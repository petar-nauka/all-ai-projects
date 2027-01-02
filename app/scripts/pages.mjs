// The parts of the window drawn without a window, for `words.test.mjs`: each with made-up things to show, so
// that every sentence of lib/words.ts stands on one of them. In the place of the room, of the look and of the
// panels stand ones that only give what they are told; a panel draws its own words in its own tests.
import { join } from "node:path";
import { openPages as open } from "../../panels/overview/scripts/pages.mjs";
import { language } from "../../words/both.ts";

const nothing = "export default () => {};";
const none = (...names) => names.map((name) => `export const ${name} = () => {};`).join("\n");
const files = {
  "": {
    "./room.svelte": `export const HALF = 480, FRONT_LINE = ".x";
      export const room = new Proxy({}, { get: (_, name) => globalThis.deskGiven.room?.[name] });`,
    "./look.svelte": `export const look = { theme: "dark", colours: "islands", terminals: "follow", forms: "plain" }, sizes = { between: 7 };
      ${none("chooseLook", "colourNumber", "firstLetter")}`,
    "./marks": `export const markWords = () => "", ownWord = () => ({ own: "over", rests: true }); ${none("endOf", "doesNow", "waitingSince")}`,
    "./messages/messages.svelte": "export const messages = { held: new Map(), isUntouched: () => true };",
    "./messages/hours.svelte": "export const hours = { waits: [] };",
    "./missed.svelte": "export const missed = { lines: new Map(), last: new Map(), come() {}, did() {}, leave() {}, touched() {}, drop() {} };",
    "./ideas.svelte": none("openIdeasFile"),
    "./board/boards.svelte": "export const boards = { waits: () => 2 };",
    "./board/BoardPlace.svelte": nothing,
    "./messages/messages.svelte": "export const messages = { ready: [], way: () => ({ how: 'send' }) };",
    "./opinions/opinions.svelte": "export const opinions = { views: new Map(), asking: {}, now() {}, why() {}, begin() {}, compare() {}, stop() {}, models() {}, price() {} };",
    "./tables": `${none("keepTablePage", "standOf", "TablePanel", "tablesReady")} export const tablePage = {}, typedAtTables = async () => true;`,
    "../../../panels/tasks/src/tasks.svelte": `export const tasks = { get rows() { return new Map((globalThis.deskGiven.tasks ?? []).map((one, i) => [i, one])); } };
      ${none("begin", "placeOf", "showAnswer", "showProposal", "showTask")}`,
    "../../../panels/tasks/src/TasksPanel.svelte": nothing,
    "../../../panels/tasks/src/bridge": "export const unapproved = async () => ({}), saved = async () => {};",
    "../../../panels/changes/src": none("ChangesPanel"),
    "../../../panels/files/src": `${none("Editor", "FileTree")} export class ProjectFiles {}`,
    "../../../panels/files/src/QuickOpen.svelte": nothing,
    "../../../panels/projects/src": "export const ProjectsPanel = (to, { above }) => above?.(to);",
    "../../../panels/keys/src/force.svelte": "export const inForce = { keys: { title: (_, words) => `${words} (Ctrl+D)` }, find() {} };",
    "../../../panels/claude/src/bridge": none("stop", "end"),
    "../../../panels/codex/src/bridge": none("stop", "end"),
    "../../../panels/opencode/src/bridge": none("stop", "end"),
    "desk-overview-panel": none("ProjectNumbers", "WaitingSessions", "SessionMark"),
    "desk-terminal-panel": `${none("TerminalPanel", "lastLines")} export const terminalAt = () => globalThis.deskGiven.terminal;`,
    "desk-claude-panel": none("watchConversations"),
    "desk-codex-panel": none("watchConversations"),
    "desk-opencode-panel": none("watchConversations"),
    "./SessionView.svelte": "export default (to, { fold }) => fold?.(to);",
    "./SessionTabs.svelte": "export default (to, { end }) => end?.(to);",
    "./LimitsField.svelte": nothing,
  },
};
/** What a press or an answer would have put there. */
const said = (name, type = "", first = "") => [`let ${name} = $state${type}(${first})`, `let ${name} = $state${type}("${name}" in globalThis.deskGiven ? globalThis.deskGiven.${name} : ${first || "undefined"})`];
const starts = {
  "EarlyText.svelte": [said("seen", "", "false"), said("late", "", "false"), said("copied", "<boolean>")],
  "FilesPlace.svelte": [said("drafts", "<number | null>", "0")],
  "PlainView.svelte": [said("problem", "", '""')],
  "MissedLine.svelte": [said("open", '<Kind | "waits" | null>', "null")],
  "LookFields.svelte": [said("problem", "", '""')],
  "KeepTexts.svelte": [said("asking", "", "false")],
  "Together.svelte": [said("at", ".raw<{ right: number; top: number } | null>", "null")],
  "QuickChoice.svelte": [said("typed", "", '""')],
  "ToTasks.svelte": [said("marked", "", '""'), said("problem", "", '""'), said("missing", '<"all" | "end">')],
};
export function openPages() {
  Object.defineProperty(globalThis, "localStorage", { configurable: true, value: { getItem: () => (globalThis.deskGiven.noted ? "yes" : null) } });
  return open(join(import.meta.dirname, ".."), { files, starts });
}

const alive = { stage: "alive", left: 0, canEnd: true, running: true };
const ended = (code = 3, more = {}) => ({ stage: "ended", code, left: 0, canStart: true, ...more });
const session = (id, more = {}) => ({ id, name: `s-${id}`, program: "Claude Code", profile: "p", way: "terminal", closed: false, lead: false, ...more });
const project = (more = {}) => ({
  id: 1, name: "Shop", folder: "C:\\Trial\\Shop", group: "", profile: "p", sessions: [session(1), session(2)], used: [], chosen: 1, panels: { widths: [1, 2, 2], folded: [false, false, false] }, ...more,
});
const docs = (all, front = all[0]) => ({ files: { docs: { all, front } }, lost: [] });
const doc = (name, more = {}) => ({ name, path: name, as: "text", ...more });
const plain = { place: "plain-1", project: 1, number: 1, name: "t-1", rests: false };
const tabOf = (s) => ({ place: `session-${s.id}`, name: s.name, session: s });
const talking = (program) => ({ project: project(), session: session(1, { program }), talk: null });

/** The window round one project, as far as these parts ask it. */
const room = (more = {}) => ({
  tabs: [], open: [], groups: [""], projects: [], plain: [], toEnd: [], keepTexts: true, edge: { width: 200, shown: true, folded: [], waiting: false }, programs: 2, placeWidth: 700, two: 967,
  files: new Map(), filesProblem: new Map(), beside: new Map(), missing: new Set(), inSession: new Set(), talks: new Map(), live: new Set(), work: {},
  round: () => 1, noTasks: () => "", tabOf: () => "session-1", tabsOf: (of) => of.sessions.map(tabOf), halvesOf: () => undefined, seesTwo: () => false, seesBeside: () => false, inHalves: () => false,
  partOf: () => 500, allowsAll: () => false, takeKeyboard: () => false, takesText: () => true, profileLabel: () => "Claude · Work", inGroup: () => [], liveIn: () => 0, ...more,
});

export async function pagesOf(pages) {
  // The one of the project 7 has begun to write its request.
  (await pages.load("lib/tasks.ts")).requests.set(7, "a");
  const one = (name, file, props, given = {}) => [name, `lib/${file}.svelte`, props, Object.defineProperties({ room: room() }, Object.getOwnPropertyDescriptors(given))];
  const folded = (...which) => ({ widths: [1, 2, 2], folded: [0, 1, 2].map((i) => which.includes(i)) });
  const inProject = (name, more, given = {}) => one(name, "ProjectView", { project: project(given) }, { room: room(more) });
  const records = { waiting: { as: "waiting" }, failed: { as: "failed" }, view: { as: "view" }, saving: { saving: true }, changed: { news: "changed" }, gone: { news: "gone" }, unsaved: { unsaved: true }, saved: {} };
  const early = (name, terminal, given = {}, starts = false) => one(`early ${name}`, "EarlyText", { place: "a", program: "Codex", terminal, starts }, { seen: true, ...given });
  const buttons = (name, terminal, more = {}) => one(`buttons ${name}`, "ProcessButtons", { terminal, works: true, ...more });
  const two = { halvesOf: () => ({ left: "session-1", right: "session-2" }) };
  const narrow = (name, beside, ...away) =>
    one(`narrow ${name}`, "SessionPlace", { project: project({ panels: folded(...away) }), fold: () => {} }, { room: room({ ...two, edgeSeen: true, beside: new Map(beside && [[1, beside]]), files: new Map(name === "editor" ? [[1, docs([doc("a.md")])]] : []) }) });
  const take = (name, given, more = {}, s = session(1, { lead: true })) => one(`take ${name}`, "ToTasks", { project: project(), session: s }, { room: room(more), tasks: [{ session: 2, group: "works", number: 5, name: "sort" }], ...given });
  const asks = (name, lead, given) => one(`tasks ${name}`, "TasksPlace", { project: project({ id: given?.id ?? 1, sessions: [session(1, { lead: true, ...lead })] }) }, given);
  const quiet = { server: { stage: "alive" }, turn: null, waiting: 0 };
  const turn = (how, session) => ({ at: Date.now(), session, project: 1, how });
  const missed = (name, line, waits = [], open) =>
    one(`missed ${name}`, "MissedLine", { line: { since: 0, to: 1, turns: [], whole: true, done: [], failed: [], checks: [], ...line }, waits, nameOf: (id) => (id === 9 ? null : `s-${id}`), last: line.done && { name: "s-1", go() {} }, toSession() {}, toTasks() {}, toFiles() {}, drop() {} }, { open });
  return [
    missed("one of each", { turns: [turn("done", 1), turn("failed", 1), turn("broken", 1)], done: [1], failed: [2], checks: [{ task: 2, session: 1, at: 1 }], files: { files: 1, more: false, commits: 1 } }, [{ session: 1, since: 5 }], "waits"),
    missed("some of each", { whole: false, turns: ["done", "failed", "broken"].flatMap((how) => [turn(how, 1), turn(how, 1), turn(how, 9)]), done: [1, 3], failed: [2, 4], checks: [2, 4].map((task) => ({ task, session: 1, at: 1 })), files: { files: 7, more: true, commits: 2 } }, [1, 2].map((session) => ({ session, since: 5 })), "turns"),
    missed("without a record", { whole: false, done: [1] }),
    early("waits", { stage: "starting" }),
    early("late", { stage: "alive", focus() {} }, { late: true }, true),
    early("copied", { stage: "starting" }, { copied: true }),
    early("not copied", { stage: "starting" }, { copied: false }),
    ...[["one", ["a.md"]], ["many", ["a.md", "b.md"]]].map(([name, all]) =>
      one(`lost ${name}`, "EditorPlace", { opened: { ...docs([]), lost: all.map((path) => ({ path, problem: "x" })) }, recipients: [], send() {} }),
    ),
    ...[["not known", null], ["some", 2]].map(([name, drafts]) => one(`files ${name}`, "FilesPlace", { project: 1, sessions: [], give() {} }, { drafts, room: room({ filesProblem: new Map([[1, "x"]]) }) })),
    one("the left edge", "LeftEdge", {}),
    ...[["with a copy", { copy: "D:\\copy" }], ["without one", { copy: null }]].map(([name, more]) => one(`older ${name}`, "OlderProgram", { older: { made: null, program: "D:\\a", ...more } })),
    one("plain, before the first", "PlainView", { project: project(), one: plain, fold: () => {} }, { terminal: alive }),
    one("plain, at rest", "PlainView", { project: project(), one: { ...plain, rests: true }, fold: () => {} }, { terminal: alive, noted: true }),
    buttons("alive", alive),
    buttons("one left", ended(3, { left: 1 })),
    buttons("some left", ended(3, { left: 4, startFailed: true }), { fresh() {} }),
    one("processes", "Processes", {}, { room: room({ toEnd: [talking("Claude Code"), talking("Codex")] }) }),
    one("the client", "ProgramChoice", { now: "codex", disabled: false, change() {} }),
    one("the look", "LookChoice", {}, { problem: "x" }),
    one("the look, no texts", "KeepTexts", {}, { room: room({ keepTexts: false }) }),
    one("the texts are kept", "KeepTexts", {}, { room: room({ keepTexts: true }) }),
    one("together", "Together", { seen: "table", choose() {} }, { at: { right: 9, top: 9 } }),
    one("the look, asks", "KeepTexts", {}, { asking: true, room: room({ toEnd: [talking("Codex")] }) }),
    ...Object.entries(records).map(([name, more]) => inProject(`project, file ${name}`, { files: new Map([[1, docs([doc("a.md", more)])]]), tabOf: () => "plain-1", missing: new Set([1]) })),
    ...["tasks", "changes", "table"].map((what) => inProject(`project, ${what}`, { beside: new Map([[1, what]]), files: new Map([[1, docs([doc("a.md")])]]) })),
    inProject("project, folded", { files: new Map([[1, docs([doc("a.md")])]]) }, { panels: folded(0, 1) }),
    one("quick, all", "QuickChoice", { close() {} }, { room: room({ inGroup: () => [project()] }) }),
    one("quick, none", "QuickChoice", { close() {} }),
    one("quick, no such", "QuickChoice", { close() {} }, { typed: "zzz", room: room({ inGroup: () => [project()] }) }),
    one("quick, places", "QuickChoice", { close() {} }, { get typed() { return language() === "en" ? "in the project" : "в проекта"; }, room: room({ inGroup: () => [], open: [project()] }) }),
    ...[true, false].map((ok) => one(`the check ${ok}`, "Result", { label: "x", answer: { profileId: "p", outcome: { ok, checks: [{ what: "moon", expected: "a", seen: "", ok }] } } })),
    ...["left", "right"].flatMap((side) => [[0, 0], [1, 0], [3, 1], [3, 2]].map(([hidden, waits]) => one(`the row ${side} ${hidden} ${waits}`, "RowEnd", { side, hidden, waits, press() {} }))),
    narrow("tasks", "tasks"),
    narrow("changes", "changes"),
    narrow("editor"),
    narrow("files"),
    narrow("edge", undefined, 0),
    one("two sessions", "SessionPlace", { project: project(), fold: () => {} }, { room: room({ ...two, seesTwo: () => true }) }),
    ...[["none", []], ["all closed", [session(1, { closed: true })]], ["none chosen", [session(1)]]].map(([name, sessions]) =>
      one(`sessions, ${name}`, "SessionPlace", { project: project({ sessions }), fold: () => {} }, { room: room({ tabOf: () => "x" }) }),
    ),
    asks("lead closed", { closed: true }),
    asks("lead", {}),
    asks("the request", {}, { id: 7 }),
    take("nothing marked", {}),
    take("marked", { marked: "x" }),
    take("an answer", {}, { talks: new Map([[1, quiet]]) }),
    take("still writes", {}, { talks: new Map([[1, { ...quiet, turn: "1" }]]) }),
    take("a task", {}, {}, session(2)),
    take("no proposal", { missing: "all" }),
    take("no end", { missing: "end" }),
  ];
}
