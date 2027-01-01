// The window in the corner of the screen, one copy of the program, and the plain terminals:
// `npm run trial:corner`. The agent programs are stand-ins. The plain terminals are real
// Windows PowerShell; on the data of a trial each keeps its history there and not with the
// user. The clicks on the icon and in its menu, and the end of the Windows session, are the
// messages that Windows would send, sent by this script to the window of the trial.
import { existsSync, mkdirSync, readFileSync, rmdirSync } from "node:fs";
import { join } from "node:path";
import { check, desktop, family, left, onScreen, open, place, prepare, screen, sleep, startAgain, text, trial } from "./window.mjs";

const SHOW = 1000;
const CLOSE = 1001;
/** The reporter of crashes of WebView2 is waited for here and in no other trial: one that never ends
 * would be seen. In milliseconds. */
const REPORTER = 300_000;
const dialog = `document.querySelector("dialog[aria-labelledby=closing]")`;
const plain = `[...document.querySelectorAll(".sessions-row [data-place] .name")].map(n=>n.innerText)`;
const ticks = `Math.max(0,...${screen}.map(r=>Number(/^tick (\\d+)$/.exec(r)?.[1]??0)))`;

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const programs = join(place, "двете програми");
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const inherited = { ANTHROPIC_API_KEY: "made-up", CODEX_HOME: "C:\\made-up", OLLAMA_HOST: "made-up", CLAUDECODE: "1" };
  const openIt = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, ...inherited });
  const look = (w) => JSON.parse(desktop(w.pid, "Look"));
  const seen = async (w, visible, front = false) => {
    let now;
    for (let i = 0; i < 10; i++) if ((now = look(w)).visible === visible && (!front || now.front)) break;
    return now;
  };
  const started = (w) => family(w.pid).filter((p) => /^(claude|codex|powershell)\.exe$/.test(p.name)).map((p) => p.id).sort();
  const said = (w, line) => w.until(`${screen}.includes(${JSON.stringify(line)})`);
  const terminal = async (w) => {
    const before = await w.js(`${plain}.length`);
    await w.click("[data-do=terminal]");
    await w.until(`${plain}.length>${before}`);
    // The path is long and takes two lines.
    await w.until(`/PS .*>$/.test(${screen}.join(""))`);
  };
  const session = async (w, account) => {
    await w.make(account, account.startsWith("codex") ? "terminal" : undefined);
    await w.click("article [data-do=start]");
    await w.until(`${screen}.includes("[ready]")`);
  };
  const cross = async (w) => {
    w.cross();
    await w.until(dialog);
  };
  const hide = async (w) => {
    await cross(w);
    await w.click("[data-do=hide]");
    return seen(w, false);
  };

  console.log("A plain terminal");
  let w = await openIt();
  await w.click(`[data-tab="1"] .name`);
  check("the folder is in the bar", (await w.js(text("footer .folder"))).endsWith("\\Моите проекти\\Проект 1"));
  await terminal(w);
  check("it says what it is", (await w.js(text("[data-what=plain]"))).includes("ежедневните ти папки и акаунти"));
  await w.picture("1-plain");
  await w.click("[data-do=noted]");
  await w.line("'in ' + (Split-Path $PWD -Leaf)");
  await said(w, "in Проект 1");
  await w.line("'names ' + @(Get-ChildItem env: | Where-Object Name -match '^(CLAUDE|ANTHROPIC|CODEX|OPENAI|OLLAMA|DISABLE)').Count");
  await said(w, "names 0");
  check("its folder is the project and its variables are clean", true);
  check("its lines went to the history of the trial", readFileSync(join(data, "history.txt"), "utf8").includes("Split-Path $PWD -Leaf"));
  await terminal(w);
  check("a second one, with a name of its own", await w.js(plain), ["Терминал 1", "Терминал 2"]);
  check("it is said once", await w.js(`!!document.querySelector("[data-what=plain]")`), false);
  check("both run", await w.js(`[...document.querySelectorAll(".sessions-row [data-place] .second .live")].map(s=>s.innerText)`), ["пуснат", "пуснат"]);
  check("no account is written beside it", (await w.js(text("[data-place='terminal-1-2']"))).includes("без акаунт"));
  const refused = (name) =>
    w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-terminal|open",{name:${JSON.stringify(name)},columns:80,rows:25,output:"__CHANNEL__:1"}).then(()=>"opened",String)`);
  check("none for a project that is not there", await refused("terminal-99-1"), "Тази програма не е в списъка.");
  check("nor for a folder named by the page", await refused("terminal-C:\\-1"), "Тази програма не е в списъка.");
  await w.click(`[data-tab="2"] .name`);
  rmdirSync(join(folders, "Проект 2"));
  await w.click("[data-do=terminal]");
  await w.until(`document.querySelector("footer [role=alert]")`);
  check("nor for a folder that is gone, with the reason", [await w.js(text("footer [role=alert]")), await w.js(plain)], ["Папката не съществува.", []]);

  console.log("The count in the bar");
  await w.click(`[data-tab="1"] .name`);
  check("both terminals are still there", await w.js(plain), ["Терминал 1", "Терминал 2"]);
  await session(w, "claude-personal");
  await w.line("child");
  await said(w, "<child>");
  await w.click("footer summary");
  await w.until(`document.querySelector("[data-load=sum]") && !document.querySelector("[data-load=sum] [data-what=part]").innerText.includes("мери се")`);
  check("two terminals and a session, each with its row, and the program that the session started", [
    (await w.js(`[...document.querySelectorAll("[data-kind=place]")].map(r=>r.dataset.load.replace(/\\d+$/,"n"))`)).sort(),
    await w.js(`[...document.querySelectorAll("[data-kind=place] [data-what=started],[data-kind=second]")].length`),
  ], [["session-n", "terminal-1-n", "terminal-1-n"], 1]);
  await w.picture("2-count");
  await w.click("footer summary");

  console.log("Into the corner");
  await w.click(`[data-place="terminal-1-1"] button`);
  await w.line("1..400 | ForEach-Object { \"tick $_\"; Start-Sleep -Milliseconds 100 }");
  await w.until(`${ticks}>3`);
  const before = started(w);
  await cross(w);
  check("three ways", await w.js(`[...document.querySelectorAll("dialog .actions button")].map(b=>b.innerText)`), ["Остани", "Скрий в ъгъла", "Спри ги и затвори"]);
  // The stand-in has started itself there, and that one stays.
  check("it names what runs, and the session with a second Claude Code in it", await w.js(`[...document.querySelectorAll("dialog li")].map(l=>l.innerText)`), [
    "Сесия 1 в „Проект 1“", "Терминал 1 в „Проект 1“", "Терминал 2 в „Проект 1“",
    "Сесия 1 в „Проект 1“: Вътре работи и още един Claude Code. Ако той държи фоновите сесии на акаунта, и те ще спрат.",
  ]);
  await w.picture("3-closing");
  if (onScreen("into the corner and back, by a click on the icon, by its menu, by a second start, also from the taskbar")) {
    await w.click("[data-do=hide]");
    check("not on the screen, an icon instead", await seen(w, false).then(({ visible, icon }) => [visible, icon]), [false, true]);
    const then = await w.js(ticks);
    await sleep(3000);
    check("the same programs go on", started(w), before);
    desktop(w.pid, "ClickIcon");
    check("a click on the icon brings it back, and the icon goes", await seen(w, true).then(({ visible, icon }) => [visible, icon]), [true, false]);
    await w.until(`${ticks}>${then + 15}`);
    const rows = (await w.js(screen)).flatMap((r) => /^tick (\d+)$/.exec(r)?.[1] ?? []).map(Number);
    check("what came meanwhile is there, with nothing missing", rows.every((n, i) => !i || n === rows[i - 1] + 1));
    check("the question is gone", await w.js(`!!${dialog}`), false);
    await w.picture("4-back");
    await hide(w);
    desktop(w.pid, "Menu", SHOW);
    check("Покажи in the menu does the same", (await seen(w, true)).visible);

    console.log("A second start");
    await hide(w);
    const again = await startAgain(data);
    check("it ends by itself", again.code, 0);
    const back = await seen(w, true, true);
    check("the hidden window is back, above the others", [back.visible, back.icon, back.front], [true, false, true]);
    // Windows gives it to a program that the user started, and this one was started by a script.
    console.log(`     the keyboard: ${back.focus ? "in it" : "left where it was"}`);
    desktop(w.pid, "Minimize");
    check("(the window is put away to the taskbar)", (await seen(w, false)).visible, false);
    check("a second start ends", (await startAgain(data)).code, 0);
    check("and brings it back from there too", (await seen(w, true, true)).front);
    check("with the same programs", started(w), before);

    console.log("Спри всичко и затвори");
    await hide(w);
    desktop(w.pid, "Menu", CLOSE);
    await w.until(dialog);
    check("it shows the window and asks, with the number", [(await seen(w, true)).visible, (await w.js(text("dialog"))).includes("Пуснати са 3 програми")], [true, true]);
  }
  let all = family(w.pid);
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  // WebView2 sees by itself that its window is gone, on a busy computer after a while.
  check("nothing is left", [await left(all.filter((p) => p.name !== "msedgewebview2.exe")), await left(all, 60_000, REPORTER)], [[], []]);

  console.log("After a restart");
  w = await openIt();
  check("the plain terminals stand in their tabs, and nothing runs in them", [await w.js(plain), started(w)], [["Терминал 1", "Терминал 2"], []]);
  await w.menu("close", "terminal-1-2");
  await w.until(`${plain}.length===1`);
  await w.click(`[data-place="terminal-1-1"] button`);
  await w.click("article [data-do=start]");
  await w.until(`/PS [^>]*>$/.test(${screen}.join(""))`);
  await cross(w);
  check("with only a plain terminal it asks too", await w.js(`[...document.querySelectorAll("dialog li")].map(l=>l.innerText)`), ["Терминал 1 в „Проект 1“"]);
  await w.click("[data-do=stay]");
  await w.menu("close");
  await w.click(".ask [data-do=yes]");
  await w.until(`${plain}.length===0`);
  check("a closed terminal ends", started(w), []);
  await w.close();
  check("with nothing running it closes without a question", true);

  console.log("The end of the Windows session (its messages, sent by the script)");
  for (const hidden of [false, true]) {
    if (hidden && !onScreen("the end of the Windows session while the window is in the corner")) continue;
    w = await openIt();
    await terminal(w);
    await w.line("Start-Process -NoNewWindow ping '-t 127.0.0.1'");
    await w.until(`${screen}.some(r=>r.includes("127.0.0.1:"))`);
    if (hidden) await hide(w);
    all = family(w.pid);
    check("a terminal with a program of its own runs", all.some((p) => p.name.toLowerCase() === "ping.exe"));
    check("the window does not stand in the way", desktop(w.pid, "EndSession"), "True");
    await w.gone();
    // WebView2 sees by itself that its window is gone, on a busy computer after a while.
    const web = all.filter((p) => p.name === "msedgewebview2.exe");
    const at = Date.now();
    check(`${hidden ? "hidden" : "on the screen"}: no program is left`, await left(all.filter((p) => !web.includes(p))), []);
    check("nor anything of WebView2", await left(web, 60_000, REPORTER), []);
    console.log(`     after ${Math.round((Date.now() - at) / 100) / 10} seconds`);
  }

  console.log("Measured: four started stand-ins, one reading each");
  w = await openIt();
  for (const account of ["claude-personal", "claude-work", "codex-personal", "codex-work"]) await session(w, account);
  const memory = async (what) => {
    await sleep(10_000);
    const l = family(w.pid).filter((p) => /project-desk|msedgewebview2/.test(p.name));
    console.log(`     ${what}: ${l.length} processes, ${l.reduce((s, p) => s + p.own, 0)} MB of their own, ${l.reduce((s, p) => s + p.set, 0)} MB working set`);
  };
  await memory("on the screen");
  if (onScreen("the memory in the corner")) {
    await hide(w);
    await memory("in the corner");
    desktop(w.pid, "Menu", CLOSE);
  } else w.cross();
  all = family(w.pid);
  await w.until(dialog);
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  check("nothing is left", [await left(all.filter((p) => p.name !== "msedgewebview2.exe")), await left(all, 60_000, REPORTER)], [[], []]);
  check("nothing was written into the folder of the project", existsSync(join(folders, "Проект 1", "history.txt")), false);
});
