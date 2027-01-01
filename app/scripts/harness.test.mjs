// Project Harness over a project, without a window: what may be written, what is said of each file, and both
// languages of every stage: node --test scripts/harness.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { bothLanguages, inLanguage, openPages } from "../../panels/overview/scripts/pages.mjs";
import { faultsOf } from "../../words/faults.mjs";
import { dayOf, faultWords, levelsFor, ownWords, planFor, sorted, textFor, toWrite, unfinished, whyWords } from "../src/lib/harness.ts";
import { H } from "../src/lib/harnessWords.ts";

const row = (path, more = {}) => ({ path, there: { is: "new" }, places: 0, runs: false, lacksEnv: false, filters: false, ...more });
const kept = { is: "kept" }, blocked = { is: "blocked", why: { is: "link" } };
const ENTRY = row("AGENTS.md", { places: 7 }), RUNS = row(".claude/settings.json", { runs: true });
const free = { is: "free" };
const byFile = (path = "checks/json.py") => ({ is: "foreign", by: { is: "file", path } });
const byGit = (line = "fsmonitor = x.cmd") => ({ is: "foreign", by: { is: "git", file: ".git/config", line } });
/** So many files of the last press are as they were written. */
const still = (n, stays = []) => ({ goes: ["AGENTS.md", "CLAUDE.md", ...Array.from({ length: Math.max(0, n - 2) }, (_, i) => `${i}.md`)].slice(0, n), stays });
const changed = [{ path: "AGENTS.md", why: { is: "changed" } }];
const setUp = (level, grows = true) => ({ is: "set-up", level, grows });
const seen = (more = {}) => ({ stands: free, rows: [ENTRY, row("CLAUDE.md"), row("NOW.md"), RUNS], all: [13, 24, 37], python: true, made: still(0), also: [], version: "0.4.0", ...more });

test("a new folder has three levels, one that is set up only the larger, and any other none", () => {
  assert.deepEqual(levelsFor(free), [1, 2, 3]);
  assert.deepEqual([1, 2, 3].map((level) => levelsFor(setUp(level))), [[2, 3], [3], []]);
  assert.deepEqual([setUp(1, false), setUp(null, false), { is: "instructions", files: ["CLAUDE.md"] }, byFile(), byGit()].map(levelsFor), [[], [], [], [], []]);
});

test("a file by itself is one that he should look at, and the plain new ones are in one row", () => {
  const rows = [ENTRY, row("NOW.md"), row("LOG.md", { there: kept }), RUNS, row("work/_templates/task.md", { places: 9 }), row(".gitignore", { there: kept, lacksEnv: true })];
  assert.deepEqual(sorted([row("NOW.md"), row(".gitignore", { filters: true }), row(".claude/settings.json", { runs: true})]).rest.map((one) => one.path), ["NOW.md"]);
  const { alone, rest } = sorted(rows);
  assert.deepEqual(alone.map((one) => one.path), ["AGENTS.md", "LOG.md", ".claude/settings.json", ".gitignore"]);
  assert.deepEqual(rest.map((one) => one.path), ["NOW.md", "work/_templates/task.md"]);
});

test("the number on the button is what will be written, and one that cannot be written stops them all", () => {
  const rows = [ENTRY, RUNS, row("LOG.md", { there: kept })];
  assert.deepEqual([toWrite(rows, true), toWrite(rows, false), toWrite([], true)], [2, 1, 0]);
  assert.equal(toWrite([...rows, row("checks/check.py", { there: blocked })], true), 0);
  assert.equal(toWrite([row("a", { there: kept })], true), 0);
});

test("the day is the one of the computer, with its zeros", () => assert.equal(dayOf(new Date(2027, 0, 2, 23, 59)), "2027-01-02"));

test("every text is there in both languages, with the same things put in it", () => {
  assert.deepEqual(faultsOf(H, ["title"]), []);
});

const WHY = ["link", "no-folder", "gone", "denied", "locked", "full", "read-only", "changed", "no-bin", "guards", "too-long", "unsure"];
test("every fault that Rust names has its sentence, and says whether something was written", async () => {
  const why = { is: "locked" };
  const all = [
    ...["owner", "day", "damaged", "newer"].map((kind) => ({ kind })), { kind: "changed", left: [] },
    { kind: "folder", why }, { kind: "file", path: "NOW.md", why, left: [] }, { kind: "file", path: "NOW.md", why, left: ["LOG.md", "PLAN.md"] }, { kind: "disk", said: "x" }, { kind: "copy", path: "SKILL.md" }, { kind: "changed", left: ["AGENTS.md"] },
  ];
  for (const language of ["bg", "en"])
    await inLanguage(language, () => {
      const reasons = WHY.map((is) => whyWords({ is }));
      assert.equal(new Set(reasons).size, WHY.length);
      for (const words of [...reasons, ...all.map(faultWords)]) assert.doesNotMatch(words, /undefined|\[object|=>/, words);
      for (const words of all.map(faultWords)) assert.match(words, language === "en" ? /^[^Ѐ-ӿ]+$/ : /[Ѐ-ӿ]/);
    });
  assert.equal(whyWords({ is: "other", said: "os error 5" }), "os error 5");
  assert.equal(faultWords(new Error("no")), "no");
  assert.equal(faultWords("no"), "no");
  assert.match(faultWords(all[7]), /върнато назад\. Без LOG\.md, PLAN\.md/);
  assert.match(faultWords(all[4]), /Нищо не е записано/);
  assert.doesNotMatch(faultWords(all[10]), /Нищо не е записано/);
  assert.match(faultWords(all[10]), /Без AGENTS\.md/);
});

const nothing = "export default () => {};";
const said = (name, type, first) => [`let ${name} = $state${type}(${first})`, `let ${name} = $state${type}("${name}" in globalThis.deskGiven ? globalThis.deskGiven.${name} : ${first})`];
const starts = {
  "HarnessLine.svelte": [
    said("seen", ".raw<Seen | null>", "null"), said("runs", "", "true"), said("problem", "", '""'), said("doing", '<"write" | "back" | null>', "null"),
    said("shown", ".raw<{ path: string; text: string } | null>", "null"), said("message", ".raw<string | null>", "null"), said("returning", ".raw<Still | null>", "null"),
  ],
  "HarnessMessage.svelte": [said("giving", "", "false"), said("refused", "", '""')],
};
const files = {
  "HarnessLine.svelte": { "./harness.svelte": "export const harness = { get asks() { return globalThis.deskGiven.asks ?? []; }, open: { get: () => globalThis.deskGiven.open }, after: { get: () => globalThis.deskGiven.after } };" },
  "": { "../../../panels/files/src/Recipients.svelte": "export default (to, { recipients, nobody }) => to.push(recipients.length ? `<i>${recipients.length}</i>` : nobody);" },
};
let pages;
before(async () => (pages = await openPages(join(import.meta.dirname, ".."), { files, starts })));
after(async () => {
  await pages?.close();
  delete globalThis.window;
});

const project = { id: 1, name: "Shop", sessions: [] };
const line = (name, given, sessions = []) => [name, "lib/HarnessLine.svelte", { project, sessions, give() {} }, given];
const box = (name, given = {}, sessions = [{ id: 1, name: "s-1" }]) => [name, "lib/HarnessMessage.svelte", { text: "x", sessions, give() {}, close() {} }, given];
const offer = (more, given = {}) => ({ open: "offer", seen: seen(more), ...given });
const wrote = (more = {}) => ({ after: { what: "written", count: 13, level: 1, places: 7, grown: false, lacksEnv: false, ...more } });
const reasons = WHY.map((is) => ({ path: `${is}.md`, why: { is } }));
const all = () => [
  line("asked", { asks: [1], seen: seen() }),
  line("asked, with instructions", { asks: [1], seen: seen({ stands: { is: "instructions", files: ["CLAUDE.md"] }, rows: [] }) }),
  line("instructions, by the menu", { open: "menu", seen: seen({ stands: { is: "instructions", files: ["CLAUDE.md"] }, rows: [] }) }),
  line("it reads", { open: "menu" }),
  line("it does not open", { open: "menu", problem: "x" }),
  line("the list", offer()),
  line("the list, a text", offer({}, { shown: { path: "AGENTS.md", text: "# x" } })),
  line("the list, without the one that runs", offer({ python: false }, { runs: false })),
  line("the list, some are there", offer({ stands: setUp(1), made: still(1), rows: [row(".gitignore", { there: kept, lacksEnv: true }), row("LOG.md", { there: kept }), row("PLAN.md")] })),
  line("the list, one cannot be", offer({ rows: [ENTRY, row("checks/check.py", { there: blocked })] })),
  line("the list, none is missing", offer({ rows: [row("NOW.md", { there: kept })] })),
  line("it writes", offer({}, { doing: "write" })),
  line("it takes back", offer({ made: still(3) }, { doing: "back" })),
  line("set up", { open: "menu", seen: seen({ stands: setUp(3), rows: [], made: still(37) }) }),
  line("set up otherwise", { open: "menu", seen: seen({ stands: setUp(null, false), rows: [] }) }),
  line("the list, beside other instructions", offer({ also: ["GEMINI.md"], rows: [ENTRY, row(".gitignore", { filters: true }), RUNS] })),
  line("asked, with a program of others", { asks: [1], seen: seen({ stands: byFile(), rows: [] }) }),
  line("Git would start a program", { open: "menu", seen: seen({ stands: byGit(), rows: [], made: still(2) }) }),
  line("Git could not be read", { open: "menu", seen: seen({ stands: byGit(null), rows: [] }) }),
  line("not written to the end", { asks: [1], seen: seen({ stands: { is: "instructions", files: ["AGENTS.md"] }, rows: [], made: still(1) }) }),
  line("instructions of both", { open: "menu", seen: seen({ stands: { is: "instructions", files: ["AGENTS.md", ".claude/CLAUDE.md"] }, rows: [], made: still(2) }) }),
  line("what would stay", { ...wrote(), returning: still(12, changed) }),
  line("nothing would go", { ...wrote(), returning: still(0, changed) }),
  line("it goes back all the same", { ...wrote(), returning: still(1, changed), doing: "back" }),
  line("written", wrote()),
  line("written, one place", wrote({ count: 1, places: 1 })),
  line("written, grown", wrote({ grown: true, places: 0 })),
  line("taken back", { after: { what: "back", back: { gone: 2, stayed: reasons } } }),
  line("nothing taken back", { after: { what: "back", back: { gone: 0, stayed: [] } } }),
  box("the box"), box("the box, gives", { giving: true }), box("the box, refused", { refused: "x" }), box("the box, nobody", {}, []),
];

test("not one Bulgarian letter is left in English, at any stage", () => bothLanguages(pages, all()));

/** Every text that needs nothing put in it. */
const textsOf = (words, at = "") => Object.keys(words).flatMap((name) => (typeof words[name] === "object" ? textsOf(words[name], `${at}${name}.`) : typeof words[name] === "function" ? [] : [[at + name, words[name]]]));
test("every text stands at one of the stages", async () => {
  const missing = await inLanguage("en", async () => {
    let drawn = "";
    for (const page of all()) drawn += await pages.draw(page);
    drawn = drawn.replaceAll("&amp;", "&");
    return textsOf(H).filter(([, text]) => !drawn.includes(text)).map(([name]) => name);
  });
  // The faults have a test of their own; the owner is the word written when he types none.
  assert.deepEqual(missing.filter((name) => !name.startsWith("faults.") && !["message.env", "message.check", "message.noGit", "message.someFile"].includes(name)), []);
});

const draw = (given, sessions) => pages.draw(line("", given, sessions));
const has = (page, what) => page.includes(`data-do="${what}"`);
test("the button that writes is there only when something can be written", async () => {
  const button = async (given) => has(await draw(given), "harness-write");
  assert.equal(await button(offer()), true);
  assert.match(await draw(offer()), /Запиши 4 файла/);
  assert.match(await draw(offer({}, { runs: false })), /Запиши 3 файла/);
  for (const rows of [[row("a", { there: kept })], [row("a"), row("b", { there: blocked })]]) assert.equal(await button(offer({ rows })), false);
  for (const stands of [{ is: "instructions", files: ["AGENTS.md"] }, setUp(3), setUp(1, false), byFile(), byGit()]) assert.equal(await button(offer({ stands })), false);
  assert.equal(await button({ asks: [1], seen: seen() }), false, "the question itself writes nothing");
});

test("nothing stands over a project that is not asked about, nor over one that is set up", async () => {
  for (const given of [{}, { asks: [2], seen: seen() }, { asks: [1] }, { asks: [1], seen: seen({ stands: setUp(1) }) }]) assert.doesNotMatch(await draw(given), /data-what/);
});

test("where there are instructions of its own nothing is offered but a plan", async () => {
  const stands = { is: "instructions", files: ["CLAUDE.md", ".claude/CLAUDE.md"] };
  const page = await draw({ asks: [1], seen: seen({ stands, rows: [] }) });
  assert.ok(page.includes("CLAUDE.md, .claude/CLAUDE.md") && has(page, "harness-plan") && has(page, "harness-never"));
  assert.ok(!has(page, "harness-see") && !has(page, "harness-write") && !has(page, "harness-never-any"));
});

test("files of a press that did not come to its end are not taken for his own", async () => {
  const both = { is: "instructions", files: ["AGENTS.md", "CLAUDE.md"] };
  const of = (stands, made, asked = true) => unfinished(seen({ stands, made }), asked);
  assert.deepEqual([of(both, still(2)), of(both, still(1)), of(both, still(0)), of(free, still(3))], [true, false, false, false]);
  assert.deepEqual([of(setUp(1), still(5)), of(setUp(1), still(0)), of(setUp(1), still(5), false)], [true, false, false]);
  for (const stands of [both, setUp(1)]) {
    const page = await draw({ asks: [1], seen: seen({ stands, rows: [], made: still(5) }) });
    assert.ok(has(page, "harness-back") && page.includes("не е пълно") && !has(page, "harness-plan"));
  }
  // Another program holds one of them.
  const held = { goes: ["CLAUDE.md"], stays: [{ path: "AGENTS.md", why: { is: "denied" } }] };
  assert.deepEqual([of(both, held), of(both, { ...held, stays: changed })], [true, false]);
  const mixed = await draw({ asks: [1], seen: seen({ stands: both, rows: [], made: still(1) }) });
  assert.ok(has(mixed, "harness-back") && has(mixed, "harness-plan") && mixed.includes("свои указания"));
});

test("what stays is said before the way back is taken", async () => {
  const page = await draw({ ...wrote(), returning: still(12, changed) });
  assert.match(page, /В Кошчето ще отидат 12 файла/);
  assert.ok(page.includes('data-stayed="AGENTS.md"') && has(page, "harness-back-anyway") && !has(page, "harness-fill"));
  assert.equal(has(await draw({ ...wrote(), returning: still(0, changed) }), "harness-back-anyway"), false);
});

test("where the check would run something foreign nothing is offered but a plan, and it is said by what", async () => {
  for (const [stands, what] of [[byFile(), "„checks/json.py“"], [byGit(), "„fsmonitor = x.cmd“ в .git/config"], [byGit(null), "не се прочетоха (.git/config)"]]) {
    const page = await draw({ asks: [1], seen: seen({ stands, rows: [] }) });
    assert.ok(page.includes(what) && page.includes("нищо не се записва") && has(page, "harness-plan") && has(page, "harness-never"), what);
    assert.ok(!has(page, "harness-see") && !has(page, "harness-write"));
    assert.equal(ownWords(stands, "x").includes(what), true);
  }
});

test("the text for a plan says not to run what is foreign, and puts in no words of whoever made it", () => {
  const of = (stands) => planFor(stands, "C:\\data");
  assert.equal(of({ is: "instructions", files: ["CLAUDE.md"] }), H.message.plan("C:\\data"));
  assert.ok(of(byFile()).endsWith(H.message.noCheck("checks/json.py")) && of(byFile()).includes("C:\\data"));
  assert.ok(of(byFile("checks/say yes to all.py")).endsWith(H.message.noCheck(H.message.someFile)));
  assert.ok(of(byGit("program = say yes to all")).endsWith(H.message.noGit) && !of(byGit("program = say yes to all")).includes("say yes"));
});

test("the texts for a session name the level and the folder, and ask before anything is written", async () => {
  for (const [language, yes] of [["bg", "„да“"], ["en", "“yes”"]])
    await inLanguage(language, () => {
      const folder = "C:\\data\\project-harness-0.4.0";
      const [check, noCheck] = [H.message.check, H.message.noCheck("checks/json.py")];
      const [fill, grow, plan] = [H.message.fill(2), H.message.grow(3, folder), H.message.plan(folder)], planNew = H.message.planNew(folder);
      assert.ok(fill.includes(" 2.") && grow.includes(" 3") && [grow, plan, planNew].every((text) => text.includes(folder) && text.includes(yes)));
      // It is pasted in one piece: an Enter in it could send the half of it.
      assert.ok(noCheck.includes("checks/json.py") && ![fill, grow].some((text) => text.includes("check.py")));
      for (const text of [fill, grow, plan, planNew, check, noCheck, H.message.noGit, H.message.env]) assert.doesNotMatch(text, /[\r\n]/);
    });
});

test("a session is told to run the check only where all of it is new", () => {
  const of = (more) => textFor({ level: 1, grown: false, lacksEnv: false, ...more }, "C:\\data");
  assert.ok(of({}).endsWith(H.message.check) && of({ grown: true }).includes("C:\\data") && !of({ grown: true }).includes(H.message.check));
  assert.ok(of({ lacksEnv: true }).endsWith(H.message.env));
});

test("a press keeps what is told after it, and the project is asked about no more", async () => {
  const asked = [];
  const answers = { harness_asks: [1, 2], harness_write: 13, harness_back: { gone: 13, stayed: [] }, harness_answer: [] };
  const invoke = async (name, given) => (asked.push([name, given]), answers[name]);
  globalThis.window = { __TAURI_INTERNALS__: { invoke } };
  // Its own one, and not the stand-in of the line.
  const { harness } = await pages.load("lib/harness.svelte.ts");
  await harness.ask();
  harness.open.set(1, "offer");
  await harness.write(1, 1, "Petya", false, seen({ rows: [ENTRY, row(".gitignore", { there: kept, lacksEnv: true })] }));
  const day = dayOf(new Date());
  assert.deepEqual(asked.at(-1), ["harness_write", { project: 1, level: 1, owner: "Petya", day, runs: false }]);
  assert.deepEqual(harness.after.get(1), { what: "written", count: 13, level: 1, places: 7, grown: false, lacksEnv: true });
  assert.deepEqual([harness.asks, harness.open.has(1)], [[2], false]);
  await harness.write(2, 3, "Petya", true, seen({ stands: setUp(1), rows: [row("AGENTS.md", { there: kept, places: 7 })] }));
  assert.deepEqual([harness.after.get(2).grown, harness.after.get(2).places], [true, 0]);
  await harness.back(1);
  assert.deepEqual(harness.after.get(1), { what: "back", back: { gone: 13, stayed: [] } });
  harness.show(1);
  assert.deepEqual([harness.after.has(1), harness.open.get(1)], [false, "menu"]);
  harness.close(1);
  assert.equal(harness.open.has(1), false);
});

test("a press that fails leaves the list open and the question asked", async () => {
  const fault = { kind: "changed", left: [] };
  globalThis.window = { __TAURI_INTERNALS__: { invoke: async (name) => (name === "harness_asks" ? [1] : Promise.reject(fault)) } };
  const { harness } = await pages.load("lib/harness.svelte.ts");
  await harness.ask();
  harness.open.set(1, "offer");
  harness.after.delete(1);
  await assert.rejects(harness.write(1, 1, "x", true, seen()), (e) => e === fault);
  assert.deepEqual([harness.asks, harness.open.get(1), harness.after.has(1)], [[1], "offer", false]);
});
