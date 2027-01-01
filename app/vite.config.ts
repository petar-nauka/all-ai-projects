import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig, type Plugin } from "vite";

// The script says which look was chosen, so nothing may be drawn before it. Vite writes the tag
// itself and would leave out the attribute if it stood in index.html.
const lookFirst: Plugin = {
  name: "look-first",
  transformIndexHtml: {
    order: "post",
    handler: (html) => html.replace('<script type="module"', '$& blocking="render"'),
  },
};

export default defineConfig({
  plugins: [svelte(), lookFirst],
  // The panels are in folders outside this one, some behind a link and some by path. They use the
  // packages here, and never a second copy: the part of the conversations holds their keys too.
  resolve: {
    preserveSymlinks: true,
    dedupe: [
      "svelte",
      "@tauri-apps/api",
      "desk-talk",
      "desk-words",
      "@codemirror/commands",
      "@codemirror/lang-markdown",
      "@codemirror/language",
      "@codemirror/merge",
      "@codemirror/search",
      "@codemirror/state",
      "@codemirror/view",
      "@lezer/highlight",
      "markdown-it",
    ],
  },
  clearScreen: false,
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
  // Read from the program itself, not over a network.
  build: { target: "esnext", chunkSizeWarningLimit: 2000 },
});
