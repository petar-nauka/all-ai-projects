import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// Builds the page of the trial window. The panel itself is built by the window that uses it.
export default defineConfig({
  root: "trial",
  plugins: [svelte({ configFile: false })],
  // One copy, also for the signs of project-desk/theme.
  resolve: { dedupe: ["svelte"] },
  clearScreen: false,
  server: {
    port: 1463,
    strictPort: true,
    // The colours, the forms and the signs come from project-desk/theme, the switches from two panels.
    fs: { allow: ["..", "../../theme", "../../words", "../files/trial", "../terminal/trial/src"] },
    watch: { ignored: ["**/src-tauri/**", "**/target/**"] },
  },
  build: { target: "esnext", outDir: "../dist", emptyOutDir: true },
});
