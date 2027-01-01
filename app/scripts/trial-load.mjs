// What each session takes of the computer, in „Процеси“, „Спри“ there, and what is said before a stop that
// could end the work of others: `npm run trial:load`. The agent programs are
// stand-ins; the plain terminal is a real Windows PowerShell with the history of the trial.
//   node scripts/trial-load.mjs [folder for pictures]
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, check, family, left, middleOf, open, place, prepare, screen, sleep, trial } from "./window.mjs";

const PART = "[data-what=part]";
const MB = /^[\d\s]+ MB$/;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of ["Магазин", "Статии"]) mkdirSync(join(folders, n), { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(programs, "desk-claude-plays.exe"));
  for (const account of ["claude-work", "claude-personal"]) writeFileSync(join(data, "profiles", account, "stand-in.txt"), "started commands remembers");
  writeFileSync(join(data, "profiles/codex-work/stand-in.txt"), "record started");
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const has = (selector) => w.js(`!!document.querySelector(${JSON.stringify(selector)})`);
  const words = (selector) => w.js(`document.querySelector(${JSON.stringify(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
  const rows = () => w.js(`[...document.querySelectorAll("[data-load]")].map(r=>({key:r.dataset.load,kind:r.dataset.kind,cells:[...r.children].map(c=>c.innerText.replace(/\\s+/g," ").trim())}))`);
  const row = async (key) => (await rows()).find((r) => r.key === key)?.cells;
  const toggle = () => w.click("footer details summary");
  const measured = () => w.until(`document.querySelector("[data-load=sum] ${PART}") && ![...document.querySelectorAll("[data-load] ${PART}")].some(p=>p.innerText.includes("мери се"))`);
  const session = async (account, way) => {
    await w.make(account, way);
    await w.click("article [data-do=start]");
    if (way === "terminal") return w.until(`${screen}.includes("[ready]")`);
    await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
    if (await has("[data-is=trust]")) {
      // The settings of the folder are read first.
      await w.until(`document.querySelector("[data-do=trust-yes]")?.disabled===false`);
      await w.click("[data-do=trust-yes]");
    }
    await w.until(`document.querySelector(".panel[data-ready=true]")`);
  };
  /** The keyboard to the terminal in front; the list lies over the middle of it. */
  const write = () => w.js(`document.querySelector(".xterm-helper-textarea").focus()`);
  /** How often the page asked Rust, from now on. */
  await w.js(`(()=>{const own=window.__TAURI_INTERNALS__.invoke;window.asked=0;window.__TAURI_INTERNALS__.invoke=(name,...rest)=>{if(name==="load_now")window.asked++;return own(name,...rest)}})()`);

  console.log("The rows");
  await w.click('[data-tab="1"] .name');
  await session("claude-work", "terminal");
  await session("claude-personal", "conversation");
  await session("codex-work", "conversation");
  await w.click("[data-do=terminal]");
  await w.until(`/PS .*>$/.test(${screen}.join(""))`);
  await sleep(3000);
  check("nothing is asked while the list is closed", await w.js("window.asked"), 0);
  await toggle();
  await w.until(`document.querySelector("[data-load=sum]")`);
  check("the memory is there at once, a share of the processor is not", [(await rows()).every((r) => MB.test(r.cells[1])), await words(`[data-load=sum] ${PART}`)], [true, "мери се"]);
  await measured();
  const all = await rows();
  console.log(all.map((r) => `     ${r.cells.join(" | ")}`).join("\n"));
  check("a row for each session and terminal, one for all, and the sum", all.map((r) => r.kind), ["place", "place", "place", "place", "rest", "sum"]);
  check("they are called as on the tabs, with the account", all.slice(0, 4).map((r) => r.cells[0]), [
    "Магазин · Сесия 1 Claude Code · Служебен", "Магазин · Сесия 2 Claude Code · Личен", "Магазин · Сесия 3 Codex · Служебен", "Магазин · Терминал 1 без акаунт",
  ]);
  const number = (cell) => Number(cell.replace(/\D/g, ""));
  const sum = all.slice(0, -1).reduce((n, r) => n + number(r.cells[1]), 0);
  // Each is rounded by itself.
  check("the sum is that of the rows", Math.abs(sum - number(all.at(-1).cells[1])) <= all.length, true);
  const load = () => w.js(`window.__TAURI_INTERNALS__.invoke("load_now",{anew:false})`);
  const whole = (now, what) => [...now.places, ...now.seconds, now.rest].reduce((n, r) => n + r[what], 0) / 1024 / 1024;
  const [asked, processes] = [whole(await load(), "asked"), family(w.pid).reduce((n, p) => n + p.own, 0)];
  console.log(`     asked for: here ${Math.round(asked)} MB, the family of the window by another question ${processes} MB`);
  check("what was asked for is what another question says of the whole family, to one in ten", Math.abs(processes - asked) < processes * 0.1, true);
  // The counter behind the column „Memory“ of Task Manager: the private working set.
  const counted = () => {
    const ask = "Get-CimInstance Win32_PerfRawData_PerfProc_Process | Select-Object IDProcess,WorkingSetPrivate | ConvertTo-Json -Compress";
    const all = JSON.parse(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", ask], { encoding: "utf8", timeout: 60_000, maxBuffer: 1e8 }));
    const memory = new Map(all.map((p) => [p.IDProcess, p.WorkingSetPrivate]));
    return family(w.pid).reduce((n, p) => n + (memory.get(p.id) ?? 0), 0) / 1024 / 1024;
  };
  // The page gives memory back while it rests: the two are compared when nothing moved in between.
  let first, theirs, last;
  for (let i = 0; i < 6 && !(Math.abs(first - last) < first * 0.02); i++) [first, theirs, last] = [whole(await load(), "memory"), counted(), whole(await load(), "memory")];
  console.log(`     private memory in RAM: here ${Math.round(first)} and ${Math.round(last)} MB, by the counter of Task Manager between them ${Math.round(theirs)} MB`);
  check("the sum is that of the counter of Task Manager, to one in twenty", Math.abs((first + last) / 2 - theirs) < theirs * 0.05, true);
  check("the list is inside the window", await w.js(`(()=>{const b=document.querySelector("[data-what=processes]").getBoundingClientRect();return b.left>=0&&b.right<=innerWidth&&b.top>=0&&b.bottom<=innerHeight})()`));
  await w.picture("1-rows");
  await w.picture("1-rows-dark", true);

  console.log("One that works");
  await write();
  await w.line("$t=[DateTime]::Now.AddSeconds(9);while([DateTime]::Now -lt $t){}");
  await sleep(5000);
  const terminal = all[3].key;
  const busy = number((await row(terminal))[2]);
  check("a terminal that works has a share, and the sessions at rest have next to none", [busy >= 3, (await row(all[0].key))[2]], [true, "0%"]);
  console.log(`     one processor kept busy: ${busy}% of the computer`);

  console.log("What a session started");
  await w.choose(1);
  await write();
  await w.line("child");
  await w.until(`document.querySelector("[data-load='session-1'] [data-what=started]")`);
  check("it is named", await words("[data-load='session-1'] [data-what=started]"), "пуснала е още 1: claude.exe");
  // The stand-in starts itself, and stays: from here it cannot be told from a service of the account.
  await w.until(`document.querySelector("[data-kind=second]")`);
  const second = (await rows()).find((r) => r.kind === "second").cells;
  check("a second Claude Code that stays gets a row of its own, and it is said why", [second[0], second[3], await has("[data-load='session-1'] [data-what=started]")], [
    "Още един Claude Code пуснат от Магазин · Сесия 1", "Не се дели: може да работи и за други сесии на акаунта", false,
  ]);
  await w.picture("2-second");
  await w.picture("2-second-dark", true);

  console.log("What is said before a stop");
  const other = "Вътре работи и още един Claude Code. Ако той държи фоновите сесии на акаунта, и те ще спрат.";
  check("a session with a second program is not to be stopped here", await has("[data-load='session-1'] [data-do=stop-session]"), false);
  await toggle();
  await w.click("article [data-do=end]");
  await w.until(`document.querySelector(".question [data-what=warning]")`);
  check("before the end of the process", await words(".question [data-what=warning]"), other);
  await w.picture("3-before-the-end");
  await w.click(".question [data-do=no]");
  await w.menu("close");
  await w.until(`document.querySelector(".ask [data-what=warning]")`);
  check("before the closing of the tab", await words(".ask [data-what=warning]"), other);
  await w.picture("3-before-the-tab");
  await w.click(".ask [data-do=no]");
  w.cross();
  await w.until(`document.querySelector("dialog [data-what=seconds]")`);
  check("before the closing of the window, with the name of the session", await words("dialog [data-what=seconds]"), `Сесия 1 в „Магазин“: ${other}`);
  await w.picture("3-before-the-window");
  await w.picture("3-before-the-window-dark", true);
  await w.click("dialog [data-do=stay]");

  console.log("„Спри“");
  await w.choose(2);
  await toggle();
  await measured();
  const stop = (id) => `[data-load='session-${id}'] [data-do=stop-session]`;
  check("one in which nothing was said has nothing to go on with", [await has(stop(2)), await has(stop(3))], [false, false]);
  await toggle();
  await w.click(".panel .write textarea");
  await w.type("hello");
  await w.key("Enter", "Enter", 13);
  await w.until(`document.querySelector('[data-session="2"] [data-mark][data-class="over"]')`);
  await toggle();
  await w.until(`document.querySelector("${stop(2)}")`);
  check("after a turn that ended it can be stopped, and it is said", await words("[data-load='session-2'] [data-what=can-stop]"), "Може да се спре.");
  await w.picture("4-can-stop");
  await w.picture("4-can-stop-dark", true);
  await w.click(stop(2));
  await w.until(`!document.querySelector("[data-load='session-2']")`);
  check("it stops at once, with no question, and its tab stays with „Продължи“", [await has("dialog[open], .ask, .panel [data-do=end-yes]"), await has('[data-at="session-2"]'), await words("article [data-do=start]")], [false, true, "Продължи"]);
  check("the others go on", (await rows()).filter((r) => r.kind === "place").map((r) => r.key).filter((key) => key.startsWith("session-")), ["session-1", "session-3"]);

  console.log("Closed again, and the cost");
  const times = await w.js(`(async()=>{const all=[];for(let i=0;i<30;i++){const t=performance.now();await window.__TAURI_INTERNALS__.invoke("load_now",{anew:false});all.push(performance.now()-t);await new Promise(r=>setTimeout(r,50))}return all})()`);
  console.log(`     one question from the page and back, ${middleOf(times)}`);
  await toggle();
  const before = await w.js("window.asked");
  await sleep(5000);
  check("nothing more is asked", (await w.js("window.asked")) - before, 0);

  const processesOfIt = family(w.pid);
  w.cross();
  await w.until(`document.querySelector("dialog [data-do=close-all]")`);
  void w.click("dialog [data-do=close-all]").catch(() => {});
  await w.gone();
  check("nothing is left", await left(processesOfIt), []);
});
