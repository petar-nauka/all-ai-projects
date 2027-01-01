// Two sessions of a project side by side: `npm run trial:two`. Claude Code and Codex are stand-ins;
// the plain terminal is a real Windows PowerShell with a history of the trial. Everybody and
// everything in it is made up. How often a program is told of a new size is read on its way out of
// the page, and the size itself from PowerShell.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { began, check, family, left, mayBeGone, open, place, prepare, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const [CTRL, SHIFT] = [2, 8];
const BOTH = CTRL + SHIFT;
/** As in src/lib/room.svelte.ts. */
const HALF = 300;
const half = (side) => `[data-half=${side}]`;
const [LEFT, RIGHT] = ["left", "right"].map(half);
const line = (side) => `${half(side)} :is(.terminal, .talk) textarea`;
const BETWEEN = "[data-border=halves]";
const STAND_INS = /^(codex|claude|desk-codex-stand-in)\.exe$/;

/** The halves on the page: which, whose, and which of them is in front. */
const halves = `[...document.querySelectorAll("[data-half]")].map(h=>[h.dataset.half,h.dataset.shows,h.dataset.front!==undefined])`;
/** What the row of tabs says of them. */
const inRow = `[...document.querySelectorAll(".sessions-row [data-side]")].map(t=>[t.dataset.at,t.querySelector(".where").ariaLabel]).sort((a,b)=>a[1].localeCompare(b[1],"bg"))`;
const chosen = `document.querySelector(".sessions-row [role=tab][aria-selected=true]")?.closest("[data-at]").dataset.at`;
/** The half with the keyboard, and whether that is where one writes. */
const keyboard = `(e=>[e?.closest("[data-half]")?.dataset.half??null,!!e?.closest(".terminal, .talk")&&e.tagName==="TEXTAREA"])(document.activeElement)`;
const sizes = `[...document.querySelectorAll("[data-half]")].map(h=>Math.round(h.getBoundingClientRect().width))`;
const rows = (side) => `[...(document.querySelector('${half(side)} .xterm-rows')?.children??[])].map(r=>r.innerText.replaceAll("\\u00a0"," ").trimEnd()).filter(Boolean)`;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of [1, 2]) {
    mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
    writeFileSync(join(folders, `Проект ${n}`, "бележка.md"), "Ред за Codex\n");
  }
  const home = (account) => join(data, "profiles", account);
  mkdirSync(home("codex-work"), { recursive: true });
  writeFileSync(join(home("codex-work"), "stand-in.txt"), "record started ");
  prepare(data, folders, programs);
  // This one understands a paste, and writes down every byte that it gets.
  writeFileSync(join(home("claude-work"), "received.txt"), "");
  const received = () => readFileSync(join(home("claude-work"), "received.txt"), "utf8");
  const said = () => {
    const file = join(home("codex-work"), "record.jsonl");
    const lines = existsSync(file) ? readFileSync(file, "utf8").split("\n").filter((l) => l.startsWith("client ")) : [];
    return lines.map((l) => JSON.parse(l.slice(7))).filter((m) => m.method === "turn/start").map((m) => m.params.input[0].text);
  };

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  /** Waits for it, and the last look says what was there when it never came. */
  const becomes = async (what, expression, expected) => {
    await w.until(`JSON.stringify(${expression})===${q(q(expected))}`).catch(() => {});
    check(what, await w.js(expression), expected);
  };
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const tab = (at) => w.click(`[data-at="${at}"] [role=tab]`);
  const split = () => w.key("Backslash", "\\", 220, BOTH);
  const toLeft = () => w.key("BracketLeft", "[", 219, BOTH);
  const toRight = () => w.key("BracketRight", "]", 221, BOTH);
  const shows = (side, what) => w.until(`${rows(side)}.some(r=>r.includes(${q(what)}))`);
  const agents = () => family(w.pid).filter((p) => STAND_INS.test(p.name)).length;
  const seesTwo = (at, right, front = "left") => [["left", at, front === "left"], ["right", right, front === "right"]];
  const enter = () => w.key("Enter", "Enter", 13);
  const claude = async (account) => {
    if (account) await w.make(account);
    await press("[data-front] [data-do=start]");
    await w.until(`${began} && document.querySelector("[data-front] .xterm-rows")?.innerText.includes("[events:")`);
  };

  console.log("1. A conversation with Codex beside a session with Claude Code");
  w = await start();
  await w.size(1700, 1000);
  await w.click(`[data-tab="1"] .name`);
  await claude("claude-work"); // 1, takes a paste
  const across = `document.querySelector("article .line").clientWidth`;
  for (let wide = 1300; (await w.js(across)) > 460 && wide > 700; wide -= 40) await w.size(wide, 800);
  check("in a narrow place the line above a session still says whose account it is, whole, and how the session stands", await w.js(`(l=>{const a=l.querySelector(".about"),m=l.querySelector(".mark");return [a.innerText.trim(),a.scrollWidth<=a.clientWidth,m.getBoundingClientRect().width>60,l.scrollWidth<=l.clientWidth]})(document.querySelector("article .line"))`), ["Служебен", true, true, true]);
  console.log(`     ${await w.js(across)} points`);
  await w.picture("0-narrow-line");
  await w.size(1700, 1000);
  await w.menu("");
  check("with one tab there is nothing to put beside it", await has("[role=menu] [data-do=beside]"));
  await w.click("[role=menu] [data-do=beside]");
  await appears("[data-what=row-problem]");
  check("and it says so", [(await words("[data-what=row-problem] span")).startsWith("Няма друга сесия"), await w.js(halves)], [true, [["whole", "session-1", true]]]);
  await w.click("[data-what=row-problem] button");
  await w.make("codex-work", "conversation"); // 2
  const says = `document.querySelector("[data-what=login]")?.innerText??""`;
  check("an account that was never started from here: it says so", (await w.js(says)).includes("още не е пускан оттук"));
  await press("[data-front] [data-do=start]");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  // 3, first as another one of Codex, then as Claude Code.
  await w.make("codex-work", "conversation");
  check("once a conversation was opened it was started, though nothing was said in it", await w.js(says), "");
  await w.click("input[name=program][value=claude-code]");
  const offered = `[...document.querySelectorAll("input[name=account]")].map(i=>[i.value,i.closest("label").querySelector(".soft")?.innerText??""])`;
  await becomes("the account that was used last is first, and it says why, beside the default one", offered, [["claude-work", "използван последно тук"], ["claude-personal", "по подразбиране"]]);
  await w.click("input[name=account][value=claude-personal]");
  await w.until(`document.querySelector("input[name=account][value=claude-personal]").checked`);
  await claude();
  await w.line("rows 40");
  await w.until(`document.querySelector("[data-front] .xterm-rows")?.innerText.includes("<rows")`);
  const running = agents();
  check("one at a time: no half is marked", [await w.js(halves), await w.js(inRow)], [[["whole", "session-3", true]], []]);
  await tab("session-1");
  await becomes("the first one is in front, with the keyboard", `[${halves},${keyboard}]`, [[["whole", "session-1", true]], ["whole", true]]);
  await w.js(`document.querySelector(".xterm").dataset.same="1"`);
  await w.menu("beside", "session-2");
  await becomes("„Покажи отдясно“ on another tab: that one is at the right", halves, seesTwo("session-1", "session-2"));
  await becomes("the keyboard is where it was, in the terminal", keyboard, ["left", true]);
  const inBar = text("footer [data-what=account]");
  await becomes("the bar at the bottom names the account of the one in front", inBar, "Claude · Служебен");
  check("and that is the same terminal, not one made anew", await has(`${LEFT} .xterm[data-same]`));
  const before = received();
  await w.line("echo наляво");
  await shows("left", "<наляво>");
  check("what is typed goes to it, and Codex got nothing", [received().slice(before.length), said()], ["echo наляво\r", []]);

  console.log("2. The row of tabs, a third tab, and the key that moves the keyboard");
  const labels = (one, two, front) => [[one, `в лявата половина${front === "left" ? ", с клавиатурата" : ""}`], [two, `в дясната половина${front === "right" ? ", с клавиатурата" : ""}`]].sort((a, b) => a[1].localeCompare(b[1], "bg"));
  check("the two tabs say which half is theirs and which has the keyboard", await w.js(inRow), labels("session-1", "session-2", "left"));
  const drawn = (at) => w.js(`(t=>[getComputedStyle(t).borderTopStyle,getComputedStyle(t.querySelector(".name")).fontWeight,!!t.querySelector("[data-do=tab-menu]"),t.querySelector(".where").classList.contains("right")])(document.querySelector('[data-at="${at}"]'))`);
  // A look with a front tab that is a ground of its own gives it no line above: the other three stay.
  const lined = !(await w.js(`getComputedStyle(document.documentElement).getPropertyValue("--f-session-front-line").trim().startsWith("0")`));
  check(`by more than a colour: ${lined ? "the line above, " : ""}the weight of the name, the button of the menu, the small sign`, [await drawn("session-1"), await drawn("session-2")], [[lined ? "solid" : "none", "600", true, false], [lined ? "dashed" : "none", "400", false, true]]);
  /** The room between the two halves as it is on the screen: each look has its own. */
  const between = await w.js(`(([a,b])=>Math.round(b.left-a.right))(["left","right"].map(h=>document.querySelector(\`[data-half=\${h}]\`).getBoundingClientRect()))`);
  check("in the line above each half nothing lies over anything else, and something of the account is seen", await w.js(`[...document.querySelectorAll("[data-half] article .line")].map(l=>{const seen=[...l.querySelectorAll(".mark > *, .about, summary, button")].filter(e=>e.getClientRects().length).map(e=>e.getBoundingClientRect());return [seen.every((r,i)=>seen.slice(i+1).every(s=>r.right<=s.left+1||s.right<=r.left+1||r.bottom<=s.top+1||s.bottom<=r.top+1)),l.querySelector(".about").clientWidth>20]})`), [[true, true], [true, true]]);
  await w.picture("1-terminal-and-codex");
  await w.picture("1-terminal-and-codex-dark", true);
  await toRight();
  await becomes("Ctrl+Shift+] : the keyboard goes to the line of the conversation", `[${halves},${keyboard}]`, [seesTwo("session-1", "session-2", "right"), ["right", true]]);
  check("the row says it too", await w.js(inRow), labels("session-1", "session-2", "right"));
  const quiet = received();
  await w.type("надясно");
  await enter();
  await w.until(`document.querySelector("${RIGHT} .list")?.innerText.includes("надясно")`);
  check("what is typed goes to Codex, and the terminal got nothing", [said().at(-1), received() === quiet], ["надясно", true]);
  await toLeft();
  await becomes("Ctrl+Shift+[ : back", `[${halves},${keyboard}]`, [seesTwo("session-1", "session-2"), ["left", true]]);
  await w.click(`${RIGHT} .list`);
  await becomes("a press in a half makes it the one in front", halves, seesTwo("session-1", "session-2", "right"));
  await tab("session-1");
  await becomes("a press on the tab of the other half moves the keyboard and nothing else", `[${halves},${keyboard}]`, [seesTwo("session-1", "session-2"), ["left", true]]);
  await toRight();
  await tab("session-3");
  await becomes("a press on a third tab puts it into the half with the keyboard", `[${halves},${keyboard}]`, [seesTwo("session-1", "session-3", "right"), ["right", true]]);
  await shows("right", "<rows 40>");
  await w.line("echo трета");
  await shows("right", "<трета>");
  check("two terminals, each with its own text", [await w.js(`${rows("left")}.some(r=>r.includes("<трета>"))`), await w.js(`${rows("right")}.some(r=>r.includes("<наляво>"))`)], [false, false]);
  check("all programs still run", agents(), running);
  await w.picture("2-two-terminals");

  console.log("3. Back to one");
  await split();
  await becomes("the same key: the one with the keyboard has the whole place", `[${halves},${keyboard}]`, [[["whole", "session-3", true]], ["whole", true]]);
  await split();
  await becomes("and again: the same two, as they were", `[${halves},${keyboard}]`, [seesTwo("session-1", "session-3", "right"), ["right", true]]);
  await w.menu("beside", "session-1");
  await becomes("„Покажи само тази“ on the tab of the other half", `[${halves},${keyboard}]`, [[["whole", "session-1", true]], ["whole", true]]);
  await w.menu("beside", "session-2");
  await becomes("Codex again at the right", halves, seesTwo("session-1", "session-2"));
  await w.click(`${RIGHT} [data-do=half-away]`);
  await becomes("the cross of a half takes the session out of it", `[${halves},${keyboard}]`, [[["whole", "session-1", true]], ["whole", true]]);
  check("nothing was ended by any of these", [agents(), (await w.js(standing(2))).startsWith("пуснат"), (await w.js(standing(3))).startsWith("пусната")], [running, true, true]);
  check("the text of the terminal is there", await w.js(`${rows("whole")}.some(r=>r.includes("<наляво>"))`));
  await w.click("[data-new=terminal]");
  await w.until(`/PS .*>$/.test(${rows("whole")}.join(""))`);
  if (await has("[data-do=noted]")) await w.click("[data-do=noted]");
  const plain = await w.js(chosen);
  await tab("session-1");
  await w.menu("beside", plain);
  await becomes("a plain terminal at the right", halves, seesTwo("session-1", plain));
  await w.menu("close", plain);
  await press("[role=alertdialog] [data-do=yes]");
  await becomes("closed: the other one has the whole place", halves, [["whole", "session-1", true]]);
  await w.menu("beside", "session-3");
  await becomes("two again", halves, seesTwo("session-1", "session-3"));
  await toRight();
  await becomes("the keyboard is at the right", keyboard, ["right", true]);
  await w.menu("close", "session-3");
  await press("[role=alertdialog] [data-do=yes]");
  await becomes("the one with the keyboard is closed: the other one stays, and is in front", `[${halves},${chosen}]`, [[["whole", "session-1", true]], "session-1"]);
  await w.until(`document.querySelector("[data-what=closed]")?.innerText==="1"`);
  const terminals = () => family(w.pid).filter((p) => p.name === "claude.exe").length;
  for (let i = 0; i < 40 && terminals() > 1; i++) await sleep(250);
  check("only the closed session was ended", [terminals(), (await w.js(standing(1))).startsWith("пусната"), (await w.js(standing(2))).startsWith("пуснат")], [1, true, true]);

  console.log("4. The line between the halves");
  await w.menu("beside", "session-2");
  await becomes("two halves", halves, seesTwo("session-1", "session-2"));
  const [l, r] = await w.js(sizes);
  check("equal at first", Math.abs(l - r) <= 1);
  await w.drag(BETWEEN, 160);
  await w.until(`Math.abs(${sizes}[0]-${l + 160})<=2`);
  check("with the mouse", true);
  await w.js(`document.querySelector(${q(BETWEEN)}).focus()`);
  await w.key("ArrowLeft", "ArrowLeft", 37);
  await w.key("ArrowLeft", "ArrowLeft", 37);
  await w.until(`Math.abs(${sizes}[0]-${l + 112})<=2`);
  check("with the arrows", true);
  /** Of the line above a session: its buttons and those that cannot be pressed where they stand;
   * whether the state and the account are read; whether anything goes out of the place. */
  const lineOf = (side) => `(h=>{const l=h.querySelector("article .line"),b=h.getBoundingClientRect(),all=[...l.querySelectorAll("button")].filter(e=>e.getClientRects().length);
    const lost=all.filter(e=>{const r=e.getBoundingClientRect();return r.left<b.left-1||r.right>b.right+1||document.elementFromPoint(r.left+r.width/2,r.top+r.height/2)?.closest("button")!==e});
    const a=l.querySelector(".about"),s=h.closest("section");
    return [all.length,lost.map(e=>e.ariaLabel??e.innerText),l.querySelector(".mark").getBoundingClientRect().width>40,a.clientWidth>40&&a.scrollWidth<=a.clientWidth,s.scrollWidth<=s.clientWidth]})(document.querySelector(${q(half(side))}))`;
  await w.drag(BETWEEN, 1500);
  await becomes("it stops where a half has its least width", `${sizes}[1]`, HALF);
  await becomes("the line of a conversation that runs is whole there: every button, the state and the account", lineOf("right"), [5, [], true, true, true]);
  await w.picture("4-least-right");
  await w.drag(BETWEEN, -1600);
  await becomes("at the left too", `${sizes}[0]`, HALF);
  await tab("session-2");
  await w.menu("beside", "session-2");
  await w.menu("beside", "session-1");
  await becomes("the conversation at the left", halves, seesTwo("session-2", "session-1"));
  await becomes("its line is whole there too", `[${sizes}[0],${lineOf("left")}]`, [HALF, [4, [], true, true, true]]);
  await w.picture("4-least-left");
  await w.menu("beside", "session-2");
  await tab("session-1");
  await w.menu("beside", "session-2");
  await becomes("back", halves, seesTwo("session-1", "session-2"));
  const at = await w.js(`(b=>[b.x+b.width/2,b.y+b.height/2])(document.querySelector(${q(BETWEEN)}).getBoundingClientRect())`);
  for (const clickCount of [1, 2])
    for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x: at[0], y: at[1], button: "left", clickCount });
  await w.until(`Math.abs(${sizes}[0]-${sizes}[1])<=1`);
  check("a double press makes them equal", true);
  await w.drag(BETWEEN, 130);
  await w.until(`${sizes}[0]-${sizes}[1]>200`);
  await tab("session-1");

  console.log("5. A terminal in a half is whole");
  await w.click("[data-new=terminal]");
  await w.until(`!(${chosen}??"session-").startsWith("session-")`);
  const shell = await w.js(chosen);
  await w.until(`/PS .*>$/.test(${rows("left")}.join(""))`);
  await becomes("a new terminal comes into the half with the keyboard", halves, seesTwo(shell, "session-2"));
  await w.menu("beside", "session-1");
  await becomes("PowerShell and Claude Code side by side", `[${halves},${keyboard}]`, [seesTwo(shell, "session-1"), ["left", true]]);
  await w.line("1..60 | ForEach-Object { 'ред {0:d2} от PowerShell, цял до края' -f $_ }");
  await shows("left", "ред 60 от");
  await toRight();
  await becomes("the keyboard is with Claude Code", keyboard, ["right", true]);
  await w.line("rows 60");
  await shows("right", "<rows 60>");
  await w.js(`(()=>{window.told=[];const real=window.fetch;window.fetch=(a,b)=>{const u=decodeURIComponent(String(a?.url??a));if(/desk-terminal\\|resize$/.test(u))window.told.push(JSON.parse(typeof b.body==="string"?b.body:new TextDecoder().decode(b.body)));return real(a,b)}})()`);
  const told = [];
  for (const by of [90, -150, 200, -60, -170, 120, 45, -80, 160, -110]) {
    const was = await w.js("window.told.length");
    await w.drag(BETWEEN, by);
    await w.until(`window.told.length>=${was + 2}`);
    // What comes late would be one time too many.
    await sleep(700);
    told.push((await w.js("window.told.length")) - was);
  }
  check("ten drags: each of the two programs is told of its new size once each time", told, Array(10).fill(2));
  {
    // Held on the way for longer than a terminal waits before it tells a new size.
    const [x, y] = await w.js(`(b=>[b.x+b.width/2,b.y+b.height/2])(document.querySelector(${q(BETWEEN)}).getBoundingClientRect())`);
    const held = (type, by, buttons) => w.send("Input.dispatchMouseEvent", { type, x: x + by, y, button: "left", buttons, clickCount: 1 });
    const [before, was] = [await w.js(sizes), await w.js("window.told.length")];
    await held("mousePressed", 0, 1);
    for (const by of [40, 80]) {
      await held("mouseMoved", by, 1);
      await sleep(500);
    }
    check("held on the way: the halves stay, and no program is told", [await w.js(sizes), (await w.js("window.told.length")) - was], [before, 0]);
    await held("mouseReleased", 80, 0);
    await w.until(`window.told.length>=${was + 2}`);
  }
  /** Every line of the terminal, from the last screen up, with the keys that scroll it. */
  const whole = async (side) => {
    await w.click(`${half(side)} .xterm-screen`);
    const found = [];
    for (let i = 0; i < 40; i++) {
      const now = await w.js(rows(side));
      found.unshift(now);
      await w.key("PageUp", "PageUp", 33, SHIFT);
      await sleep(120);
      if (q(await w.js(rows(side))) === q(now)) break;
    }
    for (let i = 0; i < 40; i++) await w.key("PageDown", "PageDown", 34, SHIFT);
    return found;
  };
  /** Which numbers stand at the beginning of a line: each once on a screen, in order, and all in all. */
  const numbers = (screens, form) => {
    const each = screens.map((s) => s.map((r) => form.exec(r)?.[1]).filter(Boolean).map(Number));
    return [each.every((n) => n.every((x, i) => !i || x === n[i - 1] + 1)), new Set(each.flat()).size];
  };
  check("PowerShell after ten sizes: every line once and in order", numbers(await whole("left"), /^ред (\d\d) от/), [true, 60]);
  check("Claude Code's stand-in too", numbers(await whole("right"), /^(\d{5}) Папката/), [true, 60]);
  const cut = (side) => w.js(`(h=>{const s=h.querySelector(".xterm-screen").getBoundingClientRect(),b=h.getBoundingClientRect();return s.left>=b.left&&s.right<=b.right+1&&s.bottom<=b.bottom+1})(document.querySelector(${q(half(side))}))`);
  check("no letter is outside its half", [await cut("left"), await cut("right")], [true, true]);
  await w.picture("3-powershell-and-claude");
  await w.click(`${LEFT} .xterm-screen`);
  await becomes("the keyboard is with PowerShell", keyboard, ["left", true]);
  await becomes("which has no account: the bar names the default one, and says that it is that", inBar, "По подразбиране: Claude · Личен");
  await w.line("'ширина ' + [Console]::WindowWidth");
  const last = await w.js("window.told.map(t=>[t.id,t.columns])");
  await w.until(`${rows("left")}.some(r=>/^ширина \\d+$/.test(r))`);
  const wide = Number((await w.js(`${rows("left")}.findLast(r=>/^ширина \\d+$/.test(r))`)).slice(7));
  check("PowerShell itself knows the last size", last.slice(-2).some(([, columns]) => columns === wide));
  console.log(`     at the end PowerShell has ${wide} columns in ${(await w.js(sizes))[0]} points`);

  console.log("6. A program that starts in one half does not take the keyboard from the other");
  await w.menu("beside", "session-1");
  await becomes("one again", halves, [["whole", "session-1", true]]);
  await w.make("claude-personal"); // 4
  const fourth = await w.js(chosen);
  await tab("session-1");
  await w.menu("beside", fourth);
  await becomes("a session that is not started, at the right", `[${halves},${keyboard}]`, [seesTwo("session-1", fourth), ["left", true]]);
  await press(`${RIGHT} [data-do=start]`);
  await w.click(`${LEFT} .xterm-screen`);
  await becomes("he goes on writing at the left", keyboard, ["left", true]);
  await shows("right", "[events:");
  const mine = received();
  await w.line("echo още съм тук");
  await shows("left", "<още съм тук>");
  check("the keyboard has stayed", [await w.js(keyboard), received().slice(mine.length)], [["left", true], "echo още съм тук\r"]);

  console.log("7. What waits, and the way to it");
  await w.menu("beside", "session-2");
  await becomes("Codex at the right", halves, seesTwo("session-1", "session-2"));
  await toRight();
  await w.type("ask-command");
  await enter();
  await appears(`${RIGHT} [data-request]`);
  await toLeft();
  await becomes("the keyboard is at the left again", keyboard, ["left", true]);
  check("a session in a half keeps its mark on its tab", [await has('[data-at="session-2"].waits'), await has('[data-session="2"] [data-class=waits]')], [true, true]);
  await w.key("KeyJ", "J", 74, BOTH);
  await w.until(`document.activeElement?.dataset?.row==="s2"`);
  await enter();
  await becomes("Ctrl+Shift+J and Enter: to the half where it is, with the keyboard", halves, seesTwo("session-1", "session-2", "right"));
  await becomes("in it", `${keyboard}[0]`, "right");
  await w.menu("beside", fourth);
  await becomes("another one at the right", halves, seesTwo("session-1", fourth, "right"));
  await toLeft();
  await w.key("KeyJ", "J", 74, BOTH);
  await w.until(`document.activeElement?.dataset?.row==="s2"`);
  await enter();
  await becomes("a session in neither half comes into the one with the keyboard", halves, [["left", "session-2", true], ["right", fourth, false]]);
  await press(`${LEFT} [data-request] [data-do=accept]`);
  await goes("[data-request]");

  console.log("8. A text for a session");
  await tab("session-1");
  await w.menu("beside", "session-2");
  await becomes("Claude Code and Codex", halves, seesTwo("session-1", "session-2"));
  await w.click('[data-path="бележка.md"]');
  await w.until(`document.querySelector(".cm-content")?.innerText.includes("Ред за Codex")`);
  const offer = async () => {
    await w.js(`document.querySelector(".cm-content").focus()`);
    await w.key("KeyA", "a", 65, CTRL);
    await w.key("KeyE", "E", 69, BOTH);
    await appears("dialog #excerpt");
  };
  const recipients = `[...document.querySelectorAll("dialog [data-recipient]")].map(e=>[e.querySelector("b").innerText,e.querySelector("input").checked])`;
  await offer();
  check("the one with the keyboard is offered first, then the one beside it", (await w.js(recipients)).slice(0, 2), [["Сесия 1", true], ["Сесия 2", false]]);
  await w.js(`document.querySelectorAll("dialog [data-recipient] input")[1].click()`);
  const none = received();
  await press("dialog [data-do=hand]");
  await goes("dialog #excerpt");
  await becomes("handed to the one in the other half: it stays there and has the keyboard", `[${halves},${keyboard}]`, [seesTwo("session-1", "session-2", "right"), ["right", true]]);
  check("the text is in its line, and the other one got nothing", [(await w.js(`document.querySelector(${q(line("right"))}).value`)).includes("Ред за Codex"), received() === none], [true, true]);
  await offer();
  check("now that one is first", (await w.js(recipients)).slice(0, 2), [["Сесия 2", true], ["Сесия 1", false]]);
  await w.click("dialog [data-do=cancel]");
  await w.menu("lead", "session-1");
  await appears('[data-session="1"] .lead');
  await w.click(`${LEFT} .xterm-screen`);
  await w.line("propose");
  await w.until(`${rows("left")}.some(r=>r.includes("=== КРАЙ ==="))`);
  await toRight();
  await press(`${LEFT} [data-do=create-tasks]`);
  await appears("[data-draft]");
  check("„Вземи предложението“ takes it from the session in its own half", [(await w.js(`document.querySelector("[data-field=proposal]").value`)).includes("=== ЗАДАЧИ ==="), await w.js(halves).then((h) => h.map(([, s]) => s))], [true, ["session-1", "session-2"]]);
  await w.picture("4-tasks-beside-two");
  await w.click("[data-show=editor]");

  console.log("9. After the program was closed and opened again");
  await tab("session-1");
  await becomes("as it is left", halves, seesTwo("session-1", "session-2"));
  await w.menu("beside", "session-1");
  await becomes("one", halves, [["whole", "session-1", true]]);
  await w.menu("beside");
  await becomes("„Покажи отдясно“ on the one in front: it goes there itself", halves, seesTwo("session-2", "session-1", "right"));
  const part = await w.js(`(s=>s[0]/(s[0]+s[1]))(${sizes})`);
  await w.click(`[data-tab="2"] .name`).catch(() => {});
  await goes(".halves.two");
  check("another project has one place", await has(".halves.two"), false);
  await w.click(`[data-tab="1"] .name`);
  await becomes("back: the same two", halves, seesTwo("session-2", "session-1", "right"));
  await becomes("and the keyboard in the one that had it", `${keyboard}[0]`, "right");
  w.cross();
  await appears("dialog[aria-labelledby=closing]");
  // The line about the proposal comes a moment after the question and moves the buttons down.
  await appears("[data-what=proposals]");
  await press("dialog[aria-labelledby=closing] [data-do=close-all]").catch(mayBeGone);
  await w.gone();
  w = await start();
  await w.size(1700, 1000);
  await appears("[data-half]");
  await becomes("the same two, in the same halves, the same one in front", halves, seesTwo("session-2", "session-1", "right"));
  check("with the same line between them", Math.abs((await w.js(`(s=>s[0]/(s[0]+s[1]))(${sizes})`)) - part) < 0.005);
  check("and no program was started", agents(), 0);
  await shows("right", "=== КРАЙ ===");
  check("their texts from before are there", [await w.js(`document.querySelector("${LEFT} .list")?.innerText.includes("надясно")`), await has(`${RIGHT} [data-what=earlier] .xterm`)], [true, true]);
  await becomes("and what was typed and not sent", `document.querySelector(${q(line("left"))})?.value.includes("Ред за Codex")`, true);
  await w.picture("5-after-a-start");

  console.log("10. Too narrow for two");
  await w.size(1280, 800);
  if (await has("#edge")) await w.key("KeyB", "B", 66, BOTH);
  await goes("#edge");
  await appears(".places > section:nth-of-type(3)");
  await appears("[data-what=narrow]");
  const widths = await w.js(`[...document.querySelectorAll(".places > section")].map(s=>s.offsetWidth)`);
  console.log(`     at 1280 by 800, with the tree and the editor: ${widths.join(", ")}; a half would be ${Math.floor((widths[1] - between) / 2)}`);
  check("one is seen, and it says why with the numbers", [await w.js(halves), (await words("[data-what=narrow] p")).includes(`Трябват поне ${2 * HALF + between} точки, по 300 за всяка, а са ${widths[1]}.`)], [[["whole", "session-1", true]], true]);
  check("it offers to hide the editor", await words("[data-do=make-room]"), "Скрий редактора");
  check("the row does not say that two are seen", await w.js(inRow), []);
  await w.picture("6-too-narrow");
  await w.picture("6-too-narrow-dark", true);
  await w.click("[data-do=make-room]");
  await becomes("pressed: two again", halves, seesTwo("session-2", "session-1", "right"));
  const now = await w.js(sizes);
  console.log(`     without the editor: ${now.join(" and ")}`);
  check("each is wide enough", now.every((n) => n >= HALF));
  await w.drag("[data-border='0']", 700);
  await sleep(300);
  check("the border of the files does not press a half under its least width", [(await w.js(sizes)).every((n) => n >= HALF), (await w.js(halves)).length], [true, 2]);
  await w.picture("7-least");
  await w.size(620, 520);
  await appears("[data-what=narrow]");
  await becomes("a smaller window: one again", halves, [["whole", "session-1", true]]);
  await w.size(1500, 900);
  await becomes("a wide one: two again, by itself", halves, seesTwo("session-2", "session-1", "right"));
  await w.size(620, 520);
  await appears("[data-what=narrow]");
  await w.click("[data-what=narrow] [data-do=one]");
  await goes("[data-what=narrow]");
  await w.size(1500, 900);
  await sleep(300);
  check("„Остави една“: it stays one", await w.js(halves), [["whole", "session-1", true]]);
  const all = family(w.pid);
  await w.close();
  check("nothing of the window is left", await left(all, 120_000), []);
});
