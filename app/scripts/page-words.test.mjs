// The tabs, the pages and the questions of the window in both languages, drawn without a window:
// node --test scripts/page-words.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { bothLanguages, inLanguage, openPages } from "../../panels/overview/scripts/pages.mjs";
import { faultsOf } from "../../words/faults.mjs";
import { L } from "../src/lib/accountWords.ts";
import { P } from "../src/lib/pageWords.ts";
import { Q } from "../src/lib/sessionWords.ts";

const CYRILLIC = /[Ѐ-ӿ]/;
const nothing = "export default () => {};";
const none = (...names) => names.map((name) => `export const ${name} = () => {};`).join("\n");
const slots = (...names) => `export default (to, given) => { ${names.map((name) => `given.${name}?.(to);`).join(" ")} };`;
const files = {
  "": {
    "./room.svelte": "export const room = new Proxy({}, { get: (_, name) => globalThis.deskGiven.room[name] });",
    "./look.svelte": `export const look = { theme: "dark", colours: "islands", forms: "plain" }, sizes = { between: 7 }; ${none("colourNumber", "firstLetter")}`,
    "./marks": none("markWords", "stateOf", "waitsForUser", "waitsInProject", "mayWork"),
    "./tables": `export const typedAtTables = async () => true;`,
    "./everyLimit.svelte": "export const allLimits = { all: null, now: 0, watch() {} };",
    "./messages/hours.svelte": "export const hours = { waits: [], all: new Map() };",
    "./messages/messages.svelte": "export const messages = { ready: [], open() {} };",
    "./messages/several.svelte": "export const several = { begin() {} };",
    "./messages/when": none("clock"),
    "./opinions/opinions.svelte": "export const opinions = { views: new Map(), asking: {}, now() {}, why() {}, begin() {}, compare() {} };",
    "./keys.svelte": `export const keptKeys = { broken: "x" };`,
    "./newer.svelte": "export const newer = {};",
    "./day.svelte": "export const day = {}, names = {}, dayTakers = [];",
    "./ideas.svelte": "export const ideas = {}, takers = []; export const openIdeasFile = () => {}, toTask = () => {};",
    "./board/boards.svelte": "export const boards = { waits: () => 2 };",
    "./board/BoardPlace.svelte": nothing,
    ...Object.fromEntries(["AllLimits", "costs/CostsPage", "versions/VersionsPage", "copies/CopiesPage", "copies/WorksIn", "NewerVersion", "NewerField", "LookFields", "KeepTexts", "OlderProgram", "FirstSteps", "messages/MessagesPage", "messages/SeveralLine", "ending/EndingPage", "ending/EndingLine", "start-day/StartPage", "start-day/StartLine", "messages/HourLine", "messages/MessageLine", "ToTasks", "OtherModelHeld", "PlaceCard", "RowEnd"].map((name) => [`./${name}.svelte`, nothing])),
    "./EarlyText.svelte": `export default (to, { starts }) => { if (starts) to.push("<i data-what=early></i>"); };`,
    "../../../panels/tasks/src/tasks.svelte": none("begin", "placeOf", "showAnswer", "showProposal", "showTask"),
    "../../../panels/tasks/src/bridge": "export const unapproved = async () => ({});",
    "../../../panels/tasks/src/TasksPanel.svelte": nothing,
    "../../../panels/keys/src/late": none("fromHere"),
    "../../../panels/keys/src/force.svelte": `export const inForce = { find() {}, keys: { shown: (id) => id.startsWith("sessions.") && id.length === 10 ? "Ctrl+" + id[9] : "Ctrl+D", aria() {}, title: (_, words) => words + " (Ctrl+D)" } };`,
    "../../../panels/keys/src": none("KeysPage"),
    "../../../panels/day/src": `export { W } from "/@fs/${join(import.meta.dirname, "../../panels/day/src/words.ts").replaceAll("\\", "/")}"; ${none("DayPage")}`,
    "../../../panels/ideas/src": `export { W } from "/@fs/${join(import.meta.dirname, "../../panels/ideas/src/words.ts").replaceAll("\\", "/")}"; ${none("IdeasPage")}`,
    "../../../panels/secrets/src": none("SecretsPage"),
    "../../../panels/secret-use/src": `export { H as helperWords } from "/@fs/${join(import.meta.dirname, "../../panels/secret-use/src/helperWords.ts").replaceAll("\\", "/")}"; ${none("SecretUsesPage", "HelperPage", "HelpersToday")} export const andWords = (names) => names.join(", "), readNote = async () => {}, secretUses = { now: { get questions() { return globalThis.deskGiven.questions ?? []; }, get notes() { return globalThis.deskGiven.notes ?? []; }, get running() { return globalThis.deskGiven.running ?? []; }, helpers: { waiting: [], get running() { return globalThis.deskGiven.helpers ?? []; } } } };`,
    "desk-overview-panel": `${none("ProjectNumbers", "SessionMark", "NoticesSwitch", "Diagnostic", "colourOf", "projectColour", "waitingInAll")} export const numbersOf = () => ({}), OverviewPanel = (to, { projects, actions }) => { projects?.(to); actions?.(to); };`,
    "desk-terminal-panel": `${none("TerminalPanel", "terminalAt")}`,
    "desk-claude-panel": `export const conversationAt = () => globalThis.deskGiven.above ?? {}; ${slots("first", "login").replace("export default", "export const ClaudePanel =")}`,
    "desk-codex-panel": `export const conversationAt = () => globalThis.deskGiven.above ?? {}; ${none("CodexPanel")}`,
    "desk-opencode-panel": `export const conversationAt = () => globalThis.deskGiven.above ?? {}; ${slots("first").replace("export default", "export const OpenCodePanel =")}`,
  },
};
/** What a press or an answer would have put there. */
const said = (name, first, type = "") => [`let ${name} = $state${type}(${first})`, `let ${name} = $state${type}("${name}" in globalThis.deskGiven ? globalThis.deskGiven.${name} : ${first})`];
const raw = (name, type) => said(name, "null", `.raw<${type} | null>`);
const starts = {
  "AccountCheck.svelte": [],
  "Accounts.svelte": [
    said("kept", "[]", ".raw<Account[]>"), said("doing", "null", '<{ what: Doing; id: string } | { what: "add" } | null>'), said("client", '"claude-code"', "<Client>"), said("service", '""'),
    raw("keys", "KeyName[]"), said("everywhere", "true"),
  ],
  "Closing.svelte": [raw("first", "{ cut: number; works: number; unsaved: number }"), raw("lacking", "Doc[]"), raw("proposals", "Project[]"), said("saving", "false")],
  "Diagnostics.svelte": [
    said("desk", "null", "<Overview | null>"), raw("work", "TasksStanding"), said("chosen", '""'), said("working", "false"), said("summary", "null", "<{ good: boolean; text: string } | null>"),
  ],
  "ProjectRow.svelte": [said("doing", '"nothing"', '<"nothing" | "changing" | "removing">'), said("allowed", "[]", "<string[]>")],
  "SessionTabs.svelte": [
    said("width", "0"), said("all", "0"), raw("menu", "{ tab: Tab; x: number; y: number }"), raw("closedAt", "{ x: number; y: number }"),
    raw("asking", '{ what: "close" | "fresh" | "remove"; tab: string; session: number | null; warning: string; x: number; y: number }'), said("renaming", "null", "<string | null>"), said("problem", '""'),
  ],
  "ModelChoice.svelte": [
    said("lists", "new Map()", ".raw<ReadonlyMap<string, List>>"), said("asks", "new Set()", ".raw<ReadonlySet<string>>"), said("troubles", "new Map()", ".raw<ReadonlyMap<string, Fresh>>"),
    said("open", "new Set()", ".raw<ReadonlySet<string>>"), said("words", '""'), said("names", '""'), said("problem", '""'), raw("last", "Chosen"),
  ],
  "SessionView.svelte": [
    raw("plan", "Plan"), said("warning", '""'), raw("model", "OtherModel"), said("refused", '""'),
  ],
};
globalThis.ResizeObserver ??= class {};
let pages;
before(async () => (pages = await openPages(join(import.meta.dirname, ".."), { files, starts })));
after(() => pages?.close());

const face = (more = {}) => ({ way: "subscription", email: null, organisation: null, plan: null, ...more });
const seen = (code, more = {}) => ({ say: "stop", code, at: 1e12, now: face(), confirmed: face(), first: face(), payers: ["ANTHROPIC_API_KEY"], firstUnknown: false, answered: null, open: false, also: null, held: null, ...more });
const account = (id, more = {}) => ({ id, name: id, label: `Claude · ${id}`, client: "claude-code", provider: "anthropic", settingsFolder: id, signIn: "login", other: null, payment: "subscription", offSince: null, ...more });
const paid = account("paid", { other: { service: "s", model: "m", key: 1 } });
const inOpen = account("open", { client: "opencode", provider: "ollama", signIn: "key", payment: "prepaid", other: { service: "opencode-ollama", model: "m", key: 1 } });
const inHere = account("of-here", { client: "opencode", provider: "ollama", signIn: "key", other: { service: "opencode-ollama-here", model: "local", key: 0 } });
const windows = account("windows", { fromWindows: true });
const service = { id: "s", name: "Service", place: "ollama-cloud", client: "claude-code", keysPage: "https://keys.invalid", moneyPage: "https://money.invalid", models: [{ name: "m", input: 1, output: 2 }] };
const openService = { ...service, id: "opencode-ollama", client: "opencode" };
const hereService = { ...openService, id: "opencode-ollama-here", place: "ollama-here", moneyPage: null, models: [] };
const session = (id, more = {}) => ({ id, name: `s-${id}`, program: "Claude Code", profile: "work", way: "terminal", conversation: "none", closed: false, lead: false, ...more });
const project = (more = {}) => ({ id: 1, name: "Shop", folder: "C:\\Trial", group: "", profile: "work", allowed: ["work"], sessions: [session(1)], ...more });
const tab = (s) => ({ place: `session-${s.id}`, name: s.name, session: s });
const plain = { place: "plain-1", name: "t-1", plain: { place: "plain-1", project: 1, number: 1, name: "t-1", rests: false } };
const profiles = [account("work"), account("codex", { client: "codex" }), paid];
const room = (more = {}) => ({
  projects: [], tabs: [], groups: [""], problem: "", page: "projects", ready: true, back: { words: "←", go() {} }, edge: { folded: [] }, narrow: false, open: [], row: [], placeAll: 1,
  listed: profiles, profiles, services: [service], profilesFolder: "C:\\Accounts", asksFor: null, account: null, missing: new Set(), live: new Set(), visits: new Map(), otherCodex: new Map(), terminals: new Map(), talks: new Map(), presses: new Map(),
  seen: new Map(), checking: new Set(), waiting: new Map(), asksKey: new Map(), parting: new Set(), startedAccounts: new Set(), files: new Map(),
  running: [], talking: [], busy: [], parcels: [], unsaved: [], profileLabel: (id) => `Claude · ${id}`, liveIn: () => 2, inGroup: () => [], tabsOf: (of) => [...of.sessions.filter((s) => !s.closed).map(tab), plain], tabOf: () => "session-1",
  halvesOf: () => ({ left: "session-1", right: "plain-1" }), seesTwo: () => false, allowsAll: () => true, inHalves: () => false, lastProgram: () => "terminal", lastAccount: () => "codex", round: () => 1, takeKeyboard: () => false, isOwnLogin: () => false, serviceOf: () => undefined, behind: () => [], cuts: () => false, shut: false, helpersOf: null, isFromWindows: (id) => id === "windows", paidTo: (s) => (s.profile === "windows" ? "windows" : null),
  accountsFor: () => [account("work"), account("codex")], places: [], wantsOther: new Set(), placeOfAccount: () => null, ...more,
});
const one = (name, file, props, given = {}, more = {}) => [name, `lib/${file}.svelte`, props, { ...given, room: room(more) }];
const talk = (more = {}) => ({ server: { stage: "alive" }, turn: "1", waiting: 0, ...more });

const check = (name, what, more = {}) => one(`check ${name}`, "AccountCheck", { seen: what, client: "claude-code", label: "Claude · work", busy: false, waits: false, answer() {}, again() {}, visit() {}, page() {}, ...more });
const both = { email: "a@b.invalid", organisation: "O", plan: "Max" };
const checks = () => [
  ...["other", "new-session", "logged-out", "refused", "payer", "other-folder"].flatMap((code) => [check(code, seen(code)), check(`${code}, runs`, seen(code, { open: true }), { runs: true })]),
  check("not right", seen("other", { answered: false })),
  check("first", seen("never-confirmed", { say: "ask", also: "Claude · Other" })),
  check("own", seen("never-confirmed", { say: "ask" }), { own: true }),
  check("first unknown", seen("not-enough", { say: "ask", firstUnknown: true })),
  check("not enough", seen("not-enough", { say: "ask" })),
  check("nobody", seen("logged-out", { confirmed: null }), { own: true }),
  ...["console", "key", "key-helper", "token", "provider", "unclear"].map((way) => check(way, seen("other", { now: face({ way, ...both }) }), { busy: true })),
];

const closing = (name, leaving, given = {}, more = {}) =>
  one(`closing ${name}`, "Closing", { leaving, stay() {} }, { first: { cut: 1, works: 1, unsaved: 1 }, lacking: [], proposals: [], ...given }, { projects: [project()], ...more });
const doc = (name, more = {}) => ({ project: project(), doc: { name, path: name, news: "", ...more } });
const talking = (id, more) => ({ project: project(), session: session(id), talk: talk(more) });
const closings = () => {
  const [close, remove, bring] = ["close", "remove", "bring"].map((how) => ({ project: project(), how }));
  const [a, b] = [doc("a.md", { news: "changed" }), doc("b.md")];
  const running = [{ project: project(), place: "session-1", name: "s-1" }];
  const uses = [{ number: 1, session: "session-1", secrets: [{ name: "K" }] }];
  return [
    closing("not known", "window", { proposals: null, lacking: null }, { unsaved: [a] }),
    closing("one of each", "window", { lacking: [a.doc], proposals: [project()], running: uses, helpers: [{ number: 1, session: "session-1", sessionName: "s-1", model: "m" }] }, { unsaved: [a], running, busy: [talking(1)], talking: [talking(1)], cuts: () => true }),
    closing("more of each", "window", { first: { cut: 4, works: 4, unsaved: 2 }, proposals: [project(), project({ id: 2 })], running: [...uses, { ...uses[0], number: 2 }] }, { unsaved: [a, b], running: [...running, ...running], busy: [talking(1), talking(2, { waiting: 2 })], talking: [talking(1, { waiting: 1 })] }),
    closing("nothing", "window", { first: { cut: 1, works: 1, unsaved: 0 } }),
    closing("a project", close, { proposals: [project()] }, { unsaved: [a], busy: [talking(1)] }),
    closing("a project, work behind", close, {}, { busy: [talking(1, { turn: null })], behind: () => ["x"] }),
    closing("a project, two", close, { first: { cut: 0, works: 0, unsaved: 2 } }, { unsaved: [a, b], busy: [talking(1), talking(2)] }),
    closing("a project, saved", close, { first: { cut: 1, works: 1, unsaved: 0 } }),
    closing("a removal", remove, { proposals: [project()], running: uses }, { unsaved: [a], busy: [talking(1), talking(2)] }),
    closing("a file comes", bring, { saving: true }, { unsaved: [a] }),
  ];
};

const accountsPage = (name, given = {}, more = {}) =>
  one(`accounts ${name}`, "Accounts", { back: { words: "←", go() {} } }, { kept: [{ profile: "work", confirmed: face(both), confirmedAt: 1e12, lastCheck: 1e12 }], keys: [{ number: 1, name: "K" }], service: "s", ...given }, { profiles: [...profiles, account("old", { offSince: 1e12 })], ...more });
const asker = { project: project(), session: session(1) };
const allAccounts = () => [
  accountsPage("all"),
  accountsPage("not confirmed", { kept: [], keys: null }),
  accountsPage("no time", { kept: [{ profile: "work", confirmed: face(), confirmedAt: null, lastCheck: null }], keys: [] }),
  accountsPage("none", {}, { listed: [] }),
  accountsPage("new", { doing: { what: "add" } }),
  accountsPage("new, for one", { doing: { what: "add" }, everywhere: false }, { asksFor: asker }),
  ...["forget", "take-off", "rename"].map((what) => accountsPage(what, { doing: { what, id: "work" } })),
  accountsPage("on this computer", {}, { listed: [inHere], profiles: [inHere], serviceOf: () => hereService }), accountsPage("paid", {}, { listed: [paid], serviceOf: () => service }),
  accountsPage("another model", { doing: { what: "other-model", id: "paid" } }), accountsPage("another model, no keys", { doing: { what: "other-model", id: "paid" }, keys: [] }),
];

const row = (name, given = {}, more = {}, of = {}) => one(`row ${name}`, "ProjectRow", { project: project(of) }, given, more);
const rows = () => [
  row("still"),
  row("nothing allowed", {}, { missing: new Set([1]) }, { allowed: [] }),
  row("changing", { doing: "changing", allowed: ["work", "paid"] }),
  row("changing, with places", { doing: "changing", allowed: ["work", "of-openrouter"] }, { places: [cloud, mine, router] }),
  row("changing, off the list", { doing: "changing", allowed: ["work"] }, { listed: [] }),
  row("removing", { doing: "removing" }),
];

const tabs = (name, given = {}, more = {}, sessions = [session(1, { lead: true }), session(2, { closed: true, lead: true })]) => one(`tabs ${name}`, "SessionTabs", { project: project({ sessions }), end() {} }, given, more);
const at = { x: 1, y: 1 };
const asks = (what, more = {}, s = {}) => tabs(`asks ${what}`, { asking: { what, tab: "session-1", session: 1, ...at } }, more, [session(1, s)]);
const allTabs = () => [
  tabs("few", { all: 5000 }),
  tabs("many", { width: 1 }),
  tabs("two", { problem: "x" }, { seesTwo: () => true, visits: new Map([[1, { why: "login", since: 0 }]]) }),
  tabs("a conversation", {}, {}, [session(1, { way: "conversation" }), session(2, { program: "Codex" })]),
  ...["session-1", "plain-1"].map((renaming) => tabs(`name of ${renaming}`, { renaming })),
  tabs("closed ones", { closedAt: at }),
  tabs("menu, plain", { menu: { tab: plain, ...at } }),
  ...[{}, { conversation: "in-the-program", lead: true }, { conversation: "known", way: "conversation" }, { conversation: "known", program: "Codex" }].map((s, i) => {
    const mine = session(1, s);
    return tabs(`menu ${i}`, { menu: { tab: tab(mine), ...at } }, { inHalves: () => i > 0 }, [mine]);
  }),
  asks("close"), asks("fresh"), asks("remove"),
  asks("close", { talks: new Map([[1, talk()]]) }), asks("close", { talks: new Map([[1, talk({ waiting: 1 })]]) }),
  asks("close", { talks: new Map([[1, talk({ turn: null })]]), behind: () => ["x"] }), asks("fresh", {}, { way: "conversation" }), asks("remove", { talks: new Map([[1, talk()]]) }, { way: "conversation" }),
  tabs("asks, with a second program", { asking: { what: "close", tab: "session-1", session: 1, warning: { toString: () => globalThis.deskLanguage() === "en" ? "One more" : "Още един" }, ...at } }),
  tabs("asks of a terminal", { asking: { what: "close", tab: "plain-1", session: null, ...at } }),
];

const plan = { program: "claude", arguments: ["--resume", "a b"], folder: "C:\\Trial", account: "work", ownVariables: ["A"], otherVariables: ["B"], servers: [], serversStay: [], serversOnlyInTalk: [], serversOfFiles: [], serversOfFilesMore: 0, serversUnread: false };
const itself = { ...plan, arguments: ["--permission-mode", "auto"] };
const view = (name, s = {}, given = {}, more = {}) => {
  const mine = session(1, s);
  return one(`session ${name}`, "SessionView", { project: project({ sessions: [mine], allowed: ["work", "codex", "paid", "open"] }), session: mine, fold() {} }, { plan, ...given }, more);
};
const [talks, known] = [{ way: "conversation" }, { conversation: "known" }];
const pays = { serviceOf: () => service };
const opens = { serviceOf: () => openService, profiles: [...profiles, inOpen], accountsFor: () => [inOpen] };
const visit = (why, more = {}) => ({ visits: new Map([[1, { why, since: 2e12 }]]), ...more });
const OF_KEY = { number: 1, session: "session-1", server: "Shop" };
const views = () => [
  view("new, with servers", {}, { plan: { ...plan, servers: ["a"], serversStay: ["b", "c"] } }), view("known, with servers", { ...known, ...talks }, { plan: { ...plan, servers: ["a", "b"], serversStay: ["c"] } }),
  view("servers only in a conversation", { profile: "codex", program: "Codex" }, { plan: { ...plan, serversOnlyInTalk: ["a"] } }), view("more of them", { profile: "codex", program: "Codex" }, { plan: { ...plan, serversOnlyInTalk: ["a", "b"] } }),
  view("servers of files", {}, { plan: { ...plan, serversOfFiles: ["a", "b"], serversOfFilesMore: 2, serversUnread: true } }), view("a key before the start", {}, { questions: [OF_KEY] }, { asksKey: new Map([[1, 0]]) }),
  view("a key of a server", talks, { questions: [OF_KEY] }, { talks: new Map([[1, talk()]]) }), view("no key came", {}, { notes: [{ session: "session-1", server: true, words: "x" }] }),
  view("new"), view("new, itself", {}, { plan: itself }), view("new, as a conversation", talks), view("new, as a conversation, itself", talks, { plan: itself }),
  view("new, Codex", { ...talks, profile: "codex", program: "Codex" }), view("new, OpenCode", { ...talks, profile: "open", program: "OpenCode" }, { model: inOpen.other }, opens), view("new, paid", { profile: "paid" }, { model: paid.other }, pays),
  ...[talks, {}].map((way, i) => view(`new, from Windows ${i}`, { ...way, profile: "windows" }, {}, { profiles: [...profiles, windows], listed: [...profiles, windows] })),
  view("others not allowed", {}, {}, { listed: ["a", "b", "c"].map((id) => account(id)) }),
  view("one not allowed", {}, {}, { listed: [account("a")] }),
  view("known", known, { warning: "x" }), view("known, itself", known, { plan: itself }), view("known, a conversation", { ...known, ...talks }), view("in the program", { conversation: "in-the-program" }),
  view("in the program, Codex", { conversation: "in-the-program", profile: "codex", program: "Codex" }),
  view("known, a conversation, itself", { ...known, ...talks }, { above: { byItself: true, rests: "returns" } }),
  view("checks", {}, {}, { checking: new Set([1]) }), view("checks, paid", {}, { model: paid.other }, { ...pays, checking: new Set([1]) }), view("starts", {}, {}, { waiting: new Map([[1, {}]]) }),
  view("to log in", {}, {}, visit("login")), view("to look", {}, {}, visit("look", { seen: new Map([[1, seen("same", { say: "go-on" })]]) })),
  ...[{ canEnd: true, model: "m" }, { canStart: true }, { canGoOn: true }].flatMap((above, i) => [
    view(`works ${i}`, { ...known, ...talks }, { above }, { talks: new Map([[1, talk()]]), seen: new Map([[1, seen("same-new-plan", { say: "go-on", answered: true, now: i ? face(both) : null })]]) }),
    view(`works, paid ${i}`, { ...known, ...talks, profile: "paid" }, { above, model: paid.other }, { ...pays, talks: new Map([[1, talk()]]) }),
    view(`works, OpenCode ${i}`, { ...known, ...talks, profile: "open", program: "OpenCode" }, { above, model: inOpen.other }, { ...opens, talks: new Map([[1, talk()]]) }),
    view(`works, Codex ${i}`, { ...known, ...talks, profile: "codex", program: "Codex" }, { above }, { talks: new Map([[1, talk()]]) }),
  ]),
  view("in a terminal", known, {}, { terminals: new Map([[1, { stage: "alive", left: 0 }]]) }),
];

const of = (id, more = {}) => ({ id, name: id, connected: true, accounts: [`of-${id}`], address: null, takesKey: true, tellsMoney: false, listNeedsKey: false, keysPage: null, hosts: [`${id}.invalid`], textPage: null, keyId: 7, listAt: 1, ...more });
const model = (name, more = {}) => ({ name, title: null, context: 200_000, contextHere: null, tools: "yes", price: { kind: "known", input: 150, output: 500, inputMost: 150, outputMost: 500 }, otherCharges: false, storesNothing: false, fits: "yes", ...more });
const list = (...models) => ({ at: 1, models, leftOut: 0, notOffered: 0, away: 0, pricesReadOn: null });
const [cloud, mine, router] = [of("ollama-cloud", { name: "Ollama" }), of("ollama-here", { name: "Ollama", takesKey: false, accounts: [], keyId: null }), of("openrouter", { name: "OpenRouter" })];
const LISTS = new Map([
  ["ollama-cloud", list(...["a1", "a2", "a3", "a4", "a5", "a6"].map((name) => model(name)), model("tiny", { fits: "noTools", tools: "no" }))],
  ["ollama-here", list(model("local", { price: { kind: "free" } }), model("small", { price: { kind: "free" }, fits: "shortContext", context: 8192 }))],
  ["openrouter", list(model("z/a1", { price: { kind: "unknown" } }), model("z/free", { price: { kind: "free" } }))],
]);
/** `chosen`: the place and the model that the session has. */
const trouble = (listTrouble, moneyTrouble = null) => ({ list: null, listTrouble, money: null, moneyTrouble });
const choice = (name, { places = [cloud, mine, router], allowed = ["of-ollama-cloud", "of-openrouter", "of-ollama-here"], chosen, ...given } = {}) =>
  one(`choice ${name}`, "ModelChoice", { project: project({ allowed }), session: session(1), model: chosen ? { service: "x", model: chosen[1], key: 1 } : null, client: "opencode", disabled: false }, { lists: LISTS, ...given }, { places, placeOfAccount: () => places.find((each) => each.id === chosen?.[0]) ?? null });
const off = (place) => ({ ...place, connected: false, accounts: [], keyId: null });
const choices = () => [
  choice("nothing", { places: [off(cloud), off(mine), off(router)], lists: new Map() }), choice("only here", { places: [off(cloud), mine, off(router)] }),
  choice("not in this project", { allowed: ["work"], lists: new Map() }), choice("all", { last: { place: "openrouter", model: "z/a1" } }), choice("all of one", { open: new Set(["ollama-cloud"]) }),
  choice("reads", { lists: new Map(), asks: new Set(["ollama-cloud"]) }), choice("silent", { troubles: new Map([["ollama-cloud", trouble("late")], ["ollama-here", trouble("notRunning")], ["openrouter", trouble(null, "wrongKey")]]) }), choice("nothing read", { lists: new Map() }),
  choice("none found", { words: "qwen9" }), choice("found", { words: "a1" }), choice("by name", { names: "ollama-cloud", problem: " " }),
  choice("chosen", { chosen: ["ollama-cloud", "a2"] }), choice("chosen, here", { chosen: ["ollama-here", "local"] }), choice("chosen, free", { chosen: ["openrouter", "z/free"] }),
  choice("chosen, no price", { chosen: ["openrouter", "z/a1"] }), choice("chosen, cannot", { chosen: ["ollama-cloud", "tiny"] }), choice("from a file", { chosen: ["ollama-cloud", "?a2"] }),
];

const desk = (more = {}) => ({
  profiles, testFolders: ["t"], dataFolder: "D", profilesFolder: "C:\\Accounts", testClient: true, claudeNotHeard: null, version: "0", made: null, noticesName: "N", noticesWhy: null, older: null, ...more,
});
const others = () => [
  one("keys line", "KeysLine", { first() {} }),
  ...[true, false].map((edgeSeen) => {
    const [a, b] = [project({ group: "G" }), project({ id: 2 })];
    return one(`tabs of projects ${edgeSeen}`, "Tabs", {}, {}, { edgeSeen, projects: [a, b], open: [a, b], tabs: [1, 2], row: [{ group: "G", projects: [a], shown: [a], folded: edgeSeen }, { group: "", projects: [b], shown: [b], folded: false }] });
  }),
  one("diagnostics, not yet", "Diagnostics", { back: { words: "←", go() {} } }),
  one("diagnostics", "Diagnostics", { back: { words: "←", go() {} } }, { desk: desk(), chosen: "work", work: { trouble: null, counts: [] }, working: true }),
  one("diagnostics, trouble", "Diagnostics", { back: { words: "←", go() {} } }, { desk: desk({ claudeNotHeard: "x", made: 1e12 }), chosen: "paid", work: { trouble: null, counts: [["running", 2]] }, summary: { good: true, text: "x" } }),
  one("overview", "Overview", { newIdea() {} }, {}, { projects: [project()], inGroup: () => [project()], allowsAll: () => true }),
];

test("every text is there in both languages, with the same things put in it", () => {
  // Only a name in the quotes of the language.
  assert.deepEqual([...faultsOf(L), ...faultsOf(P, ["closing.name"]), ...faultsOf(Q, ["page.name"])], []);
});

for (const [name, all] of Object.entries({ "the check of the account": checks, "the question before a closing": closings, "the accounts": allAccounts, "a project in the list": rows, "the tabs of the sessions": allTabs, "the page of a session": views, "the list of other models": choices, "the other pages": others }))
  test(`not one Bulgarian letter is left in English: ${name}`, () => bothLanguages(pages, all()));

/** Every text of the words, as it is and with marks in the place of what is given. */
const textsOf = (words, at = "") =>
  Object.keys(words).flatMap((name) => {
    const text = words[name];
    if (typeof text === "object") return textsOf(text, `${at}${name}.`);
    return typeof text === "function" ? [] : [[at + name, text]];
  });
/** What comes only after a press or an answer, or goes to a panel. That these have both languages is asked above. */
const LATER = [
  ...["forgotten", "addedAll", "added", "modelKept", "renamed", "off", "isBack"].map((name) => `L.page.${name}`),
  ...["toSecrets", "page.sawOwn", "page.notOwn", "page.payments.prepaid"].map((name) => `P.${name}`), "Q.page.newInTerminal",
];
test("these pages show the texts, and not only others beside them", async () => {
  const drawn = (await inLanguage("en", async () => {
    const all = [];
    for (const page of [checks, closings, allAccounts, rows, allTabs, views, others].flatMap((some) => some())) all.push(await pages.draw(page));
    return all;
  })).join("\n").replaceAll("&amp;", "&");
  const missing = await inLanguage("en", () => [["L", L], ["P", P], ["Q", Q]].flatMap(([of, words]) => textsOf(words, `${of}.`)).filter(([, text]) => !drawn.includes(text.trim())).map(([name]) => name));
  assert.deepEqual(missing.filter((name) => !LATER.includes(name) && !/^(P\.page\.checks|Q\.room)\./.test(name)), []);
});

test("the list of other models: what can be chosen, what it costs and to whom it goes", async () => {
  const at = Object.fromEntries(await Promise.all(choices().map(async (each) => [each[0].slice(7), await inLanguage("bg", () => pages.draw(each))])));
  const names = (html) => [...html.matchAll(/data-model="([^"]*)" data-place="([^"]*)" data-price="([^"]*)" data-can="([^"]*)"/g)].map(([, ...four]) => four.join(" "));
  assert.deepEqual(names(at.found), ["a1 ollama-cloud known yes", "z/a1 openrouter unknown yes"]);
  // The last one is above all, and not again among the few of its own group.
  assert.deepEqual([names(at.all)[0], names(at.all).filter((one) => one.startsWith("z/a1")).length], ["z/a1 openrouter unknown yes", 1]);
  assert.ok(names(at["all of one"]).includes("tiny ollama-cloud known no-tools"));
  assert.match(at["all of one"], /data-model="tiny"[^>]*aria-disabled="true"/);
  assert.ok(names(at.all).includes("local ollama-here free yes") && names(at.all).includes("z/free openrouter free-by-word yes"));
  // With nothing connected no list is drawn, and no field for a search in it.
  assert.doesNotMatch(at.nothing, /data-what="models"|data-field="find"/);
  assert.deepEqual(names(at["not in this project"]), []);
  const pays = (name) => /data-what="pays-how"[^>]*>(?:<!--.*?-->)*([^<]*)</.exec(at[name])?.[1];
  assert.equal(pays("chosen"), "Плаща се от сметката ти в Ollama.");
  assert.equal(pays("chosen, here"), "Безплатно. Моделът работи на този компютър.");
  assert.match(pays("chosen, no price"), /^Плаща се от сметката ти в OpenRouter\. Цената на този модел не е известна/);
  assert.match(pays("chosen, free"), /OpenRouter/);
  assert.equal(pays("from a file"), undefined, "what only a file named is not chosen");
  // Why a list did not come is said, with what helps: another try, or the page where the key is pasted.
  const troubles = (html) => [...html.matchAll(/data-what="trouble"[^]*?data-do="([^"]*)"/g)].map(([, does]) => does);
  assert.deepEqual(troubles(at.silent), ["again", "again", "to-models"]);
  assert.match(at.silent, /OpenRouter не прие ключа/);
  assert.match(at["from a file"], /Избери модел, преди да я пуснеш/);
});

test("without OpenCode on the computer a model of Ollama can still be turned to Claude Code", async () => {
  const model = inOpen.other;
  const html = (more) => inLanguage("bg", () => pages.draw(view("x", { ...talks, profile: "open", program: "OpenCode" }, { plan: null, refused: "OpenCode не е намерен на този компютър.", model }, { ...opens, ...more })));
  const turns = /data-do="other-program"[^>]*>(?:<!--.*?-->)*Работи чрез/;
  const [there, elsewhere, gone] = await Promise.all([html({ placeOfAccount: () => cloud }), html({ placeOfAccount: () => router }), html({ placeOfAccount: () => cloud, missing: new Set([1]) })]);
  assert.match(there, /не е намерен/);
  assert.match(there, turns);
  // Only Ollama in the cloud answers Claude Code; and a folder that is gone is gone for both.
  assert.doesNotMatch(elsewhere, turns);
  assert.doesNotMatch(gone, turns);
});

test("an account on this computer is free, wants no key, and is not changed for a paid one", async () => {
  const [here, other] = await inLanguage("bg", () => Promise.all(["on this computer", "paid"].map((name) => pages.draw(allAccounts().find(([each]) => each.endsWith(name))))));
  assert.match(here, /безплатно, на този компютър/);
  assert.match(here, /не е нужен/);
  assert.doesNotMatch(here, /сметка|data-do="other-model"|цената не е известна/);
  assert.match(other, /от сметката ти в Service/);
  assert.match(other, /data-do="other-model"/);
});

test("in „Настройки“ each connected place is one tick", async () => {
  const html = await inLanguage("bg", () => pages.draw(rows().find(([name]) => name === "row changing, with places")));
  const ticks = [...html.matchAll(/<input[^>]*name="place"[^>]*>/g)].map(([one]) => [/value="([^"]*)"/.exec(one)[1], / checked/.test(one)]);
  // This computer has no account yet: there is nothing of it to take away.
  assert.deepEqual(ticks, [["ollama-cloud", false], ["openrouter", true]]);
});

test("what he types is heard from the press itself, also while the keys of the servers are asked about", async () => {
  const early = async (s, more) => (await pages.draw(view("early", s, {}, more))).includes("data-what=early");
  const [asked, pressed] = [{ asksKey: new Map([[1, 0]]) }, { waiting: new Map([[1, {}]]) }];
  assert.deepEqual([await early({}, {}), await early({}, asked), await early({}, pressed)], [false, true, true]);
  assert.equal(await early(talks, asked), false, "a conversation has a field of its own");
});

test("what is told without a page is in both languages too", async () => {
  const { describe, checkName, conversation } = await pages.load("lib/desk.ts");
  const { fullTime, day, when } = await pages.load("lib/accounts.ts");
  const all = () => [
    ...profiles.concat(account("b", { signIn: "key", payment: "prepaid" }), account("c", { payment: "per-use" })).flatMap(describe).flat(),
    ...["none", "known", "in-the-program"].map((conversation_) => conversation({ conversation: conversation_, program: "Codex" })),
    ...["working-folder", "family-names", "moon"].map(checkName),
    fullTime(1e12), day(1e12), when(1e12),
  ];
  const [bg, en] = [await inLanguage("bg", all), await inLanguage("en", all)];
  assert.deepEqual(en.filter((text) => CYRILLIC.test(text)), []);
  assert.equal(bg.length, en.length);
  assert.ok(bg.filter((text) => CYRILLIC.test(text)).length > 25);
  assert.match(en.at(-2), /^9 September 2001$/);
});
