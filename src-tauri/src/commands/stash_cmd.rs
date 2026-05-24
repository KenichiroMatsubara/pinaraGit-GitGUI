use tauri::{AppHandle, State};

use crate::error::GitResult;
use crate::models::StashInfo;
use crate::state::AppState;

#[tauri::command]
pub fn stash_save(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    message: String,
    include_untracked: bool,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        let sig = repo.signature()?;
        let flags = if include_untracked {
            git2::StashFlags::INCLUDE_UNTRACKED
        } else {
            git2::StashFlags::DEFAULT
        };
        repo.stash_save(&sig, &message, Some(flags))?;
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn stash_list(state: State<'_, AppState>, repo_id: String) -> GitResult<Vec<StashInfo>> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        let mut stashes = Vec::new();
        repo.stash_foreach(|index, message, oid| {
            stashes.push(StashInfo {
                index: index as u32,
                message: message.to_string(),
                commit_id: oid.to_string(),
                timestamp: 0,
            });
            true
        })?;
        Ok(stashes)
    })
}

#[tauri::command]
pub fn stash_pop(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    index: u32,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        repo.stash_pop(index as usize, None)?;
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn stash_apply(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    index: u32,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        repo.stash_apply(index as usize, None)?;
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn stash_drop(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    index: u32,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        repo.stash_drop(index as usize)?;
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}
