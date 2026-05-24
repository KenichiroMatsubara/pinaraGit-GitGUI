use std::collections::HashSet;

use git2::Repository;

use crate::error::GitResult;
use crate::models::{CommitInfo, GraphData, GraphLane, GraphNode};

const GRAPH_COLORS: u32 = 8;

/// Each active lane tracks: (column, color_index, next_commit_id_to_reach)
type Lane = (u32, u32, String);

pub fn build_graph(repo: &Repository, limit: u32, offset: u32) -> GitResult<GraphData> {
    let mut revwalk = repo.revwalk()?;
    revwalk.push_head()?;
    revwalk.set_sorting(git2::Sort::TOPOLOGICAL | git2::Sort::TIME)?;

    let mut all_commits: Vec<CommitInfo> = Vec::new();
    for (i, oid) in revwalk.enumerate() {
        if i < offset as usize {
            continue;
        }
        if all_commits.len() >= limit as usize {
            break;
        }
        let oid = oid?;
        let commit = repo.find_commit(oid)?;
        all_commits.push(commit_to_info(&commit));
    }

    let total = count_commits(repo)?;

    // active: lanes currently in flight, each targeting a future commit
    let mut active: Vec<Lane> = Vec::new();
    let mut nodes: Vec<GraphNode> = Vec::new();

    for commit in &all_commits {
        // Find the column for this commit (first active lane targeting it, or a new free column)
        let commit_lane_pos = active.iter().position(|(_, _, tip)| tip == &commit.id);

        let (commit_col, commit_color) = match commit_lane_pos {
            Some(pos) => {
                let (col, color, _) = active[pos];
                (col, color)
            }
            None => {
                let col = find_free_col(&active);
                (col, col % GRAPH_COLORS)
            }
        };

        // Build the lane segments (from_col → to_col) and the new active list
        let mut lanes: Vec<GraphLane> = Vec::new();
        let mut new_active: Vec<Lane> = Vec::new();
        let mut commit_handled = false;

        for (col, color, tip) in &active {
            if tip == &commit.id && !commit_handled {
                commit_handled = true;
                // This lane ends at the commit node. Continue it to the first parent.
                if let Some(p0) = commit.parents.first() {
                    new_active.push((commit_col, commit_color, p0.clone()));
                    lanes.push(GraphLane {
                        from_col: *col,
                        to_col: commit_col,
                        color_index: *color,
                    });
                }
                // If commit has no parents (initial commit), the lane just ends — no segment drawn.
            } else {
                // Pass-through lane — continues straight down (but may need to shift around the commit)
                let target_col = pick_passthrough_col(*col, commit_col, &new_active);
                new_active.push((target_col, *color, tip.clone()));
                lanes.push(GraphLane {
                    from_col: *col,
                    to_col: target_col,
                    color_index: *color,
                });
            }
        }

        // If the commit was not in any active lane (branch start), add parent lanes now
        if !commit_handled {
            if let Some(p0) = commit.parents.first() {
                new_active.push((commit_col, commit_color, p0.clone()));
                // No incoming lane segment — this is the tip of a new branch
            }
        }

        // Add extra parents of merge commits as new outgoing lanes
        for parent_id in commit.parents.iter().skip(1) {
            let new_col = find_free_col(&new_active);
            let new_color = new_col % GRAPH_COLORS;
            new_active.push((new_col, new_color, parent_id.clone()));
            lanes.push(GraphLane {
                from_col: commit_col,
                to_col: new_col,
                color_index: commit_color,
            });
        }

        active = new_active;

        nodes.push(GraphNode {
            commit: commit.clone(),
            column: commit_col,
            color_index: commit_color,
            lanes,
        });
    }

    Ok(GraphData {
        nodes,
        total_commits: total,
    })
}

/// When a pass-through lane needs to route around a commit column, keep it in place if
/// possible, otherwise use the same column (lanes can overlap — frontend handles z-order).
fn pick_passthrough_col(current_col: u32, commit_col: u32, new_active: &[Lane]) -> u32 {
    let used: HashSet<u32> = new_active.iter().map(|(c, _, _)| *c).collect();
    if current_col != commit_col || !used.contains(&current_col) {
        current_col
    } else {
        // Column is taken; find a free one nearby
        find_free_col(new_active)
    }
}

fn find_free_col(active: &[Lane]) -> u32 {
    let used: HashSet<u32> = active.iter().map(|(c, _, _)| *c).collect();
    let mut col = 0u32;
    while used.contains(&col) {
        col += 1;
    }
    col
}

fn count_commits(repo: &Repository) -> GitResult<u32> {
    let mut revwalk = repo.revwalk()?;
    revwalk.push_head()?;
    let count = revwalk.count() as u32;
    Ok(count)
}

pub fn collect_log(repo: &Repository, limit: u32, offset: u32) -> GitResult<Vec<CommitInfo>> {
    let mut revwalk = repo.revwalk()?;
    revwalk.push_head()?;
    revwalk.set_sorting(git2::Sort::TIME)?;

    let mut commits = Vec::new();
    for (i, oid) in revwalk.enumerate() {
        if i < offset as usize {
            continue;
        }
        if commits.len() >= limit as usize {
            break;
        }
        let commit = repo.find_commit(oid?)?;
        commits.push(commit_to_info(&commit));
    }
    Ok(commits)
}

pub fn search_commits(repo: &Repository, query: &str, limit: u32) -> GitResult<Vec<CommitInfo>> {
    let q = query.to_lowercase();
    let mut revwalk = repo.revwalk()?;
    revwalk.push_head()?;
    revwalk.set_sorting(git2::Sort::TIME)?;

    let mut results = Vec::new();
    for oid in revwalk {
        if results.len() >= limit as usize {
            break;
        }
        let commit = repo.find_commit(oid?)?;
        let info = commit_to_info(&commit);
        if info.message.to_lowercase().contains(&q)
            || info.author.to_lowercase().contains(&q)
            || info.id.starts_with(query)
            || info.short_id.starts_with(query)
        {
            results.push(info);
        }
    }
    Ok(results)
}

pub fn commit_to_info(commit: &git2::Commit) -> CommitInfo {
    let id = commit.id().to_string();
    let short_id = id.chars().take(7).collect();
    let message = commit.message().unwrap_or("").to_string();
    let summary = message.lines().next().unwrap_or("").to_string();
    let author = commit.author().name().unwrap_or("Unknown").to_string();
    let email = commit.author().email().unwrap_or("").to_string();
    let timestamp = commit.time().seconds();
    let parents: Vec<String> = (0..commit.parent_count())
        .filter_map(|i| commit.parent_id(i).ok().map(|o| o.to_string()))
        .collect();

    CommitInfo {
        id,
        short_id,
        message,
        summary,
        author,
        email,
        timestamp,
        parents,
    }
}

pub fn get_blame_lines(
    repo: &Repository,
    path: &str,
) -> GitResult<Vec<(u32, String, String, i64)>> {
    let blame = repo.blame_file(std::path::Path::new(path), None)?;
    let mut lines = Vec::new();
    for i in 0..blame.len() {
        if let Some(hunk) = blame.get_index(i) {
            let commit = repo.find_commit(hunk.final_commit_id())?;
            let author = commit.author().name().unwrap_or("Unknown").to_string();
            let ts = commit.time().seconds();
            lines.push((i as u32 + 1, author, commit.id().to_string(), ts));
        }
    }
    Ok(lines)
}
