// The pages of the panel for `words.test.mjs`, each with a made-up picture, so that every sentence of
// the panel stands on one of them. No window and no library.
import { join } from "node:path";
import { openPages as open } from "./pages.mjs";

const given = {
  files: { "picture.svelte.ts": { "./bridge": "export const watch = async (take) => { take({ picture: globalThis.deskGiven }); if (globalThis.deskGiven.fails) throw globalThis.deskGiven.fails; };" } },
  // Each page has a picture of its own.
  starts: { "picture.svelte.ts": [["if (begun) return;", ""]] },
};
export const openPages = () => open(join(import.meta.dirname, ".."), given);

const nothing = () => {};
/** The hour of today, and the same hour of another day. */
const today = () => new Date().setHours(9, 5, 0, 0);
const EARLIER = new Date(2025, 1, 3, 14, 55).getTime();
// The library says these in the language of the window; here they are in neither.
const GROUPS = ["waits", "failed", "review", "works"].map((id) => ({ id, words: `<${id}>` }));
const row = (session, group, more) => ({
  key: `${session}`, group, where: { project: 1, session, task: null }, projectName: "Shop", sessionName: `Session ${session}`, accountName: "Work",
  taskName: null, question: null, words: `<${group}, whole>`, short: `<${group}>`, since: today(), kept: false, ...more,
});
const mark = (session, look, more) => ({ session, class: look, look, kept: false, words: `<${look}, whole>`, short: `<${look}>`, since: EARLIER, behind: [], ...more });
const project = (number, works, waits) => ({ project: number, works, waits, colour: waits ? "waits" : null, words: `<${works} ${waits}>` });
const picture = (more) => ({ whole: true, groups: GROUPS, marks: [], marksGone: [], projects: [], projectsGone: [], rows: [], order: [], notices: { on: true, trouble: null }, diagnostic: null, ...more });
const withRows = (rows) => picture({ rows, order: rows.map((one) => one.key) });

const ROWS = [
  row(1, "waits", { question: "Which one?", taskName: "Prices" }),
  row(2, "failed", { since: EARLIER, kept: true }),
  row(3, "works", { projectName: null, sessionName: null, accountName: null, since: null }),
  row(4, "review", { since: EARLIER }),
  row(5, "works", {}),
  row(6, "works", { since: EARLIER }),
];
const MARKS = [mark(1, "waits", { behind: ["<one>", "<two>"] }), mark(2, "failed", { kept: true }), mark(4, "works", {}), mark(5, "works", { since: null })];
const many = (works, waits) => picture({ projects: [project(1, works, waits), project(2, works, waits)] });
const left = (rows, open) => ["SessionRows.svelte", { rows, open, markOf: (session) => MARKS.find((one) => one.session === session), setOpen: nothing, go: nothing }, picture()];

/** Each page as `[name, file, props, given]`. */
export const pagesOf = () =>
  Object.entries({
    empty: ["OverviewPanel.svelte", { go: nothing }, picture()],
    rows: ["OverviewPanel.svelte", { go: nothing }, withRows(ROWS)],
    problem: ["OverviewPanel.svelte", { go: nothing }, { ...picture(), fails: "odd" }],
    notices: ["NoticesSwitch.svelte", {}, picture()],
    noticesTrouble: ["NoticesSwitch.svelte", {}, picture({ notices: { on: false, trouble: "odd" } })],
    numbersOfOne: ["ProjectNumbers.svelte", { project: 1 }, many(2, 1)],
    numbers: ["ProjectNumbers.svelte", { projects: [1, 2] }, many(2, 1)],
    numbersWork: ["ProjectNumbers.svelte", { projects: [1, 2] }, many(1, 0)],
    numbersWait: ["ProjectNumbers.svelte", { projects: [1, 2] }, many(0, 3)],
    mark: ["SessionMark.svelte", { session: 1 }, picture({ marks: MARKS })],
    markMore: ["SessionMark.svelte", { session: 1, more: true }, picture({ marks: MARKS })],
    markPlain: ["SessionMark.svelte", { session: 5, more: true }, picture({ marks: MARKS })],
    left: left(ROWS, true),
    leftFolded: left(ROWS, false),
    leftNoneWaits: left(ROWS.slice(4), true),
    waiting: ["WaitingSessions.svelte", { open: true, setOpen: nothing, go: nothing }, { ...withRows(ROWS), marks: MARKS }],
  }).map(([name, page]) => [name, ...page]);
