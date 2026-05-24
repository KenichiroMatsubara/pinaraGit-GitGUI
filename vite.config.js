import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";
import process from "node:process";
import { existsSync } from "node:fs";
import { resolve } from "node:path";

const host = process.env.TAURI_DEV_HOST;

// $lane resolves to the private submodule when present (private build),
// otherwise falls back to no-op stubs (OSS build).
const laneDir = resolve(import.meta.dirname, "lane/src/lib");
const laneAlias = existsSync(laneDir)
  ? laneDir
  : resolve(import.meta.dirname, "src/lib/lane-stub");

// https://vite.dev/config/
export default defineConfig({
  plugins: [sveltekit()],
  resolve: {
    alias: {
      $lane: laneAlias,
    },
  },

  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || "127.0.0.1",
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
});
