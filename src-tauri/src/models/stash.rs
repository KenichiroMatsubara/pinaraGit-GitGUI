use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StashInfo {
    pub index: u32,
    pub message: String,
    pub commit_id: String,
    pub timestamp: i64,
}
