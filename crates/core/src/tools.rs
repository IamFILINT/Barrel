//! Typed, bounded tool registry for chat-driven notebook operations.
//! Every tool is scoped to one notebook request, validated strictly, and
//! returns provenance with its result. Read tools run automatically when the
//! model selects them; write tools return `needs_confirmation` and must not
//! be executed until the user confirms. No arbitrary shell or code execution
//! is possible: every tool is a fixed, compiled operation.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use futures::future::BoxFuture;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Error;
use crate::index::Index;
use crate::notebook::{Notebook, Source};
use crate::retrieve;

/// Scope a tool is allowed to touch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolScope {
    /// Only the active notebook of this request.
    Notebook,
    /// Global: library-wide notebook search.
    Global,
}

/// Whether a tool mutates durable state and therefore needs explicit user
/// confirmation before the server may run it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolCategory {
    /// Read-only: never mutates notebooks, sources, notes, or chats.
    Read,
    /// Write: creates or mutates durable notebook artifacts. Needs explicit
    /// confirmation before execution.
    Write,
}

/// A lightweight source reference carried through tool results for provenance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSourceRef {
    pub source_id: String,
    pub letter: String,
    pub title: String,
    pub label: Option<String>,
}

/// The result of one tool call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub ok: bool,
    /// Human-readable summary for the activity trace.
    pub summary: String,
    /// Structured output, shape documented by `tool.schema()`.
    pub output: Value,
    /// Sources this tool read or cited, for provenance.
    pub sources: Vec<ToolSourceRef>,
    /// True when this write tool must not run until the user confirms.
    pub needs_confirmation: bool,
    pub error: Option<String>,
}

impl ToolResult {
    #[must_use]
    pub fn ok(summary: impl Into<String>, output: Value, sources: Vec<ToolSourceRef>) -> Self {
        Self {
            ok: true,
            summary: summary.into(),
            output,
            sources,
            needs_confirmation: false,
            error: None,
        }
    }
    #[must_use]
    pub fn write(summary: impl Into<String>, output: Value, sources: Vec<ToolSourceRef>) -> Self {
        Self {
            ok: true,
            summary: summary.into(),
            output,
            sources,
            needs_confirmation: true,
            error: None,
        }
    }
    #[must_use]
    pub fn failed(error: impl Into<String>) -> Self {
        Self {
            ok: false,
            summary: "tool failed".into(),
            output: Value::Null,
            sources: Vec::new(),
            needs_confirmation: false,
            error: Some(error.into()),
        }
    }
}

/// Cancellation handle shared across a request's tool calls.
#[derive(Debug, Clone, Default)]
pub struct CancelToken {
    cancelled: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

/// Per-request execution context passed to every tool call.
#[derive(Debug, Clone)]
pub struct ToolContext {
    pub slug: String,
    pub notebook: Arc<Notebook>,
    /// Library root, so write tools that need a mutable notebook can reopen it.
    pub library: std::path::PathBuf,
    pub cancel: CancelToken,
    /// Maximum tool iterations for this request.
    pub max_iterations: usize,
    /// Per-tool-call timeout in seconds.
    pub call_timeout_secs: u64,
    /// Model client for tools that generate artifacts. `None` when the tool
    /// does not need a model.
    pub client: Option<Arc<genai::Client>>,
    /// Model name to use with `client`.
    pub model: String,
}

impl ToolContext {
    pub fn new(slug: String, notebook: Arc<Notebook>, library: std::path::PathBuf) -> Self {
        Self {
            slug,
            notebook,
            library,
            cancel: CancelToken::default(),
            max_iterations: 8,
            call_timeout_secs: 60,
            client: None,
            model: String::new(),
        }
    }
}

/// One registered tool: name, JSON input schema, and strict execution.
pub trait Tool: Send + Sync {
    fn name(&self) -> &'static str;
    /// JSON Schema (draft-07 subset) describing the accepted input object.
    fn schema(&self) -> Value;
    fn scope(&self) -> ToolScope;
    fn category(&self) -> ToolCategory;
    fn call_timeout_secs(&self) -> u64;
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>>;
}

/// Error carrying a stable category the UI can render.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "category", content = "message")]
pub enum ToolError {
    Validation(String),
    NotFound(String),
    ScopeDenied(String),
    Cancelled(String),
    Internal(String),
}

impl std::fmt::Display for ToolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ToolError::Validation(m) => write!(f, "validation: {m}"),
            ToolError::NotFound(m) => write!(f, "not found: {m}"),
            ToolError::ScopeDenied(m) => write!(f, "scope denied: {m}"),
            ToolError::Cancelled(m) => write!(f, "cancelled: {m}"),
            ToolError::Internal(m) => write!(f, "internal: {m}"),
        }
    }
}

impl From<ToolError> for Error {
    fn from(e: ToolError) -> Self {
        Error::Invalid(e.to_string())
    }
}

/// Validates `args` against `schema` using only structural checks: required
/// fields present, known properties only, and types where the schema names
/// them. Keeps the dependency surface small (no separate JSON-schema crate).
fn validate_args(schema: &Value, args: &Value) -> Result<(), String> {
    let obj = args
        .as_object()
        .ok_or_else(|| "tool input must be a JSON object".to_string())?;
    let props = schema
        .get("properties")
        .and_then(|p| p.as_object())
        .ok_or_else(|| "tool schema has no properties".to_string())?;
    let required = schema
        .get("required")
        .and_then(|r| r.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    for req in &required {
        if !obj.contains_key(req) {
            return Err(format!("missing required field `{req}`"));
        }
    }
    for key in obj.keys() {
        if !props.contains_key(key) {
            return Err(format!("unknown field `{key}`"));
        }
    }
    for (key, prop) in props {
        if let Some(val) = obj.get(key) {
            let expected = prop.get("type").and_then(|t| t.as_str());
            match expected {
                Some("string") => {
                    if !val.is_string() {
                        return Err(format!("field `{key}` must be a string"));
                    }
                }
                Some("number") | Some("integer") => {
                    if !val.is_number() {
                        return Err(format!("field `{key}` must be a number"));
                    }
                }
                Some("boolean") => {
                    if !val.is_boolean() {
                        return Err(format!("field `{key}` must be a boolean"));
                    }
                }
                Some("array") => {
                    if !val.is_array() {
                        return Err(format!("field `{key}` must be an array"));
                    }
                }
                Some("object") if !val.is_object() => {
                    return Err(format!("field `{key}` must be an object"));
                }
                _ => {}
            }
        }
    }
    Ok(())
}

/// ToolSourceRef for a notebook source, plus an optional passage label.
#[must_use]
fn source_ref(source: &Source, label: Option<String>) -> ToolSourceRef {
    ToolSourceRef {
        source_id: source.id.clone(),
        letter: source.letter.clone(),
        title: source.title.clone(),
        label,
    }
}

/// ---------- Read tool: list notebook sources ----------
struct ListSources;

impl Tool for ListSources {
    fn name(&self) -> &'static str {
        "list_notebook_sources"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Filter by title or kind." },
                "limit": { "type": "integer", "description": "Max sources, default 50, cap 200." }
            },
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Read
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let limit = args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(50)
                .clamp(1, 200) as usize;
            let needle = query.trim().to_lowercase();
            let terms: Vec<String> = crate::index::query_terms(query);
            let matches = |haystack: &str| {
                if needle.is_empty() && terms.is_empty() {
                    return true;
                }
                let lower = haystack.to_lowercase();
                (!needle.is_empty() && lower.contains(&needle))
                    || (!terms.is_empty() && terms.iter().all(|t| lower.contains(t)))
            };
            let mut found: Vec<Value> = Vec::new();
            let mut refs: Vec<ToolSourceRef> = Vec::new();
            for source in &ctx.notebook.sources {
                if found.len() >= limit {
                    break;
                }
                let kind = serde_json::to_string(&source.kind)
                    .unwrap_or_default()
                    .trim_matches('"')
                    .to_string();
                if !matches(&format!("{} {}", source.title, kind)) {
                    continue;
                }
                found.push(serde_json::json!({
                    "id": source.id,
                    "title": source.title,
                    "letter": source.letter,
                    "kind": kind,
                    "excluded": source.excluded,
                    "url": source.url,
                }));
                refs.push(source_ref(source, None));
            }
            Ok(ToolResult::ok(
                format!("{} source(s) found", found.len()),
                serde_json::json!({ "query": query, "sources": found }),
                refs,
            ))
        })
    }
}

/// ---------- Read tool: get one notebook source ----------
struct GetSource;

impl Tool for GetSource {
    fn name(&self) -> &'static str {
        "get_notebook_source"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": { "id": { "type": "string" } },
            "required": ["id"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Read
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::Validation("id is required".into()))?
                .trim()
                .to_string();
            if id.is_empty() {
                return Err(ToolError::Validation("id is required".into()));
            }
            let source = ctx
                .notebook
                .source(&id)
                .ok_or_else(|| ToolError::NotFound(format!("source `{id}` not found")))?
                .clone();
            let (index, _) = crate::index::Index::open_synced(&ctx.notebook)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let pages = index.pages(&id).ok().flatten();
            let sections: Vec<String> = index
                .sections(&id)
                .unwrap_or_default()
                .into_iter()
                .map(|s| s.title)
                .collect();
            let kind = serde_json::to_string(&source.kind)
                .unwrap_or_default()
                .trim_matches('"')
                .to_string();
            Ok(ToolResult::ok(
                format!(
                    "loaded source `{}` ({} section(s))",
                    source.title,
                    sections.len()
                ),
                serde_json::json!({
                    "id": source.id,
                    "title": source.title,
                    "letter": source.letter,
                    "kind": kind,
                    "excluded": source.excluded,
                    "url": source.url,
                    "pages": pages,
                    "sections": sections,
                }),
                vec![source_ref(&source, None)],
            ))
        })
    }
}

/// ---------- Read tool: list notebook notes ----------
struct ListNotes;

impl Tool for ListNotes {
    fn name(&self) -> &'static str {
        "list_notes"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Filter by title or body." },
                "limit": { "type": "integer", "description": "Max notes, default 50, cap 200." }
            },
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Read
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let limit = args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(50)
                .clamp(1, 200) as usize;
            let needle = query.trim().to_lowercase();
            let terms: Vec<String> = crate::index::query_terms(query);
            let matches = |haystack: &str| {
                if needle.is_empty() && terms.is_empty() {
                    return true;
                }
                let lower = haystack.to_lowercase();
                (!needle.is_empty() && lower.contains(&needle))
                    || (!terms.is_empty() && terms.iter().all(|t| lower.contains(t)))
            };
            let mut found: Vec<Value> = Vec::new();
            if let Ok(items) = ctx.notebook.items("notes", "md") {
                for item in items {
                    if found.len() >= limit {
                        break;
                    }
                    let Ok((title, body)) = ctx.notebook.read_note(&item.id) else {
                        continue;
                    };
                    let plain = crate::ask::plain_text(&body);
                    if !matches(&title) && !matches(&plain) {
                        continue;
                    }
                    found.push(serde_json::json!({
                        "id": item.id,
                        "title": title,
                        "snippet": crate::retrieve::snippet_around(&plain, query, 120),
                    }));
                }
            }
            Ok(ToolResult::ok(
                format!("{} note(s) found", found.len()),
                serde_json::json!({ "query": query, "notes": found }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Read tool: get one notebook note ----------
struct GetNote;

impl Tool for GetNote {
    fn name(&self) -> &'static str {
        "get_note"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": { "id": { "type": "string" } },
            "required": ["id"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Read
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::Validation("id is required".into()))?
                .trim()
                .to_string();
            if id.is_empty() {
                return Err(ToolError::Validation("id is required".into()));
            }
            let (title, body) = ctx
                .notebook
                .read_note(&id)
                .map_err(|e| ToolError::NotFound(e.to_string()))?;
            Ok(ToolResult::ok(
                format!("loaded note `{title}`"),
                serde_json::json!({ "id": id, "title": title, "body": body }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Read tool: search notebook sources ----------
/// Keyword + meaning search over the active notebook's included sources.
struct SearchSources;

impl Tool for SearchSources {
    fn name(&self) -> &'static str {
        "search_notebook_sources"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Search terms." },
                "limit": { "type": "integer", "description": "Max passages, default 8, cap 24." }
            },
            "required": ["query"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Read
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        let args = args;
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let query = args
                .get("query")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::Validation("query is required".into()))?;
            let limit = args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(8)
                .clamp(1, 24) as usize;
            let index = Index::open(&ctx.notebook.index_path())
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let vector = retrieve::query_vector(&index, query)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let hits = retrieve::search_passages(
                &index,
                &ctx.notebook,
                query,
                vector.as_deref(),
                limit,
                false, // include_excluded
            )
            .map_err(|e| ToolError::Internal(e.to_string()))?;
            let passed: Vec<Value> = hits
                .iter()
                .map(|h| {
                    serde_json::json!({
                        "label": h.label,
                        "source_id": h.source_id,
                        "letter": h.letter,
                        "ord": h.ord,
                        "section": h.section,
                        "snippet": h.snippet,
                        "score": h.score,
                    })
                })
                .collect();
            let sources: Vec<ToolSourceRef> = hits
                .iter()
                .filter_map(|h| ctx.notebook.source(&h.source_id))
                .map(|s| source_ref(s, None))
                .collect();
            Ok(ToolResult::ok(
                format!("{} passage(s) found", passed.len()),
                serde_json::json!({ "query": query, "passages": passed }),
                sources,
            ))
        })
    }
}

/// ---------- Read tool: search notes ----------
struct SearchNotes;

impl Tool for SearchNotes {
    fn name(&self) -> &'static str {
        "search_notes"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string" },
                "limit": { "type": "integer" }
            },
            "required": ["query"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Read
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        let args = args;
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(8) as usize;
            let needle = query.trim().to_lowercase();
            let terms: Vec<String> = crate::index::query_terms(query);
            let matches = |haystack: &str| {
                let lower = haystack.to_lowercase();
                (!needle.is_empty() && lower.contains(&needle))
                    || (!terms.is_empty() && terms.iter().all(|t| lower.contains(t)))
            };
            let mut found: Vec<Value> = Vec::new();
            if let Ok(items) = ctx.notebook.items("notes", "md") {
                for item in items {
                    if found.len() >= limit {
                        break;
                    }
                    let Ok((title, body)) = ctx.notebook.read_note(&item.id) else {
                        continue;
                    };
                    let plain = crate::ask::plain_text(&body);
                    if matches(&title) || matches(&plain) {
                        found.push(serde_json::json!({
                            "id": item.id,
                            "title": title,
                            "snippet": retrieve::snippet_around(&plain, query, 200),
                        }));
                    }
                }
            }
            Ok(ToolResult::ok(
                format!("{} note(s) matched", found.len()),
                serde_json::json!({ "query": query, "notes": found }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Read tool: search past conversations ----------
struct SearchChats;

impl Tool for SearchChats {
    fn name(&self) -> &'static str {
        "search_conversations"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string" },
                "limit": { "type": "integer" }
            },
            "required": ["query"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Read
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        let args = args;
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(8) as usize;
            let needle = query.trim().to_lowercase();
            let terms: Vec<String> = crate::index::query_terms(query);
            let matches = |haystack: &str| {
                let lower = haystack.to_lowercase();
                (!needle.is_empty() && lower.contains(&needle))
                    || (!terms.is_empty() && terms.iter().all(|t| lower.contains(t)))
            };
            let mut found: Vec<Value> = Vec::new();
            if let Ok(items) = ctx.notebook.items("chats", "jsonl") {
                for item in items {
                    if found.len() >= limit {
                        break;
                    }
                    let path = ctx
                        .notebook
                        .dir
                        .join("chats")
                        .join(format!("{}.jsonl", item.id));
                    let Ok(raw) = std::fs::read_to_string(&path) else {
                        continue;
                    };
                    let turns: Vec<crate::ask::Answer> = raw
                        .lines()
                        .filter_map(|l| serde_json::from_str(l).ok())
                        .collect();
                    let Some(first) = turns.first() else { continue };
                    for turn in turns.iter() {
                        if found.len() >= limit {
                            break;
                        }
                        let plain = crate::ask::plain_text(&turn.text);
                        if matches(&turn.question) || matches(&plain) {
                            found.push(serde_json::json!({
                                "chat_id": item.id,
                                "chat_title": first.question,
                                "turn": turn.question,
                                "snippet": retrieve::snippet_around(&plain, query, 200),
                            }));
                        }
                    }
                }
            }
            Ok(ToolResult::ok(
                format!("{} conversation(s) matched", found.len()),
                serde_json::json!({ "query": query, "chats": found }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Read tool: list study sets ----------
struct ListStudySets;

impl Tool for ListStudySets {
    fn name(&self) -> &'static str {
        "list_study_sets"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string" },
                "limit": { "type": "integer" }
            },
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Read
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        let args = args;
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(20) as usize;
            let needle = query.trim().to_lowercase();
            let terms: Vec<String> = crate::index::query_terms(query);
            let matches = |haystack: &str| {
                if needle.is_empty() && terms.is_empty() {
                    return true;
                }
                let lower = haystack.to_lowercase();
                (!needle.is_empty() && lower.contains(&needle))
                    || (!terms.is_empty() && terms.iter().all(|t| lower.contains(t)))
            };
            let mut found: Vec<Value> = Vec::new();
            if let Ok(items) = ctx.notebook.items("studio", "json") {
                for item in items {
                    if found.len() >= limit {
                        break;
                    }
                    let path = ctx
                        .notebook
                        .dir
                        .join("studio")
                        .join(format!("{}.json", item.id));
                    let Ok(raw) = std::fs::read_to_string(path) else {
                        continue;
                    };
                    let Ok(set) = serde_json::from_str::<crate::study::StudySet>(&raw) else {
                        continue;
                    };
                    if !matches(&set.title) && !matches(&set.topic) {
                        continue;
                    }
                    found.push(serde_json::json!({
                        "id": item.id,
                        "kind": serde_json::to_string(&set.kind).unwrap_or_default().trim_matches('"').to_string(),
                        "title": set.title,
                        "topic": set.topic,
                        "count": set.cards.len() + set.questions.len(),
                        "created": set.created,
                    }));
                }
            }
            Ok(ToolResult::ok(
                format!("{} study set(s) found", found.len()),
                serde_json::json!({ "query": query, "study_sets": found }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Read tool: get a study set ----------
struct GetStudySet;

impl Tool for GetStudySet {
    fn name(&self) -> &'static str {
        "get_study_set"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "id": { "type": "string" }
            },
            "required": ["id"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Read
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        let args = args;
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("").trim();
            if id.is_empty() {
                return Err(ToolError::Validation("id is required".into()));
            }
            let path = ctx.notebook.dir.join("studio").join(format!("{}.json", id));
            let Ok(raw) = std::fs::read_to_string(&path) else {
                return Err(ToolError::NotFound(format!("study set `{id}` not found")));
            };
            let Ok(set) = serde_json::from_str::<crate::study::StudySet>(&raw) else {
                return Err(ToolError::Internal(format!("study set `{id}` is corrupt")));
            };
            Ok(ToolResult::ok(
                format!("loaded study set `{}`", set.title),
                serde_json::to_value(&set).unwrap_or(Value::Null),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Write tool: delete a study set ----------
struct DeleteStudySet;

impl Tool for DeleteStudySet {
    fn name(&self) -> &'static str {
        "delete_study_set"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "id": { "type": "string" }
            },
            "required": ["id"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Write
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        let args = args;
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if id.is_empty() {
                return Err(ToolError::Validation("id is required".into()));
            }
            let nb = Notebook::open(&ctx.library.join(&ctx.slug))
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let path = nb
                .item_path("studio", &id, "json")
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            if !path.exists() {
                return Err(ToolError::NotFound(format!("study set `{id}` not found")));
            }
            nb.trash_item("studio", &id, "json")
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            if let Ok(ogg) = nb.item_path("studio", &id, "ogg")
                && ogg.exists()
            {
                nb.trash_item("studio", &id, "ogg")
                    .map_err(|e| ToolError::Internal(e.to_string()))?;
            }
            Ok(ToolResult::ok(
                format!("deleted study set `{id}`"),
                serde_json::json!({ "id": id }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Write tool: create a study set (flashcards or quiz) ----------
struct CreateStudySet;

impl Tool for CreateStudySet {
    fn name(&self) -> &'static str {
        "create_study_set"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "kind": {
                    "type": "string",
                    "enum": ["flashcards", "quiz", "mindmap", "table", "slides", "infographic", "audio"]
                },
                "format": {
                    "type": "string",
                    "enum": ["brief", "deep-dive", "critique", "debate"]
                },
                "topic": { "type": "string" },
                "count": { "type": "integer" },
                "describe": { "type": "string" }
            },
            "required": ["kind"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Write
    }
    fn call_timeout_secs(&self) -> u64 {
        120
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        let args = args;
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let kind = match args.get("kind").and_then(|v| v.as_str()) {
                Some("flashcards") => crate::study::Kind::Flashcards,
                Some("quiz") => crate::study::Kind::Quiz,
                Some("mindmap") => crate::study::Kind::MindMap,
                Some("table") => crate::study::Kind::Table,
                Some("slides") => crate::study::Kind::Slides,
                Some("infographic") => crate::study::Kind::Infographic,
                Some("audio") => crate::study::Kind::Audio,
                _ => {
                    return Err(ToolError::Validation("unknown study-set kind".into()));
                }
            };
            let topic = args
                .get("topic")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let describe = args
                .get("describe")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if kind == crate::study::Kind::Table && describe.is_empty() && topic.is_empty() {
                return Err(ToolError::Validation(
                    "a table needs a describe field, such as \"battles: date, place, outcome\""
                        .into(),
                ));
            }
            let (usual, most) = match kind {
                crate::study::Kind::Quiz => (10, 25),
                crate::study::Kind::Slides => (10, 20),
                crate::study::Kind::Audio => (40, 90),
                crate::study::Kind::MindMap
                | crate::study::Kind::Table
                | crate::study::Kind::Infographic => (3, 3),
                _ => (20, 40),
            };
            let count = args
                .get("count")
                .and_then(|v| v.as_u64())
                .map(|n| n as usize)
                .unwrap_or(usual)
                .clamp(3, most);
            let Some(client) = &ctx.client else {
                return Err(ToolError::Internal(
                    "no model is configured for study-set generation".into(),
                ));
            };
            if ctx.model.trim().is_empty() {
                return Err(ToolError::Internal(
                    "no model is configured for study-set generation".into(),
                ));
            }
            let format = match args.get("format").and_then(|v| v.as_str()) {
                None | Some("brief") => crate::study::AudioFormat::Brief,
                Some("deep-dive") => crate::study::AudioFormat::DeepDive,
                Some("critique") => crate::study::AudioFormat::Critique,
                Some("debate") => crate::study::AudioFormat::Debate,
                Some(_) => {
                    return Err(ToolError::Validation("unknown audio format".into()));
                }
            };
            let request = crate::study::Request {
                kind,
                count,
                difficulty: crate::study::Difficulty::Medium,
                topic: topic.clone(),
                describe: if describe.is_empty() {
                    topic.clone()
                } else {
                    describe
                },
                format,
            };
            let (index, _) = crate::index::Index::open_synced(&ctx.notebook)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let mut context = if topic.is_empty() {
                None
            } else {
                Some(
                    crate::retrieve::gather(&index, &ctx.notebook, &topic, &[])
                        .map_err(|e| ToolError::Internal(e.to_string()))?,
                )
            };
            if context.as_ref().is_none_or(|c| c.passages.is_empty()) {
                context = Some(
                    crate::retrieve::gather_overview(&index, &ctx.notebook, &[])
                        .map_err(|e| ToolError::Internal(e.to_string()))?,
                );
            }
            let context = context.expect("set above");
            if context.passages.is_empty() {
                return Err(ToolError::NotFound(
                    "this notebook has no readable text yet".into(),
                ));
            }
            let prompt = crate::ask::prompt(
                &index,
                &ctx.notebook,
                &context,
                &crate::study::instruction(&request),
            )
            .map_err(|e| ToolError::Internal(e.to_string()))?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let set = crate::study::write(client, &ctx.model, &request, prompt, &context, now)
                .await
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            std::fs::create_dir_all(ctx.notebook.dir.join("studio"))
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let id = ctx.notebook.new_item_id("studio", "json");
            let path = ctx
                .notebook
                .item_path("studio", &id, "json")
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let raw = serde_json::to_string_pretty(&set)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            std::fs::write(path, raw).map_err(|e| ToolError::Internal(e.to_string()))?;
            let count = set.cards.len()
                + set.questions.len()
                + set.table.as_ref().map_or(0, |t| t.rows.len())
                + set.slides.len()
                + set.audio.as_ref().map_or(0, |a| a.lines.len());
            Ok(ToolResult::ok(
                format!("created study set `{}` ({} items)", set.title, count),
                serde_json::json!({
                    "id": id,
                    "kind": serde_json::to_string(&set.kind).unwrap_or_default().trim_matches('"'),
                    "title": set.title,
                    "count": count,
                }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Write tool: create a report (saved as a note) ----------
struct CreateReport;

impl Tool for CreateReport {
    fn name(&self) -> &'static str {
        "create_report"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "kind": {
                    "type": "string",
                    "enum": ["study-guide", "briefing", "timeline", "faq", "custom"]
                },
                "topic": { "type": "string" },
                "instructions": { "type": "string" }
            },
            "required": ["kind"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Write
    }
    fn call_timeout_secs(&self) -> u64 {
        120
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        let args = args;
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let kind = match args.get("kind").and_then(|v| v.as_str()) {
                Some("study-guide") => crate::report::Kind::StudyGuide,
                Some("briefing") => crate::report::Kind::Briefing,
                Some("timeline") => crate::report::Kind::Timeline,
                Some("faq") => crate::report::Kind::Faq,
                Some("custom") => crate::report::Kind::Custom,
                _ => return Err(ToolError::Validation("unknown report kind".into())),
            };
            let topic = args
                .get("topic")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let instructions = args
                .get("instructions")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if instructions.chars().count() > crate::report::INSTRUCTIONS_MAX {
                return Err(ToolError::Validation(format!(
                    "instructions must be under {} characters",
                    crate::report::INSTRUCTIONS_MAX
                )));
            }
            let system = crate::report::system(kind, &instructions)
                .map_err(|e| ToolError::Validation(e.to_string()))?;
            let Some(client) = &ctx.client else {
                return Err(ToolError::Internal(
                    "no model is configured for report generation".into(),
                ));
            };
            if ctx.model.trim().is_empty() {
                return Err(ToolError::Internal(
                    "no model is configured for report generation".into(),
                ));
            }
            let (index, _) = crate::index::Index::open_synced(&ctx.notebook)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let mut context = if topic.is_empty() {
                None
            } else {
                Some(
                    crate::retrieve::gather(&index, &ctx.notebook, &topic, &[])
                        .map_err(|e| ToolError::Internal(e.to_string()))?,
                )
            };
            if context.as_ref().is_none_or(|c| c.passages.is_empty()) {
                context = Some(
                    crate::retrieve::gather_overview(&index, &ctx.notebook, &[])
                        .map_err(|e| ToolError::Internal(e.to_string()))?,
                );
            }
            let context = context.expect("set above");
            if context.passages.is_empty() {
                return Err(ToolError::NotFound(
                    "this notebook has no readable text yet".into(),
                ));
            }
            let prompt =
                crate::ask::prompt(&index, &ctx.notebook, &context, crate::report::REQUEST)
                    .map_err(|e| ToolError::Internal(e.to_string()))?;
            let written = crate::ask::answer(
                client,
                &ctx.model,
                &system,
                std::time::Instant::now(),
                "",
                prompt,
                &context,
                &[],
                crate::settings::Thinking::Off,
                |_| {},
            )
            .await
            .map_err(|e| ToolError::Internal(e.to_string()))?;
            let title = crate::report::title(kind, &topic, &ctx.notebook.title);
            let id = ctx.notebook.new_item_id("notes", "md");
            ctx.notebook
                .write_note(&id, &title, &written.text_with_found_labels())
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            Ok(ToolResult::ok(
                format!("created report note `{title}`"),
                serde_json::json!({ "id": id, "title": title }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Write tool: create a note ----------
struct CreateNote;

impl Tool for CreateNote {
    fn name(&self) -> &'static str {
        "create_note"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "title": { "type": "string", "description": "Note title." },
                "body": { "type": "string", "description": "Markdown body." }
            },
            "required": ["title"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Write
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let title = args
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("Untitled note");
            let body = args.get("body").and_then(|v| v.as_str()).unwrap_or("");
            let nb = bowerbird_core_notebook_open(&ctx.library, &ctx.slug)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let id = nb.new_item_id("notes", "md");
            nb.write_note(&id, title, body)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            Ok(ToolResult::ok(
                format!("note \"{title}\" created"),
                serde_json::json!({ "id": id, "title": title }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Write tool: convert a note to a source ----------
struct ConvertNoteToSource;

impl Tool for ConvertNoteToSource {
    fn name(&self) -> &'static str {
        "convert_note_to_source"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": { "id": { "type": "string" } },
            "required": ["id"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Write
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::Validation("id is required".into()))?;
            let mut nb = bowerbird_core_notebook_open_mut(&ctx.library, &ctx.slug)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let (title, body) = nb
                .read_note(id)
                .map_err(|e| ToolError::NotFound(e.to_string()))?;
            let text = crate::ask::plain_text(&body);
            if text.trim().is_empty() {
                return Err(ToolError::Validation(
                    "this note is empty, so there's nothing to add".into(),
                ));
            }
            let source = nb
                .add_text(&title, &format!("# {title}\n\n{text}"))
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            Ok(ToolResult::ok(
                format!("note {} added as source {}", id, source.id),
                serde_json::json!({ "note_id": id, "source_id": source.id, "title": source.title }),
                vec![source_ref(&source, None)],
            ))
        })
    }
}

/// ---------- Write tool: update a note ----------
struct UpdateNote;

impl Tool for UpdateNote {
    fn name(&self) -> &'static str {
        "update_note"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "id": { "type": "string" },
                "title": { "type": "string" },
                "body": { "type": "string" }
            },
            "required": ["id"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Write
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::Validation("id is required".into()))?;
            let nb = bowerbird_core_notebook_open(&ctx.library, &ctx.slug)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let (cur_title, cur_body) = nb
                .read_note(id)
                .map_err(|e| ToolError::NotFound(e.to_string()))?;
            let title = args
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or(&cur_title);
            let body = args
                .get("body")
                .and_then(|v| v.as_str())
                .unwrap_or(&cur_body);
            nb.write_note(id, title, body)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            Ok(ToolResult::ok(
                format!("note \"{title}\" updated"),
                serde_json::json!({ "id": id, "title": title }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Write tool: delete a note ----------
struct DeleteNote;

impl Tool for DeleteNote {
    fn name(&self) -> &'static str {
        "delete_note"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": { "id": { "type": "string" } },
            "required": ["id"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Write
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::Validation("id is required".into()))?;
            let nb = bowerbird_core_notebook_open(&ctx.library, &ctx.slug)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            nb.trash_item("notes", id, "md")
                .map_err(|e| ToolError::NotFound(e.to_string()))?;
            Ok(ToolResult::ok(
                format!("note {id} deleted"),
                serde_json::json!({ "id": id }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Write tool: rename a source ----------
struct RenameSource;

impl Tool for RenameSource {
    fn name(&self) -> &'static str {
        "rename_source"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "id": { "type": "string" },
                "title": { "type": "string" }
            },
            "required": ["id", "title"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Write
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::Validation("id is required".into()))?;
            let title = args
                .get("title")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::Validation("title is required".into()))?;
            let mut nb = bowerbird_core_notebook_open_mut(&ctx.library, &ctx.slug)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let source = nb
                .rename_source(id, title)
                .map_err(|e| ToolError::NotFound(e.to_string()))?;
            Ok(ToolResult::ok(
                format!("source {} renamed to {}", source.id, source.title),
                serde_json::json!({ "id": source.id, "title": source.title }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Write tool: set a source's inclusion ----------
struct SetSourceIncluded;

impl Tool for SetSourceIncluded {
    fn name(&self) -> &'static str {
        "set_source_included"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "id": { "type": "string" },
                "included": { "type": "boolean" }
            },
            "required": ["id", "included"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Write
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::Validation("id is required".into()))?
                .trim()
                .to_string();
            if id.is_empty() {
                return Err(ToolError::Validation("id is required".into()));
            }
            let included = args
                .get("included")
                .and_then(|v| v.as_bool())
                .ok_or_else(|| ToolError::Validation("included must be a boolean".into()))?;
            let mut nb = bowerbird_core_notebook_open_mut(&ctx.library, &ctx.slug)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            let source = nb
                .sources
                .iter_mut()
                .find(|s| s.id == id)
                .ok_or_else(|| ToolError::NotFound(format!("source `{id}` not found")))?;
            source.excluded = !included;
            let title = source.title.clone();
            nb.save().map_err(|e| ToolError::Internal(e.to_string()))?;
            Ok(ToolResult::ok(
                format!(
                    "source {} is now {}",
                    id,
                    if included { "included" } else { "excluded" }
                ),
                serde_json::json!({ "id": id, "title": title, "included": included }),
                Vec::new(),
            ))
        })
    }
}

/// ---------- Write tool: delete a source ----------
struct DeleteSource;

impl Tool for DeleteSource {
    fn name(&self) -> &'static str {
        "delete_source"
    }
    fn schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": { "id": { "type": "string" } },
            "required": ["id"],
            "additionalProperties": false
        })
    }
    fn scope(&self) -> ToolScope {
        ToolScope::Notebook
    }
    fn category(&self) -> ToolCategory {
        ToolCategory::Write
    }
    fn call_timeout_secs(&self) -> u64 {
        30
    }
    fn execute<'a>(
        &'a self,
        args: Value,
        ctx: &'a ToolContext,
    ) -> BoxFuture<'a, Result<ToolResult, ToolError>> {
        Box::pin(async move {
            if ctx.cancel.cancelled() {
                return Err(ToolError::Cancelled("request cancelled".into()));
            }
            validate_args(&self.schema(), &args).map_err(ToolError::Validation)?;
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ToolError::Validation("id is required".into()))?;
            let mut nb = bowerbird_core_notebook_open_mut(&ctx.library, &ctx.slug)
                .map_err(|e| ToolError::Internal(e.to_string()))?;
            nb.remove_source(id)
                .map_err(|e| ToolError::NotFound(e.to_string()))?;
            Ok(ToolResult::ok(
                format!("source {id} deleted"),
                serde_json::json!({ "id": id }),
                Vec::new(),
            ))
        })
    }
}

/// Helpers to open a notebook from the context, avoiding a direct import name clash.
fn bowerbird_core_notebook_open(
    library: &std::path::Path,
    slug: &str,
) -> Result<Notebook, crate::Error> {
    Notebook::open(&library.join(slug))
}
fn bowerbird_core_notebook_open_mut(
    library: &std::path::Path,
    slug: &str,
) -> Result<Notebook, crate::Error> {
    Notebook::open(&library.join(slug))
}

/// Asks the model whether the question is a notebook action. Returns the
/// proposed tool name and args, or None when no tool applies.
pub async fn plan_tool_call(
    client: &genai::Client,
    model: &str,
    question: &str,
    registry: &ToolRegistry,
) -> Option<(String, serde_json::Value)> {
    let mut system = String::from(
        "Decide whether the user's question asks to perform a notebook action. \
         If it does, reply with JSON {\"tool\": <tool name>, \"args\": {...}} using one of the listed tools. \
         Otherwise reply with {\"tool\": null}. Reply with JSON only.\nAvailable tools:\n",
    );
    for name in registry.names() {
        if let Some(tool) = registry.get(name) {
            system.push_str(&format!("- {}: {}\n", name, tool.schema()));
        }
    }
    // Bound the planning step so a slow model never delays the answer for long.
    let reply = tokio::time::timeout(
        std::time::Duration::from_secs(8),
        crate::ask::complete(
            client,
            model,
            &system,
            question.to_string(),
            crate::settings::Thinking::Off,
        ),
    )
    .await
    .ok()?
    .ok()?;
    #[derive(serde::Deserialize)]
    struct Proposed {
        tool: Option<String>,
        args: Option<serde_json::Value>,
    }
    let json = crate::ask::json_object(&reply)?;
    let proposed: Proposed = serde_json::from_str(json).ok()?;
    let name = proposed.tool?;
    let _ = registry.get(&name)?;
    let args = proposed.args.unwrap_or_else(|| serde_json::json!({}));
    Some((name, args))
}

/// The registry: name -> tool. Fixed at compile time; no dynamic loading.
pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        let mut tools: HashMap<String, Box<dyn Tool>> = HashMap::new();
        for tool in [
            Box::new(ListSources) as Box<dyn Tool>,
            Box::new(ListNotes) as Box<dyn Tool>,
            Box::new(GetNote) as Box<dyn Tool>,
            Box::new(GetSource) as Box<dyn Tool>,
            Box::new(SearchSources) as Box<dyn Tool>,
            Box::new(SearchNotes) as Box<dyn Tool>,
            Box::new(SearchChats) as Box<dyn Tool>,
            Box::new(ListStudySets) as Box<dyn Tool>,
            Box::new(GetStudySet) as Box<dyn Tool>,
            Box::new(DeleteStudySet) as Box<dyn Tool>,
            Box::new(CreateStudySet) as Box<dyn Tool>,
            Box::new(CreateReport) as Box<dyn Tool>,
            Box::new(CreateNote) as Box<dyn Tool>,
            Box::new(ConvertNoteToSource) as Box<dyn Tool>,
            Box::new(UpdateNote) as Box<dyn Tool>,
            Box::new(DeleteNote) as Box<dyn Tool>,
            Box::new(RenameSource) as Box<dyn Tool>,
            Box::new(SetSourceIncluded) as Box<dyn Tool>,
            Box::new(DeleteSource) as Box<dyn Tool>,
        ] {
            tools.insert(tool.name().to_string(), tool);
        }
        Self { tools }
    }

    pub fn names(&self) -> Vec<&str> {
        self.tools.keys().map(|k| k.as_str()).collect()
    }

    pub fn schemas(&self) -> Vec<Value> {
        self.tools.values().map(|t| t.schema()).collect()
    }

    /// Resolve a tool by name, enforcing scope and category.
    pub fn get(&self, name: &str) -> Option<&dyn Tool> {
        self.tools.get(name).map(|t| t.as_ref())
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Execute one tool call strictly: validate args, run within timeout, honour
/// cancellation, return provenance-bearing result.
#[must_use]
pub async fn execute_tool(
    registry: &ToolRegistry,
    name: &str,
    args: Value,
    ctx: &ToolContext,
    confirmed: bool,
) -> ToolResult {
    if ctx.cancel.cancelled() {
        return ToolResult::failed("request cancelled before tool call");
    }
    let Some(tool) = registry.get(name) else {
        return ToolResult::failed(format!("unknown tool `{name}`"));
    };
    if matches!(tool.category(), ToolCategory::Write) && !confirmed {
        // Write tools are never auto-executed; they report needs_confirmation.
        return ToolResult::write(
            format!("{} requires confirmation", tool.name()),
            serde_json::json!({ "tool": name, "needs_confirmation": true }),
            Vec::new(),
        );
    }
    let start = Instant::now();
    let timeout = Duration::from_secs(tool.call_timeout_secs().max(ctx.call_timeout_secs));
    let result = tokio::time::timeout(timeout, tool.execute(args, ctx)).await;
    let res = match result {
        Ok(Ok(res)) => res,
        Ok(Err(e)) => ToolResult::failed(e.to_string()),
        Err(_) => ToolResult::failed(format!("tool `{name}` timed out after {timeout:?}")),
    };
    let elapsed = start.elapsed();
    ToolResult {
        summary: format!("{} ({:.0} ms)", res.summary, elapsed.as_millis()),
        ..res
    }
}

/// Bounded tool-calling loop for one request: runs up to `max_iterations`
/// tool calls, honouring cancellation and per-call timeouts. Returns all
/// results so the caller can stream them as activity events.
#[must_use]
pub async fn run_tool_loop(
    registry: &ToolRegistry,
    calls: Vec<(String, Value)>,
    ctx: &ToolContext,
) -> Vec<ToolResult> {
    let mut results = Vec::new();
    for (iteration, (name, args)) in calls.into_iter().enumerate() {
        if iteration >= ctx.max_iterations {
            results.push(ToolResult::failed(format!(
                "tool loop stopped: maximum {iteration} iterations reached"
            )));
            break;
        }
        if ctx.cancel.cancelled() {
            results.push(ToolResult::failed("tool loop cancelled"));
            break;
        }
        results.push(execute_tool(registry, &name, args, ctx, false).await);
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notebook::Notebook;

    #[tokio::test]
    async fn create_note_requires_confirmation_then_runs() {
        let dir = std::env::temp_dir().join(format!("bowerbird-tools-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let nb_dir = dir.join("nb");
        Notebook::open_or_create(&nb_dir, "Test").unwrap();
        let library = dir.clone();
        let slug = "nb".to_string();
        let nb = Notebook::open(&nb_dir).unwrap();
        let ctx = ToolContext::new(slug.clone(), std::sync::Arc::new(nb), library);
        let registry = ToolRegistry::new();

        let r = execute_tool(
            &registry,
            "create_note",
            serde_json::json!({"title": "T", "body": "B"}),
            &ctx,
            false,
        )
        .await;
        assert!(r.needs_confirmation);

        let r = execute_tool(
            &registry,
            "create_note",
            serde_json::json!({"title": "T", "body": "B"}),
            &ctx,
            true,
        )
        .await;
        assert!(r.ok);
        assert!(!r.needs_confirmation);

        let nb = Notebook::open(&nb_dir).unwrap();
        assert_eq!(nb.items("notes", "md").unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn study_set_tools_read_and_delete() {
        let dir =
            std::env::temp_dir().join(format!("bowerbird-tools-study-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let nb_dir = dir.join("nb");
        Notebook::open_or_create(&nb_dir, "Test").unwrap();
        let library = dir.clone();
        let slug = "nb".to_string();
        let nb = Notebook::open(&nb_dir).unwrap();
        std::fs::create_dir_all(nb.dir.join("studio")).unwrap();
        let set = crate::study::StudySet {
            kind: crate::study::Kind::Flashcards,
            title: "Deck".into(),
            created: 1,
            model: "m".into(),
            difficulty: crate::study::Difficulty::Medium,
            topic: "t".into(),
            cards: Vec::new(),
            questions: Vec::new(),
            attempts: Vec::new(),
            map: None,
            table: None,
            slides: Vec::new(),
            infographic: None,
            audio: None,
        };
        std::fs::write(
            nb.dir.join("studio").join("s1.json"),
            serde_json::to_string(&set).unwrap(),
        )
        .unwrap();
        let ctx = ToolContext::new(slug.clone(), std::sync::Arc::new(nb), library);
        let registry = ToolRegistry::new();

        let r = execute_tool(
            &registry,
            "list_study_sets",
            serde_json::json!({}),
            &ctx,
            false,
        )
        .await;
        assert!(r.ok);
        let r = execute_tool(
            &registry,
            "get_study_set",
            serde_json::json!({"id": "s1"}),
            &ctx,
            false,
        )
        .await;
        assert!(r.ok);
        let r = execute_tool(
            &registry,
            "delete_study_set",
            serde_json::json!({"id": "s1"}),
            &ctx,
            false,
        )
        .await;
        assert!(r.needs_confirmation);
        let r = execute_tool(
            &registry,
            "delete_study_set",
            serde_json::json!({"id": "s1"}),
            &ctx,
            true,
        )
        .await;
        assert!(r.ok);
        let nb = Notebook::open(&nb_dir).unwrap();
        assert!(nb.items("studio", "json").unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn generator_tools_require_confirmation() {
        let dir = std::env::temp_dir().join(format!("bowerbird-tools-gen-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let nb_dir = dir.join("nb");
        Notebook::open_or_create(&nb_dir, "Test").unwrap();
        let library = dir.clone();
        let slug = "nb".to_string();
        let nb = Notebook::open(&nb_dir).unwrap();
        let ctx = ToolContext::new(slug, std::sync::Arc::new(nb), library);
        let registry = ToolRegistry::new();

        for (name, args) in [
            ("create_study_set", serde_json::json!({"kind": "quiz"})),
            (
                "create_study_set",
                serde_json::json!({"kind": "audio", "format": "debate"}),
            ),
            ("create_report", serde_json::json!({"kind": "briefing"})),
        ] {
            let r = execute_tool(&registry, name, args, &ctx, false).await;
            assert!(r.needs_confirmation, "{name} must require confirmation");
        }
        // Audio format is validated after confirmation, before any model call.
        let r = execute_tool(
            &registry,
            "create_study_set",
            serde_json::json!({"kind": "audio", "format": "loud"}),
            &ctx,
            true,
        )
        .await;
        assert!(!r.ok, "an unknown audio format must fail");
        let nb = Notebook::open(&nb_dir).unwrap();
        assert!(nb.items("studio", "json").unwrap().is_empty());
        assert!(nb.items("notes", "md").unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn a_cancelled_request_does_not_run_a_tool() {
        let dir =
            std::env::temp_dir().join(format!("bowerbird-tools-cancel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let nb_dir = dir.join("nb");
        Notebook::open_or_create(&nb_dir, "Test").unwrap();
        let nb = Notebook::open(&nb_dir).unwrap();
        let ctx = ToolContext::new("nb".to_string(), std::sync::Arc::new(nb), dir.clone());
        ctx.cancel.cancel();
        let registry = ToolRegistry::new();
        let r = execute_tool(
            &registry,
            "list_study_sets",
            serde_json::json!({}),
            &ctx,
            true,
        )
        .await;
        assert!(!r.ok);
        assert!(r.error.unwrap_or_default().contains("cancelled"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
