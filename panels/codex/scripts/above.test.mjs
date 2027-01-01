// The word for a conversation that was kept: „Отпреди затварянето“ only when the window was closed
// since then, and „Отпреди“ when only a terminal had it meanwhile.
import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { createServer } from "vite";

const panel = join(import.meta.dirname, "..");
const cacheDir = mkdtempSync(join(tmpdir(), "desk-above-"));
let vite, conversationAt;
before(async () => {
  vite = await createServer({
    root: join(panel, "trial"),
    configFile: join(panel, "vite.config.ts"),
    cacheDir,
    logLevel: "error",
    appType: "custom",
    optimizeDeps: { noDiscovery: true },
    server: { middlewareMode: true, watch: null, ws: false },
    ssr: { noExternal: ["desk-talk"] },
  });
  ({ conversationAt } = await vite.ssrLoadModule(`/@fs/${join(panel, "src/above.svelte.ts").replaceAll("\\", "/")}`));
});
after(async () => {
  await vite?.close();
  rmSync(cacheDir, { recursive: true, force: true });
});

/** What is said of a conversation that waits for „Продължи“ and was kept at this moment. */
function kept(at, more = {}) {
  const top = { server: { stage: "ended", code: null, asked: true, lastWords: "" }, rests: "returns", earlier: { at, cut: false, other: null, listed: false, ...more } };
  const above = conversationAt(`kept-${at}`);
  above.shows({ top, waiting: [] });
  return above.state;
}

test("kept before the window came: from before the closing", () => {
  assert.deepEqual(kept(performance.timeOrigin - 1000), { words: "Отпреди затварянето", mark: "" });
});

test("kept in this run, and back from a terminal: nothing was closed, and nothing says so", () => {
  assert.deepEqual(kept(performance.timeOrigin + 1000), { words: "Отпреди", mark: "" });
});

test("it came from another computer: that is said, whenever it was kept", () => {
  for (const at of [-1000, 1000]) assert.deepEqual(kept(performance.timeOrigin + at, { brought: true }), { words: "От друг компютър", mark: "" });
});
