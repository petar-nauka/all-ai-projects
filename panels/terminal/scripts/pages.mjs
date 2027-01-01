// The pages of the panel for `words.test.mjs`, each with a made-up terminal, so that every sentence of
// the panel stands on one of them. No program and no xterm.js.
import { join } from "node:path";
import { openPages as open } from "../../overview/scripts/pages.mjs";

const given = {
  files: { "TerminalPanel.svelte": { "./places": "export const terminalAt = () => globalThis.deskGiven;" } },
  starts: { "TerminalPanel.svelte": [["let frame = $state<HTMLElement>();", "let frame = $state<HTMLElement>(globalThis.deskGiven.frame);"]] },
};
export const openPages = () => open(join(import.meta.dirname, ".."), given);

const box = { getBoundingClientRect: () => ({ x: 0, y: 0, height: 400 }) };
const frame = { ...box, querySelector: () => box };
const nothing = () => {};
const KEPT = { at: new Date(2026, 11, 28, 14, 55).getTime(), when: "28.12.2026 г. в 14:55 ч.", cut: false };
const file = (line, column) => ({ file: { path: "src/a.ts", whole: "C:\\Trial\\src\\a.ts", line, column } });
const link = (more, marked) => ({ page: { host: "example.com", href: "https://example.com/", ...more }, marked });
const mark = (target) => ({ mark: { target, pieces: [{ left: 0, top: 0, width: 9 }], high: 9 }, frame });
const after = (more) => ({ earlier: { ...KEPT, after: { fate: "failed", code: 1, words: "", ...more } }, stage: "ended", code: 1, canStart: true });

const SCREENS = {
  waits: { waiting: true, stage: "ended", canStart: true, earlier: { ...KEPT, cut: true } },
  starting: { stage: "starting" },
  alive: { running: true, canEnd: true },
  unknown: { stage: "unknown", running: true },
  ended: { stage: "ended", code: 0, canStart: true },
  crashed: { stage: "ended", code: 0xc0000005, canStart: true },
  endedHere: { stage: "ended", code: 0xde5c },
  interrupted: { stage: "ended", code: 0xc000013a },
  failed: { stage: "failed", problem: "odd" },
  leftOne: { stage: "ended", code: 3, left: 1, canEnd: true, asked: 1 },
  left: { stage: "ended", code: 3, left: 4, canEnd: true, asked: 4 },
  asked: { asked: 0, canEnd: true },
  unread: { earlier: { problem: "odd" } },
  startFailed: after({ words: "no such file" }),
  startCrashed: after({ code: 0xc0000005 }),
  startNotBegun: after({ code: null }),
  startStopped: after({ fate: "stopped" }),
  pastes: { pasting: "a\nb" },
  link: { link: link({}, false) },
  linkBehind: { link: link({ network: "xn--example.com", written: "https://EXAMPLE.com" }, true) },
  notice: { notice: { text: "odd", refused: true, low: false } },
  overLink: mark({ link: link({}, false) }),
  overFile: mark(file(null, null)),
  overLine: mark(file(3, null)),
  overSign: mark(file(3, 7)),
};
/** Each page as `[name, file, props, given]`. */
export const pagesOf = () =>
  Object.entries(SCREENS).map(([name, more]) => {
    const screen = { stage: "alive", code: null, left: 0, problem: "", pasting: "", asked: null, ground: "#000", scheme: "dark", waiting: false, earlier: null, notice: null, mark: null, link: null, running: false, canEnd: false, canStart: false, keeps: nothing, takes: nothing, opens: nothing, ...more };
    return [name, "TerminalPanel.svelte", { program: "plain", place: name }, screen];
  });
