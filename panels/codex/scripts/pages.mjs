// The pages of the panel drawn without a window, for `words.test.mjs`: each with made-up things to
// show, so that every sentence of the panel stands on one of them. The frame that every conversation
// has is not drawn, only what this panel puts in it.
import { join } from "node:path";
import { openPages as open } from "../../overview/scripts/pages.mjs";

const FRAME = join(import.meta.dirname, "Frame.svelte");
/** The conversation and the list that are given to a page, and what a press would choose there. */
const given = {
  files: {
    "": { "desk-talk/Panel.svelte": FRAME, "desk-talk/Said.svelte": FRAME },
    "CodexPanel.svelte": { "./talk.svelte": "export class CodexTalk { constructor() { return globalThis.deskGiven.talk; } }" },
    "PastList.svelte": { "./pasts.svelte": 'export { pastAt } from "/src/pasts.svelte.ts"; export class Pasts { constructor() { return globalThis.deskGiven.pasts; } }' },
  },
  starts: {
    "ReviewMenu.svelte": [["$state<What | null>(null)", "$state<What | null>(globalThis.deskGiven?.picked ?? null)"], ['find = $state("")', 'find = $state(globalThis.deskGiven?.find ?? "")']],
    "Menus.svelte": [['find = $state("")', 'find = $state(globalThis.deskGiven?.find ?? "")']],
    "PastList.svelte": [['$state<"names" | "said">("names")', '$state<"names" | "said">(globalThis.deskGiven?.way ?? "names")']],
  },
};
export const openPages = () => open(join(import.meta.dirname, ".."), given);

const AT = Date.UTC(2026, 11, 27, 12) / 1000;
const alive = { stage: "alive" };
const ended = (more = {}) => ({ stage: "ended", code: 3, asked: false, lastWords: "", ...more });
const talkingTo = { id: "c-1", folder: "C:\\Trial\\Shop", model: "gpt-6-codex", effort: "turbo", reviewer: "person", approvals: "on-request", sandboxAsked: "readOnly", sandbox: { type: "readOnly" } };
const top = (more = {}) => ({
  server: alive, turn: null, rests: null, earlier: null, unread: null, unkept: null, missing: false, version: "0.180.0", problem: null,
  account: { kind: "chatgpt", email: "a@example.com", plan: "pro", workspace: null }, hold: null, waitsForAccount: false, conversation: talkingTo,
  state: "idle", waiting: 0, unknown: {}, choice: { model: null, effort: null }, fill: null, gone: null, limits: null, last: null, why: null, compacts: false, reviews: null, ...more,
});
const window = (usedPercent, minutes, resetsAt = AT + 9000) => ({ usedPercent, minutes, resetsAt, at: AT });
const limit = (more = {}) => ({ id: "codex", name: null, primary: null, secondary: null, own: null, credits: null, reached: null, spendingReached: null, ...more });
const own = (unit) => ({ used: "9", limit: "10", unit, remainingPercent: 90, resetsAt: AT, at: AT });

/** What a project has set for Codex, with something of every kind. */
export function much() {
  const some = (...first) => ({ all: first.length, first });
  return {
    folders: ["C:\\Trial\\Shop\\.codex"],
    servers: { all: 60, first: ["files: npx -y made-up", "\u202eweb: https://example.com/mcp"] },
    commands: some("SessionStart: start.cmd"),
    allowed: some("files: default_tools_approval_mode = approve", "<img src=x>"),
    variables: some("SHOP_TOKEN"),
    settings: some("model"),
    files: some("C:\\Trial\\Shop\\.codex\\notes.md"),
    unread: some("C:\\Trial\\Shop\\.codex\\hooks.json"),
  };
}

/** How each conversation stands, by a name for the message of a test. */
const TOPS = {
  idle: top(),
  missing: top({ missing: true, server: ended() }),
  fresh: top({ rests: "new", version: null, server: ended(), conversation: null, account: null }),
  listed: top({ rests: "returns", server: ended(), earlier: { at: 1, listed: true } }),
  brought: top({ rests: "returns", server: ended(), earlier: { at: 1, listed: false, brought: true } }),
  kept: top({ rests: "returns", server: ended(), earlier: { at: 1, listed: false } }),
  before: top({ rests: "returns", server: ended(), earlier: { at: Date.now() + 1e9, listed: false } }),
  endedHere: top({ server: ended({ asked: true }) }),
  endedItself: top({ server: ended({ lastWords: "bye" }) }),
  endedSomehow: top({ server: ended({ code: null }) }),
  failedToStart: top({ server: { stage: "failed" }, version: null }),
  starting: top({ server: { stage: "starting" }, version: null, state: null }),
  stops: top({ turn: "stops", state: "works" }),
  works: top({ turn: "works", state: "waitsForApproval", reviews: { what: "changes" } }),
  worksOnly: top({ turn: "works", state: "waitsForAnswer", compacts: true }),
  asked: top({ turn: "asked", state: "error" }),
  waitsForAccount: top({ waitsForAccount: true, state: "notLoaded" }),
  opening: top({ state: null, account: null, limits: null }),
  error: top({ state: "error" }),
  lost: top({ last: "failed", why: "rate_limit" }),
  lostUnknown: top({ last: "lost", why: "moon" }),
  ...Object.fromEntries(["authentication_failed", "no_connection", "server_error", "invalid_request", "model_not_found", "too_long", "no_answer", "server_ended"].map((why) => [why, top({ last: "failed", why })])),
  version: top({ problem: { kind: "version", found: "0.200.0", checked: ["0.180.0", "0.181.0"], differs: false } }),
  versionDiffers: top({ problem: { kind: "version", found: "0.200.0", checked: ["0.180"], differs: true } }),
  untried: top({ server: { stage: "failed" }, version: null, state: null, problem: { kind: "untried", found: "0.181.0" } }),
  untriedOpen: top({ version: "0.181.0", untried: true }),
  versionUnknown: top({ problem: { kind: "version", found: null, checked: ["0.180.0"], differs: false } }),
  login: top({ problem: { kind: "login" }, account: { kind: "nobody" } }),
  reviewer: top({ problem: { kind: "reviewer" } }),
  notReturned: top({ problem: { kind: "return", why: "gone" } }),
  cannotGoOn: top({ problem: { kind: "return", why: "gone" }, earlier: { at: 1, listed: false } }),
  otherProblem: top({ problem: { kind: "other", why: "moon" } }),
  accountChecked: top({ hold: "accountChecked", account: { kind: "apiKey" } }),
  accountChanged: top({ hold: "accountChanged", account: { kind: "chatgpt", email: null, plan: null, workspace: "Shop" } }),
  accountLost: top({ hold: "accountChanged", account: null }),
  accountGone: top({ hold: "accountChanged", account: { kind: "nobody" } }),
  accountUnknown: top({ hold: "accountUnknown", account: { kind: "other", name: "Bedrock" } }),
  trust: top({ server: { stage: "starting" }, version: null, state: null, waiting: 1, asksTrust: { folder: "C:\\Trial\\Shop", again: false, inside: much() } }),
  trustAgain: top({ server: { stage: "starting" }, version: null, state: null, waiting: 1, asksTrust: { folder: "C:\\Trial\\Shop", again: true, inside: { ...much(), unread: { all: 0, first: [] } } } }),
  trustAbove: top({ server: { stage: "starting" }, version: null, state: null, waiting: 1, asksTrust: { folder: "C:\\Trial\\Shop\\app", again: false, inside: much() } }),
  usesProject: top({ usesProject: true }),
  leavesProject: top({ usesProject: false }),
  codexDecides: top({ approves: "codex", conversation: { ...talkingTo, reviewer: "codex" } }),
  codexUntilTheEnd: top({ approves: "codex", afterTurn: true, decides: true, turn: "works", state: "works", conversation: { ...talkingTo, reviewer: "codex" } }),
  everything: top({ approves: "all", conversation: { ...talkingTo, approvals: "never", sandbox: { type: "dangerFullAccess" } } }),
  everythingWorks: top({ approves: "all", turn: "works", state: "works" }),
  becomesAll: top({ askedApproves: "all" }),
  forbidden: top({ problem: { kind: "notTaken", wanted: "all", why: "not allowed", got: null } }),
  replaced: top({ problem: { kind: "notTaken", wanted: "codex", why: null, got: { reviewer: "person", approvals: "on-request", sandbox: "readOnly" } } }),
  tooWide: top({ problem: { kind: "notTaken", wanted: "person", why: null, got: { reviewer: "codex", approvals: { granular: {} }, sandbox: "dangerFullAccess" } } }),
  notYours: top({ hold: "reviewer", conversation: { ...talkingTo, reviewer: "codex", sandboxAsked: "workspaceWrite", sandbox: { type: "dangerFullAccess" } } }),
  external: top({ conversation: { ...talkingTo, sandboxAsked: "externalSandbox", sandbox: {} } }),
  writes: top({ conversation: { ...talkingTo, sandboxAsked: "dangerFullAccess", sandbox: { type: "workspaceWrite" } }, unknown: { "moon/rose": 3 } }),
  modelGone: top({ gone: { model: "gpt-5", effort: null, now: { model: "gpt-6-codex", effort: null } } }),
  effortGone: top({ gone: { model: "gpt-6", effort: "turbo", now: { model: "gpt-6-codex", effort: null } } }),
  noLimit: top({ limits: { all: [], none: true, why: null } }),
  limitNotSaid: top({ limits: { all: [], none: false, why: "late" } }),
  oneLimit: top({ limits: { all: [limit({ primary: window(37, 300), secondary: window(12, 10_080) })], none: false, why: null } }),
  spans: top({ limits: { all: [[1, 60], [30, 1440], [4320, null]].map(([a, b], at) => limit({ id: `l${at}`, name: at ? `Mini ${at}` : null, primary: window(80, a), secondary: window(1, b, null) })), none: false, why: "late" } }),
  reached: top({ limits: { all: [limit({ primary: window(100, 300), credits: { has: true, unlimited: false, balance: null } }), limit({ id: "b", credits: { has: false, unlimited: false, balance: null } }), limit({ id: "c", credits: { has: true, unlimited: true, balance: null } }), limit({ id: "d", credits: { has: true, unlimited: false, balance: "7" } })], none: false, why: null } }),
  spent: top({ limits: { all: [limit({ own: own("credit") }), limit({ id: "e", name: "Mini", own: { ...own("usd"), remainingPercent: 10 } })], none: false, why: null } }),
};

const place = (is, path = "src/a.ts") => ({ is, path, whole: `C:\\Trial\\${path}` });
const finding = (more = {}) => ({ kind: "finding", title: "A sum", grave: 0, place: place("inside"), from: 3, to: 3, body: "It is wrong.", ...more });
const found = (form, parts = [], words = "") => ({ kind: "findings", form, words, parts });
const REVIEWED = [{ what: "changes" }, { what: "commit", short: "abc1234", title: "First" }, { what: "commit", short: "abc1234", title: "" }, { what: "branch", name: "main" }, { what: "other", words: "the moon" }];
const ENTRIES = [
  ...REVIEWED.map((of) => ({ kind: "review", of, sent: { how: "sent" } })),
  { kind: "selfReview" },
  ...["command", "input", "files", "network", "tool", "permissions", "moon"].map((what) => ({ kind: "selfReview", decided: { what, about: "del a.txt", how: "approved", why: null } })),
  ...["denied", "timedOut", "aborted"].map((how) => ({ kind: "selfReview", decided: { what: "command", about: "del a.txt", how, why: "Too much" } })),
  found("list", [finding()]),
  found("list", [finding({ grave: 1, to: 9 }), finding({ grave: 2, place: place("outside") }), finding({ grave: 3, place: place("missing") }), finding({ grave: null }), finding({ grave: 7 }), { kind: "text", text: "More" }]),
  found("list", [finding(), { kind: "text", text: "More" }]),
  found("list", [finding(), finding()]),
  ...["nothing", "unread", "earlier", "words", "silent"].map((form) => found(form)),
];

const OFFERS = [
  { model: "gpt-6-codex", name: "GPT-6 Codex", description: "Quick", isDefault: true, efforts: [["turbo", "Fast"], ["calm", "Slow"]], defaultEffort: "calm", pictures: false },
  { model: "gpt-6", name: "GPT-6", description: "Large", isDefault: false, efforts: [], defaultEffort: "", pictures: false },
  { model: "gpt-6-mini", name: "GPT-6 mini", description: "Small", isDefault: true, efforts: [], defaultEffort: "", pictures: true },
];
const commit = (sha, title) => ({ sha, short: sha.slice(0, 7), title, at: AT });
const git = (more = {}) => ({ repository: { state: "here", top: null, branch: "main", changed: 2, new: 1, commits: [commit("abc12345", "First"), commit("def12345", "")], branches: [{ name: "a", own: 0 }], more: false, ...more }, reads: true });
const none = { why: "late" };
/** What else a conversation holds: the lists of Codex and what Git says. */
const LISTS = {
  nothing: {},
  asked: { models: "asked", skills: "asked", reviewable: "asked" },
  refused: { models: none, skills: none, reviewable: none },
  empty: { models: { all: [] }, skills: { all: [] }, reviewable: { repository: { state: "none" }, reads: true } },
  whole: { models: { all: OFFERS }, offer: OFFERS[0], skills: { all: [{ name: "tidy", description: "Tidies", scope: "repo" }, { name: "plan", description: "Plans", scope: "user" }] }, reviewable: git() },
  noGit: { reviewable: { repository: { state: "noGit" }, reads: null } },
  unclear: { reviewable: { repository: { state: "unclear", why: "odd" }, reads: null } },
  clean: { reviewable: git({ changed: 0, new: 0, commits: [], branches: [] }) },
  above: { reviewable: { ...git({ top: "C:\\Trial", branch: null }), reads: false } },
  committed: { reviewable: { ...git({ changed: 0, new: 0 }), reads: null } },
};
const talkOf = (top, lists = {}, more = {}) => ({
  top, who: top.approves ?? "person", byPerson: !top.approves && !top.afterTurn, entries: [], waiting: [], next: { model: "gpt-6-codex", effort: "turbo" }, ready: true, models: null, skills: null, reviewable: null, offer: undefined, ...lists, ...more,
});
const noted = () => {};
const menuOf = (is) => ({ is, most: 600, open: noted, close: noted, pick: noted });

/** What only the common part says in its own words. */
const COMMON = {
  thinks: top({ fill: { used: 1000, whole: 4000 }, gone: { model: "gpt-6", effort: "high", now: { model: "gpt-6-codex", effort: "low" } }, conversation: { ...talkingTo, effort: "high" } }),
};

const past = (more = {}) => ({ id: "c-9", words: "First words", named: true, at: AT, model: "gpt-6", from: null, copy: false, elsewhere: false, ...more });
const NOW = Date.now() / 1000;
const EARLIER = [
  past({ id: "c-1", at: NOW, from: "terminal" }), past({ id: "c-2", at: NOW - 86_400, from: "exec" }), past({ id: "c-3", from: "codex", copy: true }),
  past({ id: "c-4", words: "", at: AT - 3 * 31_536_000, elsewhere: true, model: null }),
];
/** The list of the earlier ones after Codex has given this part. */
async function pastsOf({ load }, part, more = {}) {
  const { Pasts } = await load("pasts.svelte.ts");
  const before = globalThis.window;
  globalThis.window = { __TAURI_INTERNALS__: { invoke: async () => ({ all: EARLIER, next: null, strays: 0, unread: 0, ...part }) } };
  try {
    const pasts = new Pasts("past");
    if (part) await pasts.read();
    return Object.assign(pasts, more);
  } finally {
    globalThis.window = before;
  }
}
const question = (more) => ({ row: { id: "c-2", words: "First words", about: [], at: AT }, turn: false, waiting: 0, brought: false, ...more });
/** What Codex gave, what stands there beside it, and the conversation behind the list. */
const PASTS_AS = {
  asked: [null],
  given: [{ strays: 1, unread: 1 }],
  opens: [{ strays: 2, unread: 3, next: "2" }, { opens: "c-2" }],
  more: [{ next: "2" }, { asks: true }],
  older: [{ next: "2" }, { asks: true, find: "first" }],
  empty: [{ all: [] }],
  found: [{}, { find: "first" }],
  foundMore: [{ next: "2" }, { find: "first" }],
  noRow: [{}, { find: "moon" }],
  noRowAmong: [{ next: "2" }, { find: "moon" }],
  refused: [{}, { why: "late", refused: "no" }],
  works: [{}, { question: question({ turn: true, waiting: 2, brought: true }) }],
  waits: [{}, { question: question({ waiting: 1 }) }],
  stays: [{}, { question: question() }],
  said: [{}, {}, "said"],
  saidOpens: [{}, { opens: "c-2" }, "said"],
};

/** Each page as `[name, file, props, given]`: `given` is put in it before it is drawn. */
export async function pagesOf(all, { common = true } = {}) {
  const { conversationAt } = await all.load("above.svelte.ts");
  const pages = [];
  for (const [name, one] of Object.entries({ ...TOPS, ...(common ? COMMON : {}) }))
    for (const waiting of name === "works" ? [[], [{}]] : [[]]) {
      const talk = talkOf(one, LISTS.whole, { waiting, entries: name === "idle" ? ENTRIES : [] });
      pages.push([`panel, ${name}`, "CodexPanel.svelte", { program: "codex", place: `panel-${name}-${waiting.length}`, account: name === "accountUnknown" ? "Work" : "" }, { talk, pasts: await pastsOf(all, null) }]);
      const above = conversationAt(`head-${name}-${waiting.length}`);
      above.shows(talk);
      pages.push([`head, ${name}`, "Head.svelte", { top: one, above, waiting: waiting.length, line: true }]);
    }
  for (const [name, lists] of Object.entries(LISTS)) {
    const talk = talkOf(top({ account: name === "above" ? { kind: "apiKey" } : null, turn: name === "above" ? "works" : null, conversation: name === "above" ? null : talkingTo }), lists);
    for (const is of ["model", "effort", "more", "skills", "review", "compact"]) pages.push([`menu ${is}, ${name}`, "Menus.svelte", { menu: menuOf(is), talk, account: "Work" }]);
    pages.push([`choices, ${name}`, "Choices.svelte", { menu: menuOf(null), talk: { ...talk, next: { model: "gpt-6", effort: name === "nothing" ? "turbo" : null } } }]);
  }
  for (const name of ["idle", "asked", "codexDecides", "codexUntilTheEnd", "everything", "everythingWorks", "becomesAll"])
    for (const is of ["who", "all", "more"]) pages.push([`menu ${is}, ${name}`, "Menus.svelte", { menu: menuOf(is), talk: talkOf(TOPS[name], LISTS.whole), account: "Work" }]);
  const talk = talkOf(top(), { reviewable: git({ more: true, branches: [["a", 0], ["b", 2], ["c", null], ["d", 1], ["e", 1], ["f", 1], ["g", 1], ["h", 1], ["i", 1]].map(([name, own]) => ({ name, own })) }), skills: LISTS.whole.skills });
  const picks = [{ picked: "commit" }, { picked: "branch" }, { picked: "branch", find: "moon" }];
  for (const one of picks) pages.push([`review, ${JSON.stringify(one)}`, "ReviewMenu.svelte", { talk, account: "Work", low: true, close: noted }, one]);
  const uncommitted = talkOf(top(), { reviewable: git({ branches: [{ name: "a", own: 0 }], more: true }) });
  pages.push(["review, only uncommitted", "ReviewMenu.svelte", { talk: uncommitted, account: "Work", low: true, close: noted }, { picked: "branch" }]);
  pages.push(["review, no difference", "ReviewMenu.svelte", { talk: talkOf(top(), { reviewable: git({ changed: 0 }) }), account: "Work", low: true, close: noted }, { picked: "branch" }]);
  pages.push(["menu skills, none of that name", "Menus.svelte", { menu: menuOf("skills"), talk, account: "Work" }, { find: "moon" }]);
  for (const [name, [part, more, way]] of Object.entries(PASTS_AS))
    for (const stage of [alive, ended()])
      pages.push([`earlier ${name}, ${stage.stage}`, "PastList.svelte", { top: top({ server: stage }), place: "past", height: 400, own: noted, close: noted }, { pasts: await pastsOf(all, part, more), way }]);
  for (const [at, entry] of ENTRIES.entries()) pages.push([`entry ${at}`, "OwnEntry.svelte", { entry, link: noted, openFile: noted }]);
  return pages;
}
