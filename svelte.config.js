// Tauri: client-only SPA via adapter-static fallback
// https://v2.tauri.app/start/frontend/sveltekit/
// https://svelte.dev/docs/kit/single-page-apps
import adapter from "@sveltejs/adapter-static";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";
import { existsSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

// $lane points to the private submodule (lane/svelte/) when present,
// otherwise falls back to no-op stubs for OSS builds.
const lanePrivate = resolve(__dirname, "lane/src/lib");
const laneAlias = existsSync(lanePrivate)
  ? lanePrivate
  : resolve(__dirname, "src/lib/lane-stub");

/** @type {import('@sveltejs/kit').Config} */
const config = {
  preprocess: vitePreprocess(),
  kit: {
    adapter: adapter({
      fallback: "index.html",
    }),
    alias: {
      $lane: laneAlias,
    },
  },
};

export default config;
