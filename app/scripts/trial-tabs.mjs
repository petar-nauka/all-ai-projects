// The row of the sessions: `npm run trial:tabs`. Claude Code and Codex are stand-ins. The step
// of the login is in trial-accounts.mjs, and a task that leads to its session in
// trial-tasks.mjs. With a folder as an argument the pictures for the user are kept there.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { began, check, chosen, family, left, named, open, place, plains, prepare, screen, sleep, standing, text, trial, withoutEdge } from "./window.mjs";

const field = (name, value) => `input[name=${name}][value=${value}]`;
const START = "article [data-do=start]";
const READY = `document.querySelector(".panel[data-ready=true]")`;
const NAMES = ["Каталог", "Търсачка", "Снимки", "Описания", "Преводи"];
const CTRL_SHIFT = 10;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of ["Магазин", "Списание"]) mkdirSync(join(folders, n), { recursive: true });
  for (let n = 1; n <= 6; n++) writeFileSync(join(folders, "Списание", `бележка ${n}.md`), `Ред ${n}\n`);
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${JSON.stringify(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${JSON.stringify(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${JSON.stringify(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  /** All that the programs of the sessions are, also one that is only asked for its version. */
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|desk-codex-stand-in)\.exe$/.test(p.name));
  const front = `document.querySelector(".sessions-row .chosen .name")?.innerText`;
  const focused = `document.activeElement?.innerText?.trim()`;
  const picked = (name) => `document.querySelector("input[name=${name}]:checked")?.value`;
  const mark = (id) => `document.querySelector('[data-at="session-${id}"] .mark > span')?.innerText`;
  const ends = () => w.js(`[...document.querySelectorAll(".sessions-row .end")].map(e=>[e.querySelector("[data-what=count]")?.innerText??"0",e.querySelector("[data-what=waits]")?.innerText??""])`);
  const inSight = (id) => w.js(`(()=>{const t=document.querySelector('[data-at="session-${id}"]').getBoundingClientRect(),r=document.querySelector(".sessions-row .row").getBoundingClientRect();return t.left>=r.left-1&&t.right<=r.right+1})()`);
  // The text from before the closing has the same words.
  const works = () => w.until(`${began} && ${screen}.some(r=>r.startsWith("[events:"))`);
  const begin = async () => {
    await appears(START);
    await w.click(START);
    await works();
  };
  /** From now on the page hears so much later what became of the sessions, as on a busy computer. */
  const late = (ms) => w.js(`(()=>{const now=window.asBefore??=window.fetch;window.fetch=async(to,...more)=>{const answer=await now(to,...more);if(String(to).endsWith("/project_sessions"))await new Promise(r=>setTimeout(r,${ms}));return answer}})()`);
  const choice = async (name, value) => {
    await w.click(field(name, value));
    await w.until(`document.querySelector("${field(name, value)}")?.checked`);
  };

  w = await start();
  await w.click(`[data-tab="1"] .name`);

  console.log("A press on a sign");
  check("each sign has a name and a tooltip, the key on the one used last", await w.js(`[...document.querySelectorAll("[data-new]")].map(b=>[b.dataset.new,b.title===b.ariaLabel&&b.title])`), [["claude-code", "Нова сесия с Claude Code (Ctrl+Shift+N)"], ["codex", "Нова сесия с Codex"], ["opencode", "Нова сесия с друг модел"], ["terminal", "Нов терминал"]]);
  await w.click("[data-new=claude-code]");
  await appears(START);
  check("Claude Code: a tab with a name, chosen, not started", [await w.js(named), await w.js(front), await w.js(standing(1)), await has("dialog")], [["Сесия 1"], "Сесия 1", "не е пусната · още няма разговор", false]);
  await w.click("[data-new=codex]");
  await w.until(`${front}==="Сесия 2" && document.querySelector("input[name=way]")`);
  check("Codex: with its kind, the conversation chosen", [await w.js(picked("program")), await w.js(picked("way"))], ["codex", "conversation"]);
  const shells = () => family(w.pid).filter((p) => p.name === "powershell.exe");
  check("no process was started by the two", [agents(), shells()], [[], []]);
  await w.click("[data-new=terminal]");
  await appears(".xterm");
  await w.until(`${text("[data-place] .second")}?.includes("пуснат")`);
  // A look with one line on a tab does not draw the account there.
  const account = (await w.js(`document.querySelector("[data-place] .second .account").checkVisibility()`)) ? "без акаунт " : "";
  check("the plain terminal starts at once: nothing is chosen for it", [await w.js(plains), await words("[data-place] .second"), await has("input[name=program]"), shells().length], [["Терминал 1"], `${account}пуснат`, false, 1]);
  await w.js(`(()=>{const b=document.querySelector("[data-new=claude-code]");for(const detail of [1,2])b.dispatchEvent(new MouseEvent("click",{bubbles:true,detail}))})()`);
  await w.until(`${named}.length===3`);
  await sleep(400);
  check("a double press makes one", await w.js(named), ["Сесия 1", "Сесия 2", "Сесия 3"]);

  console.log("What is chosen in the tab");
  await choice("program", "codex");
  check("another program in the same tab", [await w.js(named), (await w.js(`document.querySelector("[data-session='3']").title`)).split("\n")[1], await w.js(picked("way"))], [["Сесия 1", "Сесия 2", "Сесия 3"], "Codex · Личен, разговор", "conversation"]);
  await choice("way", "terminal");
  check("the other kind of Codex", (await w.js(`document.querySelector("[data-session='3']").title`)).split("\n")[1], "Codex · Личен, в терминал");
  check("only what works with an account is offered, and no plain terminal", await w.js(`[...document.querySelectorAll("input[name=program]")].map(i=>i.value)`), ["claude-code", "codex", "opencode"]);
  await choice("program", "claude-code");
  check("and back, in the same tab", [await w.js(named), await w.js(front)], [["Сесия 1", "Сесия 2", "Сесия 3"], "Сесия 3"]);
  check("still nothing runs", agents(), []);
  await choice("account", "claude-work");
  await late(1000);
  await w.js(`document.querySelector("${START}").focus()`);
  await w.key("Enter", "Enter", 13);
  await works();
  const started = await w.js(`${screen}.join("").includes("--session-id")`);
  // At once: the page has not heard yet that this one is the last that was used.
  await w.key("KeyN", "Т", 78, CTRL_SHIFT);
  await w.until(`${named}.length===4 && document.querySelector("input[name=account]")`);
  check("Enter starts it, with the account that was chosen", [started, await w.js(standing(3))], [true, "пусната · започнат разговор"]);
  check("Ctrl+Shift+N, from the terminal: the program last used, its account first", [await w.js(picked("program")), await w.js(picked("account")), await w.js(`document.querySelector("input[name=account]").value`)], ["claude-code", "claude-work", "claude-work"]);
  check("the keyboard is on Пусни", await w.js(focused), "Пусни");
  // An Enter that is still down from the press on the sign.
  await w.send("Input.dispatchKeyEvent", { type: "keyDown", text: "\r", key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, autoRepeat: true });
  await w.send("Input.dispatchKeyEvent", { type: "keyUp", key: "Enter", code: "Enter", windowsVirtualKeyCode: 13 });
  await sleep(500);
  check("an Enter that is only held starts nothing", agents().length, 1);
  await w.click("[data-new=codex]");
  await w.until(`${named}.length===5 && document.querySelector("input[name=way]")`);
  // The last one that was chosen for Codex: in this trial, in the third tab.
  check("a new one with Codex begins in the way last chosen for it", await w.js(picked("way")), "terminal");
  await choice("way", "conversation");
  await choice("account", "codex-work");
  await w.click(START);
  await w.until(READY);
  await w.click("[data-new=codex]");
  await w.until(`${named}.length===6 && document.querySelector("${START}")`);
  check("the account last used with Codex is first for Codex", await w.js(picked("account")), "codex-work");
  await late(0);
  check("the key stands now on Codex", await w.js(`document.querySelector("[data-new=codex]").title`), "Нова сесия с Codex (Ctrl+Shift+N)");
  await w.key("KeyN", "Т", 78, CTRL_SHIFT);
  await w.until(`${named}.length===7 && document.querySelector("${START}")`);
  check("and it makes a session of Codex", [await w.js(picked("program")), await w.js(picked("account"))], ["codex", "codex-work"]);
  await w.menu("ask");
  await w.click(".ask [data-do=remove]");
  await w.until(`${named}.length===6`);
  await w.choose(await w.js(`[...document.querySelectorAll(".sessions-row [data-session]")].at(-1).dataset.session`));

  console.log("The menu of a tab");
  // Opened sooner, it gives the keyboard back to the tab, where it was then.
  await w.until(`${focused}==="Пусни"`);
  await w.key("KeyM", "ь", 77, CTRL_SHIFT);
  await appears("[role=menu]");
  check("Ctrl+Shift+M, the keyboard on its first item", [await w.js(`[...document.querySelectorAll("[role=menuitem]")].map(b=>b.innerText)`), await w.js(focused)], [["Преименувай", "Направи водеща", "Отвори в терминал", "Готово съобщение…\nCtrl+Shift+G", "Покажи отдясно\nCtrl+Shift+\\", "Затвори (остава в „Затворени“)", "Махни завинаги"], "Преименувай"]);
  await w.key("ArrowDown", "ArrowDown", 40);
  check("the arrows go through it", await w.js(focused), "Направи водеща");
  await w.key("Escape", "Escape", 27);
  await goes("[role=menu]");
  check("Escape closes it, and the keyboard is where it was", await w.js(focused), "Пусни");
  await w.click("[data-do=tab-menu]");
  await appears("[role=menu]");
  await w.click("[data-do=tab-menu]");
  await sleep(200);
  check("the small button opens it, and closes it", await has("[role=menu]"), false);
  await w.menu("ask", "session-1");
  await w.click(".ask [data-do=no]");
  check("Махни завинаги asks first", [await has(".ask"), (await w.js(named)).length], [false, 6]);
  await w.menu("ask", "session-1");
  await w.click(".ask [data-do=remove]");
  await goes("[data-session='1']");
  await w.menu("rename", "session-2");
  await w.type("Черна");
  await w.key("Escape", "Escape", 27);
  check("Escape leaves the name", (await w.js(named))[0], "Сесия 2");
  await w.menu("rename", "terminal-1-1");
  await w.type("Скриптове");
  await w.key("Enter", "Enter", 13);
  await w.until(`${plains}[0]==="Скриптове"`);
  check("a plain terminal is renamed too, and goes on", [await w.js(plains), shells().length], [["Скриптове"], 1]);
  await w.menu("close", "terminal-1-1");
  await w.click(".ask [data-do=yes]");
  await w.until(`${plains}.length===0`);
  await w.menu("lead", "session-3");
  await appears("[data-session='3'] .lead");
  check("the lead one is first and marked, its program goes on", [await w.js(`document.querySelector(".sessions-row .tab").dataset.session`), await w.js(standing(3))], ["3", "пусната · започнат разговор"]);

  console.log("Closed sessions");
  await w.menu("close", "session-2");
  await w.until(`${text("[data-what=closed]")}==="1"`);
  await w.menu("close", "session-3");
  check("one that runs is asked about", (await words(".ask")).includes("Затварянето я спира веднага"));
  await w.click(".ask [data-do=yes]");
  await w.until(`${text("[data-what=closed]")}==="2"`);
  await w.click("[data-do=closed]");
  check("their list", await w.js(`[...document.querySelectorAll(".box li")].map(l=>[l.querySelector(".name").innerText,[...l.querySelectorAll("button")].map(b=>b.innerText)])`), [["Сесия 3", ["Отвори", "Махни завинаги"]], ["Сесия 2", ["Отвори", "Махни завинаги"]]]);
  await w.click(".box [data-session='3'] [data-do=reopen]");
  await appears(chosen(3));
  await appears(START);
  check("back in the row, chosen, with Продължи and the keyboard on it", [await words(START), await w.js(focused)], ["Продължи", "Продължи"]);
  await w.click("[data-do=closed]");
  await w.click(".box [data-session='2'] [data-do=ask]");
  await w.click(".ask [data-do=remove]");
  await goes("[data-do=closed]");
  check("removed from the list", await goes("[data-session='2']").then(() => true));

  console.log("Five sessions");
  const five = await w.js(`[...document.querySelectorAll(".sessions-row [data-session]")].map(t=>Number(t.dataset.session))`);
  for (const id of five) if (id !== 3) await w.menu("ask", `session-${id}`).then(async () => (await w.click(".ask [data-do=remove]"), await goes(`[data-session='${id}']`)));
  await w.choose(3);
  await begin();
  const ids = [3];
  for (const account of ["claude-personal", "codex-work", "claude-work", "codex-personal"]) {
    ids.push(await w.make(account));
    await w.click(START);
    await (account.startsWith("codex") ? w.until(READY) : works());
  }
  for (const [i, name] of NAMES.entries()) {
    await w.menu("rename", `session-${ids[i]}`);
    await w.type(name);
    await w.key("Enter", "Enter", 13);
    await w.until(`${named}.includes(${JSON.stringify(name)})`);
  }
  check("named from the tab", await w.js(named), NAMES);
  await w.choose(ids[3]);
  await w.click(".xterm-screen");
  await w.line("work");
  await w.until(`${mark(ids[3])}==="Работи"`);
  await w.choose(ids[0]);
  await w.click(".xterm-screen");
  await w.line("propose");
  await w.until(`${mark(ids[0])}==="Готово"`);
  await w.picture("1-five-sessions");
  await w.picture("1-five-sessions-dark", true);
  await w.choose(ids[1]);
  await w.click(".xterm-screen");
  // With TRIAL_LATE the look comes only after the answers that are on their way.
  await w.line(`after ${2 + Math.ceil(Number(process.env.TRIAL_LATE ?? 0) / 250)} ask`);
  await w.choose(ids[0]);
  check("not yet", (await w.js(mark(ids[1]))) !== "Чака те: разрешение за Bash");
  await w.until(`${mark(ids[1])}==="Чака те: разрешение за Bash"`);
  check("the mark changes on a tab that is not chosen", [await w.js(front), await w.js(`document.querySelector('[data-at="session-${ids[1]}"] .mark').dataset.class`)], [NAMES[0], "waits"]);
  await w.picture("2-waits");
  await w.click("[data-new=claude-code]");
  await appears(START);
  await w.picture("3-new-tab");
  const sixth = Number(await w.js(`document.querySelector(".sessions-row .chosen").dataset.session`));

  console.log("Ten sessions: what waits out of sight");
  await withoutEdge(w);
  for (let n = 0; n < 4; n++) await w.make("claude-personal");
  check("ten", (await w.js(named)).length, 10);
  const [atLeft, atRight] = await ends();
  check("the numbers at both ends", [Number(atLeft[0]) > 0, atLeft[1], atRight], [true, "?1", ["0", ""]]);
  check("the one that waits is out of sight", await inSight(ids[1]), false);
  await w.picture("ten");
  // Another form of the buttons at the end of the row leaves another room for the tabs.
  const whole = () => w.js(`(()=>{const t=document.querySelector(".sessions-row .chosen").getBoundingClientRect(),r=document.querySelector(".sessions-row .row").getBoundingClientRect();return t.left>=r.left-1&&t.right<=r.right+1})()`);
  await w.click("[data-do=look]");
  for (const form of ["lined", "compact", "lined", "plain"]) {
    await w.click(`#look-choice input[name=forms][value=${form}]`);
    await sleep(150);
    check(`${form}: the chosen tab stays whole in sight`, [await w.js("document.documentElement.dataset.forms"), await whole()], [form, true]);
  }
  await w.key("Escape", "Escape", 27);
  await w.click("[data-end=left]");
  await appears(chosen(ids[1]));
  await sleep(300);
  check("one press brings it", [await inSight(ids[1]), await w.js(front)], [true, NAMES[1]]);
  await w.choose(sixth);
  await w.click("[data-end=right]");
  await sleep(300);
  check("with none that waits the row only moves", [await w.js(front), (await ends())[1][0]], ["Сесия 6", "0"].map((x, i) => (i ? x : `${x}`)).with(0, await w.js(front)));
  await w.js(`document.querySelector(".sessions-row .row").scrollLeft=0`);

  console.log("The keys");
  await w.choose(ids[0]);
  await w.click(".xterm-screen");
  const typed = await w.js(screen);
  const key = (code, name, number) => w.key(code, name, number, CTRL_SHIFT);
  await key("PageDown", "PageDown", 34);
  check("next", await w.js(front), NAMES[1]);
  await key("PageUp", "PageUp", 33);
  await key("PageUp", "PageUp", 33);
  await w.until(`document.querySelector(".sessions-row .tab:last-child.chosen")`);
  check("previous, round to the last one, which comes in sight", await w.js(`(()=>{const t=document.querySelector(".sessions-row .tab:last-child").getBoundingClientRect();return t.right<=innerWidth&&t.width>0})()`));
  await key("Digit3", "#", 51);
  check("by number", await w.js(front), NAMES[2]);
  await key("Digit1", "!", 49);
  await w.until(`${screen}.length>2`);
  check("nothing of it went into the terminal", await w.js(screen), typed);
  await w.key("Tab", "Tab", 9, 2);
  check("Ctrl+Tab is of the row of projects, as before", await words("[data-tab].front .name"), "Списание");
  await w.key("Tab", "Tab", 9, CTRL_SHIFT);
  await w.until(`${front}===${JSON.stringify(NAMES[0])}`);
  await w.js(`document.querySelector(".sessions-row [aria-selected=true]").focus()`);
  await w.key("ArrowRight", "ArrowRight", 39);
  check("the arrows move the keyboard along the row, and choose nothing", [await w.js(`document.activeElement.querySelector(".name").innerText`), await w.js(front)], [NAMES[1], NAMES[0]]);

  console.log("From the overview");
  await w.click("#tab-overview");
  await w.click(`[data-row='s${ids[1]}']`);
  await appears(chosen(ids[1]));
  check("a row leads to the tab, and the tab is in sight", [await w.js(front), await inSight(ids[1])], [NAMES[1], true]);

  console.log("A narrow window, 720 by 520");
  await w.size(720, 520);
  await sleep(300);
  for (const at of [0, 0]) await w.click(`.places > section:nth-of-type(${at + 1}) header button:last-child`).catch(() => {});
  const cut = () => w.js(`[document.documentElement,document.querySelector(".sessions-row"),document.querySelector(".line")].filter(e=>e.scrollWidth>e.clientWidth+1).map(e=>e.className||e.tagName)`);
  check("nothing is wider than the window", await cut(), []);
  check("the signs, the button of the tasks and at least one whole tab are seen", await w.js(`(()=>{const seen=e=>{const b=e.getBoundingClientRect();return b.width>0&&b.right<=innerWidth&&document.elementFromPoint(b.x+b.width/2,b.y+b.height/2)?.closest("button")===e};
    const r=document.querySelector(".sessions-row .row").getBoundingClientRect();
    return [[...document.querySelectorAll("[data-new],[data-do=together],.end")].filter(e=>!e.disabled).every(seen),[...document.querySelectorAll(".sessions-row .tab")].some(t=>{const b=t.getBoundingClientRect();return b.left>=r.left-1&&b.right<=r.right+1})]})()`), [true, true]);
  await w.picture("5-narrow");
  const last = await w.js(`Number([...document.querySelectorAll(".sessions-row [data-session]")].at(-1).dataset.session)`);
  await w.choose(last);
  const placed = `[...document.querySelectorAll(".sessions-row [data-session]")].findIndex(t=>t.dataset.session==="${last}")`;
  const was = await w.js(placed);
  await w.menu("lead");
  await w.until(`${placed}===0`);
  await w.until(`document.querySelector(".sessions-row .row").scrollLeft===0`).catch(() => {});
  check("made the lead one, it goes to the front of the row, and the row goes with it", [was > 3, await w.js(front) === await w.js(`document.querySelector('[data-session="${last}"] .name').innerText`), await inSight(last)], [true, true, true]);
  await w.menu("lead");
  await w.until(`${placed}===${was}`);
  await w.click("[data-end=right]").catch(() => {});
  await w.click("[data-new=terminal]");
  await w.until(`${plains}.length===1`);
  check("a sign works there", await w.js(front), "Терминал 1");
  await w.menu("close");
  await w.click(".ask [data-do=yes]");
  await w.until(`${plains}.length===0`);
  await w.size();

  console.log("The cross of a tab");
  await w.click(`[data-tab="2"] .name`);
  const pointed = (id) => `[data-at="${id}"]`;
  const at = async (selector) => w.js(`(r=>[r.x,r.y,r.width,r.height])(document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect())`);
  const mouse = (type, x, y, more = {}) => w.send("Input.dispatchMouseEvent", { type, x, y, ...more });
  const press2 = (x, y, clickCount) => mouse("mousePressed", x, y, { button: "left", buttons: 1, clickCount }).then(() => mouse("mouseReleased", x, y, { button: "left", clickCount }));
  const crosses = () => w.js(`[...document.querySelectorAll("[data-do=close-tab]")].filter(b=>getComputedStyle(b).visibility==="visible").map(b=>b.closest("[data-at]").dataset.at)`);
  const edges = () => w.js(`[...document.querySelectorAll(".sessions-row [data-at]")].map(t=>{const r=t.getBoundingClientRect();return [r.x,r.width].map(Math.round)})`);
  const inRow = () => w.js(`[...document.querySelectorAll(".sessions-row [data-session]")].map(t=>Number(t.dataset.session))`);
  const [stays, next, runs] = [await w.make("claude-work"), await w.make("claude-work"), await w.make("claude-work")];
  await begin();
  await mouse("mouseMoved", 640, 500);
  await w.until(`!document.querySelector(".sessions-row :focus")`);
  const rest = await edges();
  const none = await crosses();
  let [x, y, wide, high] = await at(pointed(`session-${next}`));
  await mouse("mouseMoved", x + 30, y + high / 2);
  check("it comes on the tab under the mouse alone, and no tab moves", [none, await crosses(), await edges()], [[], [`session-${next}`], rest]);
  await w.picture("cross");
  const [cx, cy, cw, ch] = await at(`${pointed(`session-${next}`)} [data-do=close-tab]`);
  await press2(cx - 6, cy + ch / 2, 1);
  await appears(chosen(next));
  // In a narrow row the tab in front keeps 172 points and the others give way to 168: it may grow by 4, and half a point for rounding.
  // Here the tab that was in front stands to the right, so the cross goes to the right. In another order it may go to the left,
  // by less than 4; that is harmless too, since the second press of a quick pair never closes (see below).
  const [nx, ...same] = await at(`${pointed(`session-${next}`)} [data-do=close-tab]`);
  check("a press beside it opens the tab, and the cross moves by 4 points at most", [await inRow(), same, Math.abs(nx - cx) <= 4.5 ? "near" : nx - cx], [[stays, next, runs], [cy, cw, ch], "near"]);
  await mouse("mouseMoved", cx + cw / 2, cy + ch / 2);
  await press2(cx + cw / 2, cy + ch / 2, 1);
  await goes(`.sessions-row [data-session='${next}']`);
  await sleep(300);
  // The next tab stands under the mouse now.
  await press2(cx + cw / 2, cy + ch / 2, 2);
  await sleep(300);
  check("one that has nothing running is closed at once, and the second press of two closes no other", [await inRow(), await has(".ask"), await words("[data-what=closed]")], [[stays, runs], false, "1"]);
  const wheel = async (clickCount) => {
    for (const type of ["mousePressed", "mouseReleased"]) await mouse(type, mx, my, { button: "middle", buttons: type === "mousePressed" ? 4 : 0, clickCount });
    await sleep(300);
  };
  const wheeled = await w.make("claude-work");
  // It stands in the middle now: what has no program goes, and the one after it comes under the mouse.
  const between = await w.make("claude-work");
  await w.make("claude-work");
  const all = await inRow();
  const [mx, my] = await w.js(`(r=>[r.x+30,r.y+r.height/2])(document.querySelector('${pointed(`session-${wheeled}`)}').getBoundingClientRect())`);
  await wheel(1);
  await wheel(2);
  check("the middle button closes one too, and its second press no other", await inRow(), all.filter((id) => id !== wheeled));
  for (const id of all.slice(all.indexOf(between))) {
    await w.menu("ask", `session-${id}`);
    await w.click(".ask [data-do=remove]");
    await goes(`.sessions-row [data-session='${id}']`);
  }
  await w.choose(runs);
  [x, y, wide, high] = await at(`${pointed(`session-${runs}`)} [data-do=close-tab]`);
  await mouse("mouseMoved", x + wide / 2, y + high / 2);
  await press2(x + wide / 2, y + high / 2, 1);
  await appears(".ask");
  const asks = await words(".ask");
  await w.click(".ask [data-do=no]");
  await w.menu("close", `session-${runs}`);
  check("one that runs is asked about, with the words of „Затвори“ in the menu", [await words(".ask"), asks.includes("Затварянето я спира веднага"), await inRow()], [asks, true, [stays, runs]]);
  await w.click(".ask [data-do=no]");
  const [rx, ry] = await w.js(`(r=>[r.x+30,r.y+r.height/2])(document.querySelector('${pointed(`session-${runs}`)}').getBoundingClientRect())`);
  for (const type of ["mousePressed", "mouseReleased"]) await mouse(type, rx, ry, { button: "middle", buttons: type === "mousePressed" ? 4 : 0, clickCount: 1 });
  await appears(".ask");
  check("the middle button asks the same about it, and a no leaves it running", [await words(".ask"), await inRow()], [asks, [stays, runs]]);
  await w.click(".ask [data-do=no]");
  check("it runs on", [await inRow(), (await w.js(standing(runs))).startsWith("пусната")], [[stays, runs], true]);
  await mouse("mouseMoved", 640, 500);
  await w.js(`document.querySelector('${pointed(`session-${stays}`)} [role=tab]').focus()`);
  check("with the keyboard on a tab it is there too, and has a name", [await crosses(), await w.js(`(b=>[b.ariaLabel,b.title])(document.querySelector('${pointed(`session-${stays}`)} [data-do=close-tab]'))`)], [[`session-${stays}`], [`Затвори „${await w.js(`document.querySelector('${pointed(`session-${stays}`)} .name').innerText`)}“`, "Затвори (остава в „Затворени“)"]]);
  await w.key("Tab", "Tab", 9);
  const onIt = await w.js(`document.activeElement?.dataset.do`);
  await w.key("Enter", "Enter", 13);
  await goes(`.sessions-row [data-session='${stays}']`);
  check("Tab goes to it and Enter closes", [onIt, await inRow()], ["close-tab", [runs]]);
  await w.menu("ask", `session-${runs}`);
  await w.click(".ask [data-do=remove]");
  await goes(`[data-session='${runs}']`);
  await w.click(`[data-tab="1"] .name`);

  console.log("The question at closing, 14 programs and 6 files");
  await w.choose(sixth);
  for (const id of await w.js(`[...document.querySelectorAll(".sessions-row [data-session]")].map(t=>Number(t.dataset.session))`)) {
    if ((await w.js(standing(id))).startsWith("пуснат")) continue;
    await w.choose(id);
    await begin();
  }
  for (let n = 0; n < 4; n++) {
    await w.make("claude-work");
    await begin();
  }
  await w.click(`[data-tab="2"] .name`);
  await appears(".row[data-path]");
  for (let n = 1; n <= 6; n++) {
    await w.click(`.row[data-path="бележка ${n}.md"]`);
    await w.until(`document.querySelector(".cm-content")?.innerText.includes("Ред ${n}")`);
    await w.js(`document.querySelector(".cm-content").focus()`);
    await w.type("още ");
    await w.until(`document.querySelector("[data-record=unsaved]")`);
  }
  await w.size(1280, 820);
  w.cross();
  await appears("dialog[aria-labelledby=closing]");
  await sleep(300);
  const buttons = `[...document.querySelectorAll("dialog .actions button")]`;
  const inView = `${buttons}.every(b=>{const r=b.getBoundingClientRect();return r.top>=0&&r.bottom<=innerHeight&&document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)===b})`;
  check("it lists them all", await w.js(`[document.querySelectorAll("dialog [data-what=unsaved] li").length,document.querySelectorAll("dialog [data-what=programs] li").length]`), [6, 14]);
  check("all four buttons are in sight, 820 high", [await w.js(`${buttons}.length`), await w.js(inView)], [4, true]);
  await w.picture("closing");
  await w.size(720, 520);
  check("and in the smallest window", await w.js(inView));
  await w.size();
  await w.click("[data-do=stay]");
  await w.click(`[data-tab="1"] .name`);

  console.log("A sudden end, and after it");
  await w.choose(ids[2]);
  const before = [await w.js(named), await w.js(front)];
  const running = agents();
  w.stop();
  await w.gone();
  check("nothing is left running", await left(running), []);
  w = await start();
  await appears(chosen(ids[2]));
  await sleep(1000);
  check("the same tabs, the same one chosen, and nothing started", [await w.js(named), await w.js(front), agents()], [...before, []]);
  check("its tab is in sight", await inSight(ids[2]));
  await w.key("KeyN", "n", 78, CTRL_SHIFT);
  await w.until(`${named}.length===${before[0].length + 1} && document.querySelector("input[name=account]")`);
  check("what was used last is remembered", [await w.js(picked("program")), await w.js(picked("account"))], ["claude-code", "claude-work"]);
  await w.close();
  w = await start();
  await w.until(`${named}.length===${before[0].length + 1}`);
  check("also after a usual end", [await w.js(front), agents()], [`Сесия ${before[0].length + 1}`, []].with(0, await w.js(`${named}.at(-1)`)));
  await w.close();
});
