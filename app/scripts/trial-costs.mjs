// „Колко струва“ in the window: `npm run trial:costs`. A conversation with the stand-in of Claude Code is counted, also
// over a new start; the days before today, and a paid model, are made up in the file. Nothing real is started or paid.
// The copying is not pressed: the clipboard is that of the person at the computer.
//   node scripts/trial-costs.mjs [folder for pictures]
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, check, open, place, prepare, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];
const HOUR = 3_600_000;
const two = (n) => String(n).padStart(2, "0");
/** The date so many days ago, by the clock of this computer. */
const ago = (days) => {
  const at = new Date();
  at.setHours(12, 0, 0, 0);
  at.setDate(at.getDate() - days);
  return `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`;
};

await trial(async () => {
  // At midnight „today“ would become another day in the middle of it.
  if (new Date().getHours() === 23 && new Date().getMinutes() > 45) throw new Error("it is almost midnight: nothing was tried");
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const names = ["Проект 1", "Проект 2"];
  for (const name of names) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, STAND_IN));
  copyFileSync(join(built, STAND_IN), join(programs, PLAYS));
  writeFileSync(join(data, "profiles/claude-work/stand-in.txt"), "started commands remembers");
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const begin = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const file = join(data, "project-costs.json");
  const costs = () => JSON.parse(readFileSync(file, "utf8"));

  let w = await begin();
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const said = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const press = async (s) => {
    await w.until(`document.querySelector(${q(s)})?.disabled===false`);
    await w.click(s);
  };
  const cell = (project, column) => said(`tr[data-project="${project}"] [data-column=${column}] b`);
  const page = async () => {
    await w.click("#tab-overview");
    // Opened anew, so that it reads anew.
    if (await w.js(`!!document.querySelector(".costs")`)) await w.click(".costs [data-do=back]");
    await w.page("#costs");
    await appears(".costs [data-what=since]");
  };
  const say = async (words) => {
    await w.click(".panel .write textarea");
    await w.type(words);
    await w.key("Enter", "Enter", 13);
    await w.until(`document.querySelector(".panel .write textarea").value===""`);
    // The mark of a turn that is over; the one before it may still be there for a moment.
    await sleep(500);
    await appears('[data-session="1"] [data-mark][data-class="over"]');
    await sleep(500);
  };

  console.log("Before any work");
  await page();
  check("it says that nothing was recorded", await said(".costs [data-what=empty]"), "През тези дни няма записана работа.");
  await w.picture("1-empty");

  console.log("A conversation of two turns");
  await w.click('[data-tab="1"] .name, li[data-project="1"] .open');
  const talk = await w.make("claude-work", "conversation");
  check("the first session has the number 1", talk, 1);
  await press("article [data-do=start]");
  await appears("[data-is=trust]");
  await press("[data-do=trust-yes]");
  await appears(".panel[data-ready=true]");
  await say("първо; done");
  await say("второ; done");
  await page();
  // The stand-in says 14 sent and 5 answered for each turn, with its small model.
  check("its tokens are those of both turns", await cell(1, "tokens"), "38");
  check("a subscription has no money", await cell(1, "money"), "по абонамент");
  await press('tr[data-project="1"] .project');
  await appears('[data-parts-of="1"] li[data-model="stand-in-large"]');
  check("both models stand apart", await w.js(`[...document.querySelectorAll('[data-parts-of="1"] li')].map(l=>l.innerText.replace(/\\s+/g," "))`), [
    "stand-in-large: изпратени 26, отговорени 8, повторени от паметта 200",
    "stand-in-small: изпратени 2, отговорени 2, повторени от паметта 0",
  ]);
  await w.picture("2-open");
  const inside = readFileSync(file, "utf8");
  check("no name, no word and no path is in the file", [...names, "първо", "второ", "Моите"].filter((one) => inside.includes(one)), []);

  console.log("After a new start the same conversation goes on");
  // The conversation is at rest, so the window asks nothing.
  await w.close();
  w = await begin();
  await w.click('[data-tab="1"] .name, li[data-project="1"] .open');
  await press(".panel [data-do=go-on]");
  await appears(".panel[data-ready=true]");
  await page();
  check("the start alone counts nothing", await cell(1, "tokens"), "38");
  await w.click('[data-tab="1"] .name');
  await say("трето; done");
  await page();
  // The stand-in begins its count anew, which the real one does not.
  check("and the next turn is added", await cell(1, "tokens"), "57");
  await w.close();

  console.log("Earlier days, a paid model and a helper");
  const made = costs();
  const worked = (s, p, a, g, hours, more = {}) => ({ s, p, a, g, works: hours * HOUR, waits: 0, turns: 4, heard: true, ...more });
  made.since = { hours: ago(20), tokens: ago(12) };
  made.days[ago(2)] = {
    projects: { 1: 3 * HOUR, 2: 41 * HOUR + 5 * 60_000 },
    accounts: { 1: { "claude-work": 3 * HOUR }, 2: { "codex-work": 41 * HOUR } },
    sessions: [worked(1, 1, "claude-work", "claude", 3), worked(2, 1, "claude-work", "claude", 2), worked(3, 2, "codex-work", "codex", 41)],
    spent: [
      { s: 1, p: 1, a: "claude-work", g: "claude", on: "claude", m: "claude-opus", sent: 410_000, answered: 90_000, cached: 2_900_000 },
      { s: 3, p: 2, a: "codex-work", g: "codex", on: "codex", m: "gpt", sent: 1_200_000, answered: 300_000, cached: 9_000_000 },
      { s: 4, p: 2, a: "ollama", g: "opencode", on: "ollama-cloud", m: "glm", whole: 29_495, answered: 646, cost: 5_200_000, unknown: 1, most: 20_000_000 },
      { s: 1, p: 1, g: "helper", on: "ollama-cloud", m: "qwen", whole: 5000, answered: 900, cost: 800_000 },
    ],
  };
  made.days[ago(10)] = { projects: { 1: HOUR }, accounts: { 1: { "claude-work": HOUR } }, sessions: [worked(1, 1, "claude-work", "claude", 1)], spent: [] };
  made.undated = [{ s: 4, p: 2, a: "ollama", g: "opencode", on: "ollama-cloud", m: "glm", whole: 900, answered: 30, cost: 90_000 }];
  writeFileSync(file, q(made));
  w = await begin();
  await page();
  const order = () => w.js(`[...document.querySelectorAll(".costs tbody tr[data-project]")].map(r=>r.dataset.project)`);
  check("all projects together, and then each", (await order())[0], "all");
  check("so many hours in 7 days", [await cell(1, "time"), await cell(2, "time")].map((one) => one.replace("поне ", "")), ["3 ч", "41 ч 5 мин"]);
  // One piece of work of the second has no known cost, so its sum is a least.
  check("the money of both", [await cell(1, "money"), await cell(2, "money")], ["0,0008 $", "поне 0,0052 $"]);
  for (const project of [1, 2]) if (!(await w.js(`!!document.querySelector('[data-parts-of="${project}"]')`))) await press(`tr[data-project="${project}"] .project`);
  await appears('[data-parts-of="2"] [data-what=before]');
  await w.picture("3-week");
  await w.picture("3-week-dark", true);
  await press(".costs [data-days='30']");
  await w.until(`document.querySelector(".costs [data-days='30']").ariaPressed==="true"`);
  check("with 30 days the earlier hour comes too", (await cell(1, "time")).replace("поне ", ""), "4 ч");

  console.log("A narrow window, and English");
  await w.size(720, 520);
  check("nothing goes out of the smallest window", await w.js(`[document.documentElement.scrollWidth, [...document.querySelectorAll(".costs *")].filter(e=>e.getBoundingClientRect().right>721).length]`), [720, 0]);
  await w.picture("4-narrow");
  await w.size();
  await w.wear({ language: "en" });
  await page();
  check("no Bulgarian word is left but the names", (await w.js(`document.querySelector(".costs").innerText`)).replaceAll(/Проект \d|Служебен|Личен/g, "").match(/[а-я]{2,}/gi) ?? [], []);
  await w.picture("5-english");
  await w.size(720, 520);
  await w.picture("5-english-narrow");
  await w.size();
  await w.wear({ language: "bg" });

  console.log("The switch and the erasing");
  await page();
  await press(".costs [data-do=count]");
  await appears(".costs [data-what=not-counted]");
  check("the file says it too", costs().off, true);
  await press(".costs [data-do=count]");
  await w.until(`!document.querySelector(".costs [data-what=not-counted]")`);
  const tokens = () => Object.values(costs().days).flatMap((day) => day.spent).length;
  await press(".costs [data-do=erase]");
  await press(".costs [data-do=erase-no]");
  check("his no erases nothing", tokens() > 0);
  await press(".costs [data-do=erase]");
  await w.picture("6-erase");
  await press(".costs [data-do=erase-yes]");
  await w.until(`document.querySelector(".costs [data-said]")?.innerText==="Изтрити са."`);
  check("no tokens are left, and the hours are", [tokens(), costs().undated.length, Object.keys(costs().days[ago(2)].projects).length], [0, 0, 2]);
  await w.picture("7-erased");
  await w.close();
});
