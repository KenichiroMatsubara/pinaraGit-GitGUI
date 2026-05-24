use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use git2::Repository;

use crate::error::{GitError, GitResult};
use crate::models::{OpenRepoResult, RepoInfo};

#[derive(Clone)]
pub struct RepoHandle {
    pub id: String,
    pub path: PathBuf,
    pub repo: Arc<Mutex<Repository>>,
}

/// Canonicalize a path and produce a deterministic ID from it, so the same
/// repository on disk always resolves to the same handle ID.
fn canonical_path_and_id(path: &Path) -> GitResult<(PathBuf, String)> {
    let canonical = std::fs::canonicalize(path)
        .map_err(|e| GitError::Other(format!("Failed to resolve {}: {e}", path.display())))?;
    // On Windows, canonicalize() returns a UNC path (\\?\...) which we keep
    // as-is for stable identity; only the hash needs to be stable.
    let key = canonical.to_string_lossy();
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    let id = format!("{:016x}", hasher.finish());
    Ok((canonical, id))
}

impl RepoHandle {
    pub fn open(path: &str) -> GitResult<Self> {
        let path_buf = PathBuf::from(path);
        if !path_buf.exists() {
            return Err(GitError::InvalidPath(path.to_string()));
        }
        let repo = Repository::open(&path_buf)?;
        let (canonical, id) = canonical_path_and_id(&path_buf)?;
        Ok(Self {
            id,
            path: canonical,
            repo: Arc::new(Mutex::new(repo)),
        })
    }

    pub fn init(path: &str) -> GitResult<Self> {
        let path_buf = PathBuf::from(path);
        std::fs::create_dir_all(&path_buf).map_err(|e| GitError::Other(e.to_string()))?;
        let repo = Repository::init(&path_buf)?;
        let (canonical, id) = canonical_path_and_id(&path_buf)?;
        Ok(Self {
            id,
            path: canonical,
            repo: Arc::new(Mutex::new(repo)),
        })
    }

    pub fn clone(url: &str, path: &str) -> GitResult<Self> {
        let path_buf = PathBuf::from(path);
        let repo = git2::build::RepoBuilder::new()
            .clone(url, &path_buf)?;
        let (canonical, id) = canonical_path_and_id(&path_buf)?;
        Ok(Self {
            id,
            path: canonical,
            repo: Arc::new(Mutex::new(repo)),
        })
    }

    pub fn info(&self) -> GitResult<RepoInfo> {
        let repo = self.repo.lock().map_err(|e| GitError::Other(e.to_string()))?;
        let branch = repo
            .head()
            .ok()
            .and_then(|h| h.shorthand().map(|s| s.to_string()))
            .unwrap_or_else(|| "HEAD".to_string());
        let name = self
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("repo")
            .to_string();
        Ok(RepoInfo {
            id: self.id.clone(),
            path: self.path.to_string_lossy().to_string(),
            name,
            branch,
        })
    }

    pub fn with_repo_mut<F, T>(&self, f: F) -> GitResult<T>
    where
        F: FnOnce(&mut Repository) -> GitResult<T>,
    {
        let mut repo = self.repo.lock().map_err(|e| GitError::Other(e.to_string()))?;
        f(&mut repo)
    }

    pub fn with_repo<F, T>(&self, f: F) -> GitResult<T>
    where
        F: FnOnce(&Repository) -> GitResult<T>,
    {
        let repo = self.repo.lock().map_err(|e| GitError::Other(e.to_string()))?;
        f(&repo)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

pub fn open_result(handle: &RepoHandle) -> GitResult<OpenRepoResult> {
    Ok(OpenRepoResult {
        repo: handle.info()?,
    })
}
