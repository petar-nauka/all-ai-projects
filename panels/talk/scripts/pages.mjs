// The pages of a conversation drawn without a window, for `words.test.mjs`: each with made-up things to
// show, so that every sentence of the common part stands on one of them.
import { join } from "node:path";
import { openPages as open } from "../../overview/scripts/pages.mjs";

const start = (what, name, or) => [what, what.replace(/\((\w+|""|null)\)$/, () => `(globalThis.deskGiven?.${name} ?? ${or})`)];
/** What is given to a page, and what a press would choose there. */
const given = {
  files: { "Said.svelte": { "./finding.svelte": "export const SHORTEST = 3; export class Said { constructor() { return globalThis.deskGiven.said; } }" } },
  starts: {
    "Answer.svelte": [start("asked = $state(false)", "exact", "false")],
    "SaidReading.svelte": [start("moved = $state(false)", "moved", "false")],
    "Write.svelte": [
      start("let hunt = $state.raw<{ at: number; letters: string } | null>(null)", "hunt", "null"),
      start("let large = $state.raw<Attached | null>(null)", "large", "null"),
      ["let [wide, tall, scrolled] = $state([0, 0, 0])", "let [wide, tall, scrolled] = $state([globalThis.deskGiven?.wide ?? 0, 0, 0])"],
    ],
  },
};
export const openPages = () => open(join(import.meta.dirname, ".."), given);

const [who, noted] = ["Parrot", () => {}];
const AT = new Date(2026, 11, 28, 14, 55).getTime();
const alive = { stage: "alive" };
const ended = { stage: "ended", code: 0, asked: false, lastWords: "" };
const topOf = (more = {}) => ({ server: alive, turn: null, rests: null, earlier: null, unread: null, unkept: null, missing: false, queued: null, ...more });
const earlier = (more = {}) => ({ at: AT, cut: false, other: null, listed: false, ...more });

const WAITS = ["waiting", "accepted", "declined", "cancelled", "answered", "gone"];
const request = (more = {}) => ({
  kind: "request", number: 1, what: "command", reason: null, command: "dir", folder: null, root: null, network: null, permissions: null, changes: [], elsewhere: false, raw: { a: 1 }, state: "waiting", ...more,
});
const change = (how) => ({ path: "a.ts", how, to: null, diff: "+1" });
const CHANGES = ["add", "update", "delete", "whole", "moon"].map(change);
const ofServer = (more = {}) => ({ name: "store", tool: "order", title: "Order goods", words: "Orders from the store", given: { count: 3 }, page: null, yes: true, ...more });
const RIGHTS = { network: { enabled: true }, fileSystem: { read: ["C:\\a"], write: ["C:\\b", "C:\\c"] } };
const REQUESTS = [
  request({ reason: "to look", folder: "C:\\Trial", root: "C:\\Trial\\out", elsewhere: true }),
  request({ command: null }),
  request({ network: { host: "example.com", protocol: "https" } }),
  request({ network: {} }),
  request({ what: "input" }),
  request({ what: "files", changes: CHANGES }),
  request({ what: "files" }),
  request({ what: "permissions", permissions: RIGHTS }),
  request({ what: "permissions", permissions: { ...RIGHTS, moon: 1 } }),
  request({ what: "permissions", permissions: {} }),
  request({ what: "tool", command: null, server: ofServer() }),
  request({ what: "tool", command: null, server: ofServer({ title: null, words: null, given: null }) }),
  request({ what: "serverAsks", command: null, server: ofServer({ tool: null, title: null, given: null, words: "Delete it?" }) }),
  request({ what: "serverAsks", command: null, server: ofServer({ tool: null, title: null, given: null, words: "Which day?", yes: false }) }),
  request({ what: "serverAsks", command: null, server: ofServer({ tool: null, title: null, given: null, words: "Log in", page: "https://example.com/", yes: false }) }),
  request({ what: "moon" }),
];
const part = (more = {}) => ({ id: "a", header: "Colour", text: "Which one?", choices: [["Red", "warm"]], other: true, secret: false, answer: null, ...more });
const question = (more = {}) => ({ kind: "question", number: 2, blocking: true, parts: [part(), part({ id: "b", choices: [], secret: true })], state: "waiting", ...more });
const cannot = (more = {}) => ({ kind: "cannot", number: 3, method: "moon/rise", raw: { b: 2 }, state: "waiting", ...more });
const person = (more = {}) => ({ kind: "person", text: "Hello", sent: { how: "yes" }, pictures: [], skills: [], files: [], middle: false, ...more });
const MARKDOWN = "# Title\n\n![A cat](cat.png) ![](dog.png)\n\n```js\nlet a;\n```\n\n```\nplain\n```\n";
const answer = (more = {}) => ({ kind: "answer", text: MARKDOWN, finished: true, by: { model: "m-1", effort: "high" }, ...more });
const STATUS = ["inProgress", "completed", "failed", "declined", "endUnknown", "moon"];

const ENTRIES = [
  person({ pictures: ["a.png", ""], skills: ["tidy", "plan"], files: ["C:\\Trial\\a.ts"] }),
  person({ sent: { how: "sending" } }),
  person({ sent: { how: "unsure" } }),
  person({ sent: { how: "refused", why: "late" } }),
  person({ middle: true }),
  person({ middle: true, sent: { how: "refused", why: "late" } }),
  person({ middle: true, sent: { how: "refused", why: "late", late: true } }),
  answer(),
  answer({ by: null }),
  answer({ by: { model: "m-1", effort: null } }),
  ...["none", "minimal", "low", "medium", "high", "xhigh", "max", "turbo"].map((effort) => answer({ text: "Yes", by: { model: "m-1", effort } })),
  answer({ text: "x".repeat(1_000_001) }),
  ...STATUS.flatMap((status) => [
    { kind: "command", command: "dir", folder: "C:\\Trial", status, code: status === "failed" ? 3 : null },
    { kind: "files", changes: CHANGES, status },
  ]),
  ...["webSearch", "mcpToolCall", "plan", "contextCompaction", "moon"].map((what) => ({ kind: "did", what, text: "a" })),
  ...["inProgress", "failed", "declined", "endUnknown"].flatMap((end) => ["a", "", "a (неуспешно)", "(започна, краят не се знае)"].map((text) => ({ kind: "did", what: "plan", text, end }))),
  ...["interrupted", "failed", "lost"].map((how) => ({ kind: "turnEnded", how, why: "late" })),
  { kind: "trouble", why: "late", goesOn: true },
  { kind: "trouble", why: "late", goesOn: false },
  { kind: "returned", turns: 1 },
  { kind: "returned", turns: 7 },
  { kind: "brought", knows: true, turns: 1 },
  { kind: "brought", knows: true, turns: 0, whole: true },
  { kind: "brought", knows: false, turns: 0 },
  ...REQUESTS.map((one) => ({ ...one, state: "accepted" })),
  ...WAITS.flatMap((state) => [request({ state }), question({ state, parts: [part({ answer: "Red" }), part({ id: "b", secret: true })] }), cannot({ state })]),
];

const picture = { name: "cat.png", url: "data:,", shown: "data:,cat", width: 40, height: 30, bytes: 2_400_000 };
const small = { ...picture, name: "dog.png", shown: "data:,dog", bytes: 2400 };
const file = { at: 0, name: "a.ts", path: "a.ts", whole: "C:\\Trial\\a.ts" };
const queued = (more = {}) => ({ text: "Later", skills: [], files: [file], pictures: ["cat.png"], lost: false, goes: false, held: null, ...more });
const HELD = [...["stopped", "failed", "lost", "asks", "closed", "left", "unsure"].map((is) => ({ is })), { is: "refused", why: "late" }];

/** A conversation as a page reads it. */
const talkOf = (top, more = {}) => ({
  top, entries: [], waiting: [], first: 0, opened: new Set(), problem: "", notAdded: "", hunt: null, refused: [], blind: "", queues: false, takesQueued: false, takesMore: true,
  canAdd: true, canQueue: true, canSay: true, ready: true, draft: { text: "", pictures: [], files: [], skills: [], answers: {} }, ...more,
});
const worked = [person(), { kind: "command", command: "dir", folder: "", status: "completed", code: 0 }, answer(), { kind: "worked", turn: "1", ms: 303_000 }];

const TALKS = {
  ready: talkOf(topOf()),
  works: talkOf(topOf({ turn: "works" })),
  busy: talkOf(topOf({ turn: "works" }), { takesMore: false }),
  queues: talkOf(topOf({ turn: "works" }), { queues: true, takesQueued: true }),
  missing: talkOf(topOf({ missing: true, server: ended })),
  returns: talkOf(topOf({ rests: "returns", server: ended })),
  fresh: talkOf(topOf({ rests: "new", server: ended })),
  attached: talkOf(topOf(), { draft: { text: "@a.ts", pictures: [picture, small], files: [file], skills: [], answers: {} } }),
  ...Object.fromEntries(
    Object.entries({
      kept: {}, cut: { cut: true }, listed: { listed: true }, brought: { brought: true }, before: { at: Date.now() + 1e9 }, other: { other: { was: "Work", now: "Personal" } },
    }).flatMap(([name, more]) => [[name, talkOf(topOf({ rests: "returns", server: ended, earlier: earlier(more) }))], [`${name}, new`, talkOf(topOf({ rests: "new", server: ended, earlier: earlier(more) }))]]),
  ),
  asked: talkOf(topOf({ turn: "works" }), { waiting: [...REQUESTS, question(), question({ number: 4, blocking: false }), cannot()].map((one, number) => ({ ...one, number })) }),
  askedNoTurn: talkOf(topOf(), { waiting: [cannot()] }),
  broughtWhole: talkOf(topOf({ rests: "returns", server: ended, earlier: earlier({ brought: true }) }), { entries: [answer(), { kind: "brought", knows: true, turns: 0, whole: true }] }),
  worked: talkOf(topOf(), { entries: worked }),
  workedOpen: talkOf(topOf(), { entries: worked, opened: new Set([1]) }),
};

const place = (more = {}) => ({ id: "c-1", place: "p-1", entry: 1, words: "First words", person: true, at: AT, before: true, after: true, parts: [["a ", false], ["cat", true]], ...more });
const SAID = {
  busy: { busy: true }, off: { end: "off" }, full: { end: "full" }, found: { end: "all", searched: 9 }, nowhere: { end: "all", places: [], searched: 9 }, nothing: { end: "all", places: [], searched: 0 },
  short: { places: [] }, refused: { why: "late", refused: "no", places: [] }, unread: { unread: ["a.json"] }, unreadMore: { unread: ["a.json", "b.json"] },
};
const saidOf = (more = {}) => ({
  places: [place(), place({ id: "c-2", place: "p-2", person: false, words: "" })], unread: [], searched: 9, end: "all", busy: false, why: "", words: "cat", reads: null, opens: null, refused: "", stop: noted, ...more,
});
const long = [...Array(200)].flatMap((_, n) => [person({ text: `Cat ${n}` }), answer({ text: "Yes ".repeat(4000) })]);

/** Each page as `[name, file, props, given]`: `given` is put in it before it is drawn. */
export function pagesOf() {
  const pages = [];
  const add = (name, file, props, more) => pages.push([name, file, props, more]);
  for (const [name, talk] of Object.entries(TALKS))
    for (const wide of [0, 900])
      add(`panel, ${name}, ${wide}`, "Panel.svelte", { talk, who, program: "parrot", quotes: true, folds: noted, asked: true, reads: name === "missing" && !!wide }, { wide });
  for (const [at, one] of ENTRIES.entries()) add(`entry ${at}, ${one.kind}`, "EntryView.svelte", { entry: one, who, over: true, link: noted });
  add("answer, exact", "Answer.svelte", { entry: answer(), who, speaks: who, over: true, link: noted }, { exact: true });
  for (const link of ["https://example.com/a", "ftp://example.com", ""]) add(`link ${link}`, "LinkCard.svelte", { link, who, open: noted, close: noted });
  add("picture", "PictureView.svelte", { picture, close: noted, remove: noted });
  for (const [name, one] of [...HELD.map((held) => [held.is, queued({ held })]), ["goes", queued({ goes: true })], ["waits", queued({ lost: true, pictures: [] })]])
    for (const turn of [null, "works"]) add(`queued ${name}, ${turn}`, "Queued.svelte", { talk: talkOf(topOf({ queued: one, turn }), { queues: true }), who, then: noted });
  const write = { who, most: 400, tight: false, held: false };
  const hunts = { empty: [{ at: 0, letters: "" }, null], busy: [{ at: 0, letters: "a" }, null], refused: [{ at: 0, letters: "a" }, { letters: "a", why: "late" }], none: [{ at: 0, letters: "a" }, { letters: "a", files: [], more: false }], more: [{ at: 0, letters: "a" }, { letters: "a", files: [file], more: true }] };
  for (const [name, [hunt, found]] of Object.entries(hunts)) add(`files, ${name}`, "Write.svelte", { ...write, talk: talkOf(topOf(), { hunt: found }) }, { hunt });
  for (const name of ["works", "queues"]) add(`write, tight, ${name}`, "Write.svelte", { ...write, talk: TALKS[name], tight: true, held: true });
  add("write, large", "Write.svelte", { ...write, talk: TALKS.attached }, { large: picture });
  const search = { finder: {}, place: "p", who, openLink: noted, here: "c-1" };
  for (const [name, more] of Object.entries(SAID)) add(`said, ${name}`, "Said.svelte", { ...search, typed: name === "short" ? "c" : "cat" }, { said: saidOf(name === "short" ? { ...more, end: null } : more) });
  for (const found of [place(), place({ entry: 200, person: false }), place({ entry: 201, person: false })])
    for (const [cut, moved] of [[true, true], [false, false]]) add(`reading ${found.entry}, ${cut}`, "SaidReading.svelte", { found, words: "cat", copy: { at: AT, cut, entries: long }, name: "Cats", when: "today", who, openLink: noted, back: noted }, { moved });
  for (const ms of [0, 5000, 60_000, 303_000, 3_600_000, 3_900_000, null])
    for (const steps of [1, 4]) add(`work ${ms} ${steps}`, "WorkLine.svelte", { work: { at: 0, ms, steps, hides: [] }, open: steps === 1, turn: noted });
  return pages;
}
