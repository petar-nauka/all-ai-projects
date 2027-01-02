// The left edge with all projects: `npm run trial:left`. Claude Code and Codex are stand-ins, and
// everybody and everything in it is made up. The dialog of Windows for a folder is never opened:
// what the Rust side would answer to „+“ is played on the page.
import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { BEFORE_12, began, check, family, front, left, open, place, prepare, screen, sleep, tabs, text, trial, widths, withoutEdge } from "./window.mjs";
import { measureFour } from "./contrast.mjs";

const q = JSON.stringify;
const NAMES = ["Архив със снимки", "Блог за водорода", "Водород и климат", "Годишен отчет", "Детски празник", "Електронен каталог", "Желязната къща", "Зимен лагер", "Интервюта", "Йога студио", "Книжарница „Пробна“ с много дълго име на проекта", "Лекции"];
const [ARCHIVE, BLOG, CLIMATE, REPORT, PARTY, CATALOGUE, HOUSE, CAMP, , , BOOKS, LECTURES] = NAMES.map((_, i) => i + 1);
const [CTRL, SHIFT] = [2, 8];
const FIELD = "#edge [data-field=search]";
const question = "#edge dialog";

/** What the panel shows, part by part: its name and the projects in it. */
const parts = `[...document.querySelectorAll("#edge [data-part]")].map(p=>[p.dataset.part.replace("group:",""),[...p.querySelectorAll("[data-project]")].map(r=>Number(r.dataset.project))])`;
/** How many work and how many wait in this row, and the words for who cannot see it. */
const counted = (selector) => `(e=>e?[e.querySelector("[data-works]")?.dataset.works??"0",e.querySelector("[data-waits]")?.dataset.waits??"0",e.querySelector("[data-numbers]")?.ariaLabel??""]:null)(document.querySelector(${q(selector)}))`;
const inGroup = (id) => `#edge [data-part^="group:"] [data-project="${id}"], #edge [data-part=rest] [data-project="${id}"]`;
const seen = (selector) => `(e=>!!e&&e.getClientRects().length>0)(document.querySelector(${q(selector)}))`;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const name of NAMES) mkdirSync(join(folders, name), { recursive: true });
  for (const n of [1, 2, 3]) writeFileSync(join(folders, NAMES[2], `бележка ${n}.md`), `Ред ${n}\n`);
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = (at = data) => open(at, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  /** The name alone: a tab says also who works in it. */
  const named = (it) => it.split("\n")[0];
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const becomes = async (what, expression, expected) => {
    // The last look says what was there, when it never came.
    await w.until(`JSON.stringify(${expression})===${q(q(expected))}`).catch(() => {});
    check(what, await w.js(expression), expected);
  };
  /** What is kept. The database lets nobody else in while the window is open: its Rust side reads it. */
  const kept = (what) => w.js(`window.__TAURI_INTERNALS__.invoke("arrangement").then(a=>${what})`);
  const database = (work, at = data) => {
    const db = new DatabaseSync(join(at, "project-desk.sqlite"));
    try {
      return work(db);
    } finally {
      db.close();
    }
  };
  const mouse = (type, x, y, more = {}) => w.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1, ...more });
  const middle = (selector) => w.js(`(e=>{e.scrollIntoView({block:"nearest"});const b=e.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})(document.querySelector(${q(selector)}))`);
  /** The panel takes no press less than 0.4 seconds after its rows have moved. */
  const press = async (selector) => {
    await appears(selector);
    await sleep(450);
    await w.click(selector);
  };
  const menuOf = async (selector, item) => {
    const [x, y] = await middle(selector);
    for (const type of ["mousePressed", "mouseReleased"]) await mouse(type, x, y, { button: "right", buttons: type === "mousePressed" ? 2 : 0 });
    await appears("#edge [data-menu]");
    if (item) await w.click(`#edge [data-menu=${item}]`);
  };
  const act = async () => {
    await w.until(`document.querySelector("${question} [data-do=act]")?.disabled===false`);
    await w.click(`${question} [data-do=act]`);
    await goes(question);
  };
  const fill = async (selector, value) => {
    await w.click(selector);
    await w.js(`document.querySelector(${q(selector)}).select()`);
    await w.type(value);
  };
  const turn = () => w.key("KeyB", "B", 66, CTRL + SHIFT);
  const begin = async () => {
    const id = await w.make("claude-work");
    await w.click("article [data-do=start]");
    await w.until(`${began} && ${screen}.some(r=>r.startsWith("[events:"))`);
    return id;
  };
  const says = (id, what) => w.until(`document.querySelector('[data-session="${id}"] [data-mark="${id}"] span')?.innerText===${q(what)}`);
  const overview = () => w.click("#tab-overview");

  console.log("1. A first start with twelve projects");
  w = await start();
  await appears("#edge [data-project]");
  check("the edge is there, with every project in one part", await w.js(parts), [["rest", NAMES.map((_, i) => i + 1)]]);
  check("nothing says that anybody works or waits", await has("#edge [data-numbers], #edge [data-line]"), false);
  const [edge, main] = await w.js(`["#edge","#front"].map(s=>{const b=document.querySelector(s).getBoundingClientRect();return [b.left-parseFloat(getComputedStyle(document.querySelector(s)).marginLeft),b.right,innerWidth,b.top]})`);
  check("at the left, and the rest begins where it ends", [edge[0], main[0] === edge[1], main[1] === main[2], main[3] === edge[3]], [0, true, true, true]);
  const names = await w.js(`(r=>{const n=r.querySelector(".name");return [n.scrollWidth>n.clientWidth,r.title.split("\\n")[0]]})(document.querySelector('#edge [data-project="${BOOKS}"]'))`);
  check("a name that does not fit is cut, and whole in the tip", names, [true, NAMES[BOOKS - 1]]);

  console.log("2. To a project, and its tab");
  await press(inGroup(CLIMATE));
  check("a press brings its tab to the front", await w.js(front), NAMES[CLIMATE - 1]);
  await becomes("it is marked by more than a colour: said, in stronger letters and with a bar", `[...document.querySelectorAll("#edge [aria-current]")].map(r=>[Number(r.dataset.project),getComputedStyle(r).fontWeight,getComputedStyle(r,"::before").width])`, [[CLIMATE, "600", "3px"], [CLIMATE, "600", "3px"]]);
  check("it is the one that was in front last", (await w.js(parts))[0], ["recent", [CLIMATE]]);
  check("the edge is there in a project", await w.js(seen("#edge")));
  await overview();
  check("in the overview", await w.js(seen("#edge")));
  await w.page("#accounts");
  await appears("[data-what=accounts]");
  check("and in the accounts", await w.js(seen("#edge")));
  await press(inGroup(CLIMATE));
  await appears(`[data-tab="${CLIMATE}"].front`);
  await begin();
  await w.line("work");
  await says(1, "Работи");
  const row = await w.js(`[...document.querySelectorAll("[data-tab]")].length`);
  await w.click(`[data-tab="${CLIMATE}"] .close`);
  await goes(`[data-tab="${CLIMATE}"]`);
  check("a closed tab leaves the row of tabs", await w.js(`document.querySelectorAll("[data-tab]").length`), row - 1);
  check("its project stays in the edge, says that it has no tab, and that its session works", [await w.js(`document.querySelector(${q(inGroup(CLIMATE))}).title.split("\\n").at(-1)`), await w.js(counted(inGroup(CLIMATE)))], ["Сега няма таб. Натискането го отваря.", ["1", "0", "работят: 1"]]);
  check("and in the database, with its session", await kept(`(p=>[p?.name,p?.sessions.length,a.tabs.includes(${CLIMATE})])(a.projects.find(p=>p.id===${CLIMATE}))`), [NAMES[CLIMATE - 1], 1, false]);
  await press(inGroup(CLIMATE));
  await appears(`[data-tab="${CLIMATE}"].front`);
  await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
  check("a press opens the tab again, and its session has gone on", [named((await w.js(tabs)).at(-1)), family(w.pid).filter((p) => p.name === "claude.exe").length], [NAMES[CLIMATE - 1], 1]);

  console.log("3. Favourites, with the mouse and with the keyboard");
  await menuOf(inGroup(BOOKS), "favourite");
  await becomes("„Добави в любими“: first in the edge", `${parts}[0]`, ["favourites", [BOOKS]]);
  await menuOf(inGroup(BLOG), "favourite");
  await becomes("a new one goes last", `${parts}[0]`, ["favourites", [BOOKS, BLOG]]);
  const focusRow = (key) => w.js(`document.querySelector('#edge [data-row="${key}"]').focus()`);
  const focused = `document.activeElement?.dataset?.row??null`;
  await focusRow(`rest/${CATALOGUE}`);
  await w.key("F10", "F10", 121, SHIFT);
  await appears("#edge [data-menu]");
  // Before it stand „Настройки“, „Помощници“, „Идеи“ and the rules for the agents.
  for (let i = 0; i < 4; i++) await w.key("ArrowDown", "ArrowDown", 40);
  await w.key("Enter", "Enter", 13);
  await becomes("the same with the keyboard alone", `${parts}[0]`, ["favourites", [BOOKS, BLOG, CATALOGUE]]);
  await focusRow(`favourites/${CATALOGUE}`);
  await w.key("ArrowUp", "ArrowUp", 38, CTRL + SHIFT);
  await becomes("Ctrl+Shift+↑ moves it up, and the keyboard stays on it", `[${parts}[0],${focused}]`, [["favourites", [BOOKS, CATALOGUE, BLOG]], `favourites/${CATALOGUE}`]);
  const [from, to] = [await middle(`#edge [data-row="favourites/${BLOG}"]`), await middle(`#edge [data-row="favourites/${BOOKS}"]`)];
  await mouse("mousePressed", ...from, { buttons: 1 });
  for (let i = 1; i <= 8; i++) await mouse("mouseMoved", from[0], from[1] + ((to[1] - 9 - from[1]) * i) / 8, { buttons: 1 });
  await mouse("mouseReleased", to[0], to[1] - 9);
  await becomes("and by dragging", `${parts}[0]`, ["favourites", [BLOG, BOOKS, CATALOGUE]]);
  check("nothing was opened by it", named(await w.js(front)), NAMES[CLIMATE - 1]);
  for (const id of [REPORT, PARTY, HOUSE, CAMP, LECTURES, ARCHIVE, BLOG]) {
    await press(inGroup(id));
    await appears(`[data-tab="${id}"].front`);
  }
  check("„Последни“: the five that were in front last and are no favourites", (await w.js(parts))[1], ["recent", [ARCHIVE, LECTURES, CAMP, HOUSE, PARTY]]);
  await menuOf(`#edge [data-row="favourites/${CATALOGUE}"]`, "favourite");
  await becomes("„Махни от любими“", `${parts}[0]`, ["favourites", [BLOG, BOOKS]]);

  console.log("4. Groups");
  const toGroup = async (id, name) => {
    await menuOf(inGroup(id), "group");
    await appears(question);
    const there = await w.js(`[...document.querySelectorAll("${question} label")].findIndex(l=>l.innerText.trim()===${q(name)})`);
    if (there < 0) await fill(`${question} [data-field=group]`, name);
    else await w.click(`${question} label:nth-of-type(${there + 1}) input`);
    await act();
  };
  await toGroup(PARTY, "Клиенти");
  for (const id of [HOUSE, BOOKS, CATALOGUE]) await toGroup(id, "Клиенти");
  for (const id of [CLIMATE, BLOG, LECTURES]) await toGroup(id, "Наука");
  for (const id of [ARCHIVE, CAMP]) await toGroup(id, "Лични");
  const groups = `${parts}.filter(([name])=>!["favourites","recent"].includes(name))`;
  await becomes("a new group, and one that exists; by the alphabet, and those in none last", groups, [["Клиенти", [PARTY, CATALOGUE, HOUSE, BOOKS]], ["Лични", [ARCHIVE, CAMP]], ["Наука", [BLOG, CLIMATE, LECTURES]], ["rest", [REPORT, 9, 10]]]);
  await menuOf(inGroup(HOUSE), "out");
  await becomes("„Извади от групата“", `${groups}.at(-1)`, ["rest", [REPORT, HOUSE, 9, 10]]);
  await focusRow("group:Лични");
  await w.key("ArrowLeft", "ArrowLeft", 37);
  await becomes("← folds a group", groups + `[1]`, ["Лични", []]);
  await w.key("F2", "F2", 113);
  await appears(`${question} [data-field=name]`);
  await w.type("наука ");
  check("the name of another group is refused, in words", [await words(`${question} [role=status]`), await w.js(`document.querySelector("${question} [data-do=act]").disabled`)], ["Вече има група с това име.", true]);
  await fill(`${question} [data-field=name]`, "За мен");
  await w.key("Enter", "Enter", 13);
  await goes(question);
  await becomes("renamed with F2, and still folded", groups + `.map(([n,p])=>[n,p.length])`, [["За мен", 0], ["Клиенти", 3], ["Наука", 3], ["rest", 4]]);
  await toGroup(REPORT, "За кратко");
  await becomes("a group for one project", groups + `.map(([n])=>n)`, ["За кратко", "За мен", "Клиенти", "Наука", "rest"]);
  await menuOf(inGroup(REPORT), "out");
  await becomes("goes by itself when it is empty", groups + `.map(([n])=>n)`, ["За мен", "Клиенти", "Наука", "rest"]);
  check("the same groups in the overview", (await overview(), await w.js(`[...document.querySelectorAll("#front section h4")].map(h=>h.innerText)`)), ["За мен", "Клиенти", "Наука", "Без група"]);

  console.log("5. Who works and who waits");
  /** Every project, as its row here and its row in the overview say it at the same moment. */
  const both = `[...document.querySelectorAll("#front li[data-project]")].map(li=>{const n=(e)=>[e?.querySelector("[data-works]")?.dataset.works??"0",e?.querySelector("[data-waits]")?.dataset.waits??"0"].join("/");const id=li.dataset.project;return [Number(id),n(li),[...document.querySelectorAll('#edge [data-project="'+id+'"]')].map(n)]})`;
  const differ = `${both}.filter(([,there,here])=>here.some(one=>one!==there))`;
  // On its name, as a person does: in the middle of the row a look can have the button of its menu.
  await press(`#edge [data-row="group:За мен"] .name`);
  await press(inGroup(BOOKS));
  const asks = await begin();
  await w.line("ask");
  await says(asks, "Чака те: разрешение за Bash");
  const works = await begin();
  await w.line("work");
  await says(works, "Работи");
  await becomes("one works and one waits, apart, each with its sign", `[...document.querySelectorAll(${q(`${inGroup(BOOKS)}`)})].map(r=>[...r.querySelectorAll("[data-numbers]>span")].map(s=>s.innerText.replace(/[\\s\\uFE0E]/g,"")))`, [["▶1", "?1"]]);
  check("nothing where nobody works or waits", await w.js(`document.querySelector(${q(inGroup(PARTY))}).querySelector("[data-numbers]")`), null);
  await w.click(`[data-tab="${BOOKS}"] .close`);
  await goes(`[data-tab="${BOOKS}"]`);
  await overview();
  await w.until(`${both}.length===12`);
  check("the numbers of the overview at the same moment, for all twelve, also without a tab", [await w.js(differ), await w.js(`${both}.filter(([,n])=>n!=="0/0").map(([id,n])=>[id,n])`)], [[], [[BOOKS, "1/1"], [CLIMATE, "1/0"]]]);
  await press(`#edge [data-row="group:Клиенти"] .name`);
  await becomes("a folded group says the sum of its projects", counted(`#edge [data-row="group:Клиенти"]`), ["1", "1", "работят: 1 · чакат те: 1"]);
  await press(`#edge [data-row="group:Клиенти"] .name`);
  await becomes("an open one leaves it to its rows", counted(`#edge [data-row="group:Клиенти"]`), ["0", "0", ""]);
  // Every change from now on, in both places, frame by frame.
  await w.js(`(()=>{window.apart=0;window.looks=0;const look=()=>{window.looks++;if(${differ}.length)window.apart++;window.watch=requestAnimationFrame(look)};look()})()`);
  await press(inGroup(CLIMATE));
  await appears(`[data-tab="${CLIMATE}"].front`);
  await w.line("after 2 ask");
  await overview();
  await w.until(`document.querySelector(${q(`${inGroup(CLIMATE)}`)})?.querySelector("[data-waits]") && document.querySelector('#front li[data-project="${CLIMATE}"] [data-waits]')`);
  check("when one begins to wait, no frame shows another number here than there", [await w.js("window.apart"), await w.js("cancelAnimationFrame(window.watch),window.looks>10")], [0, true]);

  console.log("6. The sessions that wait, above the list");
  /** The same moment: the row in the overview and the row here. */
  await becomes("they are the ones that „Общ преглед“ has on top, in its order", `[[...document.querySelectorAll("#edge ul.top [data-line]")].map(r=>"s"+r.dataset.line),[...document.querySelector("#front h3[data-part=waits]").nextElementSibling.querySelectorAll("[data-row]")].map(r=>r.dataset.row)]`, [[`s${asks}`, "s1"], [`s${asks}`, "s1"]]);
  check("those that work are one line, folded", [await words("#edge [data-line=works]"), await w.js(`document.querySelector("#edge [data-line=works]").ariaExpanded`)], ["Работят 1", "false"]);
  await w.picture("1-edge");
  await w.picture("1-edge-dark", true);
  if (process.env.TRIAL_CONTRAST || process.env.TRIAL_LEFT_CONTRAST !== "0") check("every text of the edge has a contrast of 4.5 or more, in the four looks", (await measureFour(w)).panels.filter((one) => /projects|sessions/.test(one)), []);
  await press(`#edge [data-line="${asks}"]`);
  await appears(`[data-tab="${BOOKS}"].front`);
  check("a press goes to that session, and opens its tab", await has(`[data-session="${asks}"] [aria-selected=true]`));
  await w.picture("2-edge-project");
  await press("#edge [data-line=works]");
  await becomes("„Работят“ opens", `[...document.querySelectorAll("#edge ul.below [data-line]")].map(r=>Number(r.dataset.line))`, [works]);
  const list = `[...document.querySelectorAll("#edge .list [data-row]")].map(r=>r.dataset.row)`;
  const rows = await w.js(list);
  await w.click("#edge [data-do=waiting]");
  await goes("#edge [data-line]");
  check("the switch hides them, and the list stands as without them", [await w.js(list), await w.js(`(e=>e.getBoundingClientRect().height)(document.querySelector("#edge .above"))`), await w.js(`document.querySelector("#edge [data-do=waiting]").ariaPressed`)], [rows, 0, "false"]);
  await w.click("#edge [data-do=waiting]");
  await appears("#edge ul.below [data-line]");
  check("and brings them back, open as they were", await has("#edge [data-line=works][aria-expanded=true]"));

  console.log("7. Hidden and shown, wider and narrower");
  await w.js(`document.querySelector("article .terminal textarea").focus()`);
  const before = await w.js(`document.querySelector("#front").getBoundingClientRect().left`);
  await turn();
  await goes("#edge");
  check("Ctrl+Shift+B from a terminal hides it: no room is taken, and the keyboard stays", [await w.js(`(b=>[b.left,b.right===innerWidth])(document.querySelector("#front").getBoundingClientRect())`), await w.js(`!!document.activeElement.closest(".terminal")`)], [[0, true], true]);
  await w.picture("3-hidden");
  await turn();
  await appears("#edge");
  await becomes("again: it is back as wide, with the keyboard in its field", `[document.querySelector("#front").getBoundingClientRect().left,document.activeElement.matches("${FIELD}")]`, [before, true]);
  await w.key("Escape", "Escape", 27);
  await becomes("Escape gives the keyboard back to the terminal", `!!document.activeElement.closest(".terminal")`, true);
  await w.click("nav [data-do=edge]");
  await goes("#edge");
  await w.click("nav [data-do=edge]");
  await appears("#edge");
  check("a press on „Проекти“ does the same", await w.js(`document.querySelector("nav [data-do=edge]").ariaPressed`), "true");
  const wide = `Math.round(document.querySelector("#edge").offsetWidth)`;
  const was = await w.js(wide);
  await w.drag("[data-border=edge]", 60);
  await becomes("its border is dragged by 60 points", wide, was + 60);
  await w.drag("[data-border=edge]", -900);
  await becomes("never below 180", wide, 180);
  await w.drag("[data-border=edge]", 900);
  await becomes("nor over 420", wide, 420);
  await w.js(`document.querySelector("[data-border=edge]").focus()`);
  for (let i = 0; i < 5; i++) await w.key("ArrowLeft", "ArrowLeft", 37);
  await becomes("and by the arrows", wide, 300);

  console.log("8. A name typed in the field");
  await w.click(FIELD);
  await w.type("вод");
  await becomes("only what is found stays, the best answer first", parts, [["found", [CLIMATE, BLOG]]]);
  await w.key("Escape", "Escape", 27);
  await w.type("отчет");
  await w.key("Enter", "Enter", 13);
  await appears(`[data-tab="${REPORT}"].front`);
  check("Enter opens the only one", await w.js(front), NAMES[REPORT - 1]);
  await w.click("#edge [data-do=clear]");

  console.log("9. A folder that is added");
  // The commands go by `fetch`. Without this the dialog of Windows would open: it is looked at first.
  await w.js(`(()=>{const real=window.fetch,say=(how,what)=>new Response(JSON.stringify(what),{headers:{"Tauri-Response":how,"content-type":"application/json"}});window.answers=[()=>say("ok",null),()=>say("error","Тази папка вече е добавена като проект „Лекции“.")];window.played=async(to,...more)=>String(to).endsWith("/add_project")?window.answers.shift()():real(to,...more);window.fetch=window.played})()`);
  if (!(await w.js(`window.fetch===window.played&&window.__TAURI_INTERNALS__.convertFileSrc("add_project","ipc").endsWith("/add_project")`))) throw new Error("the answer of the dialog is not played: „+“ is not pressed");
  await w.click("#edge [data-do=add]");
  await w.until("window.answers.length===1");
  check("given up in the dialog: nothing happens", [await has("#edge [role=alert]"), (await w.js(tabs)).length], [false, 12]);
  await w.click("#edge [data-do=add]");
  await appears("#edge [role=alert]");
  check("refused: the reason stands above the list", await words("#edge [role=alert]"), "Тази папка вече е добавена като проект „Лекции“.");

  console.log("10. Removed from the program");
  await press(inGroup(CLIMATE));
  await appears(`[data-tab="${CLIMATE}"].front`);
  await w.click(`[data-tab="${CLIMATE}"] .close`);
  await menuOf(inGroup(CLIMATE), "remove");
  await appears(`${question} [data-is=goes]`);
  check("first it says what goes and what stays", (await w.js(text(`${question} [data-is=goes]`))).split("\n"), [
    "Пуснатите в него програми (1) ще спрат веднага.",
    "Сесии в него: 1. Те се махат от програмата, а разговорите им остават при Claude Code, Codex и OpenCode.",
    "Запазеното от сесиите му, текстове и поставени картини, също се изтрива.",
    "Папката на диска остава, с всичко в нея.",
  ]);
  await w.picture("4-remove");
  await w.click(`${question} [data-do=cancel]`);
  await goes(question);
  check("„Откажи“ changes nothing", [await has(inGroup(CLIMATE)), family(w.pid).filter((p) => p.name === "claude.exe").length], [true, 3]);
  const ends = family(w.pid).filter((p) => p.name === "claude.exe").length;
  await menuOf(inGroup(CLIMATE), "remove");
  await act();
  await goes(`#edge [data-project="${CLIMATE}"]`);
  check("„Премахни“ takes it out, with its session, and its folder stays", [await kept(`a.projects.filter(p=>p.id===${CLIMATE}).length`), existsSync(join(folders, NAMES[CLIMATE - 1], "бележка 1.md"))], [0, true]);
  let now = ends;
  for (let i = 0; i < 100 && now !== ends - 1; i++) (now = family(w.pid).filter((p) => p.name === "claude.exe").length), await sleep(100);
  check("its program has ended, and no other", now, ends - 1);

  console.log("11. After a restart");
  await press(`#edge [data-row="group:Наука"] .name`);
  const last = [await w.js(parts), await w.js(wide), named(await w.js(front))];
  const all = family(w.pid);
  await w.cross();
  await appears("dialog[aria-labelledby=closing]");
  check("the question at closing comes as before", (await words("dialog[aria-labelledby=closing]")).includes("Пуснати са 2 програми"));
  await w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  check("nothing of the window is left", await left(all, 120_000), []);
  w = await start();
  await appears("#edge [data-project]");
  check("the same parts, the same folded group, as wide, the same project in front", [await w.js(parts), await w.js(wide), named(await w.js(front))], last);
  await turn();
  await goes("#edge");
  await w.close();
  w = await start();
  check("hidden, it stays hidden at the next start", [await has("#edge"), await w.js(`document.querySelector("nav [data-do=edge]").ariaPressed`)], [false, "false"]);
  await turn();
  await appears("#edge");

  console.log("12. Small windows");
  await press(inGroup(LECTURES)).catch(() => {});
  await overview();
  await press(inGroup(ARCHIVE));
  writeFileSync(join(folders, NAMES[0], "дневник.md"), "Ред\n");
  await w.click("[data-new=terminal]");
  await appears(".xterm");
  await appears(".row[data-path]");
  await w.click(".row[data-path]");
  await w.until(`${widths}.length===3`);
  await w.js(`document.querySelector('[data-border=edge]').focus()`);
  await w.size(1280, 800);
  for (let i = 0; i < 3; i++) await w.key("ArrowLeft", "ArrowLeft", 37);
  await w.key("ArrowRight", "ArrowRight", 39);
  for (const width of ["hidden", 1920, 1600, 1280, 1120, 1000, 999, 800, 720]) {
    // At 1280 once without the edge, to compare.
    if (width === "hidden") await withoutEdge(w);
    else await w.size(width, width === 720 ? 520 : 800);
    const [columns, each, panel] = await w.js(`[document.querySelector(".xterm-rows > *")?.parentElement?Math.floor(document.querySelector(".terminal").clientWidth/(document.querySelector(".xterm-screen").offsetWidth/Math.max(1,Math.round(document.querySelector(".xterm-screen").offsetWidth/7.7)))):0,${widths},${seen("#edge")}?${wide}:0]`);
    console.log(`     ${width} wide: the edge ${panel}, the tree, the terminal and the editor ${each.join(", ")}; about ${columns} signs in a line`);
    if (width === "hidden") await turn(), await appears("#edge");
  }
  check("at 720 by 520 it is not beside the project", await has("#edge"), false);
  await turn();
  await appears("#edge.over");
  const over = await w.js(`(()=>{const e=document.querySelector("#edge").getBoundingClientRect(),f=document.querySelector("#front").getBoundingClientRect();return [f.left,f.width,e.left-parseFloat(getComputedStyle(document.querySelector("#edge")).marginLeft),document.elementFromPoint(e.width/2,e.top+e.height/2).closest("#edge")!==null,document.documentElement.scrollWidth<=innerWidth]})()`);
  check("it opens over the rest, which does not move", over, [0, 720, 0, true, true]);
  await w.picture("5-small");
  await press(inGroup(BOOKS));
  await goes("#edge");
  check("and closes after a press on a project", await w.js(front), NAMES[BOOKS - 1]);
  await w.click("nav [data-do=edge]");
  await appears("#edge");
  await becomes("opened with the mouse it has the keyboard too", `document.activeElement.matches("${FIELD}")`, true);
  await w.key("Escape", "Escape", 27);
  await goes("#edge");
  await becomes("and gives it back", `document.activeElement.matches("nav [data-do=edge]")`, true);
  await w.click("nav [data-do=edge]");
  await appears("#edge");
  await mouse("mousePressed", 700, 300, { buttons: 1 });
  await mouse("mouseReleased", 700, 300);
  await goes("#edge");
  check("Escape and a press beside it close it too", await has("#edge"), false);
  await w.size();
  await appears("#edge:not(.over)");
  check("in a wide window it is there again, as it was left", await w.js(wide), 252);
  const rest = family(w.pid);
  await w.cross();
  await appears("dialog[aria-labelledby=closing]").then(() => w.click("[data-do=close-all]")).catch(() => {});
  await w.gone();
  check("nothing of the window is left", await left(rest, 120_000), []);

  console.log("13. Sixty projects in eight groups");
  const [many, manyFolders] = [join(place, "много"), join(place, "Много проекти")];
  for (let n = 1; n <= 60; n++) mkdirSync(join(manyFolders, `Проект ${String(n).padStart(2, "0")}`), { recursive: true });
  prepare(many, manyFolders);
  database((db) => db.exec(`UPDATE projects SET group_name = 'Група ' || (id % 8 + 1); UPDATE projects SET favourite = id WHERE id < 4; UPDATE projects SET last_front = id WHERE id > 40`), many);
  w = await start(many);
  await appears("#edge [data-project]");
  check("every one is there, in eight groups", await w.js(`(p=>[p.map(([n,all])=>[n,all.length]),new Set(p.flatMap(([,all])=>all)).size])(${parts})`), [[["favourites", 3], ["recent", 5], ...[1, 2, 3, 4, 5, 6, 7, 8].map((n) => [`Група ${n}`, n >= 2 && n <= 5 ? 8 : 7])], 60]);
  const stood = await w.js(`[document.querySelector("#front").getBoundingClientRect().top,document.documentElement.scrollTop]`);
  await w.js(`document.querySelector('#edge [data-row="favourites/1"]').focus()`);
  await w.key("End", "End", 35);
  check("End leads to the last: only the list has scrolled", [await w.js(`document.querySelector("#edge .list [role=tree]").scrollTop>200`), await w.js(`[document.querySelector("#front").getBoundingClientRect().top,document.documentElement.scrollTop]`), await w.js(`document.documentElement.scrollHeight<=innerHeight`)], [true, stood, true]);
  await w.picture("6-sixty");
  await w.close();

  console.log("14. Data of the form before");
  const newest = database((db) => db.prepare("PRAGMA user_version").get().user_version, many);
  database((db) => db.exec(`PRAGMA wal_checkpoint(TRUNCATE); ${BEFORE_12} PRAGMA user_version = 11`), many);
  w = await start(many);
  await appears("#edge [data-project]");
  check("it opens, with the groups, and with the edge shown", (await w.js(parts)).length, 8);
  await w.close();
  check("the form is the new one, and a copy of the old was made first", [database((db) => db.prepare("PRAGMA user_version").get().user_version, many), readdirSync(join(many, "database-copies"))], [newest, ["form-11-copy-1.sqlite"]]);
});
