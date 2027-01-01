// Starts sessions in the window, four accounts at once: `npm run trial:terminals`. Claude
// Code and Codex are stand-ins here: copies of the test client, in a folder that is the only
// one in PATH with programs in it. Neither real program is started.
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { began, check, family, left, lettersOf, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const ACCOUNTS = ["claude-personal", "claude-work", "codex-personal", "codex-work"];
const FOR_CODEX = "--no-daemon -c approvals_reviewer=user --ask-for-approval on-request -c check_for_update_on_startup=false";
const state = (id) => `${standing(id)}.split(" · ")[0]`;
const about = text("article .about");

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const [none, both] = ["без програми", "двете програми"].map((n) => join(place, n));
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  mkdirSync(none);
  prepare(data, folders, both);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  // A key of the parent must not reach a session.
  const openWith = (programs) =>
    open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, ANTHROPIC_API_KEY: "made-up", OPENAI_API_KEY: "made-up" });
  const agents = (w) => family(w.pid).filter((p) => /^(claude|codex)\.exe$/.test(p.name));
  const add = async (w, account) => {
    await w.make(account, account.startsWith("codex") ? "terminal" : undefined);
  };
  const choose = async (w, id) => {
    await w.choose(id);
    await w.until(`document.querySelector("[data-do=start]") || document.querySelector(".xterm-rows")`);
  };
  const said = async (w, line) => w.until(`${screen}.includes(${JSON.stringify(line)})`);
  const shown = (w) => w.js(`${screen}.join("")`);
  const inside = (w) => w.js(`document.querySelector("article").innerText`);

  let w = await openWith(both);
  await w.click(`[data-tab="1"] .name`);

  console.log("Before the first start");
  for (const account of ACCOUNTS) await add(w, account);
  check("four sessions made and chosen, nothing started", agents(w), []);
  check("a login is announced", (await w.js(text("[data-what=login]"))).includes("Влизаш ти, в самия терминал"));
  check("whose approvals", (await w.js(about)).includes("одобренията на Codex идват при теб"));
  await w.picture("1-before");

  console.log("Four accounts at once");
  const seen = {};
  for (let id = 1; id <= 4; id++) {
    await choose(w, id);
    await w.click("[data-do=start]");
    await w.until(`${screen}.some(r=>r.startsWith("[updates off"))`);
    await w.line(`echo session ${id}`);
    await said(w, `<session ${id}>`);
    seen[id] = await shown(w);
  }
  await w.line("echo думи, трета точка");
  await said(w, "<думи, трета точка>");
  await w.js(`[...document.querySelectorAll(".xterm-rows > div")].find(r=>r.innerText.includes("<думи")).id="said"`);
  await lettersOf(w)("the terminal", "#said");
  const markers = ACCOUNTS.map((a) => readFileSync(join(data, "profiles", a, "project-desk-marker.txt"), "utf8").trim());
  for (let id = 1; id <= 4; id++) {
    const codex = id > 2;
    check(`${ACCOUNTS[id - 1]}: only its own profile`, markers.map((m) => seen[id].includes(`[${m}]`)), [1, 2, 3, 4].map((n) => n === id));
    check("  only its own output", [1, 2, 3, 4].map((n) => seen[id].includes(`<session ${n}>`)), [1, 2, 3, 4].map((n) => n === id));
    check("  its folder, its arguments", [seen[id].includes("[Проект 1]"), codex ? seen[id].includes(FOR_CODEX) : /\[--session-id [0-9a-f-]{36}\]/.test(seen[id])], [true, true]);
    check("  no key of the parent, no update of Claude Code", [seen[id].includes("API_KEY"), seen[id].includes("[updates off: true]")], [false, !codex]);
  }
  const four = agents(w);
  check("four programs run", four.map((p) => p.name).sort(), ["claude.exe", "claude.exe", "codex.exe", "codex.exe"]);
  check("the list says what is known", await w.js(`[${[1, 2, 3, 4].map(standing)}]`), [
    ...Array(2).fill("пусната · започнат разговор"),
    ...Array(2).fill("пусната · разговорът е в списъка на Codex"),
  ]);
  check("«Работи» is not said", (await inside(w)).includes("Работи"), false);
  await w.picture("2-four");
  await w.picture("3-four-dark", true);

  console.log("Another project, and back");
  const before = await shown(w);
  await w.click(`[data-tab="2"] .name`);
  check("the terminal is not on the page", await w.js(`document.querySelectorAll(".xterm").length`), 0);
  await w.click("#tab-overview");
  check("the row of the project counts them", (await w.js(text(`li[data-project="1"] .live`))), "Пуснати програми: 4");
  await w.click(`li[data-project="1"] [data-do=ask]`);
  check("its removal says that they would stop", (await w.js(text(`li[data-project="1"]`))).includes("Пуснатите в него програми (4) ще спрат веднага."));
  await w.click(`[data-tab="1"] .name`);
  await w.until(`document.querySelector(".xterm-rows")`);
  await said(w, "<session 4>");
  check("the output is still there", await shown(w), before);
  await w.line("echo back");
  await said(w, "<back>");
  check("the same four programs", agents(w).map((p) => p.id).sort(), four.map((p) => p.id).sort());

  console.log("Stopping");
  await w.click("[data-do=interrupt]");
  await w.until(`${state(4)}==="спряна с Ctrl+C"`);
  await choose(w, 3);
  await w.line("child");
  await said(w, "<child>");
  const ending = agents(w).filter((p) => p.name === "codex.exe");
  check("session 3 has a second program", ending.length, 2);
  await w.click("article [data-do=end]");
  await w.until(`document.querySelector(".question")`);
  check("the question counts it", (await w.js(text(".question p"))).includes("още 1 програма"));
  await w.click(".question [data-do=yes]");
  await w.until(`${state(3)}==="спряна оттук"`);
  check("both are gone", await left(ending), []);
  await choose(w, 2);
  await w.line("exit 3");
  await w.until(`${state(2)}==="приключи с код 3"`);
  await w.picture("4-ended");
  const number = (all) => all.match(/[0-9a-f]{8}-[0-9a-f-]{27}/)?.[0];
  await w.click("article .line [data-do=start]");
  await w.until(`${screen}.some(r=>r.includes("--resume"))`);
  check("started again it returns to the same conversation", (await shown(w)).includes(`--resume ${number(seen[2])}`));

  console.log("Closing a session");
  await w.menu("close");
  check("it asks", (await w.js(text(".ask"))).includes("Затварянето я спира веднага"));
  await w.click(".ask [data-do=no]");
  check("Отказ leaves it", await w.js(state(2)), "пусната");
  const second = agents(w).filter((p) => p.name === "claude.exe" && !four.some((f) => f.id === p.id));
  await w.menu("close");
  await w.click(".ask [data-do=yes]");
  await w.until(`!document.querySelector(".sessions-row [data-session='2']")`);
  check("its program ended", [second.length, await left(second)], [1, []]);

  console.log("Closing the window");
  const last = agents(w);
  check("session 1 went on through all this", [last.length, four.some((p) => p.id === last[0]?.id)], [1, true]);
  w.cross();
  await w.until(`document.querySelector("dialog[aria-labelledby=closing]")`);
  check("it names what runs", await w.js(text("dialog ul")), "Сесия 1 в „Проект 1“");
  await w.picture("5-closing");
  await w.click("[data-do=stay]");
  check("Остани leaves the window and the program", [await w.js(`!!document.querySelector("dialog")`), agents(w).map((p) => p.id)], [false, last.map((p) => p.id)]);
  w.cross();
  await w.until(`document.querySelector("dialog[aria-labelledby=closing]")`);
  const all = family(w.pid);
  // The page goes with the window and cannot answer.
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  const drawn = all.filter((p) => p.name === "msedgewebview2.exe");
  check("Спри ги и затвори leaves nothing running", await left(all.filter((p) => !drawn.includes(p))), []);
  // WebView2 sees by itself that its window is gone, on a busy computer after a while.
  check("and nothing of WebView2", await left(drawn, 60_000), []);

  console.log("After a restart");
  w = await openWith(both);
  await choose(w, 1);
  await sleep(500);
  check("nothing starts by itself", agents(w), []);
  check("no login is announced for an account that was started", await w.js(`!!document.querySelector("[data-what=login]")`), false);
  check("the button is Продължи", await w.js(text("[data-do=start]")), "Продължи");
  await w.picture("6-return");
  await w.click("[data-do=start]");
  // The text from before the closing has the same words.
  await w.until(`${began} && ${screen}.some(r=>r.startsWith("[updates off"))`);
  const again = await shown(w);
  check("the same conversation, with the same account", [again.includes(`[--resume ${number(seen[1])}]`), markers.map((m) => again.includes(`[${m}]`))], [true, [true, false, false, false]]);
  await choose(w, 4);
  check("Codex will show its list", (await inside(w)).includes("ще покаже своя списък"));
  await w.click("[data-do=start]");
  await w.until(`${began} && ${screen}.some(r=>r.startsWith("[updates off"))`);
  const list = await shown(w);
  check("through its own list, with the same account", [list.includes("[resume "), list.includes(`${FOR_CODEX.slice(-20)}`), list.includes(`[${markers[3]}]`)], [true, true, true]);
  await w.line("exit 0");
  await w.until(`${state(4)}==="приключи с код 0"`);
  await w.menu("fresh");
  check("a new conversation is asked about first", (await w.js(text(".ask"))).includes("нов разговор"));
  await w.click(".ask [data-do=yes]");
  // It waits until the old text is away.
  await w.until(`document.querySelector("article [data-do=start]:enabled")?.innerText==="Пусни"`);
  await w.click("[data-do=start]");
  await w.until(`${began} && ${screen}.some(r=>r.startsWith("[updates off"))`);
  check("and it starts as a new one", (await shown(w)).includes("[resume "), false);

  console.log("Refused");
  await w.js(`window.__TAURI_INTERNALS__.invoke("change_project",{id:1,name:"Проект 1",group:"",profile:"claude-personal",allowed:["claude-personal"]})`);
  await w.line("exit 0");
  await w.until(`${state(4)}==="приключи с код 0"`);
  await w.click("article .line [data-do=start]");
  // The terminal says first that it was refused; the reason comes a moment later, in its place.
  await w.until(`document.querySelector("article .bad")?.innerText.startsWith("Отказано")`);
  check("an account that is not allowed any more", [await w.js(text("article .bad")), await w.js(state(4)), await w.js(`!!document.querySelector("[data-do=start]")`)], ["Отказано: проектът не разрешава този акаунт.", "не е пусната", false]);
  await w.picture("7-refused");
  await choose(w, 1);
  await w.line("exit 0");
  await w.until(`${state(1)}==="приключи с код 0"`);
  await w.close();
  w = await openWith(none);
  await w.click(`[data-session="1"] button`);
  await w.until(`document.querySelector("article .bad")`);
  check("a program that is not there", [await w.js(text("article .bad")), await w.js(`!!document.querySelector("[data-do=start]")`)], ["Claude Code не е намерен на този компютър.", false]);
  await w.close();

  console.log("Measured, with stand-ins");
  const db = new DatabaseSync(join(data, "project-desk.sqlite"));
  check("four accounts were started", db.prepare("SELECT profile FROM started_accounts ORDER BY profile").all().map((r) => r.profile), ACCOUNTS);
  db.close();
  w = await openWith(both);
  await w.click(`[data-tab="2"] .name`);
  const times = [];
  for (let n = 0; n < 4; n++) {
    await add(w, ACCOUNTS[n]);
    times.push(
      await w.js(`(async()=>{const t=performance.now();document.querySelector("[data-do=start]").click();
        while(!${screen}.includes("[ready]"))await new Promise(r=>requestAnimationFrame(r));
        return performance.now()-t})()`),
    );
  }
  const three = times.slice(0, 3).map(Math.round);
  console.log(`     from Пусни to the first output: ${three.join(", ")} ms; median ${[...three].sort((a, b) => a - b)[1]}, peak ${Math.max(...three)}`);
  await sleep(8000);
  const now = family(w.pid);
  const window = now.filter((p) => /project-desk|msedgewebview2/.test(p.name));
  for (const [what, l] of [["the window", window], ["the four programs with their consoles", now.filter((p) => !window.includes(p))]])
    console.log(`     four started, one reading, ${what}: ${l.length} processes, ${l.reduce((s, p) => s + p.own, 0)} MB of their own, ${l.reduce((s, p) => s + p.set, 0)} MB working set`);
  w.cross();
  await w.until(`document.querySelector("[data-do=close-all]")`);
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  const web = now.filter((p) => p.name === "msedgewebview2.exe");
  check("no program is left running", await left(now.filter((p) => !web.includes(p))), []);
  check("nor anything of WebView2", await left(web, 60_000), []);
});
