// The marks, "Общ преглед" and the notices of Windows: `npm run trial:overview`. Claude Code
// and Codex are stand-ins; that of Claude Code runs the real small program for each event, as
// Claude Code does. The notices go to a file in the data of the trial and none is shown.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { began, built, check, desktop, family, left, middleOf, onScreen, open, place, prepare, screen, seenHere, sleep, standing, text, trial } from "./window.mjs";

const START = "article [data-do=start]";
const READY = `document.querySelector(".panel[data-ready=true]")`;
const UNKNOWN = "Още не се знае";
const NEVER = "Не е пускана";
const QUESTION = "Remove-Item -Recurse .\\стари-снимки";
const EVENT = "desk-claude-event.exe";

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const programs = join(place, "програми");
  for (const n of [1, 2]) {
    mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
    writeFileSync(join(folders, `Проект ${n}`, "бележка.md"), "Ред\n");
  }
  prepare(data, folders, programs);

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const variables = { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` };
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${JSON.stringify(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${JSON.stringify(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${JSON.stringify(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const go = (n) => w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  const add = async (account, way) => {
    await w.make(account, way);
  };
  const choose = async (id) => {
    await w.choose(id);
  };
  // The text from before the closing has the same words.
  const works = () => w.until(`${began} && ${screen}.some(r=>r.startsWith("[events:"))`);
  /** Its terminal is on the page, and not with the text from before. Its first lines may be far above. */
  const visible = () => w.until(`${began} && ${screen}.length>2`);
  const begin = async () => {
    await w.click(START);
    await works();
  };
  /** Its words, its class and whether it says since when; `null` without a mark. */
  const markOf = (id) =>
    `(m=>m&&[m.querySelector("span").innerText,m.dataset.class,!!m.querySelector("time")])(document.querySelector('[data-session="${id}"] [data-mark="${id}"]'))`;
  const mark = (id) => w.js(markOf(id));
  const says = (id, what) => w.until(`${markOf(id)}?.[0]===${JSON.stringify(what)}`);
  /** How many work and how many wait, and the colour: of the tab, and in the list of projects. */
  const numbers = (where) =>
    w.js(`(e=>[e.querySelector("[data-works]")?.dataset.works??0,e.querySelector("[data-waits]")?.dataset.waits??0,e.dataset.colour??null].map(String))(document.querySelector(${JSON.stringify(where)}))`);
  const tab = (n) => numbers(`[data-tab="${n}"]`);
  /** The first project has one session that waits, or one that works; seen from anywhere. */
  const oneThat = (what) => w.until(`document.querySelector('[data-tab="1"] [data-${what}="1"]')`);
  /** The rows of the overview by group, as project, session, words and question. */
  const rows = () =>
    w.js(`[...document.querySelectorAll("h3[data-part]")].map(h=>[h.dataset.part,...[...h.nextElementSibling.querySelectorAll("[data-row]")].map(r=>[r.dataset.row,r.querySelector(".state").innerText])])`);
  const focused = () => w.js(`document.activeElement?.dataset?.row??null`);
  const waiting = () => w.key("KeyJ", "J", 74, 10);

  const paper = join(data, "notices.txt");
  const told = () => (existsSync(paper) ? readFileSync(paper, "utf8").split("\n").filter(Boolean) : []);
  let seen = 0;
  let lost = 0;
  /** What was told to Windows since the last time. A moment is given to what comes late. */
  const news = async (count = 0) => {
    for (let i = 0; i < 200 && told().length < seen + count; i++) await sleep(50);
    await sleep(400);
    const now = await w.js("window.lost?.length??0").catch(() => 0);
    if (now > lost) console.log(`     the window lost the keyboard: ${now - lost}`);
    lost = now;
    const all = told().slice(seen);
    seen += all.length;
    return all;
  };
  /** On a desktop that nobody sees Windows has no window in front, so there every change is one
   * that the user did not see, and what is told of it says nothing. */
  const notices = async (what, count, expected) => {
    if (onScreen(what)) check(what, await news(count), expected);
    else await news();
  };
  const eyes = () => JSON.parse(desktop(w.pid, "Look"));
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|desk-codex-stand-in)\.exe$/.test(p.name));

  w = await open(data, variables);
  await sleep(300);
  // Windows does not take the keyboard from a program that somebody uses.
  if (seenHere && !eyes().focus) throw new Error("another window has the keyboard, and this trial needs it: nothing was tried");
  // Another program that takes the keyboard meanwhile would change what is expected here.
  await w.js(`window.addEventListener("blur",()=>(window.lost??=[]).push(document.querySelector("[aria-selected=true]").innerText))`);
  await notices("at a start what was left is taken away", 1, ["clear"]);

  console.log("The first session, before the eyes");
  await go(1);
  await add("claude-work"); // Сесия 1
  check("made and not started: it says so", await mark(1), [NEVER, "not-known", false]);
  await w.click(".before-start > details summary");
  check("the settings are named where the start is shown", (await words("[data-what=arguments]")).includes("--settings \"‹какво прави сесията, за знака ѝ›\""));
  await w.js(`(()=>{const all=window.said=[];const look=()=>{const m=${markOf(1)}?.[0];if(m!==all.at(-1))all.push(m)};look();
    new MutationObserver(look).observe(document.body,{subtree:true,childList:true,characterData:true,attributes:true})})()`);
  await begin();
  check("the stand-in got the settings, and is held from updating itself", [(await w.js(screen)).includes("[events: 14]"), (await w.js(screen)).includes("[updates off: true]")], [true, true]);
  const first = /--session-id([0-9a-f-]{36})/.exec((await w.js(`${screen}.join("")`)).replace(/\s/g, ""))?.[1];
  await sleep(1200);
  check("its program runs, and nothing is known", [await mark(1), await w.js(standing(1)), await tab(1)], [[UNKNOWN, "not-known", true], "пусната · започнат разговор", ["0", "0", "null"]]);
  await w.line("open");
  await says(1, "Отворена");
  check("then open, and never that it works", await w.js("window.said"), [NEVER, UNKNOWN, "Отворена"]);
  await w.line("work");
  await says(1, "Работи");
  check("works, with one on the tab", [await mark(1), await tab(1), await words("[data-tab='1'] [data-numbers]")], [["Работи", "works", true], ["1", "0", "works"], await words("[data-tab='1'] [data-numbers]")]);
  for (const [word, what] of [["ask", "разрешение за Bash"], ["question", "отговор"], ["plan", "план за одобрение"], ["helper", "разрешение за Edit"]]) {
    await w.line(word);
    await says(1, `Чака те: ${what}`);
    check(`${word}: waits, with since when, and one that waits on the tab`, [(await mark(1)).slice(1), await tab(1)], [["waits", true], ["0", "1", "waits"]]);
    if (word === "ask") await w.picture("1-waits");
    await w.line(word === "helper" ? "work" : "answer");
    await says(1, "Работи");
  }
  await w.line("done");
  await says(1, "Готово");
  check("done", [(await mark(1))[1], (await tab(1)).slice(0, 2)], ["over", ["0", "0"]]);
  await w.line("work");
  await says(1, "Работи");
  await w.line("stop");
  await says(1, "Спряна от теб");
  await w.line("work");
  await says(1, "Работи");
  await w.line("fail");
  await says(1, "Грешка: лимитът е достигнат");
  check("failed", [(await mark(1))[1], await tab(1)], ["failed", ["0", "0", "failed"]]);
  await w.picture("2-failed");
  await notices("all of it before the eyes: no notice", 0, []);

  console.log("The same session, seen from another project");
  await w.line("work");
  await says(1, "Работи");
  // With TRIAL_LATE the look comes only after the answers that are on their way.
  await w.line(`after ${2 + Math.ceil(Number(process.env.TRIAL_LATE ?? 0) / 250)} ask`);
  await go(2);
  check("the tab says that it works", await tab(1), ["1", "0", "works"]);
  await w.until(`document.querySelector('[data-tab="1"] [data-waits="1"]')`);
  check("and then that it waits", await tab(1), ["0", "1", "waits"]);
  await notices("one notice, with the project, the session and the kind", 1, ["show 1 Проект 1 / Сесия 1: Чака те"]);
  await w.picture("3-other-project");
  await go(1);
  await visible();
  await notices("it is before the eyes again: the notice is taken back", 1, ["back 1"]);
  await w.line("answer");
  await says(1, "Работи");
  await w.line("after 2 ask");
  await go(2);
  await oneThat("waits");
  await notices("a new wait: one more", 1, ["show 1 Проект 1 / Сесия 1: Чака те"]);

  console.log("A conversation with Codex that asks");
  await add("codex-work"); // Сесия 2
  check("made and not started", await mark(2), [NEVER, "not-known", false]);
  await w.click(START);
  await w.until(READY);
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
  };
  await says(2, "Отворена");
  await say("ask-command");
  await says(2, "Чака те: искане от Codex");
  await notices("before the eyes: no notice", 0, []);
  await go(0);
  check("both wait on top, the older one first", await rows(), [["waits", ["s1", "Чака те: разрешение за Bash"], ["s2", "Чака те: искане от Codex"]]]);
  // Since „Веднъж“ stands there, the whole command is below the row and not in it.
  check("what Codex asks is with its row", (await w.js(`document.querySelector('[data-below="s2"] [data-is=command]')?.textContent`))?.includes(QUESTION) ?? false);
  check("in the list of projects the same numbers", [await numbers("li[data-project='1']"), await numbers("li[data-project='2']")], [["0", "1", "waits"], ["0", "1", "waits"]]);
  await w.picture("4-overview");
  await w.picture("4-overview-dark", true);
  await w.size(720, 520);
  await sleep(200);
  check("in the smallest window nothing is cut off at the side", await w.js("document.documentElement.scrollWidth<=720"));
  await w.picture("4-overview-small");
  await w.size();
  await notices("a wait that he has seen is not told when he goes away", 0, []);

  console.log("To a session and back");
  await w.click("[data-row='s2']");
  await appears("[data-request]");
  check("the row leads to its project and its session", [await has("[data-tab='2'].front"), await has("[data-session='2'] [aria-selected=true]")], [true, true]);
  await go(0);
  await sleep(200);
  check("back: the same row has the keyboard", await focused(), "s2");
  await w.key("ArrowUp", "ArrowUp", 38);
  await w.key("Enter", "Enter", 13);
  await appears("[data-tab='1'].front");
  await visible();
  check("Enter does the same", await has("[data-session='1'] [aria-selected=true]"));
  await news();

  console.log("Ctrl+Shift+J");
  await w.click(".xterm-screen");
  await waiting();
  await w.until(`document.activeElement?.dataset?.row==="s1"`);
  check("from a terminal", await has("#tab-overview[aria-selected=true]"));
  await go(1);
  await visible();
  await w.click("[data-session='1'] button");
  await waiting();
  await w.until(`document.activeElement?.dataset?.row==="s1"`);
  check("from the list of sessions: the first one that waits", [await has("#tab-overview[aria-selected=true]"), await focused()], [true, "s1"]);
  await go(2);
  await appears("[data-request]");
  await w.click(".panel .write textarea");
  await waiting();
  await w.until(`document.activeElement?.dataset?.row==="s1"`);
  check("from the line of a conversation", true);
  await go(2);
  await w.click("#front [role=treeitem]");
  await appears(".cm-content");
  await w.click(".cm-content");
  await waiting();
  await w.until(`document.activeElement?.dataset?.row==="s1"`);
  check("from the editor", true);
  await w.page("#diagnostics");
  await appears("[data-what=heard]");
  await waiting();
  await w.until(`document.activeElement?.dataset?.row==="s1"`);
  check("from Диагностика", true);
  await w.key("Enter", "Enter", 13);
  await visible();
  check("Enter leads to the session", await has("[data-session='1'] [aria-selected=true]"));

  console.log("Answered while he is elsewhere");
  await w.line("answer");
  await says(1, "Работи");
  await w.line("after 1 ask");
  await go(0);
  await oneThat("waits");
  await notices("the overview open is not the session: a notice", 1, ["show 1 Проект 1 / Сесия 1: Чака те"]);
  await go(1);
  await visible();
  await news(1);
  await w.line("answer");
  await w.line("after 1 ask");
  await w.line("after 1 question");
  await w.line("after 1 answer");
  await go(2);
  await oneThat("waits");
  await oneThat("works");
  await notices("two changes in the same wait give one notice, and the answer takes it back", 2, ["show 1 Проект 1 / Сесия 1: Чака те", "back 1"]);
  await go(1);
  await visible();
  await w.line("answer");
  await w.line("after 1 done");
  await go(2);
  await w.until(`!document.querySelector('[data-tab="1"] [data-works="1"]')`);
  await notices("finished", 1, ["show 1 Проект 1 / Сесия 1: Готово"]);
  await go(0);
  check("ready to be looked at", (await rows()).find(([part]) => part === "review"), ["review", ["s1", "Готово"]]);
  await go(1);
  await visible();
  await go(0);
  if (onScreen("seen: no longer in the list")) check("seen: no longer in the list", (await rows()).some(([part]) => part === "review"), false);
  await news(1);

  if (onScreen("a window that nobody sees: hidden in the corner, put away, and a press on a notice")) {
    console.log("A window that nobody sees");
    await go(1);
    await visible();
    await w.line("work");
    await says(1, "Работи");
    await w.line("after 3 fail");
    w.cross();
    await appears("[data-do=hide]");
    await w.click("[data-do=hide]");
    await notices("the same session, and he does not see it: a notice", 1, ["show 1 Проект 1 / Сесия 1: Грешка"]);
    check("the window is hidden", eyes().visible, false);
    await w.js(`document.querySelector("[data-session='1'] button").blur()`);
    writeFileSync(join(data, "press-1"), "");
    await sleep(1200);
    check("a press brings it back from the corner, to the session", [eyes().visible, await has("[data-tab='1'].front"), await has("[data-session='1'] [aria-selected=true]")], [true, true, true]);
    await news();
    await w.line("work");
    await says(1, "Работи");
    await w.line("after 4 ask");
    desktop(w.pid, "Minimize");
    await notices("minimized", 1, ["show 1 Проект 1 / Сесия 1: Чака те"]);
    await go(2);
    writeFileSync(join(data, "press-1"), "");
    await appears("[data-tab='1'].front");
    await sleep(500);
    check("a press brings it back from there too, from another project", [eyes().visible, await has("[data-session='1'] [aria-selected=true]")], [true, true]);
    await news();
  } else {
    // As that part leaves it: a session that waits.
    await go(1);
    await visible();
    await w.line("work");
    await says(1, "Работи");
    await w.line("ask");
    await says(1, "Чака те: разрешение за Bash");
    await news();
  }

  console.log("The switch");
  await visible();
  await w.line("answer");
  await says(1, "Работи");
  await w.page("#settings");
  await w.click("[data-do=notices]");
  await w.until(`!document.querySelector("[data-do=notices]").checked`);
  await go(1);
  await visible();
  await w.line("after 1 ask");
  await go(2);
  await w.until(`document.querySelector('[data-tab="1"] [data-waits="1"]')`);
  await notices("off: the mark comes, the notice does not", 0, []);
  await w.page("#settings");
  await w.click("[data-do=notices]");
  await w.until(`document.querySelector("[data-do=notices]").checked`);
  await notices("on again: nothing is told of what was before", 0, []);

  console.log("The check of the account");
  await go(1);
  await add("codex-work", "terminal"); // Сесия 3
  await begin();
  await sleep(600);
  check("Codex in a terminal: nothing is known", (await mark(3)).slice(0, 2), [UNKNOWN, "not-known"]);
  await add("claude-personal"); // Сесия 4
  const home = join(data, "profiles/claude-personal");
  execFileSync(join(built, "desk-test-client.exe"), ["--log-in", "out"], { env: { ...process.env, CLAUDE_CONFIG_DIR: home }, stdio: "ignore" });
  await w.click(START);
  await appears("[data-account]");
  await w.until(`${markOf(4)}?.[1]==="waits"`);
  const held = (await mark(4))[0];
  check("a hold is in the mark", held, "Чака те: никой не е влязъл");
  check("and on the tab, with the one that asks", await tab(1), ["0", "2", "waits"]);
  await go(0);
  check("and in the overview", (await rows())[0].find(([key]) => key === "s4"), ["s4", held]);
  await w.picture("5-account");

  console.log("Диагностика");
  await w.page("#diagnostics");
  await appears("[data-diagnostic]");
  await sleep(2500);
  const living = agents().length;
  check("the numbers, who is heard, and the name of the notices", [await words("[data-diagnostic]"), await words("[data-what=heard]"), await words("[data-what=notices-name]"), await words("[data-what=notices-why]"), await has("#four")], [`Задачи в работа: 0 · подадени: 0 · живи процеси: ${living} · в опашката: 0`, "Чува се: сесиите му казват какво правят.", "Windows PowerShell", "В менюто „Старт“ не е записвано нищо, затова известията остават под името Windows PowerShell.", true]);
  const { version } = JSON.parse(readFileSync(join(import.meta.dirname, "../package.json"), "utf8"));
  check("the number of the program, and when it was built", (await words("[data-what=version]")).replace(/\d+ \p{L}+ \d{4} г\., \d\d:\d\d$/u, "…"), `${version}, построена на …`);
  await w.picture("6-diagnostics");

  console.log("A session that the window ends, and one that falls");
  await w.click("#tab-overview");
  await go(1);
  await choose(3);
  await visible();
  await w.line("exit 3");
  await sleep(500);
  check("Codex in a terminal that fell: still nothing is known", (await mark(3))[0], UNKNOWN);
  await add("claude-work"); // Сесия 5
  await begin();
  await w.line("work");
  await says(5, "Работи");
  await news();
  await w.menu("close");
  await w.click(".ask [data-do=yes]");
  await goes(`.sessions-row [data-session='5']`);
  await sleep(1500);
  check("closed by the window: no error, no number", await tab(1), ["0", "2", "waits"]);
  await notices("and no notice", 0, []);
  await w.click("[data-do=closed]");
  await w.click("[data-session='5'] [data-do=reopen]");
  await appears(`.sessions-row [data-session='5']`);
  await choose(5);
  await begin();
  await w.line("open");
  await says(5, "Отворена");
  await w.line("exit 0");
  await says(5, "Приключила");
  check("ended by the user: closed, and no error", (await mark(5))[1], "closed");
  await notices("nor a notice", 0, []);
  await w.click("article .line [data-do=start]");
  await visible();
  await w.line("work");
  await says(5, "Работи");
  await w.line("exit 3");
  await says(5, "Грешка: Claude Code спря неочаквано");
  check("fell while it worked: failed, and the list says with which code", [(await mark(5))[1], (await w.js(standing(5))).startsWith("приключи с код 3")], ["failed", true]);
  await w.click("article .line [data-do=start]");
  await visible();
  await w.until(`${markOf(5)}?.[0]===${JSON.stringify(UNKNOWN)}`);
  await w.line("work");
  await says(5, "Работи");

  console.log("From an event to the mark on the page, measured");
  for (let round = 1; round <= 3; round++) {
    await w.js(`(()=>{const all=window.at=[];const look=()=>{const m=${markOf(5)}?.[0];if(m&&m!==all.at(-1)?.[0])all.push([m,Date.now()])};look();
      window.o?.disconnect();window.o=new MutationObserver(look);window.o.observe(document.querySelector("[data-session='5'] .mark"),{subtree:true,childList:true,characterData:true,attributes:true})})()`);
    const times = [];
    for (let i = 0; i < 20; i++) {
      const [word, what] = i % 2 ? ["answer", "Работи"] : ["ask", "Чака те: разрешение за Bash"];
      await w.line(word);
      await w.until(`window.at.length>${i + 1}`);
      const [got, at] = await w.js(`window.at[${i + 1}]`);
      if (got !== what) check(`${word} gives ${what}`, got, what);
      const said = `${screen}.findLast(r=>r.startsWith("<${word} "))`;
      await sleep(80);
      times.push(at - Number(/\d+/.exec(await w.js(said))[0]));
    }
    console.log(`     ${round}. ${middleOf(times)}`);
  }

  console.log("Closing with work in it, and a new start");
  await news();
  let running = agents();
  w.cross();
  await appears("[data-do=close-all]");
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  check("nothing is left running", await left(running), []);
  await notices("no error and no notice, and what was shown is taken away", 1, ["clear"]);
  const kept = readFileSync(join(data, "marks.json"), "utf8");
  check("what is kept has no name and no text", ["Проект", "Сесия", "claude-", "codex-", "example.com", "Remove-Item", "Bash"].filter((t) => kept.includes(t)), []);
  console.log(`     ${kept}`);
  w = await open(data, variables);
  await sleep(500);
  check("no tab has a number or a colour from before", [await tab(1), await tab(2)], [["0", "0", "null"], ["0", "0", "null"]]);
  await go(1);
  await choose(1);
  check("the marks say what was; a hold of the account is asked anew", [(await mark(1))[0], (await mark(4))[0], (await mark(5))[0]], [`${UNKNOWN}. Преди затварянето те чакаше`, NEVER, `${UNKNOWN}. Преди затварянето работеше`]);
  await w.picture("7-kept");
  await notices("no notice about it", 1, ["clear"]);
  await begin();
  await says(1, UNKNOWN);
  await w.line("clear");
  await says(1, "Отворена");
  await w.line("after 1 ask");
  await go(2);
  await oneThat("waits");
  await notices("a notice is up", 1, ["show 1 Проект 1 / Сесия 1: Чака те"]);

  console.log("A sudden end");
  running = agents();
  w.stop();
  await w.gone();
  await notices("the notice was left", 0, []);
  check("nothing is left running", await left(running), []);
  w = await open(data, variables);
  await notices("and the next start takes it away", 1, ["clear"]);
  await go(1);
  await choose(1);
  await w.click(".before-start > details summary");
  const plan = await words("[data-what=arguments]");
  await begin();
  const shown = (await w.js(`${screen}.slice(0,4).join("")`)).replace(/\s/g, "");
  const number = /--resume ([0-9a-f-]{36})/.exec(plan)?.[1];
  check("Продължи returns to the conversation that Claude Code opened itself", [!!first && !!number && number !== first, shown.includes(number)], [true, true]);
  await w.line("exit 0");
  await says(1, "Приключила");
  await w.close();
  await news();

  console.log("Without the small program");
  const other = join(place, "без малката програма");
  mkdirSync(other);
  for (const name of ["project-desk.exe"]) copyFileSync(join(built, name), join(other, basename(name)));
  check(`(${EVENT} stands beside the built program)`, existsSync(join(built, EVENT)));
  w = await open(data, variables, join(other, "project-desk.exe"));
  await go(1);
  await choose(1);
  await begin();
  check("the session works", (await w.js(screen)).includes("[events: 0]"));
  await w.line("ask");
  await sleep(500);
  check("and its mark says that nothing is known", (await mark(1))[0], UNKNOWN);
  await go(0);
  await w.page("#diagnostics");
  await appears("[data-what=heard]");
  check("Диагностика says why, and has no buttons for the test client", [await words("[data-what=heard]"), await has("#one"), await has("#four")], [`Не се чува: до програмата го няма файла ${EVENT}. Сесиите му работят, но знакът им остава „Още не се знае“.`, false, false]);
  await w.picture("8-deaf");
  await w.click("#tab-overview");
  await go(1);
  await visible();
  await w.line("exit 0");
  await w.until(`${standing(1)}.startsWith("приключи")`);
  await w.close();
});
