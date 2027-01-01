import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// Builds the page of the made-up program, which `npm test` opens. The part itself is built by the
// window, through the panel that uses it.
export default defineConfig({
  root: "trial",
  plugins: [svelte({ configFile: false })],
  resolve: { dedupe: ["svelte"] },
  clearScreen: false,
  build: { target: "esnext", outDir: "../dist", emptyOutDir: true },
});
