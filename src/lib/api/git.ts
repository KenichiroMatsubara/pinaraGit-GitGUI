import { invoke } from '@tauri-apps/api/core';

export type StatusKind =
	| 'modified'
	| 'added'
	| 'deleted'
	| 'renamed'
	| 'copied'
	| 'untracked'
	| 'ignored'
	| 'conflict'
	| 'unknown';

export interface FileStatus {
	path: string;
	status: StatusKind;
	staged: boolean;
	old_path?: string | null;
}

export interface RepoStatus {
	branch: string;
	ahead: number;
	behind: number;
	files: FileStatus[];
	has_conflicts: boolean;
}

export interface RepoInfo {
	id: string;
	path: string;
	name: string;
	branch: string;
}

export interface OpenRepoResult {
	repo: RepoInfo;
}

export interface BranchInfo {
	name: string;
	is_head: boolean;
	is_remote: boolean;
	upstream?: string | null;
	ahead: number;
	behind: number;
}

export interface RemoteInfo {
	name: string;
	url: string;
}

export interface TagInfo {
	name: string;
	commit_id: string;
	message?: string | null;
}

export interface CommitInfo {
	id: string;
	short_id: string;
	message: string;
	summary: string;
	author: string;
	email: string;
	timestamp: number;
	parents: string[];
}

export type DiffLineKind = 'context' | 'addition' | 'deletion' | 'hunkheader' | 'fileheader';

export interface DiffLine {
	kind: DiffLineKind;
	content: string;
	old_line?: number | null;
	new_line?: number | null;
}

export interface DiffResult {
	path: string;
	old_path?: string | null;
	is_binary: boolean;
	lines: DiffLine[];
}

export interface GraphLane {
	from_col: number;
	to_col: number;
	color_index: number;
}

export interface GraphNode {
	commit: CommitInfo;
	column: number;
	color_index: number;
	lanes: GraphLane[];
}

export interface GraphData {
	nodes: GraphNode[];
	total_commits: number;
}

export interface StashInfo {
	index: number;
	message: string;
	commit_id: string;
	timestamp: number;
}

export interface BlameLine {
	line: number;
	author: string;
	commit_id: string;
	timestamp: number;
}

export type CenterTab = 'working' | 'history';
export type Theme = 'system' | 'light' | 'dark';

export const gitApi = {
	openRepo: (path: string) => invoke<OpenRepoResult>('open_repo', { path }),
	cloneRepo: (url: string, path: string) => invoke<OpenRepoResult>('clone_repo', { url, path }),
	initRepo: (path: string) => invoke<OpenRepoResult>('init_repo', { path }),
	closeRepo: (repoId: string) => invoke<void>('close_repo', { repoId }),
	listRepos: () => invoke<RepoInfo[]>('list_repos'),
	getRecentRepos: () => invoke<string[]>('get_recent_repos'),
	getTheme: () => invoke<string>('get_theme'),
	setTheme: (theme: string) => invoke<void>('set_theme', { theme }),

	getStatus: (repoId: string) => invoke<RepoStatus>('get_status', { repoId }),
	getDiff: (repoId: string, path: string, staged: boolean) =>
		invoke<DiffResult>('get_diff', { repoId, path, staged }),
	getCommitDiff: (repoId: string, commitId: string, path?: string) =>
		invoke<DiffResult>('get_commit_diff', { repoId, commitId, path }),

	stageFiles: (repoId: string, paths: string[]) =>
		invoke<void>('stage_files_cmd', { repoId, paths }),
	unstageFiles: (repoId: string, paths: string[]) =>
		invoke<void>('unstage_files_cmd', { repoId, paths }),
	discardChanges: (repoId: string, paths: string[]) =>
		invoke<void>('discard_changes_cmd', { repoId, paths }),

	commitChanges: (repoId: string, message: string, amend = false) =>
		invoke<CommitInfo>('commit_changes', { repoId, message, amend }),

	getLog: (repoId: string, limit = 100, offset = 0) =>
		invoke<CommitInfo[]>('get_log', { repoId, limit, offset }),
	getGraph: (repoId: string, limit = 100, offset = 0) =>
		invoke<GraphData>('get_graph', { repoId, limit, offset }),
	searchCommits: (repoId: string, query: string, limit = 50) =>
		invoke<CommitInfo[]>('search_commits', { repoId, query, limit }),

	cherryPick: (repoId: string, commitId: string) =>
		invoke<void>('cherry_pick_commit', { repoId, commitId }),
	revertCommit: (repoId: string, commitId: string) =>
		invoke<CommitInfo>('revert_commit', { repoId, commitId }),
	getBlame: (repoId: string, path: string) =>
		invoke<BlameLine[]>('get_blame', { repoId, path }),
	launchExternalDiff: (repoId: string, path: string) =>
		invoke<void>('launch_external_diff', { repoId, path }),
	launchExternalMerge: (repoId: string, path: string) =>
		invoke<void>('launch_external_merge', { repoId, path }),

	getBranches: (repoId: string) => invoke<BranchInfo[]>('get_branches', { repoId }),
	checkoutBranch: (repoId: string, branch: string) =>
		invoke<void>('checkout_branch', { repoId, branch }),
	createBranch: (repoId: string, name: string, startPoint?: string) =>
		invoke<void>('create_branch', { repoId, name, startPoint }),
	deleteBranch: (repoId: string, name: string) =>
		invoke<void>('delete_branch', { repoId, name }),
	mergeBranch: (repoId: string, branch: string) =>
		invoke<void>('merge_branch', { repoId, branch }),

	getRemotes: (repoId: string) => invoke<RemoteInfo[]>('get_remotes', { repoId }),
	getTags: (repoId: string) => invoke<TagInfo[]>('get_tags', { repoId }),
	createTag: (repoId: string, name: string, commitId?: string, message?: string) =>
		invoke<void>('create_tag', { repoId, name, commitId, message }),
	deleteTag: (repoId: string, name: string) => invoke<void>('delete_tag', { repoId, name }),

	fetch: (repoId: string, remote?: string) => invoke<void>('fetch_remote', { repoId, remote }),
	pull: (repoId: string, remote?: string, branch?: string) =>
		invoke<void>('pull_remote', { repoId, remote, branch }),
	push: (repoId: string, remote?: string, branch?: string) =>
		invoke<void>('push_remote', { repoId, remote, branch }),

	stashSave: (repoId: string, message: string, includeUntracked = false) =>
		invoke<void>('stash_save', { repoId, message, includeUntracked }),
	stashList: (repoId: string) => invoke<StashInfo[]>('stash_list', { repoId }),
	stashPop: (repoId: string, index: number) => invoke<void>('stash_pop', { repoId, index }),
	stashApply: (repoId: string, index: number) => invoke<void>('stash_apply', { repoId, index }),
	stashDrop: (repoId: string, index: number) => invoke<void>('stash_drop', { repoId, index }),

	interactiveRebase: (repoId: string, count: number) =>
		invoke<void>('interactive_rebase', { repoId, count }),

	openInNewWindow: (repoId: string) =>
		invoke<void>('open_in_new_window', { repoId })
};

export function statusLabel(kind: StatusKind): string {
	const map: Record<StatusKind, string> = {
		modified: 'M',
		added: 'A',
		deleted: 'D',
		renamed: 'R',
		copied: 'C',
		untracked: '?',
		ignored: 'I',
		conflict: '!',
		unknown: 'U'
	};
	return map[kind] ?? 'U';
}

export function statusColor(kind: StatusKind): string {
	const map: Record<StatusKind, string> = {
		modified: 'var(--git-modified)',
		added: 'var(--git-added)',
		deleted: 'var(--git-deleted)',
		renamed: 'var(--git-modified)',
		copied: 'var(--git-added)',
		untracked: 'var(--git-untracked)',
		ignored: 'var(--git-muted)',
		conflict: 'var(--git-conflict)',
		unknown: 'var(--git-muted)'
	};
	return map[kind] ?? 'var(--git-muted)';
}

export function formatTimestamp(ts: number): string {
	return new Date(ts * 1000).toLocaleString();
}
