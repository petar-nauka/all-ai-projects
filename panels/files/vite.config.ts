import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// The look is chosen by the script of the page: nothing is drawn before it has run.
const look = {
  name: "look-before-paint",
  transformIndexHtml: { order: "post" as const, handler: (html: string) => html.replace('<script type="module"', '$& blocking="render"') },
};

export default defineConfig({
  plugins: [svelte(), look],
  // The signs are in project-desk/theme, which has no packages of its own.
  resolve: { dedupe: ["svelte"] },
  clearScreen: false,
  server: { port: 1431, strictPort: true, fs: { allow: [".", "../../theme", "../../words", "../keys/src", "../talk", "../../crates/desk-keys-in-files", "../terminal/trial/src"] }, watch: { ignored: ["**/src-tauri/**", "**/target/**"] } },
  // The language of Markdown brings those of HTML, CSS and JavaScript with it.
  build: { target: "esnext", chunkSizeWarningLimit: 1500 },
});
