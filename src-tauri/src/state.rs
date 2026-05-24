use std::collections::HashMap;
use std::sync::Mutex;

use tauri::{AppHandle, Emitter};

use crate::error::{GitError, GitResult};
use crate::git::RepoHandle;
use crate::settings::SettingsStore;
use crate::watcher::RepoWatcher;

pub struct AppState {
    app: AppHandle,
    repos: Mutex<HashMap<String, RepoHandle>>,
    watchers: Mutex<HashMap<String, RepoWatcher>>,
    pub settings: SettingsStore,
}

impl AppState {
    pub fn new(app: &AppHandle) -> GitResult<Self> {
        Ok(Self {
            app: app.clone(),
            repos: Mutex::new(HashMap::new()),
            watchers: Mutex::new(HashMap::new()),
            settings: SettingsStore::new(app)?,
        })
    }

    pub fn get_repo(&self, repo_id: &str) -> GitResult<RepoHandle> {
        let repos = self.repos.lock().map_err(|e| GitError::Other(e.to_string()))?;
        repos
            .get(repo_id)
            .cloned()
            .ok_or_else(|| GitError::RepoNotFound(repo_id.to_string()))
    }

    pub fn insert_repo(&self, handle: RepoHandle) -> GitResult<RepoHandle> {
        let id = handle.id.clone();
        let path = handle.path.to_string_lossy().to_string();

        // If this repo is already registered (same canonical path → same id),
        // reuse the existing handle and skip re-creating the watcher.
        {
            let repos = self.repos.lock().map_err(|e| GitError::Other(e.to_string()))?;
            if let Some(existing) = repos.get(&id) {
                let existing = existing.clone();
                drop(repos);
                self.settings.add_recent_repo(&path)?;
                return Ok(existing);
            }
        }

        let mut repos = self.repos.lock().map_err(|e| GitError::Other(e.to_string()))?;
        repos.insert(id.clone(), handle.clone());
        drop(repos);

        let watcher = RepoWatcher::watch(self.app.clone(), id.clone(), handle.path())
            .map_err(|e| GitError::Other(e))?;
        let mut watchers = self.watchers.lock().map_err(|e| GitError::Other(e.to_string()))?;
        watchers.insert(id, watcher);

        self.settings.add_recent_repo(&path)?;
        Ok(handle)
    }

    pub fn remove_repo(&self, repo_id: &str) -> GitResult<()> {
        let mut repos = self.repos.lock().map_err(|e| GitError::Other(e.to_string()))?;
        repos.remove(repo_id);
        drop(repos);
        let mut watchers = self.watchers.lock().map_err(|e| GitError::Other(e.to_string()))?;
        watchers.remove(repo_id);
        Ok(())
    }

    pub fn list_repos(&self) -> GitResult<Vec<crate::models::RepoInfo>> {
        let repos = self.repos.lock().map_err(|e| GitError::Other(e.to_string()))?;
        repos.values().map(|h| h.info()).collect()
    }

    pub fn emit_repo_changed(&self, app: &AppHandle, repo_id: &str) {
        let _ = app.emit("repo-changed", repo_id);
    }
}
