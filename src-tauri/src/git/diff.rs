use git2::{Delta, DiffFormat, Repository, Status};

use crate::error::{GitError, GitResult};
use crate::models::{DiffLine, DiffLineKind, DiffResult, FileStatus, RepoStatus, StatusKind};

pub fn collect_status(repo: &Repository) -> GitResult<RepoStatus> {
    let mut opts = git2::StatusOptions::new();
    opts.include_untracked(true)
        .recurse_untracked_dirs(true)
        .include_ignored(false)
        .renames_head_to_index(true)
        .renames_index_to_workdir(true);

    let statuses = repo.statuses(Some(&mut opts))?;
    let mut files = Vec::new();
    let mut has_conflicts = false;

    for entry in statuses.iter() {
        let status = entry.status();
        if status.is_conflicted() {
            has_conflicts = true;
        }
        let path = entry.path().unwrap_or("").to_string();
        let old_path = entry
            .head_to_index()
            .and_then(|d| d.old_file().path())
            .or_else(|| entry.index_to_workdir().and_then(|d| d.old_file().path()))
            .map(|p| p.to_string_lossy().to_string());

        if status.is_index_new() || status.is_index_modified() || status.is_index_deleted()
            || status.is_index_renamed() || status.is_index_typechange()
        {
            files.push(FileStatus {
                path: path.clone(),
                status: map_status(status, true),
                staged: true,
                old_path: old_path.clone(),
            });
        }
        if status.is_wt_new() || status.is_wt_modified() || status.is_wt_deleted()
            || status.is_wt_renamed() || status.is_wt_typechange()
        {
            files.push(FileStatus {
                path,
                status: map_status(status, false),
                staged: false,
                old_path,
            });
        }
    }

    files.sort_by(|a, b| a.path.cmp(&b.path));

    let (branch, ahead, behind) = branch_tracking(repo)?;

    Ok(RepoStatus {
        branch,
        ahead,
        behind,
        files,
        has_conflicts,
    })
}

fn map_status(status: Status, staged: bool) -> StatusKind {
    if status.is_conflicted() {
        return StatusKind::Conflict;
    }
    if staged {
        if status.is_index_new() {
            StatusKind::Added
        } else if status.is_index_modified() {
            StatusKind::Modified
        } else if status.is_index_deleted() {
            StatusKind::Deleted
        } else if status.is_index_renamed() {
            StatusKind::Renamed
        } else {
            StatusKind::Unknown
        }
    } else if status.is_wt_new() {
        StatusKind::Added
    } else if status.is_wt_modified() {
        StatusKind::Modified
    } else if status.is_wt_deleted() {
        StatusKind::Deleted
    } else if status.is_wt_renamed() {
        StatusKind::Renamed
    } else if status.is_ignored() {
        StatusKind::Ignored
    } else {
        StatusKind::Unknown
    }
}

fn branch_tracking(repo: &Repository) -> GitResult<(String, u32, u32)> {
    let head = match repo.head() {
        Ok(h) => h,
        Err(_) => return Ok(("HEAD".to_string(), 0, 0)),
    };
    let branch_name = head.shorthand().unwrap_or("HEAD").to_string();
    let mut ahead = 0u32;
    let mut behind = 0u32;

    if let Ok(branch) = repo.find_branch(&branch_name, git2::BranchType::Local) {
        if let Ok(upstream) = branch.upstream() {
            let local_oid = head.target();
            let upstream_oid = upstream.get().target();
            if let (Some(local), Some(upstream)) = (local_oid, upstream_oid) {
                let (a, b) = repo.graph_ahead_behind(local, upstream)?;
                ahead = a as u32;
                behind = b as u32;
            }
        }
    }

    Ok((branch_name, ahead, behind))
}

pub fn stage_files(repo: &mut Repository, paths: &[String]) -> GitResult<()> {
    let mut index = repo.index()?;
    for path in paths {
        index.add_path(std::path::Path::new(path))?;
    }
    index.write()?;
    Ok(())
}

pub fn unstage_files(repo: &mut Repository, paths: &[String]) -> GitResult<()> {
    let head_tree = repo
        .head()
        .ok()
        .and_then(|h| h.peel_to_tree().ok());
    let mut index = repo.index()?;
    for path in paths {
        let p = std::path::Path::new(path);
        match head_tree.as_ref().and_then(|t| t.get_path(p).ok()) {
            Some(entry) => {
                index.add(&git2::IndexEntry {
                    ctime: git2::IndexTime::new(0, 0),
                    mtime: git2::IndexTime::new(0, 0),
                    dev: 0,
                    ino: 0,
                    mode: entry.filemode() as u32,
                    uid: 0,
                    gid: 0,
                    file_size: 0,
                    id: entry.id(),
                    flags: 0,
                    flags_extended: 0,
                    path: path.as_bytes().to_vec(),
                })?;
            }
            None => {
                index.remove_path(p)?;
            }
        }
    }
    index.write()?;
    Ok(())
}

pub fn discard_changes(repo: &mut Repository, paths: &[String]) -> GitResult<()> {
    let mut checkout_opts = git2::build::CheckoutBuilder::new();
    checkout_opts.force().remove_untracked(true);
    for path in paths {
        checkout_opts.path(path);
    }
    repo.checkout_head(Some(&mut checkout_opts))?;
    Ok(())
}

pub fn diff_file(repo: &Repository, path: &str, staged: bool) -> GitResult<DiffResult> {
    let mut diff_opts = git2::DiffOptions::new();
    diff_opts.pathspec(path);

    let diff = if staged {
        let head_tree = repo
            .head()
            .ok()
            .and_then(|h| h.peel_to_tree().ok());
        let index = repo.index()?;
        repo.diff_tree_to_index(head_tree.as_ref(), Some(&index), Some(&mut diff_opts))?
    } else {
        let index = repo.index()?;
        repo.diff_index_to_workdir(Some(&index), Some(&mut diff_opts))?
    };

    parse_diff(&diff, path)
}

pub fn diff_commit(repo: &Repository, commit_id: &str, path: Option<&str>) -> GitResult<DiffResult> {
    let oid = git2::Oid::from_str(commit_id).map_err(|e| GitError::Other(e.to_string()))?;
    let commit = repo.find_commit(oid)?;
    let commit_tree = commit.tree()?;
    let parent_tree = if commit.parent_count() > 0 {
        Some(commit.parent(0)?.tree()?)
    } else {
        None
    };

    let mut diff_opts = git2::DiffOptions::new();
    if let Some(p) = path {
        diff_opts.pathspec(p);
    }

    let diff = repo.diff_tree_to_tree(
        parent_tree.as_ref(),
        Some(&commit_tree),
        Some(&mut diff_opts),
    )?;

    parse_diff(&diff, path.unwrap_or(""))
}

fn parse_diff(diff: &git2::Diff, default_path: &str) -> GitResult<DiffResult> {
    let mut lines = Vec::new();
    let mut path = default_path.to_string();
    let mut old_path = None;
    let mut is_binary = false;

    diff.print(DiffFormat::Patch, |delta, _hunk, line| {
        if path.is_empty() {
            if let Some(p) = delta.new_file().path() {
                path = p.to_string_lossy().to_string();
            }
        }
        if delta.status() == Delta::Deleted {
            if let Some(p) = delta.old_file().path() {
                path = p.to_string_lossy().to_string();
            }
        }
        if delta.old_file().path() != delta.new_file().path() {
            old_path = delta.old_file().path().map(|p| p.to_string_lossy().to_string());
        }
        if delta.flags().contains(git2::DiffFlags::BINARY) {
            is_binary = true;
        }

        let content = std::str::from_utf8(line.content())
            .unwrap_or("")
            .trim_end_matches('\n')
            .to_string();

        let kind = match line.origin() {
            '+' => DiffLineKind::Addition,
            '-' => DiffLineKind::Deletion,
            ' ' => DiffLineKind::Context,
            '@' => DiffLineKind::HunkHeader,
            'F' | 'H' => DiffLineKind::FileHeader,
            _ => DiffLineKind::Context,
        };

        lines.push(DiffLine {
            kind,
            content,
            old_line: line.old_lineno(),
            new_line: line.new_lineno(),
        });
        true
    })?;

    Ok(DiffResult {
        path,
        old_path,
        is_binary,
        lines,
    })
}
