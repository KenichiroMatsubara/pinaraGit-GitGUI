use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tauri::{AppHandle, Emitter};

pub struct RepoWatcher {
    _watcher: RecommendedWatcher,
}

impl RepoWatcher {
    pub fn watch(app: AppHandle, repo_id: String, path: &Path) -> Result<Self, String> {
        let app_clone = app.clone();
        let repo_id_clone = repo_id.clone();
        let last_emit = Arc::new(Mutex::new(std::time::Instant::now()));

        let watcher = RecommendedWatcher::new(
            move |res: Result<notify::Event, notify::Error>| {
                if let Ok(event) = res {
                    if matches!(
                        event.kind,
                        EventKind::Modify(_) | EventKind::Create(_) | EventKind::Remove(_)
                    ) {
                        let mut last = last_emit.lock().unwrap();
                        if last.elapsed() > Duration::from_millis(300) {
                            *last = std::time::Instant::now();
                            let _ = app_clone.emit("repo-changed", repo_id_clone.clone());
                        }
                    }
                }
            },
            Config::default(),
        )
        .map_err(|e| e.to_string())?;

        let mut w = watcher;
        w.watch(path, RecursiveMode::Recursive)
            .map_err(|e| e.to_string())?;

        Ok(Self { _watcher: w })
    }
}
