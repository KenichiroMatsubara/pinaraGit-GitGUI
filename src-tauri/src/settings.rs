use std::sync::Arc;

use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

use crate::error::{GitError, GitResult};

const STORE_PATH: &str = "settings.json";

const RECENT_KEY: &str = "recent_repos";
const THEME_KEY: &str = "theme";

fn normalize_repo_path(path: &str) -> String {
    // Strip Windows UNC prefix (\\?\C:\... → C:\...)
    let s = path.strip_prefix(r"\\?\").unwrap_or(path);
    // Strip trailing .git segment (C:\foo\.git → C:\foo)
    let s = s.strip_suffix(r"\.git").or_else(|| s.strip_suffix("/.git")).unwrap_or(s);
    s.to_string()
}

#[derive(Clone)]
pub struct SettingsStore {
    app: AppHandle,
}

impl SettingsStore {
    pub fn new(app: &AppHandle) -> GitResult<Self> {
        Ok(Self { app: app.clone() })
    }

    fn store(&self) -> GitResult<Arc<tauri_plugin_store::Store<tauri::Wry>>> {
        self.app
            .store(STORE_PATH)
            .map_err(|e| GitError::Other(e.to_string()))
    }

    pub fn get_recent_repos(&self) -> GitResult<Vec<String>> {
        let store = self.store()?;
        let raw: Vec<String> = store
            .get(RECENT_KEY)
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        Ok(raw.into_iter().map(|p| normalize_repo_path(&p)).collect())
    }

    pub fn add_recent_repo(&self, path: &str) -> GitResult<()> {
        let normalized = normalize_repo_path(path);
        let store = self.store()?;
        let mut recent: Vec<String> = store
            .get(RECENT_KEY)
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        recent.retain(|p| normalize_repo_path(p) != normalized);
        recent.insert(0, normalized);
        recent.truncate(20);
        store.set(RECENT_KEY, serde_json::json!(recent));
        store.save().map_err(|e| GitError::Other(e.to_string()))?;
        Ok(())
    }

    pub fn get_theme(&self) -> GitResult<String> {
        let store = self.store()?;
        Ok(store
            .get(THEME_KEY)
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| "system".to_string()))
    }

    pub fn set_theme(&self, theme: &str) -> GitResult<()> {
        let store = self.store()?;
        store.set(THEME_KEY, serde_json::json!(theme));
        store.save().map_err(|e| GitError::Other(e.to_string()))?;
        Ok(())
    }
}
