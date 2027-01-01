import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// Builds the page of the trial window. The panel itself is built by the window that uses it.
export default defineConfig({
  root: "trial",
  plugins: [svelte({ configFile: false })],
  // One copy of each, also for what is used from the other panels.
  resolve: { dedupe: ["svelte", "@tauri-apps/api", "markdown-it"] },
  clearScreen: false,
  server: {
    port: 1459,
    strictPort: true,
    // The colours come from project-desk/theme, the Markdown and the marks from two panels.
    fs: { allow: ["..", "../../theme", "../../words", "../files", "../tasks/src", "../terminal/trial/src"] },
    watch: { ignored: ["**/src-tauri/**", "**/target/**"] },
  },
  build: { target: "esnext", outDir: "../dist", emptyOutDir: true },
});
