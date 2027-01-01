import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// The look is chosen by the script of the page: nothing is drawn before it has run.
const look = {
  name: "look-before-paint",
  transformIndexHtml: { order: "post" as const, handler: (html: string) => html.replace('<script type="module"', '$& blocking="render"') },
};

// Builds the page of the trial window. The panel itself is built by the window that uses it.
export default defineConfig({
  root: "trial",
  plugins: [svelte({ configFile: false }), look],
  // The signs are in project-desk/theme, which has no packages of its own. The part that all
  // conversations share is reached through a link and takes its packages from here, as in the window.
  resolve: { dedupe: ["svelte", "desk-words"], preserveSymlinks: true },
  clearScreen: false,
  server: { port: 1461, strictPort: true, watch: { ignored: ["**/src-tauri/**", "**/target/**"] } },
  build: { target: "esnext", outDir: "../dist", emptyOutDir: true },
});
