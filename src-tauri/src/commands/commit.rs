use tauri::{AppHandle, State};

use crate::error::{GitError, GitResult};
use crate::models::CommitInfo;
use crate::state::AppState;

#[tauri::command]
pub fn commit_changes(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    message: String,
    amend: bool,
) -> GitResult<CommitInfo> {
    let handle = state.get_repo(&repo_id)?;
    let info = handle.with_repo_mut(|repo| {
        let sig = repo.signature()?;
        let mut index = repo.index()?;
        let tree_id = index.write_tree()?;
        let tree = repo.find_tree(tree_id)?;

        let oid = if amend {
            let head = repo.head()?.peel_to_commit()?;
            repo.commit(Some("HEAD"), &sig, &sig, &message, &tree, &[&head])?
        } else {
            let parents: Vec<git2::Commit> = if let Ok(head) = repo.head() {
                vec![head.peel_to_commit()?]
            } else {
                vec![]
            };
            let parent_refs: Vec<&git2::Commit> = parents.iter().collect();
            repo.commit(Some("HEAD"), &sig, &sig, &message, &tree, &parent_refs)?
        };

        let commit = repo.find_commit(oid)?;
        Ok(crate::git::graph::commit_to_info(&commit))
    })?;

    state.emit_repo_changed(&app, &repo_id);
    Ok(info)
}

#[tauri::command]
pub fn get_log(
    state: State<'_, AppState>,
    repo_id: String,
    limit: u32,
    offset: u32,
) -> GitResult<Vec<CommitInfo>> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo(|repo| crate::git::graph::collect_log(repo, limit, offset))
}

#[tauri::command]
pub fn get_graph(
    state: State<'_, AppState>,
    repo_id: String,
    limit: u32,
    offset: u32,
) -> GitResult<crate::models::GraphData> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo(|repo| crate::git::graph::build_graph(repo, limit, offset))
}

#[tauri::command]
pub fn search_commits(
    state: State<'_, AppState>,
    repo_id: String,
    query: String,
    limit: u32,
) -> GitResult<Vec<CommitInfo>> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo(|repo| crate::git::graph::search_commits(repo, &query, limit))
}

#[tauri::command]
pub fn cherry_pick_commit(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    commit_id: String,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        let oid = git2::Oid::from_str(&commit_id).map_err(|e| GitError::Other(e.to_string()))?;
        let commit = repo.find_commit(oid)?;
        repo.cherrypick(&commit, None)?;
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn revert_commit(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    commit_id: String,
) -> GitResult<CommitInfo> {
    let handle = state.get_repo(&repo_id)?;
    let info = handle.with_repo_mut(|repo| {
        let oid = git2::Oid::from_str(&commit_id).map_err(|e| GitError::Other(e.to_string()))?;
        let commit = repo.find_commit(oid)?;
        repo.revert(&commit, None)?;
        let rev_commit = repo.head()?.peel_to_commit()?;
        Ok(crate::git::graph::commit_to_info(&rev_commit))
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(info)
}

#[tauri::command]
pub fn get_blame(
    state: State<'_, AppState>,
    repo_id: String,
    path: String,
) -> GitResult<Vec<BlameLine>> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo(|repo| {
        let lines = crate::git::graph::get_blame_lines(repo, &path)?;
        Ok(lines
            .into_iter()
            .map(|(line, author, commit_id, timestamp)| BlameLine {
                line,
                author,
                commit_id,
                timestamp,
            })
            .collect())
    })
}

#[derive(serde::Serialize)]
pub struct BlameLine {
    pub line: u32,
    pub author: String,
    pub commit_id: String,
    pub timestamp: i64,
}

#[tauri::command]
pub fn launch_external_diff(
    state: State<'_, AppState>,
    repo_id: String,
    path: String,
) -> GitResult<()> {
    use std::process::Command;

    let handle = state.get_repo(&repo_id)?;
    let repo_path = handle.path().to_string_lossy().to_string();

    let output = Command::new("git")
        .args(["difftool", "--no-prompt", "--", &path])
        .current_dir(&repo_path)
        .output()
        .map_err(|e| GitError::Other(format!("Failed to launch difftool: {e}")))?;

    if !output.status.success() {
        return Err(GitError::Other(
            String::from_utf8_lossy(&output.stderr).to_string(),
        ));
    }
    Ok(())
}