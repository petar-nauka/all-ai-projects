// The texts of the window itself in both languages: node --test scripts/words.test.mjs
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { bothLanguages, inLanguage } from "../../panels/overview/scripts/pages.mjs";
import { faultsOf } from "../../words/faults.mjs";
import { W } from "../src/lib/words.ts";
import { openPages, pagesOf } from "./pages.mjs";

let pages;
before(async () => (pages = await openPages()));
after(() => pages?.close());

test("every text is there in both languages, with the same things put in it", () => {
  // Which side and how many: these are no names, and the numbers of the check say nothing there.
  assert.deepEqual(faultsOf(W, ["record.of", "behind.name"]).filter((fault) => !fault.startsWith("rowEnd.")), []);
});

const CYRILLIC = /[Ѐ-ӿ]/;
/** In the choice of the language each has its own name. */
const ITS_OWN_NAME = "Български";
test("not one Bulgarian letter is left on the English pages", async () => {
  await bothLanguages(pages, await pagesOf(pages), ITS_OWN_NAME);
});

test("what is told without a page is in both languages too", async () => {
  const load = async (name) => pages.load(`lib/${name}.ts`);
  const [{ goesWith }, { standing, plainStanding, exitCode }, { talkStanding, requests }, { PROGRAMS }, { projectsWords }, { refusal }] =
    await Promise.all(["goes", "terminals", "talks", "programs", "groups", "hand"].map(load));
  const s = (more) => ({ stage: "ended", code: 3, left: 0, ...more });
  const project = { id: 1, sessions: [{ way: "conversation" }] };
  const all = async () => {
    globalThis.deskGiven = { room: { liveIn: () => 2, plain: [] }, terminal: s() };
    return [
      await goesWith(project),
      ...[undefined, s(), s({ code: 0xde5c }), s({ code: 0xc000013a }), ...["starting", "alive", "unknown", "failed"].map((stage) => s({ stage }))].flatMap((t) => [standing(t), standing(t, "terminal")]),
      plainStanding({ rests: true }), plainStanding({}), exitCode(s()),
      ...[undefined, null, ...["starting", "alive", "failed", "ended"].map((stage) => ({ server: { stage } }))].map(talkStanding),
      ...PROGRAMS.map((one) => one.name), ...[1, 2].flatMap((n) => [requests(n), projectsWords(n)]), refusal("notUnderstood"), refusal("notRunning"),
    ];
  };
  const [bg, en] = [await inLanguage("bg", all), await inLanguage("en", all)];
  assert.deepEqual(en.filter((text) => CYRILLIC.test(text)), []);
  assert.deepEqual(bg.filter((text) => !CYRILLIC.test(text)), ["Claude Code", "Codex", "OpenCode"]);
});

test("the request to the lead session begins with its empty line, and is whole in one language", async () => {
  const { requestNow, gapOf, FORMS } = await pages.load("lib/tasks.ts");
  const { BEGIN, END } = await pages.load("lib/marked.ts");
  for (const language of ["bg", "en"])
    await inLanguage(language, () => {
      const text = requestNow();
      assert.equal(text.slice(gapOf(text) - 2, gapOf(text) + 2), "\n\n\n\n");
      // Whole in one language: the form in it, and what is said of the form.
      assert.ok(text.includes(`\n\n${FORMS[language]}\n\n`));
      if (language === "en") assert.doesNotMatch(text, CYRILLIC);
      else assert.doesNotMatch(text.replace("src/search", ""), /[a-z]/i);
    });
  for (const language of ["bg", "en"]) assert.ok(FORMS[language].startsWith(`${BEGIN[language]}\n`) && FORMS[language].endsWith(`\n${END[language]}`));
});

/** What a program reads again: the form of a proposal. */
const READ = ["marked.ts", "tasks.ts"];
test("no other text of the window stands outside its words", () => {
  const src = join(import.meta.dirname, "../src/lib");
  const code = (text) => text.replace(/<!--.*?-->|\/\*.*?\*\//gs, "").replace(/(^|\s)\/\/.*$/gm, "");
  const texts = readdirSync(src).filter((name) => /\.(svelte|ts)$/.test(name)).map((name) => [name, code(readFileSync(join(src, name), "utf8")).replace(`"${ITS_OWN_NAME}"`, "")]);
  const found = texts.filter(([, text]) => CYRILLIC.test(text) && !text.includes("inBoth(")).map(([name]) => name);
  assert.deepEqual(found.filter((name) => !READ.includes(name)), []);
});
