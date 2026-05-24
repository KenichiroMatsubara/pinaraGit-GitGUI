# PinaraGit

Lightweight Sourcetree-style Git GUI built with **Tauri 2** + **SvelteKit 5** + **Rust git2**.

## Features

- **Working Copy** — staged/unstaged file lists, diff viewer, commit
- **History** — commit graph (SVG), search, cherry-pick, revert
- **Branches / Remotes / Tags** — checkout, create, merge, fetch/pull/push
- **Stash** — save, pop, apply, drop
- **Blame** — per-line author view
- **Multi-repo** — open and switch between repositories
- **Themes** — system / light / dark (macOS-inspired design tokens)
- **Keyboard shortcuts** — ⌘/Ctrl+Enter commit, ⌘/Ctrl+Shift+P push

## Development

```bash
npm install
node scripts/generate-icons.mjs   # first time only
npm run tauri:dev
```

## Build

```bash
npm run icons   # if src-tauri/icons/ is missing
npm run build
npm run tauri build
```

## Benchmark

```bash
npm run benchmark -- /path/to/repo
```

## Architecture

- **Frontend:** Svelte 5 runes, custom CSS design system, Tauri invoke IPC
- **Backend:** Rust `git2` (libgit2), `notify` file watcher, `tauri-plugin-store` settings

## License

MIT
