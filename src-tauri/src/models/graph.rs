use serde::{Deserialize, Serialize};

use super::CommitInfo;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub commit: CommitInfo,
    pub column: u32,
    pub color_index: u32,
    /// Lines to draw FROM this row TO the next row.
    /// Each lane goes from `from_col` at this row's Y to `to_col` at the next row's Y.
    pub lanes: Vec<GraphLane>,
}

/// A single line segment connecting two rows in the commit graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphLane {
    pub from_col: u32,
    pub to_col: u32,
    pub color_index: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphData {
    pub nodes: Vec<GraphNode>,
    pub total_commits: u32,
}
