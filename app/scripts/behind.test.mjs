// What still goes on in a conversation at rest is a reason to ask before anything of it is closed:
// node --test scripts/behind.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { inLanguage, openPages } from "../../panels/overview/scripts/pages.mjs";
import { bareRoom as files } from "./bare-room.mjs";

const src = join(import.meta.dirname, "../src");
/** The question is there as soon as it is asked for. */
const starts = { "Closing.svelte": [["$state.raw<{ cut: number; works: number; unsaved: number } | null>(null)", "$state.raw({ cut: 1, works: 1, unsaved: 0 })"]] };

let pages, room;
before(async () => {
  globalThis.innerWidth = 1200;
  globalThis.deskGiven = {};
  pages = await openPages(join(import.meta.dirname, ".."), { files, starts });
  ({ room } = await pages.load("lib/room.svelte.ts"));
});
after(async () => {
  await pages?.close();
  delete globalThis.innerWidth;
});

const session = (id, more = {}) => ({ id, name: `s-${id}`, program: "Claude Code", profile: "p", way: "conversation", closed: false, lead: false, ...more });
const project = { id: 1, name: "Shop", folder: "C:\\Trial\\Shop", group: "", profile: "p", sessions: [session(5)], chosen: 5, panels: { folded: [false, false, false] } };
const nobody = { questions: [], running: [], ended: [], notes: [], helpers: { questions: [], waiting: [], running: [], ended: [] } };
const withHelper = [{ number: 7, session: "session-5", sessionName: "s-5", model: "flash" }];
const helpers = (more) => ({ helpers: { ...nobody.helpers, ...more } });
const withKey = [{ number: 1, session: "session-5", secrets: [{ name: "Shop key" }] }];
const rest = { place: "session-5", server: { stage: "alive" }, turn: null, waiting: 0, background: 0 };

/** The room as it is with this one conversation. */
function now(talk = {}, uses = {}, sessions = project.sessions) {
  globalThis.deskGiven = { uses: { ...nobody, ...uses } };
  // The same numbers as before are no change for what the room keeps in mind.
  room.projects = [{ ...project, sessions }];
  room.tabs = [1];
  room.talks = new Map([[5, { ...rest, ...talk }]]);
  room.leaving = null;
  return room.busy.length;
}

test("a conversation in which nothing goes on is no reason to ask", () => {
  assert.equal(now(), 0);
  assert.equal(now({}, { running: [{ ...withKey[0], session: "session-6" }] }), 0, "a command of another session");
});

test("before the window is closed it is said which session holds a second program", async () => {
  now();
  const of = { place: "session-5", client: "codex" };
  globalThis.window = { __TAURI_INTERNALS__: { invoke: async () => [of, { ...of, place: "session-6" }] } };
  try {
    const { seconds, warningOf } = await pages.load("lib/second.ts");
    assert.deepEqual([...(await seconds())], [["session-5", "Codex"], ["session-6", "Codex"]]);
    assert.equal(await warningOf("session-7"), "");
    assert.match(await warningOf("session-5"), /^Вътре работи и още един Codex\./);
    globalThis.window.__TAURI_INTERNALS__.invoke = async () => Promise.reject(new Error("no"));
    assert.match(await warningOf("session-5"), /^Не можах да проверя/, "a stop is not held by it, and it is said");
    assert.equal(await seconds(), null);
  } finally {
    delete globalThis.window;
  }
});

test("something in the background, and a command with a key that runs or waits, are", () => {
  assert.equal(now({ background: 2 }), 1);
  assert.equal(now({}, { running: withKey }), 1);
  assert.equal(now({}, { questions: withKey }), 1);
  assert.equal(now({ turn: "works" }), 1, "as before");
  // Codex says nothing of a background.
  assert.equal(now({ background: undefined }), 0);
});

test("the tab of a project with one is not closed without a question", () => {
  now({ background: 1 });
  room.close(1);
  assert.deepEqual([room.leaving?.how, room.leaving?.project.id], ["close", 1]);
});

test("the three questions say what it is", async () => {
  const drawn = (language, leaving) => inLanguage(language, () => pages.draw(["", "lib/Closing.svelte", { leaving, stay() {} }, globalThis.deskGiven]));
  const both = { bg: ["нещо още работи във фонов режим", "още работи команда, която ползва „Shop key“"], en: ["something is still running in the background", "a command that uses “Shop key” is still running"] };
  for (const [language, [behind, key]] of Object.entries(both)) {
    now({ background: 1 }, { running: withKey });
    const asks = [await drawn(language, "window"), await drawn(language, { project, how: "close" }), await drawn(language, { project, how: "remove" })];
    for (const page of asks) assert.ok(page.includes(behind), page);
    assert.ok(asks[1].includes(`${behind}, ${key}`), asks[1]);
    // Its session is told of once more there, with the name of the key.
    for (const page of [asks[0], asks[2]]) assert.match(page, /data-what="with-key".*Shop key/);
    now({ turn: "works", background: 1 });
    assert.ok(!(await drawn(language, "window")).includes(behind), "the turn is told first");
  }
});

test("more than one key is named, and what is only asked for too", async () => {
  const { behindOf } = await pages.load("lib/behind.ts");
  const secrets = [{ name: "A" }, { name: "B" }];
  const say = (uses) => inLanguage("en", () => behindOf("session-5", null, { ...nobody, ...uses }));
  assert.deepEqual(await say({ running: [{ session: "session-5", secrets }] }), ["a command that uses “A”, “B” is still running"]);
  assert.deepEqual(await say({ questions: [{ session: "session-5", secrets }] }), ["a command is waiting for you to allow “A”, “B”"]);
});

test("a helper that works, waits for its turn or for a yes is a reason too, and is named", async () => {
  const says = { running: ["още работи помощник flash", "the helper flash is still working"], waiting: ["помощник flash чака ред", "the helper flash is waiting for its turn"], questions: ["помощник flash чака да го разрешиш", "the helper flash is waiting for you to allow it"] };
  for (const [what, words] of Object.entries(says)) {
    assert.equal(now({}, helpers({ [what]: withHelper })), 1, what);
    assert.equal(now({}, helpers({ [what]: [{ ...withHelper[0], session: "session-6" }] })), 0, `${what}, of another session`);
    now({}, helpers({ [what]: withHelper }));
    for (const [n, language] of ["bg", "en"].entries())
      for (const leaving of ["window", { project, how: "close" }]) {
        const page = await inLanguage(language, () => pages.draw(["", "lib/Closing.svelte", { leaving, stay() {} }, globalThis.deskGiven]));
        // The window says of a conversation only that something goes on, and names the helpers in a list of theirs.
        if (leaving === "window") assert.equal(page.includes("<li>s-5: flash</li>"), what !== "questions", page);
        else assert.ok(page.includes(words[n]), page);
      }
  }
  // One that is over is none.
  assert.equal(now({}, helpers({ ended: withHelper })), 0);
});

test("a task that he gave himself is of no session, and stops only with the window", async () => {
  const his = helpers({ running: [{ number: 8, session: "", sessionName: "", model: "flash" }] });
  assert.equal(now({}, his), 0, "no conversation asks because of it");
  const drawn = (leaving) => pages.draw(["", "lib/Closing.svelte", { leaving, stay() {} }, globalThis.deskGiven]);
  const window = await inLanguage("bg", () => drawn("window"));
  assert.ok(window.includes("<li>HIS: flash</li>"));
  assert.ok(!window.includes("Вече няма пуснати"), "something still works");
  assert.ok(!(await drawn({ project, how: "close" })).includes("HIS"));
  assert.match(readFileSync(join(src, "App.svelte"), "utf8"), /hours\.waits\.length \+ asked\)/);
});

test("the tab of a session asks at the same place", () => {
  const tabs = readFileSync(join(src, "lib/SessionTabs.svelte"), "utf8");
  assert.match(tabs, /room\.cuts\(tab\.session\)/);
  assert.match(tabs, /askedBehind\.join/);
});
