// What the line says of a file that is named with „@“ to a model of another company.
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { createServer } from "vite";

const app = join(import.meta.dirname, "..");
let vite, said;
before(async () => {
  globalThis.deskLanguage = () => "bg";
  vite = await createServer({
    root: app, configFile: join(app, "vite.config.ts"), logLevel: "error", appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true }, cacheDir: "node_modules/.vite-named-file",
  });
  said = (await vite.ssrLoadModule("/src/lib/namedFile.ts")).saidOfNamed;
});
after(async () => {
  delete globalThis.deskLanguage;
  await vite?.close();
});

test(".env is not given, another file with keys is seen by the company, and an ordinary one says nothing", () => {
  const cloud = { name: "Ollama", place: "ollama-cloud" };
  for (const path of [".env", "a/.ENV.local", ".env/auth.json"]) assert.match(said(path, cloud), /не се дава на модел от Ollama.*само имената/, path);
  for (const path of ["auth.json", "ключове/server.pem"]) assert.match(said(path, cloud), /вижда го и Ollama/, path);
  for (const path of ["план.md", ".env.example", "src/author.ts"]) assert.equal(said(path, cloud), null, path);
});

test("a model on his own computer sends nothing to a company", () => {
  const here = { name: "Ollama", place: "ollama-here" };
  assert.equal(said("auth.json", here), null);
  assert.match(said(".env", here), /не се дава/);
});
