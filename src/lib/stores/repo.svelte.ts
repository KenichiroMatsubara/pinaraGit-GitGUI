import { listen } from '@tauri-apps/api/event';
import { gitApi, type CommitInfo, type GraphData, type RepoInfo, type RepoStatus } from '$lib/api/git';

class RepoStore {
	repos = $state.raw<RepoInfo[]>([]);
	activeRepoId = $state<string | null>(null);
	status = $state.raw<RepoStatus | null>(null);
	commits = $state.raw<CommitInfo[]>([]);
	graph = $state.raw<GraphData | null>(null);
	recentRepos = $state.raw<string[]>([]);
	loading = $state(false);
	error = $state<string | null>(null);

	activeRepo = $derived(this.repos.find((r) => r.id === this.activeRepoId) ?? null);

	unlisten: (() => void) | null = null;

	async init() {
		this.recentRepos = await gitApi.getRecentRepos();
		this.unlisten = await listen<string>('repo-changed', (event) => {
			if (event.payload === this.activeRepoId) {
				void this.refreshActive();
			}
		});

		// New windows pass ?repoId=<id> to pre-select a repo that's already
		// open in the backend (opened from another window).
		const params = new URLSearchParams(window.location.search);
		const initialRepoId = params.get('repoId');
		if (initialRepoId) {
			const repos = await gitApi.listRepos();
			this.repos = repos;
			if (repos.find((r) => r.id === initialRepoId)) {
				this.activeRepoId = initialRepoId;
				await this.refreshActive();
			}
		}
	}

	destroy() {
		this.unlisten?.();
	}

	setError(err: unknown) {
		this.error = err instanceof Error ? err.message : String(err);
	}

	clearError() {
		this.error = null;
	}

	async openRepo(path: string) {
		this.loading = true;
		this.clearError();
		try {
			const result = await gitApi.openRepo(path);
			this.repos = [...this.repos.filter((r) => r.id !== result.repo.id), result.repo];
			this.activeRepoId = result.repo.id;
			await this.refreshActive();
			this.recentRepos = await gitApi.getRecentRepos();
		} catch (err) {
			this.setError(err);
		} finally {
			this.loading = false;
		}
	}

	async cloneRepo(url: string, path: string) {
		this.loading = true;
		this.clearError();
		try {
			const result = await gitApi.cloneRepo(url, path);
			this.repos = [...this.repos, result.repo];
			this.activeRepoId = result.repo.id;
			await this.refreshActive();
		} catch (err) {
			this.setError(err);
		} finally {
			this.loading = false;
		}
	}

	async initRepo(path: string) {
		this.loading = true;
		this.clearError();
		try {
			const result = await gitApi.initRepo(path);
			this.repos = [...this.repos, result.repo];
			this.activeRepoId = result.repo.id;
			await this.refreshActive();
		} catch (err) {
			this.setError(err);
		} finally {
			this.loading = false;
		}
	}

	async selectRepo(repoId: string) {
		this.activeRepoId = repoId;
		await this.refreshActive();
	}

	async refreshActive() {
		if (!this.activeRepoId) return;
		try {
			const [status, commits, graph, repos] = await Promise.all([
				gitApi.getStatus(this.activeRepoId),
				gitApi.getLog(this.activeRepoId, 200),
				gitApi.getGraph(this.activeRepoId, 200),
				gitApi.listRepos()
			]);
			this.status = status;
			this.commits = commits;
			this.graph = graph;
			this.repos = repos;
		} catch (err) {
			this.setError(err);
		}
	}

	async refreshStatus() {
		if (!this.activeRepoId) return;
		this.status = await gitApi.getStatus(this.activeRepoId);
	}

	async stage(paths: string[]) {
		if (!this.activeRepoId) return;
		await gitApi.stageFiles(this.activeRepoId, paths);
		await this.refreshActive();
	}

	async unstage(paths: string[]) {
		if (!this.activeRepoId) return;
		await gitApi.unstageFiles(this.activeRepoId, paths);
		await this.refreshActive();
	}

	async discard(paths: string[]) {
		if (!this.activeRepoId) return;
		await gitApi.discardChanges(this.activeRepoId, paths);
		await this.refreshActive();
	}

	async commit(message: string, amend = false) {
		if (!this.activeRepoId) return;
		await gitApi.commitChanges(this.activeRepoId, message, amend);
		await this.refreshActive();
	}

	async fetch() {
		if (!this.activeRepoId) return;
		await gitApi.fetch(this.activeRepoId);
		await this.refreshActive();
	}

	async pull() {
		if (!this.activeRepoId) return;
		await gitApi.pull(this.activeRepoId);
		await this.refreshActive();
	}

	async push() {
		if (!this.activeRepoId) return;
		await gitApi.push(this.activeRepoId);
		await this.refreshActive();
	}

	async checkout(branch: string) {
		if (!this.activeRepoId) return;
		await gitApi.checkoutBranch(this.activeRepoId, branch);
		await this.refreshActive();
	}
}

export const repoStore = new RepoStore();
