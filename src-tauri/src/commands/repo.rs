use tauri::{AppHandle, Manager, State};

use crate::error::{GitError, GitResult};
use crate::git::{open_result, RepoHandle};
use crate::models::{OpenRepoResult, RepoInfo};
use crate::state::AppState;

#[tauri::command]
pub fn open_repo(state: State<'_, AppState>, path: String) -> GitResult<OpenRepoResult> {
    let handle = RepoHandle::open(&path)?;
    let result = open_result(&handle)?;
    state.insert_repo(handle)?;
    Ok(result)
}

#[tauri::command]
pub fn clone_repo(
    state: State<'_, AppState>,
    url: String,
    path: String,
) -> GitResult<OpenRepoResult> {
    let handle = RepoHandle::clone(&url, &path)?;
    let result = open_result(&handle)?;
    state.insert_repo(handle)?;
    Ok(result)
}

#[tauri::command]
pub fn init_repo(state: State<'_, AppState>, path: String) -> GitResult<OpenRepoResult> {
    let handle = RepoHandle::init(&path)?;
    let result = open_result(&handle)?;
    state.insert_repo(handle)?;
    Ok(result)
}

#[tauri::command]
pub fn close_repo(state: State<'_, AppState>, repo_id: String) -> GitResult<()> {
    state.remove_repo(&repo_id)
}

#[tauri::command]
pub fn list_repos(state: State<'_, AppState>) -> GitResult<Vec<RepoInfo>> {
    state.list_repos()
}

#[tauri::command]
pub fn get_recent_repos(state: State<'_, AppState>) -> GitResult<Vec<String>> {
    state.settings.get_recent_repos()
}

#[tauri::command]
pub fn get_theme(state: State<'_, AppState>) -> GitResult<String> {
    state.settings.get_theme()
}

#[tauri::command]
pub fn set_theme(state: State<'_, AppState>, theme: String) -> GitResult<()> {
    state.settings.set_theme(&theme)
}

#[tauri::command]
pub fn open_in_new_window(app: AppHandle, repo_id: String) -> GitResult<()> {
    use tauri::WebviewWindowBuilder;

    // Deterministic label: safe chars from repo_id (UUID hex)
    let safe_id: String = repo_id
        .chars()
        .take(16)
        .map(|c| if c.is_alphanumeric() || c == '-' { c } else { '-' })
        .collect();
    let label = format!("repo-{}", safe_id);

    // If a window for this repo is already open, just focus it
    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.set_focus();
        return Ok(());
    }

    let url = format!("/?repoId={}", repo_id);

    WebviewWindowBuilder::new(&app, label, tauri::WebviewUrl::App(url.into()))
        .title("PinaraGit")
        .inner_size(1280.0, 800.0)
        .min_inner_size(900.0, 600.0)
        .decorations(false)
        .build()
        .map_err(|e| GitError::Other(e.to_string()))?;

    Ok(())
}
