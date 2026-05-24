use tauri::{AppHandle, State};

use crate::error::{GitError, GitResult};
use crate::models::{BranchInfo, RemoteInfo, TagInfo};
use crate::state::AppState;

#[tauri::command]
pub fn get_branches(state: State<'_, AppState>, repo_id: String) -> GitResult<Vec<BranchInfo>> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo(|repo| {
        let head_name = repo
            .head()
            .ok()
            .and_then(|h| h.shorthand().map(|s| s.to_string()));

        let mut branches = Vec::new();

        for branch_result in repo.branches(Some(git2::BranchType::Local))? {
            let (branch, _) = branch_result?;
            let name = branch.name()?.unwrap_or("").to_string();
            let is_head = head_name.as_deref() == Some(name.as_str());
            let (upstream, ahead, behind) = branch_tracking_info(repo, &branch)?;
            branches.push(BranchInfo {
                name,
                is_head,
                is_remote: false,
                upstream,
                ahead,
                behind,
            });
        }

        for branch_result in repo.branches(Some(git2::BranchType::Remote))? {
            let (branch, _) = branch_result?;
            let name = branch.name()?.unwrap_or("").to_string();
            branches.push(BranchInfo {
                name,
                is_head: false,
                is_remote: true,
                upstream: None,
                ahead: 0,
                behind: 0,
            });
        }

        branches.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(branches)
    })
}

fn branch_tracking_info(
    repo: &git2::Repository,
    branch: &git2::Branch,
) -> GitResult<(Option<String>, u32, u32)> {
    let upstream = branch.upstream().ok();
    let upstream_name = upstream
        .as_ref()
        .and_then(|u| u.name().ok().flatten().map(|s| s.to_string()));

    let mut ahead = 0u32;
    let mut behind = 0u32;
    if let Some(up) = upstream {
        let local = branch.get();
        let upstream_ref = up.get();
        if let (Some(l), Some(u)) = (local.target(), upstream_ref.target()) {
            let (a, b) = repo.graph_ahead_behind(l, u)?;
            ahead = a as u32;
            behind = b as u32;
        }
    }

    Ok((upstream_name, ahead, behind))
}

#[tauri::command]
pub fn checkout_branch(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    branch: String,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        let branch_ref = if branch.starts_with("origin/") {
            repo.find_branch(&branch, git2::BranchType::Remote)?
        } else {
            repo.find_branch(&branch, git2::BranchType::Local)?
        };
        let commit = branch_ref.get().peel_to_commit()?;
        repo.checkout_tree(commit.as_object(), None)?;
        if !branch.starts_with("origin/") {
            repo.set_head(&format!("refs/heads/{branch}"))?;
        }
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn create_branch(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    name: String,
    start_point: Option<String>,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        let obj = if let Some(ref sp) = start_point {
            repo.revparse_single(sp)?
        } else {
            repo.head()?.peel(git2::ObjectType::Commit)?
        };
        let commit = obj.peel_to_commit()?;
        repo.branch(&name, &commit, false)?;
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn delete_branch(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    name: String,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        let mut branch = repo.find_branch(&name, git2::BranchType::Local)?;
        branch.delete()?;
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn merge_branch(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    branch: String,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        let branch_ref = repo.find_branch(&branch, git2::BranchType::Local)?;
        let commit = branch_ref.get().peel_to_commit()?;
        let annotated = repo.find_annotated_commit(commit.id())?;
        let (analysis, _) = repo.merge_analysis(&[&annotated])?;

        if analysis.is_up_to_date() {
            return Ok(());
        }

        if analysis.is_fast_forward() {
            let mut checkout = git2::build::CheckoutBuilder::new();
            repo.checkout_tree(commit.as_object(), Some(&mut checkout))?;
        } else {
            repo.merge(&[&annotated], None, None)?;
        }
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn get_remotes(state: State<'_, AppState>, repo_id: String) -> GitResult<Vec<RemoteInfo>> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo(|repo| {
        let mut remotes = Vec::new();
        for name in repo.remotes()?.iter().flatten() {
            if let Ok(remote) = repo.find_remote(name) {
                remotes.push(RemoteInfo {
                    name: name.to_string(),
                    url: remote.url().unwrap_or("").to_string(),
                });
            }
        }
        Ok(remotes)
    })
}

#[tauri::command]
pub fn get_tags(state: State<'_, AppState>, repo_id: String) -> GitResult<Vec<TagInfo>> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo(|repo| {
        let mut tags = Vec::new();
        for tag_name in repo.tag_names(None)?.iter().flatten() {
            if let Ok(tag_ref) = repo.find_reference(&format!("refs/tags/{tag_name}")) {
                let oid = tag_ref.target().ok_or_else(|| {
                    GitError::Other(format!("Tag {tag_name} has no target"))
                })?;
                let (commit_id, message) = if let Ok(tag) = repo.find_tag(oid) {
                    (
                        tag.target_id().to_string(),
                        tag.message().map(|m| m.to_string()),
                    )
                } else if let Ok(commit) = repo.find_commit(oid) {
                    (commit.id().to_string(), None)
                } else {
                    (oid.to_string(), None)
                };
                tags.push(TagInfo {
                    name: tag_name.to_string(),
                    commit_id,
                    message,
                });
            }
        }
        Ok(tags)
    })
}

#[tauri::command]
pub fn create_tag(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    name: String,
    commit_id: Option<String>,
    message: Option<String>,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        let obj = if let Some(ref cid) = commit_id {
            repo.revparse_single(cid)?
        } else {
            repo.head()?.peel(git2::ObjectType::Commit)?
        };
        let commit = obj.peel_to_commit()?;
        let sig = repo.signature()?;
        if let Some(ref msg) = message {
            repo.tag(&name, commit.as_object(), &sig, msg, false)?;
        } else {
            repo.tag_lightweight(&name, commit.as_object(), false)?;
        }
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn delete_tag(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    name: String,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        repo.tag_delete(&name)?;
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}
