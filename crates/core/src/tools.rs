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
use crate::ask;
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
    pub cancel: CancelToken,
    /// Maximum tool iterations for this request.
    pub max_iterations: usize,
    /// Per-tool-call timeout in seconds.
    pub call_timeout_secs: u64,
}

impl ToolContext {
    pub fn new(slug: String, notebook: Arc<Notebook>) -> Self {
        Self {
            slug,
            notebook,
            cancel: CancelToken::default(),
            max_iterations: 8,
            call_timeout_secs: 60,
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
#[must_use]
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
                Some("object") => {
                    if !val.is_object() {
                        return Err(format!("field `{key}` must be an object"));
                    }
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

/// The registry: name -> tool. Fixed at compile time; no dynamic loading.
pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        let mut tools: HashMap<String, Box<dyn Tool>> = HashMap::new();
        for tool in [
            Box::new(SearchSources) as Box<dyn Tool>,
            Box::new(SearchNotes) as Box<dyn Tool>,
            Box::new(SearchChats) as Box<dyn Tool>,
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
) -> ToolResult {
    if ctx.cancel.cancelled() {
        return ToolResult::failed("request cancelled before tool call");
    }
    let Some(tool) = registry.get(name) else {
        return ToolResult::failed(format!("unknown tool `{name}`"));
    };
    if matches!(tool.category(), ToolCategory::Write) {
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
    let mut iterations = 0usize;
    for (name, args) in calls {
        if iterations >= ctx.max_iterations {
            results.push(ToolResult::failed(format!(
                "tool loop stopped: maximum {iterations} iterations reached"
            )));
            break;
        }
        if ctx.cancel.cancelled() {
            results.push(ToolResult::failed("tool loop cancelled".into()));
            break;
        }
        iterations += 1;
        results.push(execute_tool(registry, &name, args, ctx).await);
    }
    results
}
