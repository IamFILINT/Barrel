//! Secure credential storage abstraction.
//!
//! On Android the store uses Android Keystore via `android-native-keyring-store`.
//! Elsewhere it falls back to a `secrets.toml` file with 0600 permissions.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::{Error, Result};
#[cfg(target_os = "android")]
use keyring_core::Entry;

/// Trait for a store of long-lived secrets.
pub trait SecretStore: Send + Sync {
    fn get(&self, name: &str) -> Result<Option<String>>;
    fn set(&self, name: &str, value: &str) -> Result<()>;
    fn remove(&self, name: &str) -> Result<()>;
}

/// Returns the platform-appropriate secret store.
pub fn default_store() -> Arc<dyn SecretStore> {
    store_for(&crate::settings::path())
}

/// Returns a store for a settings file path. On non-Android platforms the
/// secrets file lives next to the settings file.
pub fn store_for(settings_path: &std::path::Path) -> Arc<dyn SecretStore> {
    #[cfg(target_os = "android")]
    {
        let _ = settings_path;
        Arc::new(AndroidKeyStore::new())
    }
    #[cfg(not(target_os = "android"))]
    {
        let path = settings_path.with_file_name("secrets.toml");
        Arc::new(FileStore { path })
    }
}

/// File-backed store used on non-Android platforms and in tests.
pub struct FileStore {
    path: PathBuf,
}

impl FileStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn read(&self) -> Result<std::collections::BTreeMap<String, String>> {
        match std::fs::read_to_string(&self.path) {
            Ok(raw) => toml::from_str(&raw).map_err(|e| Error::Toml(e.to_string())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Ok(std::collections::BTreeMap::new())
            }
            Err(e) => Err(e.into()),
        }
    }

    fn write(&self, map: &std::collections::BTreeMap<String, String>) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let raw = toml::to_string_pretty(map).map_err(|e| Error::Toml(e.to_string()))?;
        let tmp = self.path.with_extension("toml.tmp");
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        std::io::Write::write_all(&mut options.open(&tmp)?, raw.as_bytes())?;
        std::fs::rename(tmp, &self.path)?;
        Ok(())
    }
}

impl SecretStore for FileStore {
    fn get(&self, name: &str) -> Result<Option<String>> {
        Ok(self.read()?.get(name).cloned())
    }

    fn set(&self, name: &str, value: &str) -> Result<()> {
        let mut map = self.read()?;
        map.insert(name.to_string(), value.to_string());
        self.write(&map)
    }

    fn remove(&self, name: &str) -> Result<()> {
        let mut map = self.read()?;
        map.remove(name);
        self.write(&map)
    }
}

/// Android Keystore-backed store.
#[cfg(target_os = "android")]
pub struct AndroidKeyStore {
    store: Arc<android_native_keyring_store::Store>,
}

#[cfg(target_os = "android")]
impl Default for AndroidKeyStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "android")]
impl AndroidKeyStore {
    pub fn new() -> Self {
        ndk_context::initialize();
        let context = ndk_context::android_context();
        let store = android_native_keyring_store::Store::new_with_context(
            "barrel",
            android_native_keyring_store::AndroidContext::from(context),
        )
        .expect("Android Keystore is available");
        Self {
            store: Arc::new(store),
        }
    }

    fn entry(&self, name: &str) -> Result<Entry> {
        Entry::new_in_store(&self.store, "barrel", name)
            .map_err(|e| Error::Other(format!("keyring: {e}")))
    }
}

#[cfg(target_os = "android")]
impl SecretStore for AndroidKeyStore {
    fn get(&self, name: &str) -> Result<Option<String>> {
        match self.entry(name)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring_core::Error::NoEntry) => Ok(None),
            Err(e) => Err(Error::Other(format!("keyring: {e}"))),
        }
    }

    fn set(&self, name: &str, value: &str) -> Result<()> {
        self.entry(name)?
            .set_password(value)
            .map_err(|e| Error::Other(format!("keyring: {e}")))
    }

    fn remove(&self, name: &str) -> Result<()> {
        match self.entry(name)?.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring_core::Error::NoEntry) => Ok(()),
            Err(e) => Err(Error::Other(format!("keyring: {e}"))),
        }
    }
}

/// In-memory store for tests.
pub struct MemoryStore {
    map: Mutex<std::collections::BTreeMap<String, String>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            map: Mutex::new(std::collections::BTreeMap::new()),
        }
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Wrapper around `Arc<dyn SecretStore>` that implements `Default` and
/// `Clone` so it can be used in a `#[serde(skip)]` field without needing the
/// trait object itself to implement those traits.
#[derive(Clone)]
pub struct SecretStoreArc(pub Arc<dyn SecretStore>);

impl Default for SecretStoreArc {
    fn default() -> Self {
        Self(default_store())
    }
}

impl std::ops::Deref for SecretStoreArc {
    type Target = Arc<dyn SecretStore>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl SecretStore for MemoryStore {
    fn get(&self, name: &str) -> Result<Option<String>> {
        Ok(self.map.lock().unwrap().get(name).cloned())
    }

    fn set(&self, name: &str, value: &str) -> Result<()> {
        self.map
            .lock()
            .unwrap()
            .insert(name.to_string(), value.to_string());
        Ok(())
    }

    fn remove(&self, name: &str) -> Result<()> {
        self.map.lock().unwrap().remove(name);
        Ok(())
    }
}
