// The true sources of the panel for the tests, drawn without a window.
import { join } from "node:path";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

/** `cache`: its own for each file of tests; they run beside each other. */
export const sources = (cache) =>
  createServer({
    cacheDir: `../node_modules/.vite-day-${cache}`,
    root: join(import.meta.dirname, "../src"), configFile: false, plugins: [svelte({ configFile: false })], resolve: { dedupe: ["svelte"] },
    logLevel: "error", appType: "custom", server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
  });

export const MINUTE = 60_000;
/** An hour of a day of December 2026 on the clock of this computer. */
export const at = (day, hour, minute = 0) => new Date(2026, 11, day, hour, minute).getTime();
export const session = (number, project, given = {}) => ({ session: number, project, works: 0, waits: 0, open: 0, heard: true, turns: 0, failed: 0, stopped: 0, broken: 0, underWay: false, ...given });
export const counted = (given = {}) => ({ from: null, to: null, gaps: [], sessions: [], projects: {}, damaged: false, ...given });

const SESSIONS = { 11: { name: "Session 1", about: "Claude Code · Work", closed: false }, 12: { name: "Session 2", about: "Codex", closed: true }, 21: { name: "Session 1", about: "Codex", closed: false } };
export const NAMES = { project: (id) => ({ 1: "Shop", 2: "Magazine" })[id] ?? null, session: (id) => SESSIONS[id] ?? null };

/** A program that has these days, by date, and these answers of Git, by project: a number of the answer, or
 * the state with which it refuses. A question goes on until `answer()`, or until the page leaves. */
export function made({ today = "2026-12-31", days = {}, git = {}, accepted = [] } = {}) {
  const now = { today, on: true, trouble: null, refuses: false };
  const calls = [];
  const open = [];
  const bridge = {
    async day(date) {
      calls.push(["day", date]);
      if (now.refuses) throw "Access is denied";
      const of = date ?? now.today;
      return { date: of, today: now.today, days: Object.keys(days), on: now.on, trouble: now.trouble, counted: structuredClone(days[of] ?? counted()), accepted: of === now.today ? accepted : [] };
    },
    git(project, date) {
      calls.push(["git", project, date]);
      return new Promise((good, bad) => {
        const answer = git[project];
        open.push({ good: () => (typeof answer === "string" ? bad({ state: answer, why: "грешка" }) : good(answer)), bad });
      });
    },
    async leave() {
      calls.push(["leave"]);
      for (const one of open.splice(0)) one.bad({ state: "stopped" });
    },
    async record(on) {
      now.on = on;
    },
    async erase() {
      if (now.refuses) throw "in use";
      for (const day of Object.keys(days)) delete days[day];
    },
  };
  const rest = () => new Promise((r) => setTimeout(r));
  /** Git answers the question that is open now. */
  const answer = async () => {
    await rest();
    open.shift()?.good();
    await rest();
  };
  return { bridge, now, calls, days, answer, rest, asked: () => calls.filter(([what]) => what === "git").map(([, project, date]) => [project, date]) };
}
