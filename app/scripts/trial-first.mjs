// „Първи стъпки“ on a computer that has nothing yet: `npm run trial:first`. The programs are stand-ins
// and come one after the other while the window is open, as if they were installed: the folder in
// PROJECT_DESK_LATER_PATH plays what Windows would have added to PATH. The registry of this computer
// is not asked, its own programs are not found, and nobody logs in anywhere. A project is there from
// the beginning where one is needed: the dialog of Windows that chooses a folder is not driven here.
import { copyFileSync, mkdirSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { began, built, check, family, front, left, open, place, prepare, screen, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const START = "article [data-do=start]";
const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");

await trial(async () => {
  const [now, later] = [join(place, "при старта"), join(place, "после")];
  for (const folder of [now, later]) mkdirSync(folder);
  const install = (name, folder = later) => copyFileSync(join(built, "desk-test-client.exe"), join(folder, `${name}.exe`));
  copyFileSync(join(built, "desk-codex-stand-in.exe"), join(later, "desk-codex-stand-in.exe"));

  let w;
  const start = async (data) => (w = await open(data, { [nameOfPath]: `${now};${process.env.SystemRoot}\\System32`, PROJECT_DESK_LATER_PATH: later }));
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|git|desk-codex-stand-in)\.exe$/.test(p.name));
  const names = () => agents().map((p) => p.name).sort();
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  /** The steps that are done, and the one that is next. */
  const steps = () => w.js(`[[...document.querySelectorAll("[data-step].done")].map(s=>s.dataset.step),document.querySelector("[data-step].now")?.dataset.step]`);
  /** What is said of each program, in the long list. */
  const tools = () => w.js(`Object.fromEntries([...document.querySelectorAll("[data-tool]")].map(t=>[t.dataset.tool,t.querySelector("[role=status]").innerText.trim()]))`);
  const places = () => w.js(`Object.fromEntries([...document.querySelectorAll("[data-place]")].map(p=>[p.dataset.place,[p.innerText.trim(),!!p.parentElement.querySelector("[data-what=later]")]]))`);
  const diagnostics = async () => {
    await w.page("#diagnostics");
    await appears("[data-place=git]");
    const seen = await places();
    await w.click("#front header button");
    await w.click(".settings [data-do=back]");
    return seen;
  };
  const NONE = "Не е намерен";

  console.log("Nothing is here");
  await start(join(place, "празно"));
  await appears("[data-tool=git]");
  await w.until(`document.querySelector("[data-tool=git] [data-do=how]")`);
  check("the page comes by itself", [await w.js(front), await words("[data-what=first-steps] h1")], ["Общ преглед", "Първи стъпки"]);
  check("none of the three is found: those of this computer are hidden", await tools(), { "claude-code": NONE, codex: NONE, git: NONE });
  check("the first step is next", await steps(), [[], "programs"]);
  check("Диагностика says the same", await diagnostics(), { "claude-code": [NONE, false], codex: [NONE, false], git: [NONE, false] });
  await w.picture("1-nothing");
  await w.picture("1-nothing-dark", true);

  console.log("They are installed while the window is open");
  install("git");
  await press("[data-do=again]");
  await w.until(`document.querySelector("[data-tool=git] [role=status]").innerText.trim()==="Намерен"`);
  check("Git alone is not enough", await steps(), [[], "programs"]);
  install("claude");
  // The window is hidden and never comes to the front by itself: the event is made here.
  await w.js(`window.dispatchEvent(new Event("focus")),0`);
  await w.until(`document.querySelector("[data-step=programs].done")`);
  check("Claude Code is found when the person comes back, with no new start", await steps(), [["programs"], "project"]);
  check("Диагностика: where they are, and that they came later", await diagnostics(), { "claude-code": [join(later, "claude.exe"), true], codex: [NONE, false], git: [join(later, "git.exe"), true] });
  check("nothing was started for all this", names(), []);
  await w.picture("2-claude");
  await w.size(720, 520);
  check("in the smallest window nothing is cut off at the side", await w.js("document.documentElement.scrollWidth<=720"));
  await w.size();
  await w.close();

  console.log("A project, Claude Code alone, and nobody logged in");
  unlinkSync(join(later, "git.exe")); // `rmSync` of Node 24 leaves a path with Cyrillic where it is, and says nothing
  const [data, folders] = [join(place, "данни"), join(place, "Моите проекти")];
  mkdirSync(join(folders, "Градина"), { recursive: true });
  prepare(data, folders);
  await start(data);
  await appears("li[data-project]");
  check("who has a project never sees the page by itself", await has("[data-what=first-steps]"), false);
  await w.click("[data-do=first-steps]");
  await w.until(`document.querySelector("[data-step=session].now")`);
  check("by its button it is there, with the way back", [await steps(), await has("[data-do=back]")], [[["programs", "project"], "session"], true]);
  check("only what is here can be chosen", await w.js(`[...document.querySelectorAll("input[name=first-program]")].map(i=>[i.value,i.checked,i.disabled])`), [["claude-code", true, false], ["codex", false, true]]);
  await w.picture("3-ready");
  await press("[data-do=open]");
  await appears(START);
  check("a session is there, and nothing was started", [await w.js(front), names()], ["Градина", []]);
  await press(START);
  await appears("[data-account=logged-out]");
  check("no stop at a first login", await words("[data-account] p:first-child"), "Още никой не е влязъл в Claude Code с акаунта „Личен“.");
  await press("[data-do=account-visit]");
  await w.until(`${screen}.includes("Кой влиза?")`);
  await w.click(".xterm-screen");
  await w.line("ana");
  await appears("[data-account=never-confirmed]");
  const asks = await words("[data-account]");
  check("right after the login: is it yours, with the address", [asks.includes("Твоят ли е?"), asks.includes("ana@example.com"), asks.includes("/status")], [true, true, false]);
  await w.picture("4-yours");
  await press("[data-do=account-yes]");
  await w.until(`${began} && ${screen}.some(r=>r.startsWith("[updates off"))`);
  check("the first session works", names(), ["claude.exe"]);
  await w.line("exit 0");
  await w.until(`${standing(1)}.startsWith("приключи с код 0")`);
  const running = agents();
  await w.close();
  check("closed, and nothing is left", await left(running), []);

  console.log("Two of them: the one of the start wins");
  install("claude", now);
  // Whoever took this one would start nothing.
  writeFileSync(join(later, "claude.exe"), "not a program");
  install("codex");
  await start(data);
  // The project that was in front comes back in front.
  await appears("#tab-overview");
  await w.click("#tab-overview");
  await appears("li[data-project]");
  check("Диагностика: Claude Code of the start, Codex that came later", await diagnostics(), { "claude-code": [join(now, "claude.exe"), false], codex: [join(later, "codex.exe"), true], git: [NONE, false] });
  await w.click("[data-do=first-steps]");
  await w.until(`document.querySelector("[data-step=session].now")`);
  check("both can be chosen", await w.js(`[...document.querySelectorAll("input[name=first-program]")].map(i=>i.disabled)`), [false, false]);
  await w.picture("5-both");
  await press("[data-do=open]");
  await appears(START);
  await press(START);
  await w.until(`${began} && ${screen}.some(r=>r.startsWith("[updates off"))`);
  check("it is the one that works", names(), ["claude.exe"]);
  const last = agents();
  await w.line("exit 0");
  await w.until(`${standing(2)}.startsWith("приключи с код 0")`);
  await w.close();
  check("closed, and nothing is left", await left(last), []);
});
