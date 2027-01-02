// The one menu of the window, its page „Настройки“, the pages with two parts and „Заедно“, drawn without a window:
// node --test scripts/one-menu.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { bothLanguages, inLanguage, openPages } from "../../panels/overview/scripts/pages.mjs";

const nothing = "export default () => {};";
const files = {
  "": {
    "./room.svelte": "export const room = new Proxy({}, { get: (_, name) => globalThis.deskGiven?.room?.[name] });",
    "./look.svelte": `export const look = { language: "bg", theme: "dark", colours: "islands", terminals: "follow", forms: "plain" }; export const chooseLook = () => {};`,
    "./newer.svelte": `export const newer = { stands: { own: "1" }, checking: false, check() {} }, lastCheck = () => "";`,
    "desk-overview-panel": `export const NoticesSwitch = (to) => to.push("<i data-what=notices></i>");`,
    "../../../panels/keys/src/force.svelte": `export const inForce = { keys: { shown: (id) => "<" + id + ">" } };`,
    "svelte/reactivity/window": "export const innerHeight = { get current() { return globalThis.deskGiven?.high ?? 800; } };",
  },
  // The true one, for its ways from page to page, is drawn in four-small.test.mjs.
};
const starts = { "Together.svelte": [["let at = $state.raw<{ right: number; top: number } | null>(null)", "let at = $state.raw<{ right: number; top: number } | null>({ right: 1, top: 1 })"]] };
let pages, menu, names;
before(async () => {
  pages = await openPages(join(import.meta.dirname, ".."), { files, starts });
  menu = await pages.load("lib/windowMenu.ts");
  names = await pages.load("lib/pageNames.ts");
});
after(() => pages?.close());

const room = (more = {}) => ({ front: null, page: "projects", shut: false, version: "1.2.3", keepTexts: true, toEnd: [], ...more });
const one = (component, props = {}, more = {}, given = {}) => [component, `lib/${component}.svelte`, props, { room: room(more), ...given }];
const drawn = async (page) => (await inLanguage("bg", () => pages.draw(page))).replace(/<!--.*?-->/gs, "");
const ids = (html) => [...html.matchAll(/<button[^>]* id="([a-z-]+)"/g)].map(([, id]) => id);
const marked = (html) => [...html.matchAll(/<button[^>]*>/g)].filter(([tag]) => tag.includes('aria-current="page"')).map(([tag]) => / id="([a-z-]+)"/.exec(tag)[1]);
const ALL = ["overview", "ideas", "day", "messages", "accounts", "models", "secrets", "servers", "settings", "help"];

test("the words are there in both languages", async () => {
  const { G } = await pages.load("lib/settingsWords.ts");
  const { N } = await pages.load("lib/menuWords.ts");
  // From the same page as the words: it knows them by what made them.
  const { faultsOf } = await pages.load("../../words/faults.mjs");
  assert.deepEqual([...faultsOf(N), ...faultsOf(G)], []);
  // „Български“ stands in both: the look and the texts are asked in words.test.mjs.
  await bothLanguages(pages, [
    one("WindowMenu"), one("WindowMenu", {}, {}, { high: 600 }), one("DayParts"), one("AccountParts"), one("Together", { seen: "tasks", choose() {} }),
  ]);
});

test("each page has one place in the menu, and a project has none", () => {
  const here = (page) => menu.menuNow(page).flat().filter((item) => item.here).map((item) => item.id);
  const all = Object.fromEntries([...names.FOUND_PAGES, "helpers"].map((page) => [page, here(page)]));
  for (const [page, places] of Object.entries(all)) assert.equal(places.length, 1, page);
  assert.deepEqual([all.projects, all.limits, all["secret-uses"], all.ending, all.keys, all.diagnostics, all["first-steps"]].flat(), ["overview", "accounts", "secrets", "day", "settings", "settings", "help"]);
  assert.deepEqual(here(null), []);
});

test("the column has every place in its order, a mark on the page that is seen, and the version at its foot", async () => {
  const html = await drawn(one("WindowMenu", {}, { page: "servers" }));
  assert.deepEqual([ids(html), marked(html)], [ALL, ["servers"]]);
  assert.match(html, /data-what="program-version"[^>]*>Версия 1\.2\.3</);
  // One stop for Tab, on that page.
  assert.deepEqual([...html.matchAll(/<button id="([a-z]+)"[^>]*tabindex="0"/g)].map(([, id]) => id), ["servers"]);
  const over = await drawn(one("WindowMenu", {}, { page: "servers", front: 3 }));
  assert.deepEqual(marked(over), [], "a project is in front, not the page behind it");
});

test("in a low window the first group stays with the page that is seen, and the rest is behind „Още“", async () => {
  const html = await drawn(one("WindowMenu", {}, { page: "secrets" }, { high: 600 }));
  assert.deepEqual([ids(html), marked(html)], [["overview", "ideas", "day", "messages", "secrets", "more"], ["secrets"]]);
  assert.doesNotMatch(html, /data-what="program-version"/, "it goes behind „Още“ too");
  const { seen, rest } = menu.folded(menu.menuNow("day"));
  assert.deepEqual([seen.map((one_) => one_.id), rest.flat().map((one_) => one_.id)], [ALL.slice(0, 4), ALL.slice(4)]);
});

test("where the column is not seen it is a row without a way to the page that it stands on", async () => {
  assert.deepEqual(ids(await drawn(one("WindowMenu", { row: true }, {}, { high: 600 }))), ALL.slice(1));
  // Nothing that would ask for data that cannot be read.
  assert.deepEqual(ids(await drawn(one("WindowMenu", { row: true }, { shut: true }))), ["messages", "settings", "help"]);
});

test("„Настройки“ has the look, the keys, the notices, the kept texts and „Диагностика“ last", async () => {
  const html = await drawn(one("SettingsPage", { back: { words: "←", go() {} } }));
  const order = ['name="language"', 'name="theme"', 'name="colours"', 'id="keys"', "data-what=notices", 'name="keep-texts"', 'data-what="settings"', 'id="diagnostics"'];
  const at = order.filter((what) => what !== 'data-what="settings"').map((what) => html.indexOf(what));
  assert.ok(at.every((place, n) => place > 0 && (!n || place > at[n - 1])), at.join());
});

test("the accounts, the limits and the costs are parts of one page, and so are the day and its end", async () => {
  const parts = async (component, page) => [...(await drawn(one(component, {}, { page }))).matchAll(/data-part-of="([a-z-]+)" aria-pressed="(true|false)"/g)].map(([, of, on]) => [of, on]);
  assert.deepEqual(await parts("AccountParts", "limits"), [["accounts", "false"], ["limits", "true"], ["costs", "false"]]);
  assert.deepEqual(await parts("DayParts", "day"), [["start-day", "false"], ["day", "true"], ["ending", "false"]]);
});

test("„Заедно“ has the three, a sentence for each, and says which one is open", async () => {
  const html = await drawn(one("Together", { seen: "table", choose() {} }));
  assert.deepEqual([...html.matchAll(/aria-checked="(true|false)"[^>]*data-do="([a-z]+)"/g)].map(([, on, what]) => [what, on]), [["tasks", "false"], ["table", "true"], ["opinions", "false"]]);
  assert.equal(html.match(/<small[^>]*>[^<]{20,}<\/small>/g).length, 3);
});

test("„Независими мнения“ opens a new question for them, also before it is known what was kept", async () => {
  const { placeOf, newOpinions } = await pages.load("../../panels/table/src/tables.svelte.ts");
  const place = placeOf(7);
  newOpinions(7);
  assert.equal(place.making, false, "what was kept is not yet read");
  await place.begin(async () => ({ file: "a.md", asked: null, making: false, alone: false, models: [], chosen: [2], question: "typed", line: "" }));
  assert.deepEqual([place.file, place.making, place.alone, place.question, place.chosen], [null, true, true, "typed", [2]]);
  Object.assign(place, { asked: 4, making: false, alone: false });
  newOpinions(7);
  assert.deepEqual([place.asked, place.making, place.alone], [null, true, true]);
});
