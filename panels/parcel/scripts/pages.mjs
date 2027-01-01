// The pages of the panel drawn without a window, for `words.test.mjs`: each step with made-up things to show,
// so that every sentence of the panel stands on one of them.
import { join } from "node:path";
import { openPages as open } from "../../overview/scripts/pages.mjs";

/** Where a page begins with nothing, it begins with what is given to it. */
const begin = (file, names) => [file, names.map(([is, name, empty = ""]) => [`let ${name} = ${is}(${empty})`, `let ${name} = ${is}(globalThis.deskGiven?.${name.split(":")[0]} ?? ${empty || "undefined"})`])];
const starts = Object.fromEntries([
  begin("Bring.svelte", [["$state<Step>", "step", '"file"'], ["$state.raw<Checked>", "whole"], ["$state.raw<View>", "view"], ["$state.raw<(Take | null)[]>", "takes", "[]"], ["$state<string[]>", "accounts", "[]"], ["$state.raw<Finished>", "told"], ["$state", "late", "false"], ["$state.raw<Trouble>", "trouble"], ["$state", "earlier", "false"], ["$state.raw<Target>", "target", "null"], ["$state", "file", '""']]),
  begin("Save.svelte", [['$state<"counting" | "choose" | "saving" | "done">', "step", '"counting"'], ["$state.raw<Counted>", "there"], ["$state.raw<Fits>", "fits"], ["$state<Ticks>", "ticks", "{ files: true, git: true, keys: [], again: [], without: [], records: false }"], ["$state", "locks", "false"], ["$state", "first", '""'], ["$state", "problem", '""'], ["$state", "unread", "false"], ["$state.raw<Saved>", "saved"], ["$state", "folded", "false"]]),
  begin("NewLock.svelte", [["$state", "seen", "false"], ["$state", "news", '""'], ["$state", "made", "false"]]),
  begin("Resumed.svelte", [["$state.raw<Result>", "told"], ["$state", "busy", "true"], ["$state", "asks", "false"]]),
  ["work.svelte.ts", [["stops = $state(false)", "stops = $state(!!globalThis.deskGiven?.stops)"]]],
]);
export const openPages = () => open(join(import.meta.dirname, ".."), { starts });

const AT = new Date(2026, 11, 30, 2, 5).getTime();
const item = (path, many = 1) => ({ path, many, len: 1536 * many });
const WHY = ["madeAgain", "key", "login", "notChosen", "link", "name", "unread", "gitProgram", "gitPart", "gitNotWhole", "damaged"];
const leftOut = WHY.flatMap((why) => Array.from({ length: 9 }, (_, n) => ({ path: `${why}-${n}`, why })));
const counted = (more = {}) => ({ name: "Shop", folder: true, files: item("", 1200), git: item("", 3), again: [item("dist", 4)], keys: [item(".env")], heavy: [item("video", 2), item("big.zip")], kept: item(""), records: true, ...more });
const WITH = { files: true, git: true, keys: [], again: [], without: [], records: true };
const save = (name, given, props = {}) => [name, "Save.svelte", { project: 1, name: "Shop", close: () => {}, ...props }, given];

const whole = (more = {}) => ({ name: "Shop", computer: "LAPTOP", at: AT, sessions: 3, files: 1200, records: 0, len: 2_469_606_195, hasFiles: true, newer: true, madeHere: false, leftOut, known: null, alike: null, ...more });
const line = (more = {}) => ({ what: "file", name: "plan.md", since: "both", there: AT, here: AT, take: null, ways: ["here", "there", "both"], ...more });
const LINES = [
  line(),
  line({ name: "price.js", what: "draft" }),
  ...["file", "session"].flatMap((what) => [
    line({ what, since: "newerThere", here: null, ways: ["here", "there"] }),
    line({ what, since: "goneThere", there: null, ways: ["here", "there"] }),
    line({ what, since: "newerHere", there: null, ways: ["here", "there"] }),
    line({ what, since: "goneHere", here: null, ways: ["here", "there"] }),
  ]),
  line({ what: "git", name: ".git", here: 0 }),
];
const SHOP = { number: 1, name: "Shop" };
const common = (more = {}) => ({ known: false, same: 4, there: 1200, here: 6, history: true, other: true, ...more });
const accounts = [{ program: "Claude Code", name: "Work", paid: false, choices: [{ id: "a", name: "Mine" }] }, { program: "Claude Code", name: "Other", paid: true, choices: [] }];
const view = (more = {}) => ({ project: SHOP, folder: "C:\\Trial\\Shop", files: 2, sessions: 1, differences: LINES, common: common(), strangers: false, accounts, keepsTexts: true, ...more });
const finished = (more = {}) => ({ kind: "finished", project: 1, name: "Shop", files: 2, sessions: 1, histories: 1, drafts: 1, removed: 1, replaced: "replaced.zip", texts: "texts.zip", stayed: ["plan.md"], records: 0, without: [], ...more });
const bring = (name, given, props = {}) => [name, "Bring.svelte", { came: () => {}, open: () => {}, close: () => {}, ...props }, { file: "Shop.desk", ...given }];
const choices = (name, more, given = {}) => bring(name, { step: "choices", whole: whole(), view: view(more), takes: LINES.map((_, n) => (n % 2 ? "there" : null)), accounts: ["", ""], ...given });
const resumed = (name, told, given = {}) => [name, "Resumed.svelte", { ready: () => {} }, { told, busy: false, ...given }];
const trouble = (kind, project = null) => ({ kind, words: "x", project });

export const PAGES = [
  save("counting", {}),
  save("counting failed", { problem: "x" }),
  save("what goes in", { step: "choose", there: counted(), fits: { most: 1536, records: null } }),
  save("with the records of Claude Code", { step: "choose", there: counted(), ticks: WITH, locks: true, first: "x", fits: { most: 1536, records: item("", 2) } }),
  save("with no record found", { step: "choose", there: counted(), ticks: WITH, fits: { most: 1536, records: item("", 0) } }),
  save("with a password", { step: "choose", there: counted(), locks: true, first: "x", made: true }),
  save("with a password that is seen", { step: "choose", there: counted(), locks: true, first: "x", seen: true }),
  save("no folder, and something was not read", { step: "choose", there: counted({ folder: false }), unread: true }),
  save("saving", { step: "saving" }),
  save("saving stops", { step: "saving", stops: true }),
  save("saved", { step: "done", locks: true, saved: { name: "Shop.desk", folder: "D:\\", len: 1536, leftOut, noRecord: ["Review"] } }),
  save("saving in one line", { step: "saving", folded: true }),
  save("saved in one line", { step: "done", folded: true }),
  bring("choose a file", { file: "", earlier: true }),
  bring("choose a file to check", { file: "" }, { only: true }),
  bring("another file", {}),
  bring("checking", { step: "checking" }),
  bring("locked", { step: "locked" }),
  bring("checked only", { step: "checked", whole: whole() }, { only: true }),
  bring("a new project", { step: "checked", whole: whole() }),
  bring("a new project without files", { step: "checked", whole: whole({ hasFiles: false, sessions: 1 }) }),
  bring("one of the list", { step: "checked", whole: whole({ known: SHOP }) }),
  bring("one like it", { step: "checked", whole: whole({ alike: SHOP }) }),
  bring("the folder is of another", { step: "checked", whole: whole(), trouble: trouble("taken", SHOP) }),
  bring("the folder is lost", { step: "checked", whole: whole(), trouble: trouble("noFolder"), target: { number: 1, restore: false } }),
  bring("comparing", { step: "comparing" }),
  choices("differences", {}),
  choices("one thing left", { differences: LINES.slice(0, 1), common: common({ same: 0, history: false }) }, { takes: [null] }),
  choices("strangers", { strangers: true, common: common({ same: 0 }) }),
  choices("strangers with one file", { strangers: true, common: common({ same: 1 }) }),
  choices("strangers with a few", { strangers: true }),
  choices("strangers, no files here", { strangers: true, common: common({ here: 0 }) }),
  choices("strangers, no files there", { strangers: true, common: common({ there: 0 }) }),
  choices("no differences", { differences: [] }),
  choices("into a new folder", { project: null, differences: [], common: null }),
  choices("no texts are kept", { keepsTexts: false }),
  choices("with one record", {}, { whole: whole({ records: 1 }) }),
  choices("with records", {}, { whole: whole({ records: 3 }) }),
  choices("an earlier one waits", {}, { trouble: trouble("unfinished") }),
  bring("importing", { step: "bringing" }),
  bring("imported", { step: "done", late: true, view: view(), takes: LINES.map((one) => one.ways.at(-1)), told: finished() }),
  bring("nothing came", { step: "done", told: finished({ files: 0, sessions: 0, histories: 0, drafts: 0, removed: 0, replaced: null, texts: null, stayed: [] }) }),
  bring("more came", { step: "done", told: finished({ histories: 2, drafts: 3, stayed: ["a", "b"] }) }),
  bring("a record came", { step: "done", told: finished({ records: 1 }) }),
  bring("records came", { step: "done", told: finished({ records: 2, without: ["Review", "Prices"] }) }),
  resumed("resuming", undefined, { busy: true }),
  resumed("undone", { kind: "undone", name: "Shop" }),
  resumed("finished", finished()),
  resumed("its folder is away", { kind: "away", name: "Shop", folder: "E:\\Shop" }),
  resumed("give it up?", { kind: "away", name: "Shop", folder: "E:\\Shop" }, { asks: true }),
];
