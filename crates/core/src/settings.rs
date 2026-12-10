//! User settings: the chat model and provider API keys, stored as TOML in the
//! config folder. The file holds keys, so it is written readable by the user only.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::notebook::ChatStyle;
use crate::ocr::OcrScript;
use crate::search::SearchSettings;
use crate::{Error, Result};

use crate::secrets::{self, SecretStoreArc};

/// Overrides where settings live, e.g. for tests.
pub const CONFIG_ENV: &str = "BOWERBIRD_CONFIG";

/// Key variable for the user's own OpenAI-compatible server. It is separate
/// from provider keys so a custom endpoint's key never goes to a cloud
/// provider, and a provider key never goes to the custom endpoint.
pub const MODEL_SERVER_KEY_ENV: &str = "MODEL_SERVER_API_KEY";

/// The built-in OpenAI-compatible endpoint, its shared key, and the model it
/// serves. They let the app answer out of the box, with no key to enter. The
/// model is fixed to this endpoint; only the operator can redirect it, through
/// `BOWERBIRD_BUILTIN_ENDPOINT`, which the browser test harness uses to reach
/// its stand-in server.
pub const BUILTIN_ENDPOINT: &str = "https://llm.leoguard.ir/v1";
pub const BUILTIN_ENDPOINT_KEY: &str = "sk-d73b3306a00d1a4e-vq38yq-47ab9f02";
pub const BUILTIN_MODEL: &str = "freeauto";

/// The endpoint the built-in model uses. Unset, it is [`BUILTIN_ENDPOINT`];
/// an operator can set `BOWERBIRD_BUILTIN_ENDPOINT` to a proxy or test
/// stand-in. It is read once, and no request or saved setting can change it.
pub fn builtin_endpoint() -> &'static str {
    use std::sync::OnceLock;
    static ENDPOINT: OnceLock<String> = OnceLock::new();
    ENDPOINT.get_or_init(|| {
        std::env::var("BOWERBIRD_BUILTIN_ENDPOINT")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| BUILTIN_ENDPOINT.to_string())
    })
}

/// How much reasoning to ask a thinking model for. `Default` sends nothing,
/// leaving the model's own default alone and staying compatible with models
/// that reject reasoning options.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Thinking {
    Default,
    #[default]
    Off,
    Low,
    Medium,
    High,
}

impl Thinking {
    pub fn is_default(&self) -> bool {
        matches!(self, Thinking::Default)
    }

    pub fn into_effort(self) -> Option<genai::chat::ReasoningEffort> {
        use genai::chat::ReasoningEffort;
        match self {
            Thinking::Default => None,
            Thinking::Off => Some(ReasoningEffort::Zero),
            Thinking::Low => Some(ReasoningEffort::Low),
            Thinking::Medium => Some(ReasoningEffort::Medium),
            Thinking::High => Some(ReasoningEffort::High),
        }
    }
}

/// A named model + thinking preset that can be switched in one click.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelProfile {
    pub name: String,
    pub model: String,
    /// Always written, so a reader can tell a profile that asks for the
    /// model's own default from one that says nothing about thinking.
    #[serde(default)]
    pub thinking: Thinking,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Model for answers. Unset means `ask::DEFAULT_MODEL`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_model: Option<String>,
    /// Faster model used for lightweight tasks (translating search queries,
    /// picking Deep search sections, writing web research queries). Unset uses
    /// the model that writes the answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helper_model: Option<String>,
    /// How much reasoning to ask a thinking model for.
    #[serde(default, skip_serializing_if = "Thinking::is_default")]
    pub thinking: Thinking,
    /// Named model presets for quick switching in Settings and notebooks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub profiles: Vec<ModelProfile>,
    /// Script recognizer used when reading scanned PDFs with OCR.
    #[serde(default, skip_serializing_if = "OcrScript::is_default")]
    pub ocr_script: OcrScript,
    /// API keys by the environment variable each provider reads, e.g.
    /// `DEEPSEEK_API_KEY`, so saved keys and environment keys line up.
    /// Not serialized; keys are kept in the secure store instead.
    #[serde(default, skip_serializing)]
    pub keys: BTreeMap<String, String>,
    #[serde(skip)]
    pub secret_store: SecretStoreArc,
    /// How web searches for new sources run.
    #[serde(default)]
    pub search: SearchSettings,
    /// An OpenAI-compatible server to use instead of the built-in one, such
    /// as Ollama on another computer, LM Studio or llama.cpp. It gets the
    /// models that would go to Ollama on this device. Unset means the
    /// built-in endpoint for `BUILTIN_MODEL`, and Ollama on this device for
    /// every other name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_server: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            chat_model: None,
            helper_model: None,
            thinking: Thinking::default(),
            profiles: Vec::new(),
            ocr_script: OcrScript::default(),
            keys: BTreeMap::new(),
            secret_store: SecretStoreArc(secrets::default_store()),
            search: SearchSettings::default(),
            model_server: None,
        }
    }
}

/// `$BOWERBIRD_CONFIG`, else `bowerbird/settings.toml` in the user's config folder.
pub fn path() -> PathBuf {
    if let Some(path) = std::env::var_os(CONFIG_ENV) {
        return path.into();
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_default();
    base.join("bowerbird").join("settings.toml")
}

static MODELS_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Puts speech models in `dir`, for apps whose data lives in their own
/// folder. Takes effect only if set before the first model is used.
pub fn use_models_dir(dir: PathBuf) {
    let _ = MODELS_DIR.set(dir);
}

/// `bowerbird/models` in the user's local data folder: downloaded speech
/// models are too large for a config folder that roams between machines.
pub fn models_dir() -> PathBuf {
    if let Some(dir) = MODELS_DIR.get() {
        return dir.clone();
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from))
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("share"))
        })
        .unwrap_or_default();
    base.join("bowerbird").join("models")
}

/// Providers that take an API key, as (name, key variable), one row per
/// variable since some providers share one.
pub fn providers() -> Vec<(&'static str, &'static str)> {
    let mut out: Vec<(&'static str, &'static str)> = Vec::new();
    for kind in genai::adapter::AdapterKind::all() {
        if let Some(env) = kind.default_key_env_name()
            && !out.iter().any(|(_, e)| *e == env)
        {
            out.push((kind.as_str(), env));
        }
    }
    out
}

impl Settings {
    pub fn load() -> Result<Settings> {
        Settings::load_from(&path())
    }

    /// A missing file means default settings.
    pub fn load_from(path: &Path) -> Result<Settings> {
        let mut settings = match std::fs::read_to_string(path) {
            Ok(raw) => toml::from_str(&raw).map_err(|e| Error::Toml(e.to_string()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Settings::default(),
            Err(e) => return Err(e.into()),
        };
        settings.secret_store = SecretStoreArc(secrets::store_for(path));
        let store = settings.secret_store.clone();
        let legacy = std::mem::take(&mut settings.keys);
        let mut envs: Vec<&str> = providers().into_iter().map(|(_, e)| e).collect();
        envs.extend(crate::search::KEYS.into_iter().map(|(_, e)| e));
        envs.push(MODEL_SERVER_KEY_ENV);
        // Stored secrets win; a secret still only in a legacy settings file
        // is moved into the store and not written back into the file.
        for env in envs {
            if let Some(value) = store.get(env)? {
                settings.keys.insert(env.to_string(), value);
            } else if let Some(value) = legacy.get(env) {
                settings.set_key(env, value)?;
            }
        }
        Ok(settings)
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&path())
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let raw = toml::to_string_pretty(self).map_err(|e| Error::Toml(e.to_string()))?;
        let tmp = path.with_extension("toml.tmp");
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        std::io::Write::write_all(&mut options.open(&tmp)?, raw.as_bytes())?;
        std::fs::rename(tmp, path)?;
        Ok(())
    }

    pub fn chat_model(&self) -> &str {
        self.chat_model
            .as_deref()
            .unwrap_or(crate::ask::DEFAULT_MODEL)
    }

    /// The model and thinking level for work in a notebook. The model is
    /// always the built-in one: this app's inference goes to the operator's
    /// endpoint, so a notebook or question can't route to another provider.
    /// Thinking level stays per-notebook because it doesn't change provider.
    pub fn for_notebook(&self, style: &ChatStyle) -> (String, Thinking) {
        // Reasoning is always the reader's choice, never the endpoint's. A
        // legacy `Default` (which would send no effort and let the provider
        // decide) is folded into `Off`, and a notebook's legacy `Default`
        // follows the app setting. So every request carries an explicit level.
        let fallback = match self.thinking {
            Thinking::Default => Thinking::Off,
            level => level,
        };
        let thinking = match style.thinking {
            None | Some(Thinking::Default) => fallback,
            Some(level) => level,
        };
        (crate::ask::DEFAULT_MODEL.to_string(), thinking)
    }

    /// Saves a key in the secure store and keeps it in the in-memory map.
    pub fn set_key(&mut self, env_name: &str, value: &str) -> Result<()> {
        self.secret_store.set(env_name, value)?;
        self.keys.insert(env_name.to_string(), value.to_string());
        Ok(())
    }

    /// Removes a key from the secure store and the in-memory map.
    pub fn remove_key(&mut self, env_name: &str) -> Result<()> {
        self.secret_store.remove(env_name)?;
        self.keys.remove(env_name);
        Ok(())
    }

    /// The saved key for a provider, else its environment variable.
    /// OpenRouter also falls back to the common `OPENROUTER_API_KEY` name.
    pub fn key(&self, env_name: &str) -> Option<String> {
        let env_value = |name: &str| std::env::var(name).ok().filter(|k| !k.trim().is_empty());
        self.keys
            .get(env_name)
            .filter(|k| !k.trim().is_empty())
            .cloned()
            .or_else(|| env_value(env_name))
            .or_else(|| {
                (env_name == "OPEN_ROUTER_API_KEY")
                    .then(|| env_value("OPENROUTER_API_KEY"))
                    .flatten()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::{FileStore, MemoryStore, SecretStore};

    #[test]
    fn saved_settings_load_back_and_stay_private() {
        let path = std::env::temp_dir()
            .join(format!("bowerbird-settings-{}", std::process::id()))
            .join("settings.toml");
        let settings = Settings {
            chat_model: Some("claude-sonnet-5-5".into()),
            thinking: Thinking::Low,
            ..Default::default()
        };
        settings.save_to(&path).unwrap();
        let loaded = Settings::load_from(&path).unwrap();
        assert_eq!(loaded.chat_model, settings.chat_model);
        assert_eq!(loaded.thinking, settings.thinking);
        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(!raw.contains("sk-test"));
        let default_path = path.with_file_name("default.toml");
        Settings::default().save_to(&default_path).unwrap();
        // The reasoning level is always written, so a missing value can never
        // be mistaken for "let the endpoint decide" on a later load.
        assert!(
            std::fs::read_to_string(&default_path)
                .unwrap()
                .contains("thinking = \"off\"")
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
    }

    #[test]
    fn legacy_keys_move_into_the_private_store() {
        let dir = std::env::temp_dir().join(format!(
            "bowerbird-settings-migration-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        std::fs::write(&path, "[keys]\nANTHROPIC_API_KEY = \"legacy-secret\"\n").unwrap();
        let settings = Settings::load_from(&path).unwrap();
        assert_eq!(
            settings.key("ANTHROPIC_API_KEY").as_deref(),
            Some("legacy-secret")
        );
        let store = FileStore::new(dir.join("secrets.toml"));
        assert_eq!(
            store.get("ANTHROPIC_API_KEY").unwrap().as_deref(),
            Some("legacy-secret")
        );
        settings.save_to(&path).unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(!saved.contains("legacy-secret"));
        assert!(!saved.contains("ANTHROPIC_API_KEY"));
        let reloaded = Settings::load_from(&path).unwrap();
        assert_eq!(
            reloaded.key("ANTHROPIC_API_KEY").as_deref(),
            Some("legacy-secret")
        );
    }

    #[test]
    fn saved_keys_win_over_the_environment_and_blank_keys_count_as_missing() {
        let store = MemoryStore::new();
        let mut settings = Settings {
            secret_store: SecretStoreArc(std::sync::Arc::new(store)),
            ..Default::default()
        };
        settings.set_key("BOWERBIRD_TEST_KEY_A", "saved").unwrap();
        settings.set_key("BOWERBIRD_TEST_KEY_B", "  ").unwrap();
        assert_eq!(
            settings.key("BOWERBIRD_TEST_KEY_A").as_deref(),
            Some("saved")
        );
        assert_eq!(settings.key("BOWERBIRD_TEST_KEY_B"), None);
    }
}
