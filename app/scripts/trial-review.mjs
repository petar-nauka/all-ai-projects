// What the review of 27 December found, point by point as in the task
// work/2026-12-27-review-window: `npm run trial:review`. Claude Code and Codex are stand-ins.
// The plain terminals are a real PowerShell, into which nothing is typed. With a folder as an
// argument the pictures for the user are kept there.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { began, built, check, chosen, family, left, open, place, plains, prepare, screen, sleep, text, trial, withoutEdge } from "./window.mjs";

const START = "article [data-do=start]";
const READY = `document.querySelector(".panel[data-ready=true]")`;
const LONG = "Проект с много дълго име за проба на таба";
const PROJECTS = ["Магазин", "Списание", "Блог", "Сайт на асоциацията", "Годишен отчет 2026", "Преводи", "Курс по програмиране", "Бюлетин", LONG, "Архив"].sort();
const CTRL_SHIFT = 10;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of PROJECTS) {
    mkdirSync(join(folders, n), { recursive: true });
    writeFileSync(join(folders, n, "бележка.md"), "Ред\n");
  }
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = async () => {
    const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
    await w.size(1280, 800);
    return w;
  };
  let w = await start();
  const has = (selector) => w.js(`!!document.querySelector(${JSON.stringify(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${JSON.stringify(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${JSON.stringify(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const at = (id) => `[data-at="session-${id}"]`;
  const mark = (id) => `document.querySelector('${at(id)} .mark > span')?.innerText`;
  const says = (id, what) => w.until(`${mark(id)}===${JSON.stringify(what)}`);
  // The text from before the closing has the same words.
  const works = () => w.until(`${began} && ${screen}.some(r=>r.startsWith("[events:"))`);
  const project = async (name) => {
    const id = await w.js(`[...document.querySelectorAll("[data-tab]")].find(t=>t.querySelector(".name").textContent.trim().startsWith(${JSON.stringify(name)})).dataset.tab`);
    await w.click(`[data-tab="${id}"] .name`);
    await appears(`[data-tab="${id}"].front`);
    return Number(id);
  };
  const begin = async (account, way) => {
    // A new one with Codex begins as the last one that was chosen, so it is always said.
    const id = await w.make(account, way ?? (account.startsWith("codex") ? "conversation" : undefined));
    await w.click(START);
    await (account.startsWith("codex") && way !== "terminal" ? w.until(READY) : account.startsWith("codex") ? w.until(`${screen}.includes("[ready]")`) : works());
    return id;
  };
  const box = (selector) => w.js(`(({left,top,right,bottom,width,height})=>({left,top,right,bottom,width,height}))(document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect())`);
  /** Whether the words in it are all seen, and are not cut by a box round them. */
  const whole = (selector) =>
    w.js(`(()=>{for(let e=document.querySelector(${JSON.stringify(selector)}),r=e.getBoundingClientRect(),n=e;n&&!n.matches(".sessions-row");n=n.parentElement){
      if(n.scrollWidth>n.clientWidth+1&&getComputedStyle(n).overflowX!=="visible"&&n.clientWidth)return false;
      const b=n.getBoundingClientRect();if(r.right>b.right+1||r.left<b.left-1)return false}return true})()`);
  /** Whether no „…“ stands at its end: for a part of a point too, which the numbers above leave out. */
  const unended = (selector) =>
    w.js(`(()=>{const e=document.querySelector(${JSON.stringify(selector)}),r=document.createRange();r.selectNodeContents(e);return e.getBoundingClientRect().width>=r.getBoundingClientRect().width-.01})()`);
  /** The two ends of a row: how many are hidden there, and how many of them wait. */
  const ends = (row) =>
    w.js(`[...document.querySelectorAll(${JSON.stringify(`${row} [data-end]`)})].map(e=>[Number(e.querySelector("[data-what=count]")?.innerText??0),e.querySelector("[data-what=waits]")?.innerText??""])`);
  const key = (code, name, number, modifiers = CTRL_SHIFT) => w.key(code, name, number, modifiers);

  console.log("1. The mark of a tab");
  const shop = await project("Архив");
  const asks = await begin("claude-work");
  await w.line("work");
  await w.line("ask");
  await says(asks, "Чака те: разрешение за Bash");
  await sleep(800);
  check("one tab in an empty row: the reason and the name are read whole", [await whole(`${at(asks)} .mark > span`), await whole(`${at(asks)} .name`)], [true, true]);
  check("its tip says the name and the whole mark, and nothing of the conversation", (await w.js(`document.querySelector('${at(asks)}').title`)).split("\n"), ["Сесия 1", "Claude Code · Служебен", "Чака те: разрешение за Bash", "започнат разговор"]);
  await w.picture("1-tab-waits");

  console.log("3. One line above a terminal");
  const line = await box(".sessions .line");
  const terminal = await box(".terminal .xterm");
  console.log(`     the terminal begins at ${terminal.top}, the line at ${line.top} is ${line.height} high`);
  check("under the row of tabs one line, and under it the terminal, or a note that can be put away", [(await w.js(`document.querySelectorAll(".sessions article > .line").length`)), await has(".terminal header"), (await words(".sessions .line")).match(/Чака те/g).length], [1, false, 1]);
  if (await has(".news button")) await w.click(".news button");
  await sleep(200);
  const top = (await box(".terminal .xterm")).top;
  console.log(`     without the note the terminal begins at ${top}`);
  check("without the note the terminal begins at least 20 points higher than the 154 of before", top <= 134);
  await w.picture("3-line");
  const buttons = () => w.js(`[...document.querySelectorAll(".sessions .line > button:not([aria-label])")].map(b=>b.innerText)`);
  check("while it may work: the buttons that fit", await buttons(), ["Стоп", "Спри процеса"]);

  console.log("4. No state is said two ways");
  await w.click(".xterm-screen");
  const both = async (id) => [await w.js(mark(id)), await words(".sessions .line .mark > span")];
  await w.line("answer");
  await w.line("done");
  await says(asks, "Готово");
  const look = () => w.js(`document.querySelector('${at(asks)} [data-look]').dataset.look`);
  const done = await look();
  check("a turn that is over: nothing to stop but the process", await buttons(), ["Спри процеса"]);
  await w.line("work");
  await w.line("stop");
  await says(asks, "Спряна от теб");
  check("a turn that was stopped is told apart by its sign too", [await both(asks), (await look()) !== done], [["Спряна от теб", "Спряна от теб"], true]);
  await w.line("bye");
  const OVER = "Приключила, програмата още работи";
  await says(asks, OVER);
  check("the conversation is over and the program runs: the tab and the line say the same", [await both(asks), await w.js(`document.querySelector(".sessions .line").innerText.includes("Пусната")`)], [[OVER, OVER], false]);
  const fresh = await w.make("codex-work", "conversation");
  check("a tab that was never started says so", await both(fresh), ["Не е пускана", "Не е пускана"]);
  await w.click(START);
  await w.until(READY);
  check("the conversation with Codex: one line too", [await w.js(`document.querySelectorAll(".sessions article > .line").length`), await w.js(`document.querySelector(".talk header")?.getClientRects().length??0`)], [1, 0]);
  console.log(`     the conversation begins at ${(await box(".talk .panel")).top}`);
  await w.picture("3-line-codex");
  await w.click(".sessions .line [data-do=details]");
  await w.until(`document.querySelector(".talk .details")?.getClientRects().length`);
  check("Подробности opens under the line", (await words(".talk .details")).includes("Работно пространство"));
  await w.click(".sessions .line [data-do=details]");
  await w.until(`!document.querySelector(".talk .details")?.getClientRects().length`);

  console.log("9. The question beside its tab");
  await w.choose(asks);
  const before = await box(".terminal .xterm");
  await w.menu(null, `session-${asks}`);
  check("the two ends of the menu say what they do", await w.js(`[...document.querySelectorAll("[role=menuitem]")].slice(-2).map(b=>b.innerText)`), ["Затвори (остава в „Затворени“)", "Махни завинаги"]);
  await w.click("[role=menu] [data-do=close]");
  await appears(".ask");
  const question = await box(".ask");
  const tab = await box(at(asks));
  check("a small box, under its tab, and nothing is pushed down", [question.width <= 360, question.height <= 160, question.top >= tab.bottom - 1 && question.top - tab.bottom < 12, question.left < tab.right && question.right > tab.left, (await box(".terminal .xterm")).top === before.top], [true, true, true, true, true]);
  check("the keyboard is on the answer that changes nothing", await w.js("document.activeElement.innerText"), "Отказ");
  await w.picture("9-question");
  await w.key("Escape", "Escape", 27);
  await goes(".ask");
  check("Escape leaves the session", await w.js(`document.querySelector('${at(asks)}').dataset.stands.startsWith("пусната")`));

  console.log("10. and 9. A plain terminal");
  await w.click("[data-new=terminal]");
  await appears(".terminal .xterm");
  await w.until(`${text("[data-place] .second")}?.includes("пуснат")`);
  check("the sign starts it at once, and asks nothing", [await has(START), await has("article input[type=radio]"), family(w.pid).filter((p) => p.name === "powershell.exe").length], [false, false, 1]);
  await w.menu("rename");
  await w.type("Скриптове");
  await w.key("Enter", "Enter", 13);
  await w.until(`${plains}[0]==="Скриптове"`);
  check("it is renamed", await w.js(plains), ["Скриптове"]);

  console.log("11. The signs for a new session");
  await withoutEdge(w);
  const signs = () => w.js(`[...document.querySelectorAll(".signs [data-new]")].map(b=>b.innerText.trim())`);
  await w.menu("close");
  await w.click(".ask [data-do=yes]");
  await w.until(`${plains}.length===0`);
  check("with room: a plus, and words beside them", [await signs(), await words(".signs .plus")], [["Claude Code", "Codex", "Друг модел", "Терминал"], "+"]);
  for (let n = 0; n < 3; n++) await w.make("claude-personal");
  await sleep(300);
  check("five tabs: the signs alone, with their names in the tip", [await signs(), await w.js(`[...document.querySelectorAll(".signs [data-new]")].every(b=>b.title&&b.getAttribute("aria-label"))`)], [["", "", "", ""], true]);
  await w.choose(asks);
  await w.click(START.replace("article", "article .line")).catch(() => {});
  if ((await w.js(mark(asks))) === OVER) await w.line("open");
  await w.line("work");
  await w.line("ask");
  await says(asks, "Чака те: разрешение за Bash");
  await sleep(800);
  check("five tabs at 1280 are all in sight, and the reason is still read whole", [await w.js(`(()=>{const r=document.querySelector(".sessions-row .row").getBoundingClientRect();return [...document.querySelectorAll(".sessions-row .tab")].filter(t=>{const b=t.getBoundingClientRect();return b.left>=r.left-1&&b.right<=r.right+1}).length})()`), await whole(`${at(asks)} .mark > span`), await unended(`${at(asks)} .mark > span`)], [5, true, true]);
  await w.picture("1-five-tabs");
  // „Табло“ is wider by its number when something waits on the board, and that is when he looks at both.
  await w.js(`(()=>{const b=document.querySelector(".wide"),n=document.createElement("span");n.className=b.className.replace("wide","count");n.textContent="2";b.querySelector("[data-do=board]").append(n)})()`);
  await sleep(200);
  check("with a number at „Табло“ too", [await w.js(`document.querySelector(".wide .count").getBoundingClientRect().width>=16`), await whole(`${at(asks)} .mark > span`), await unended(`${at(asks)} .mark > span`)], [true, true, true]);
  await w.choose(fresh);
  check("and when another session is in front", [await whole(`${at(asks)} .mark > span`), await unended(`${at(asks)} .mark > span`)], [true, true]);
  await w.choose(asks);
  await w.js(`document.querySelector(".wide .count").remove()`);
  // A word that changes must not move what the mouse is about to press, however late it comes: the mouse stands still
  // for longer than anything here takes. Then the same for a number in the row of the projects.
  const mouse = (x, y) => w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  const stays = async (row, selector, now) => {
    const from = await box(selector);
    await mouse(from.left + 30, from.top + 20);
    await sleep(1500);
    await now();
    await sleep(200);
    check(`while the mouse stands on the row of the ${row} no tab moves`, (await box(selector)).left, from.left);
    await mouse(640, 600);
    await sleep(200);
    check("when it leaves, each is as wide as its words again", (await box(selector)).left === from.left, false);
  };
  await stays("sessions", at(fresh), async () => (await w.line("answer"), await says(asks, "Работи")));
  await stays("projects", `[data-tab="${shop}"] + [data-tab]`, async () => (await w.line("done"), await says(asks, "Готово")));
  await w.line("work");
  await w.line("ask");
  await says(asks, "Чака те: разрешение за Bash");

  console.log("2. The row of projects, ten of them");
  const [, right] = await ends("nav");
  check("at the left end of the row: how many are hidden at the right, none waits", [right[0] > 0, right[1]], [true, ""]);
  await w.click("[data-end=right]:is(nav *)");
  await sleep(400);
  const hidden = await ends("nav");
  check("moved: the project that waits is counted at the left", [hidden[0][0] > 0, hidden[0][1]], [true, "?1"]);
  // Stopped on purpose in the middle of a tab, where its last letters would stand alone. The row goes on to
  // where a tab begins, once the mouse has left it.
  await w.js(`(()=>{const row=document.querySelector("nav .row"),t=row.querySelectorAll("[data-tab]")[1];row.scrollLeft=t.offsetLeft+t.offsetWidth/2})()`);
  await mouse(640, 600);
  // What has just moved it is heard in the next picture of the page.
  await w.js("new Promise((r)=>requestAnimationFrame(()=>requestAnimationFrame(()=>setTimeout(r))))");
  await w.until(`document.querySelector("nav .row").hasAttribute("data-rests")`);
  check("no end of a hidden tab stands beside Общ преглед", await w.js(`(()=>{const r=document.querySelector("nav .row").getBoundingClientRect();
    return [...document.querySelectorAll("[data-tab]")].filter(t=>{const b=t.getBoundingClientRect();return b.left<r.left-4&&b.right>r.left+1}).map(t=>t.dataset.tab)})()`), []);
  await project(PROJECTS.at(-1));
  await sleep(300);
  await w.picture("2-ten-projects");
  check("the arrow with the number leads to the one that waits", await w.click("[data-end=left]:is(nav *)").then(() => appears(`[data-tab="${shop}"].front`)).then(() => true));

  console.log("5. The keys from a terminal");
  await w.choose(asks);
  await w.until(`${screen}.length>2`);
  await w.click(".xterm-screen");
  const typed = await w.js(screen);
  check("(the terminal has the keyboard)", await w.js(`!!document.activeElement.closest(".xterm")`));
  await key("KeyJ", "О", 74);
  await w.until(`document.activeElement?.dataset?.row==="s${asks}"`);
  check("Ctrl+Shift+J: the first one that waits, with the keyboard on it", await has("#tab-overview[aria-selected=true]"));
  await w.key("Enter", "Enter", 13);
  await appears(chosen(asks));
  await w.until(`${screen}.length>2`);
  await w.click(".xterm-screen");
  await key("KeyO", "О", 79);
  check("Ctrl+Shift+O: Общ преглед", await has("#tab-overview[aria-selected=true]"));
  await project("Архив");
  await w.until(`${screen}.length>2`);
  check("nothing of it went into the program", await w.js(screen), typed);

  console.log("6. Ctrl+K finds sessions");
  await w.menu("rename", `session-${fresh}`);
  await w.type("Каталог");
  await w.key("Enter", "Enter", 13);
  await w.until(`${text(`${at(fresh)} .name`)}==="Каталог"`);
  await project("Блог");
  await key("KeyK", "k", 75, 2);
  await appears("dialog [role=combobox]");
  await w.type("катал");
  await appears(`[data-found="session-${fresh}"]`);
  check("a part of the name: the session, with its project", [await w.js(`[...document.querySelectorAll("[data-found]")].map(f=>f.dataset.found)`), (await words(`[data-found="session-${fresh}"]`)).includes("Архив · Codex · Служебен")], [[`session-${fresh}`], true]);
  await w.picture("6-find");
  await w.key("Enter", "Enter", 13);
  await appears(chosen(fresh));
  check("Enter leads to its tab", await has(`[data-tab="${shop}"].front`));

  console.log("12. The accounts");
  const home = join(data, "profiles", "codex-work");
  execFileSync(join(built, "desk-test-client.exe"), ["--log-in", "ana"], { env: { ...process.env, CODEX_HOME: home }, stdio: "ignore" });
  await w.click(".panel .write textarea");
  await w.type("account");
  await w.key("Enter", "Enter", 13);
  await appears("[data-account]");
  await w.picture("12-held");
  await w.click("[data-do=to-accounts]");
  await appears("[data-what=accounts]");
  check("the box of a held account leads to the page, and to its account", [await words("[data-what=accounts] h1"), await w.js(`document.activeElement.dataset.accountOf`)], ["Акаунти и лимити", "codex-work"]);
  check("no line breaks a name in two", await w.js(`[...document.querySelectorAll("[data-account-of] dd, [data-account-of] h2")].filter(d=>{const r=document.createRange();r.selectNodeContents(d);return new Set([...r.getClientRects()].map(b=>Math.round(b.bottom/8))).size>2||d.offsetHeight>32}).map(d=>d.innerText)`), []);
  await w.js(`document.querySelector("[data-what=accounts]").scrollIntoView()`);
  await w.picture("12-accounts");
  await w.click("[data-account-of=codex-work] [data-do=forget-account]");
  await appears("[data-account-of=codex-work] [data-do=forget-yes]");
  check("forgetting asks first", await w.js(`window.__TAURI_INTERNALS__.invoke("accounts").then(a=>!!a.find(x=>x.profile==="codex-work").confirmed)`));
  await w.click("[data-account-of=codex-work] [data-do=forget-no]");
  await w.click("#tab-overview");
  await w.page("#diagnostics");
  await appears("[data-what=heard]");
  check("Диагностика keeps the tests and has no accounts", [await has("#four"), await has("[data-do=forget-account]")], [true, false]);

  console.log("13. The names of the tasks");
  await project("Архив");
  check("the button of the row", await words("[data-do=together]"), "Заедно ▾");
  await w.beside("tasks");
  await appears(".tasks");
  check("the pane", await w.js(`[...document.querySelectorAll(".places h2")].map(h=>h.innerText).includes("Задачи")`));
  await w.beside("tasks");
  await w.choose(asks);
  await w.menu("lead");
  await appears("[data-do=create-tasks]");
  check("the button under the lead session, and what it takes", [await words("[data-do=create-tasks]"), await w.js(`document.querySelector("[data-do=create-tasks]").title`)], ["Вземи предложението", "Взема последното цяло предложение от терминала, или само частта, която маркираш"]);

  console.log("7. What the question at closing lists");
  await project("Блог");
  await begin("codex-personal", "terminal");
  await w.click("[data-do=terminal]");
  await w.until(`${plains}.length===1`);
  await w.until(`${text("[data-place] .second")}?.includes("пуснат")`);
  await begin("claude-personal");
  await begin("codex-personal"); // a conversation in which nothing works
  // Each program of a session or a terminal is the first of its own console, or a server.
  const all = family(w.pid);
  const run = all.filter((p) => /^(claude|powershell|desk-codex-stand-in)\.exe$/.test(p.name)).length + 1; // and Codex in a terminal
  w.cross();
  await appears("dialog[aria-labelledby=closing]");
  const listed = await w.js(`[...document.querySelectorAll("dialog [data-what=programs] li")].map(l=>l.innerText)`);
  check("as many as Windows shows, the held conversation among them", [listed.length, run, listed.filter((l) => l.startsWith("Каталог в „Архив“, разговор с Codex")).length], [6, 6, 1]);
  check("and the number over the list is the same", (await words("dialog")).includes("Пуснати са 6 програми"));
  await w.picture("7-closing");
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  const web = all.filter((p) => p.name === "msedgewebview2.exe");
  check("Спри ги и затвори ends every one", await left(all.filter((p) => !web.includes(p))), []);
  await left(web, 60_000);

  console.log("8. Data that a newer program wrote");
  const file = join(data, "project-desk.sqlite");
  const db = new DatabaseSync(file);
  const { user_version: form } = db.prepare("PRAGMA user_version").get();
  db.exec("PRAGMA wal_checkpoint(TRUNCATE)");
  // The newer one makes a copy before it changes the form.
  mkdirSync(join(data, "database-copies"), { recursive: true });
  const copy = join(data, "database-copies", `form-${form}-copy-1.sqlite`);
  copyFileSync(file, copy);
  db.exec(`PRAGMA user_version = ${form + 1}`);
  db.close();
  const marks = readFileSync(join(data, "marks.json"), "utf8");
  w = await start();
  await appears("[data-what=older]");
  check("it says what happened, and what to do", [await words("#older"), (await words("[data-what=older]")).includes("Затвори този прозорец и отвори по-новата програма.")], ["Отворена е по-стара програма", true]);
  const stamp = await words("[data-what=made]");
  check("from when this program is, where it is and where the copy is", [/^\d{1,2} [а-я]+ \d{4} г\., \d\d:\d\d$/.test(stamp), (await words("[data-what=program]")).toLowerCase().endsWith("project-desk.exe"), (await words("[data-what=copy]")) === copy], [true, true, true]);
  console.log(`     it says: ${stamp}`);
  check("nothing that cannot work is offered", await w.js(`[...document.querySelectorAll("button")].filter(b=>!b.disabled&&b.getClientRects().length).map(b=>b.innerText.trim()||b.ariaLabel)`), ["Общ преглед"]);
  await key("KeyK", "k", 75, 2);
  check("Ctrl+K opens nothing either", await has("dialog"), false);
  await w.picture("8-newer-data");
  await w.picture("8-newer-data-dark", true);
  await w.close();
  const again = new DatabaseSync(file, { readOnly: true });
  check("the data is as the newer one left it", again.prepare("PRAGMA user_version").get().user_version, form + 1);
  again.close();
  check("and so is what is known of the sessions", [readFileSync(join(data, "marks.json"), "utf8") === marks, marks.length > 40], [true, true]);
});
