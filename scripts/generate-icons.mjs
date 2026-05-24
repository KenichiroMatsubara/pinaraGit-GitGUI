#!/usr/bin/env node
/** Generate Tauri icons (valid .ico / .icns / .png) from app-icon.svg */
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const source = join(root, 'app-icon.svg');
const output = join(root, 'src-tauri', 'icons');

if (!existsSync(source)) {
	console.error('Missing app-icon.svg in project root');
	process.exit(1);
}

const result = spawnSync(
	'npm',
	['exec', 'tauri', '--', 'icon', source, '-o', output],
	{ cwd: root, stdio: 'inherit', shell: true }
);

process.exit(result.status ?? 1);
