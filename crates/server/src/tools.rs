//! Typed tool execution for the UI and chat: runs a registered tool for one
//! notebook, asking for confirmation before any write tool runs.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path as UrlPath, State};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use bowerbird_core::tools::{ToolContext, ToolRegistry, execute_tool};

use crate::{ApiResult, AppState, Body, blocking, open_notebook};

#[derive(Deserialize)]
pub(crate) struct ToolCall {
    #[serde(default)]
    args: Value,
    #[serde(default)]
    confirmed: bool,
}

#[derive(Serialize)]
pub(crate) struct ToolListEntry {
    name: String,
    schema: Value,
}

/// Lists the tools available for a notebook.
pub(crate) async fn list_tools(
    State(_state): State<AppState>,
    UrlPath(_slug): UrlPath<String>,
) -> ApiResult<Json<Vec<ToolListEntry>>> {
    let registry = ToolRegistry::new();
    let mut out = Vec::new();
    for name in registry.names() {
        if let Some(tool) = registry.get(name) {
            out.push(ToolListEntry {
                name: name.to_string(),
                schema: tool.schema(),
            });
        }
    }
    Ok(Json(out))
}

/// Runs one tool for a notebook. Write tools return `needs_confirmation`
/// unless `confirmed` is true.
pub(crate) async fn run_tool(
    State(state): State<AppState>,
    UrlPath((slug, name)): UrlPath<(String, String)>,
    Body(body): Body<ToolCall>,
) -> ApiResult<Json<bowerbird_core::tools::ToolResult>> {
    let library = (*state.library).clone();
    let slug_for_nb = slug.clone();
    let state_for_nb = state.clone();
    let notebook = blocking(move || open_notebook(&state_for_nb, &slug_for_nb)).await?;
    let (model, thinking) = state.settings().for_notebook(&notebook.chat);
    let mut ctx = ToolContext::new(slug, Arc::new(notebook), library);
    // Tools that generate artifacts need a model client.
    if let Ok(client) = bowerbird_core::ask::client_with_thinking(state.settings.clone(), thinking)
    {
        ctx.client = Some(Arc::new(client));
        ctx.model = model;
    }
    let registry = ToolRegistry::new();
    let result = execute_tool(&registry, &name, body.args, &ctx, body.confirmed).await;
    Ok(Json(result))
}
