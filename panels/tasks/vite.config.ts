import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// Builds the page of the trial window. The panel itself is built by the window that uses it.
export default defineConfig({
  root: "trial",
  plugins: [svelte({ configFile: false })],
  clearScreen: false,
  server: {
    port: 1456,
    strictPort: true,
    // The colours and the forms come from project-desk/theme, the switch „Бутони“ from the files panel.
    fs: { allow: ["..", "../../theme", "../../words", "../files/trial"] },
    watch: { ignored: ["**/src-tauri/**", "**/target/**"] },
  },
  build: { target: "esnext", outDir: "../dist", emptyOutDir: true },
});
