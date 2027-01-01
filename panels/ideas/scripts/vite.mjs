// The true sources of the panel for the tests, drawn without a window.
import { join } from "node:path";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

/** `cache`: its own for each file of tests; they run beside each other. */
export const sources = (cache) =>
  createServer({
    cacheDir: `../node_modules/.vite-ideas-${cache}`,
    root: join(import.meta.dirname, "../src"), configFile: false, plugins: [svelte({ configFile: false })], resolve: { dedupe: ["svelte"] },
    logLevel: "error", appType: "custom", server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
  });

export const PROJECTS = [{ id: 1, name: "Shop" }, { id: 2, name: "Magazine" }];

/** A program that keeps everything in the memory. `files`: by project, what stands in its file.
 * `refuses`: why no file takes anything. `slow` is waited for before each writing of a draft. */
export function made({ kept = {}, files = {}, refuses = null } = {}) {
  const now = { ideas: [], files: {}, draft: { project: null, text: "" }, ...kept };
  let next = 100;
  const calls = [];
  const bridge = {
    kept: async () => structuredClone(now),
    add: async (project, at, text, typed) => {
      calls.push(["add", project, at, text]);
      if (!text.trim()) throw { kind: "empty" };
      now.ideas.push({ number: ++next, project, at, text: text.trim(), why: null });
      if (typed) now.draft = { project: null, text: "" };
      return next;
    },
    toFile: async (project, only) => {
      const file = now.files[project] ?? null;
      const go = now.ideas.filter((idea) => file && idea.project === project && (only === null || idea.number === only));
      if (refuses) go.forEach((idea) => (idea.why = refuses));
      else {
        files[project].items.push(...go.map(({ at, text }) => ({ at, text })));
        now.ideas = now.ideas.filter((idea) => !go.includes(idea));
      }
      return { file, why: go.length ? refuses : null };
    },
    keepDraft: async (draft) => {
      await new Promise((r) => setTimeout(r, 20));
      calls.push(["draft", draft.text]);
      now.draft = structuredClone(draft);
    },
    inFile: async (project) => {
      if (files[project]?.why) throw files[project].why;
      return structuredClone(files[project]);
    },
    choose: async () => "notes/my ideas.md",
    keepIn: async (project, file, fresh) => {
      if (fresh && files[project]) throw { kind: "file", why: "taken" };
      files[project] ??= { items: [], other: false };
      now.files[project] = file;
      return bridge.toFile(project, null);
    },
    keepHere: async (project) => void delete now.files[project],
    rewrite: async (number, text) => void (now.ideas.find((idea) => idea.number === number).text = text),
    giveTo: async (number, project) => void (now.ideas.find((idea) => idea.number === number).project = project),
    remove: async (number) => void (now.ideas = now.ideas.filter((idea) => idea.number !== number)),
    removeFromFile: async (project, item) => {
      const at = files[project].items.findIndex((one) => one.at === item.at && one.text === item.text);
      if (at < 0) throw { kind: "changed" };
      files[project].items.splice(at, 1);
    },
    putAside: async () => {},
  };
  return { bridge, now, files, calls, refuse: (why) => (refuses = why) };
}
