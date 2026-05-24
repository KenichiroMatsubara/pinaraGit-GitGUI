use tauri::State;

use crate::error::GitResult;
use crate::git::diff::{collect_status, diff_commit, diff_file};
use crate::models::{DiffResult, RepoStatus};
use crate::state::AppState;

#[tauri::command]
pub fn get_status(state: State<'_, AppState>, repo_id: String) -> GitResult<RepoStatus> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo(collect_status)
}

#[tauri::command]
pub fn get_diff(
    state: State<'_, AppState>,
    repo_id: String,
    path: String,
    staged: bool,
) -> GitResult<DiffResult> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo(|repo| diff_file(repo, &path, staged))
}

#[tauri::command]
pub fn get_commit_diff(
    state: State<'_, AppState>,
    repo_id: String,
    commit_id: String,
    path: Option<String>,
) -> GitResult<DiffResult> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo(|repo| diff_commit(repo, &commit_id, path.as_deref()))
}
