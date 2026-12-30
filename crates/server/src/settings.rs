//! Settings: OCR, thinking and web search. No API keys are user-configurable:
//! inference keys stay operator-owned, and the search backends are keyless.

use std::collections::BTreeMap;
use std::sync::PoisonError;

use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use bowerbird_core::ask;
use bowerbird_core::ocr::OcrScript;
use bowerbird_core::search::{self, SearchSettings};
use bowerbird_core::settings::{ModelProfile, Settings, Thinking};
use serde::{Deserialize, Serialize};

use crate::{ApiError, ApiResult, AppState, Body, blocking};

#[derive(Serialize)]
struct ProviderView {
    name: &'static str,
    key_env: &'static str,
    /// A key is saved in Settings or set in the environment.
    has_key: bool,
    /// The key is saved in Settings, so Settings can remove it.
    saved: bool,
}

/// Settings as the UI sees them. Keys never leave the server.
#[derive(Serialize)]
pub(crate) struct SettingsView {
    chat_model: String,
    default_model: &'static str,
    helper_model: Option<String>,
    thinking: Thinking,
    profiles: Vec<ModelProfile>,
    ocr_script: OcrScript,
    providers: Vec<ProviderView>,
    search: SearchSettings,
    /// Search services that take a key. None remain: DuckDuckGo and SearXNG
    /// are the only backends, and neither takes a key.
    search_keys: Vec<ProviderView>,
    model_server: Option<String>,
}

fn settings_view(settings: &Settings) -> SettingsView {
    SettingsView {
        // Inference is locked to the operator's built-in endpoint. No model,
        // provider, server address, or model key is user-configurable.
        chat_model: ask::DEFAULT_MODEL.to_string(),
        default_model: ask::DEFAULT_MODEL,
        helper_model: None,
        thinking: settings.thinking,
        profiles: Vec::new(),
        ocr_script: settings.ocr_script,
        providers: Vec::new(),
        search: settings.search.clone(),
        search_keys: Vec::new(),
        model_server: None,
    }
}

pub(crate) async fn get_settings(State(state): State<AppState>) -> Json<SettingsView> {
    Json(settings_view(&state.settings()))
}

#[derive(Deserialize)]
pub(crate) struct ModelsQuery {
    provider: String,
}

#[derive(Serialize)]
pub(crate) struct ModelsView {
    provider: String,
    models: Vec<String>,
}

/// Lists available models from a provider or the user's own server.
pub(crate) async fn list_models(
    State(state): State<AppState>,
    Query(query): Query<ModelsQuery>,
) -> ApiResult<Json<ModelsView>> {
    let (provider, models) = ask::list_models(state.settings.clone(), &query.provider).await?;
    Ok(Json(ModelsView { provider, models }))
}

#[derive(Serialize)]
pub(crate) struct ModelTest {
    provider: String,
}

/// Sends the built-in model one short message.
pub(crate) async fn test_model(State(state): State<AppState>) -> ApiResult<Json<ModelTest>> {
    let model = ask::DEFAULT_MODEL.to_string();
    let client = ask::client(state.settings.clone())?;
    let provider = tokio::time::timeout(
        std::time::Duration::from_secs(12),
        ask::check_model(&client, &model),
    )
    .await
    .map_err(|_| {
        ApiError(
            StatusCode::GATEWAY_TIMEOUT,
            "The model server did not respond within 12 seconds.".into(),
        )
    })??;
    Ok(Json(ModelTest { provider }))
}

#[derive(Deserialize)]
pub(crate) struct SettingsUpdate {
    thinking: Option<Thinking>,
    ocr_script: Option<OcrScript>,
    /// Kept so older clients that still send keys don't break, but every key
    /// is now refused: search runs without keys, and inference keys are
    /// operator-owned.
    #[serde(default)]
    keys: BTreeMap<String, String>,
    search: Option<SearchSettings>,
}

pub(crate) async fn put_settings(
    State(state): State<AppState>,
    Body(update): Body<SettingsUpdate>,
) -> ApiResult<Json<SettingsView>> {
    // Every backend is keyless now: DuckDuckGo needs no key, and SearXNG is
    // the user's own server. Any key at all is refused, even if an old client
    // still sends one.
    if let Some(name) = update
        .keys
        .keys()
        .find(|k| !search::KEYS.iter().any(|(_, env)| *env == k.as_str()))
    {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            format!("Barrel takes no API keys; {name} is not used."),
        ));
    }
    blocking(move || {
        let mut current = state
            .settings
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        let mut next = current.clone();
        if let Some(thinking) = update.thinking {
            next.thinking = thinking;
        }
        if let Some(ocr_script) = update.ocr_script {
            next.ocr_script = ocr_script;
        }
        if let Some(search) = update.search {
            next.search = search;
        }
        for (env, key) in update.keys {
            if key.trim().is_empty() {
                next.remove_key(&env)?;
            } else {
                next.set_key(&env, key.trim())?;
            }
        }
        next.save_to(&state.settings_path)?;
        *current = next;
        Ok(Json(settings_view(&current)))
    })
    .await
}
