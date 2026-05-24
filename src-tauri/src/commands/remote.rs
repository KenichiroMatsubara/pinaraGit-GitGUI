use tauri::{AppHandle, State};

use crate::error::GitResult;
use crate::state::AppState;

#[tauri::command]
pub fn fetch_remote(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    remote: Option<String>,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        let remote_name = remote.unwrap_or_else(|| "origin".to_string());
        let mut remote = repo.find_remote(&remote_name)?;
        remote.fetch(&[] as &[&str], None, None)?;
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn pull_remote(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    remote: Option<String>,
    branch: Option<String>,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        let remote_name = remote.unwrap_or_else(|| "origin".to_string());
        let branch_name = branch.unwrap_or_else(|| {
            repo.head()
                .ok()
                .and_then(|h| h.shorthand().map(|s| s.to_string()))
                .unwrap_or_else(|| "main".to_string())
        });

        let mut remote = repo.find_remote(&remote_name)?;
        remote.fetch(&[] as &[&str], None, None)?;

        let fetch_head = repo.find_reference("FETCH_HEAD")?;
        let annotated = repo.reference_to_annotated_commit(&fetch_head)?;
        let (analysis, _) = repo.merge_analysis(&[&annotated])?;

        if analysis.is_up_to_date() {
            return Ok(());
        }

        if analysis.is_fast_forward() {
            let refname = format!("refs/heads/{branch_name}");
            let mut reference = repo.find_reference(&refname)?;
            reference.set_target(annotated.id(), "Fast-forward")?;
            repo.set_head(&refname)?;
            repo.checkout_head(Some(git2::build::CheckoutBuilder::new().force()))?;
        } else {
            repo.merge(&[&annotated], None, None)?;
        }
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn push_remote(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    remote: Option<String>,
    branch: Option<String>,
) -> GitResult<()> {
    let handle = state.get_repo(&repo_id)?;
    handle.with_repo_mut(|repo| {
        let remote_name = remote.unwrap_or_else(|| "origin".to_string());
        let branch_name = branch.unwrap_or_else(|| {
            repo.head()
                .ok()
                .and_then(|h| h.shorthand().map(|s| s.to_string()))
                .unwrap_or_else(|| "main".to_string())
        });

        let mut remote = repo.find_remote(&remote_name)?;
        let refspec = format!("refs/heads/{branch_name}:refs/heads/{branch_name}");
        remote.push(&[&refspec], None)?;
        Ok(())
    })?;
    state.emit_repo_changed(&app, &repo_id);
    Ok(())
}

#[tauri::command]
pub fn launch_external_merge(
    state: State<'_, AppState>,
    repo_id: String,
    path: String,
) -> GitResult<()> {
    use std::process::Command;

    let handle = state.get_repo(&repo_id)?;
    let repo_path = handle.path().to_string_lossy().to_string();

    let output = Command::new("git")
        .args(["mergetool", "--no-prompt", "--", &path])
        .current_dir(&repo_path)
        .output()
        .map_err(|e| crate::error::GitError::Other(format!("Failed to launch mergetool: {e}")))?;

    if !output.status.success() {
        return Err(crate::error::GitError::Other(
            String::from_utf8_lossy(&output.stderr).to_string(),
        ));
    }
    Ok(())
}
