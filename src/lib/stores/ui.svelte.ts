import { gitApi, type CenterTab, type DiffResult, type Theme } from '$lib/api/git';

class UiStore {
	centerTab = $state<CenterTab>('working');
	selectedFile = $state<string | null>(null);
	selectedStaged = $state(false);
	selectedCommitId = $state<string | null>(null);
	diff = $state.raw<DiffResult | null>(null);
	sidebarWidth = $state(Number(localStorage.getItem('pinaraGit_sidebarWidth') || 240));
	centerWidth = $state(Number(localStorage.getItem('pinaraGit_centerWidth') || 280));
	detailOpen = $state(true);
	searchQuery = $state('');
	theme = $state<Theme>('system');
	showBlame = $state(false);
	toast = $state<string | null>(null);

	async initTheme() {
		const saved = (await gitApi.getTheme()) as Theme;
		this.theme = saved;
		this.applyTheme();
	}

	async setTheme(theme: Theme) {
		this.theme = theme;
		await gitApi.setTheme(theme);
		this.applyTheme();
	}

	applyTheme() {
		const root = document.documentElement;
		if (this.theme === 'system') {
			root.removeAttribute('data-theme');
		} else {
			root.setAttribute('data-theme', this.theme);
		}
	}

	showToast(message: string) {
		this.toast = message;
		setTimeout(() => {
			if (this.toast === message) this.toast = null;
		}, 3000);
	}

	selectFile(path: string, staged: boolean) {
		this.selectedFile = path;
		this.selectedStaged = staged;
		this.selectedCommitId = null;
		this.showBlame = false;
	}

	selectCommit(commitId: string) {
		this.selectedCommitId = commitId;
		this.selectedFile = null;
		this.showBlame = false;
	}
}

export const uiStore = new UiStore();
