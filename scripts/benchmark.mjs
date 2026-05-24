#!/usr/bin/env node
/**
 * PinaraGit performance benchmark script.
 * Measures git status refresh timing against the current repo.
 *
 * Usage: npm run benchmark -- [repo-path]
 */
import { execSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';

const repoPath = resolve(process.argv[2] ?? '.');

if (!existsSync(resolve(repoPath, '.git'))) {
	console.error(`Not a git repository: ${repoPath}`);
	process.exit(1);
}

function bench(label, fn) {
	const start = performance.now();
	fn();
	const ms = performance.now() - start;
	console.log(`${label}: ${ms.toFixed(1)}ms`);
	return ms;
}

console.log(`\nPinaraGit Benchmark — ${repoPath}\n`);

bench('git status', () => {
	execSync('git status --porcelain', { cwd: repoPath, stdio: 'pipe' });
});

bench('git log (200)', () => {
	execSync('git log -200 --oneline', { cwd: repoPath, stdio: 'pipe' });
});

bench('git rev-list count', () => {
	execSync('git rev-list --count HEAD', { cwd: repoPath, stdio: 'pipe' });
});

console.log('\nTargets: status < 500ms, log < 300ms on 10k-file repos\n');
