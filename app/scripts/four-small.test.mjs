// „←“ goes where he came from, a new session begins as the last one chosen, a new project opens, and the quick
// choice finds the pages and the commands: node --test scripts/four-small.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, beforeEach, test } from "node:test";
import { inLanguage, openPages } from "../../panels/overview/scripts/pages.mjs";
import { bareRoom as files } from "./bare-room.mjs";

const starts = { "QuickChoice.svelte": [['let typed = $state("")', "let typed = $state(globalThis.deskGiven.typed)"]] };
let pages, room, names, force, asked, answers, focused;
before(async () => {
  Object.assign(globalThis, { innerWidth: 1200, deskGiven: { uses: { questions: [], running: [] } }, window: globalThis });
  globalThis.document = { querySelector: (place) => (place === "dialog[open]" ? null : { focus: () => focused.push(place) }) };
  globalThis.__TAURI_INTERNALS__ = { invoke: async (name, given) => (asked.push([name, given]), answers[name]?.(given) ?? null) };
  pages = await openPages(join(import.meta.dirname, ".."), { files, starts });
  ({ room } = await pages.load("lib/room.svelte.ts"));
  names = await pages.load("lib/pageNames.ts");
  force = (await pages.load("../../panels/keys/src/force.svelte.ts")).inForce;
});
after(async () => {
  // The keyboard is moved a moment after a page opens: not when its document is gone.
  await settle();
  await pages?.close();
  for (const name of ["innerWidth", "window", "document", "__TAURI_INTERNALS__", "deskGiven"]) delete globalThis[name];
});

const session = (id, more = {}) => ({ id, name: `s-${id}`, program: "Claude Code", profile: "claude", way: "terminal", conversation: "none", closed: false, lead: false, ...more });
const project = (id, name, more = {}) => ({ id, name, folder: `C:\\${id}`, group: "", profile: "claude", allowed: ["claude", "codex"], used: [], sessions: [session(id * 10)], chosen: id * 10, panels: { widths: [1, 1, 1], folded: [false, false, false] }, ...more });
beforeEach(() => {
  [asked, answers, focused] = [[], {}, []];
  room.projects = [project(1, "Shop"), project(2, "Site")];
  room.tabs = [1, 2];
  room.profiles = [{ id: "claude", client: "claude-code", offSince: null, other: null }, { id: "codex", client: "codex", offSince: null, other: null }];
  room.edge = { ...room.edge, ways: {} };
  room.shut = false;
  room.ready = true;
  room.toOverview();
});
const settle = () => new Promise((r) => setTimeout(r, 20));
const way = () => room.back.words;
const back = () => (room.back.go(), [room.page, room.front]);

test("each page leads back to the project that he came from, by its name", () => {
  for (const page of names.FOUND_PAGES.filter((one) => one !== "projects")) {
    room.show(2);
    room.toPage(page);
    assert.deepEqual([room.page, room.front, way()], [page, null, "← Site"], page);
    assert.deepEqual(back(), ["projects", 2], page);
    room.toOverview();
    room.toPage(page);
    assert.equal(way(), "← Общ преглед", page);
    assert.deepEqual(back(), ["projects", null], page);
  }
});

test("the project that he came from last is known also behind two pages, and none from the overview", () => {
  room.show(2);
  room.toSecrets();
  room.toSecretUses(false);
  assert.equal(room.cameFrom, 2);
  room.toOverview();
  room.toSecrets();
  room.toSecretUses(false);
  assert.equal(room.cameFrom, null);
});

test("in a narrow window each press in the menu of the column closes it", () => {
  room.width = 700;
  try {
    const open = () => (room.turnEdge(), assert.equal(room.edgeSeen, true));
    room.toPage("limits");
    for (const press of [() => room.toPage("limits"), () => room.toAccounts(null), () => room.toPage("ideas"), () => room.toPage("day"), () => room.toEnding()]) {
      open();
      press();
      assert.equal(room.edgeSeen, false, `${press}`);
    }
  } finally {
    room.width = 1200;
  }
});

test("from a page to another and back step by step, and never round in a circle", async () => {
  room.show(1);
  room.toSecrets();
  room.toServers();
  assert.equal(way(), "← Тайни");
  // „Тайни“ is open behind it: it is gone back to, with its own way back.
  room.toSecrets();
  assert.deepEqual([room.page, way()], ["secrets", "← Shop"]);
  room.toSecretUses(false);
  focused = [];
  assert.deepEqual(back(), ["secrets", null]);
  await settle();
  assert.equal(focused.at(-1), ".secrets [data-do=uses]");
  // Its key goes back too.
  room.toSecrets();
  assert.equal(room.front, 1);

  room.toServers();
  assert.equal(way(), "← Shop", "from over a session");
  back();
  room.toOverview();
  room.toDay();
  room.toEnding();
  // They are two parts of one page: the way back leads past both.
  assert.deepEqual([room.page, way()], ["ending", "← Общ преглед"]);
  room.toDay();
  assert.deepEqual([room.page, way()], ["day", "← Общ преглед"]);
  // Who has gone to a project in between comes from there.
  room.show(2);
  room.toKeys();
  assert.equal(way(), "← Site");
});

test("a project that is closed meanwhile is passed over, and so are the helpers of one that is gone", () => {
  room.show(2);
  room.toHelpers(2);
  room.toSecrets();
  assert.equal(way(), "← Помощници");
  room.projects = [project(1, "Shop")];
  room.tabs = [1];
  assert.equal(way(), "← Общ преглед");
  assert.deepEqual(back(), ["projects", null]);
});

test("the settings of a project lead back only to another place", () => {
  room.show(2);
  room.toSettings(2);
  assert.deepEqual([room.wantsSettings, room.page, room.front, way()], [{ project: 2, leadsBack: true }, "projects", null, "← Site"]);
  assert.deepEqual(back(), ["projects", 2]);
  room.toOverview();
  room.toSecrets();
  room.toSettings(1);
  assert.equal(way(), "← Тайни");
  room.toOverview();
  room.toSettings(1);
  assert.equal(room.wantsSettings.leadsBack, false);
});

test("the way chosen for a new session is that of the next ones, for each program apart, and is kept", async () => {
  const sessionsOf = (id) => ({ sessions: room.projects.find((p) => p.id === id).sessions, chosen: id * 10, used: [], lead: null });
  answers = { project_sessions: ({ project }) => sessionsOf(project ?? 1), set_way: () => sessionsOf(1), add_session: () => sessionsOf(1) };
  const begins = async (program) => {
    asked = [];
    await room.begin(room.projects[0], program);
    return asked.find(([name]) => name === "add_session")?.[1].way;
  };
  assert.equal(await begins("claude-code"), "terminal", "before the first choice as until now");
  asked = [];
  await room.changeWay(1, 10, "conversation");
  await settle();
  assert.deepEqual(asked.find(([name]) => name === "set_edge")?.[1].edge.ways, { "claude-code": "conversation" });
  assert.equal(await begins("claude-code"), "conversation");

  // One that has begun is only carried to the other way.
  room.projects = [project(1, "Shop", { sessions: [session(10, { conversation: "known", program: "Codex", profile: "codex" })] }), project(2, "Site")];
  await room.changeWay(1, 10, "terminal");
  assert.deepEqual(room.edge.ways, { "claude-code": "conversation" });
});

test("a Codex that cannot talk here begins in a terminal whatever was chosen", async () => {
  const { wayOfNew } = await pages.load("lib/firstSteps.ts");
  assert.deepEqual(["0.180.4", "0.179.0", null].map((version) => wayOfNew("codex", version, "conversation")), ["conversation", "terminal", "conversation"]);
  assert.deepEqual(["0.180.4", "0.179.0", null].map((version) => wayOfNew("codex", version, "terminal")), ["terminal", "terminal", "terminal"]);
  assert.equal(wayOfNew("opencode", null, "terminal"), "conversation");
});

test("that Codex is why a session is in a terminal is said only to one who did not choose it", async () => {
  const codex = session(10, { program: "Codex", profile: "codex" });
  for (const [ways, said] of [[{}, "0.179.0"], [{ codex: "conversation" }, "0.179.0"], [{ codex: "terminal" }, undefined]]) {
    room.projects = [project(1, "Shop", { profile: "codex", sessions: [codex] }), project(2, "Site")];
    room.edge = { ...room.edge, ways };
    const sessions = () => ({ sessions: [{ ...codex, way: "terminal" }], chosen: 10, used: [], lead: null });
    // The first time nobody knows yet which Codex it is.
    answers = { look_for_program: () => ({ version: "0.179.0", problem: null }), project_sessions: sessions, add_session: (given) => ({ ...sessions(), sessions: [{ ...codex, way: given.way }] }), set_way: sessions };
    room.otherCodex = new Map();
    await room.begin(room.projects[0], "codex");
    await settle();
    assert.equal(room.otherCodex.get(10), said, JSON.stringify(ways));
  }
});

test("a new project opens; in „Първи стъпки“ he stays with the next step", async () => {
  const added = (id) => () => [id, { projects: [...room.projects, project(id, `New ${id}`)] }];
  room.toSecrets();
  answers.add_project = added(3);
  await room.addProject();
  assert.deepEqual([room.front, room.tabs], [3, [1, 2, 3]]);
  answers.add_project = () => null;
  room.show(1);
  await room.addProject();
  assert.equal(room.front, 1, "the box of Windows was cancelled");
  room.toFirstSteps();
  answers.add_project = added(4);
  await room.addProject();
  assert.deepEqual([room.page, room.front, room.tabs.at(-1)], ["first-steps", null, 4]);
});

/** What the quick choice shows for these words: `[key, name]`. */
const finds = async (typed) => {
  const page = await pages.draw(["quick", "lib/QuickChoice.svelte", { close() {} }, { ...globalThis.deskGiven, typed }]);
  return [...page.matchAll(/data-found="([^"]*)"/g)].map(([, key]) => key);
};

test("the quick choice finds pages, what a project has and commands, after the projects and the sessions", async () => {
  room.show(1);
  for (const [typed, key] of [
    ["тайни", "page-secrets"], ["парола", "page-secrets"], ["ЛИМИТИ", "page-limits"], ["клавиши", "page-keys"], ["диагностика", "page-diagnostics"], ["openrouter", "page-models"],
    ["настройки", "settings-1"], ["настройки site", "settings-2"], ["задачи", "tasks-1"], ["нова сесия", "new-1"], ["помощници", "helpers-1"],
    ["нова идея", "command-window.idea"], ["две сесии", "command-sessions.split"], ["общ преглед", "page-projects"],
  ]) assert.equal((await finds(typed))[0], key, typed);
  await inLanguage("en", async () => {
    for (const [typed, key] of [["secrets", "page-secrets"], ["shortcut", "page-keys"], ["project settings", "settings-1"], ["new session", "new-1"], ["new idea", "command-window.idea"]])
      assert.equal((await finds(typed))[0], key, typed);
  });
  // The questions of „Помощ“ stand after all else.
  assert.equal((await finds("друг модел")).at(-1).startsWith("help-"), true);
  assert.ok((await finds("n8n")).includes("help-tools"));
  room.projects = [project(1, "Тайни"), project(2, "Site", { sessions: [session(20, { name: "тайни на сайта" })] })];
  assert.deepEqual((await finds("тайни")).slice(0, 3), ["project-1", "session-20", "page-secrets"]);
  assert.deepEqual(await finds(""), ["project-1", "project-2"], "without a word only the projects");
  room.toOverview();
  assert.deepEqual((await finds("две сесии")).filter((key) => key.startsWith("command-")), [], "a command of a session wants a project in front");
});

test("a command chosen by its name goes the way of its key, also without one, and only then", () => {
  const heard = [];
  globalThis.Element ??= class {};
  globalThis.KeyboardEvent ??= class {};
  const { document } = globalThis;
  globalThis.document = { activeElement: { dispatchEvent: (e) => heard.push(force.find(e)) } };
  try {
    force.press("window.idea");
    assert.deepEqual(heard, ["window.idea"]);
    const none = { code: "", ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, repeat: false, getModifierState: () => false, target: null };
    assert.equal(force.find(none), undefined);
  } finally {
    globalThis.document = document;
  }
});
