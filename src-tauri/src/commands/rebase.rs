use std::process::Command;

use tauri::State;

use crate::error::{GitError, GitResult};
use crate::state::AppState;

#[tauri::command]
pub fn interactive_rebase(
    state: State<'_, AppState>,
    repo_id: String,
    count: u32,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    let repo_path = handle.path().to_string_lossy().to_string();
    let upstream = format!("HEAD~{count}");

    let status = Command::new("git")
        .args(["rebase", "-i", &upstream])
        .current_dir(&repo_path)
        .status()
        .map_err(|e| GitError::Other(format!("Failed to start interactive rebase: {e}")))?;

    if !status.success() {
        return Err(GitError::Other("Interactive rebase exited with error".to_string()));
    }
    Ok(())
}
