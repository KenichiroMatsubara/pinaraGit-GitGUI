use tauri::{AppHandle, State};

use crate::error::GitResult;
use crate::git::diff::{discard_changes, stage_files, unstage_files};
use crate::state::AppState;

#[tauri::command]
pub fn stage_files_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    paths: Vec<String>,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| stage_files(repo, &paths))?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn unstage_files_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    paths: Vec<String>,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| unstage_files(repo, &paths))?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn discard_changes_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    paths: Vec<String>,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| discard_changes(repo, &paths))?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}
