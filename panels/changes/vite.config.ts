import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// Builds the page of the trial window. The panel itself is built by the window that uses it.
export default defineConfig({
  root: "trial",
  plugins: [svelte({ configFile: false })],
  // One copy of each: the drawing of a text comes from the files panel, which has its own.
  resolve: {
    dedupe: [
      "svelte",
      "@codemirror/commands",
      "@codemirror/lang-markdown",
      "@codemirror/language",
      "@codemirror/merge",
      "@codemirror/search",
      "@codemirror/state",
      "@codemirror/view",
      "@lezer/highlight",
    ],
  },
  clearScreen: false,
  server: {
    port: 1464,
    strictPort: true,
    // The colours, the forms and the signs come from project-desk/theme, the drawing and the switches from two panels.
    fs: { allow: ["..", "../../theme", "../../words", "../files/src", "../files/trial", "../keys/src", "../../crates/desk-keys-in-files", "../terminal/trial/src"] },
    watch: { ignored: ["**/src-tauri/**", "**/target/**"] },
  },
  build: { target: "esnext", outDir: "../dist", emptyOutDir: true, chunkSizeWarningLimit: 1000 },
});
