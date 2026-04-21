import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

// Plugin to handle Tauri's special script path
const tauriScriptPlugin = () => ({
  name: "tauri-script",
  resolveId(id) {
    if (id === "/__/tauri.js") {
      return { id, external: true };
    }
    return null;
  },
  load(id) {
    if (id === "/__/tauri.js") {
      return "export default {}";
    }
    return null;
  },
});

// https://vitejs.dev/config/
export default defineConfig(async () => ({
  plugins: [tauriScriptPlugin(), vue()],

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
  },
  // 3. to make use of `TAURI_DEBUG` and other env variables
  // https://tauri.studio/v1/api/config#buildconfig.beforedevcommand
  envPrefix: ["VITE_", "TAURI_"],

  // Tauri expects a fixed port, fail if that port is not available
  build: {
    // Tauri uses Chromium on Windows and WebKit on macOS and Linux
    target: process.env.TAURI_PLATFORM === "windows" ? "chrome105" : "safari13",
    // Don't minify for debug builds
    minify: !process.env.TAURI_DEBUG ? "esbuild" : false,
    // Produce sourcemaps for debug builds
    sourcemap: !!process.env.TAURI_DEBUG,
  },
}));
