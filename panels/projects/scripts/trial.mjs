// Works in the built trial window as a person would, and measures. The projects are made up and
// nothing is read from the disk. Leave the window alone meanwhile.
//   npm run trial -- [--no-times] [--above: only the sessions above the list] [--seven: only the looks of 2027]
import { forms } from "../../files/scripts/forms.mjs";
import { colours, THEMES } from "../../terminal/scripts/colours.mjs";
import { closeToMouse, hand } from "../../order/scripts/drag.mjs";
import { aboveTheList } from "./above.mjs";
import { sevenLooks } from "./seven.mjs";
import { SIGNS } from "./signs.mjs";
import { family, left, open, sleep } from "./window.mjs";

let failed = 0;
let passed = 0;
function check(what, seen, expected = true) {
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  ok ? passed++ : failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}
const part = (name) => console.log(`\n${name}`);

const w = await open();
const { js, key, click } = w;
const q = JSON.stringify;
const has = (selector) => js(`!!document.querySelector(${q(selector)})`);
const text = (selector) => js(`document.querySelector(${q(selector)})?.innerText.replace(/\s+/g," ").trim()`);
const names = (where) => js(`[...document.querySelectorAll(${q(`${where} [data-project] .name`)})].map(e=>e.textContent)`);
const told = () => js(`made.told.at(-1) ?? null`);
const many = () => js(`made.told.length`);
/** The row that has the keyboard, by its key. */
const at = () => js(`document.activeElement?.dataset.row ?? document.activeElement?.dataset.field ?? document.activeElement?.dataset.do ?? document.activeElement?.dataset.menu ?? document.activeElement?.tagName`);
const items = () => js(`[...document.querySelectorAll("[data-menu]")].map(e=>e.dataset.menu)`);
const row = (which) => `[data-row="${which}"]`;
const set = (what, value) => js(`(()=>{const e=document.querySelector('[data-do="${what}"]');e.type==="checkbox"?e.checked=${JSON.stringify(value)}:e.value="${value}";for(const t of ["input","change"])e.dispatchEvent(new Event(t,{bubbles:true}));return new Promise(r=>setTimeout(r,80))})()`);
const fresh = async (count = 12) => {
  await js(`made.use(${count})`);
  await sleep(120);
};
const down = () => key("ArrowDown", "ArrowDown", 40);
const up = () => key("ArrowUp", "ArrowUp", 38);
const right = () => key("ArrowRight", "ArrowRight", 39);
const leftKey = () => key("ArrowLeft", "ArrowLeft", 37);
const enter = () => key("Enter", "Enter", 13);
const escape = () => key("Escape", "Escape", 27);
const tab = (back) => key("Tab", "Tab", 9, back ? 8 : 0);
const focus = (which) => js(`document.querySelector(${q(row(which))}).focus()`);
const search = async (words) => {
  await w.type('[data-field="search"]', words);
  await sleep(50);
};
const CLUB = "group:Клуб";

async function edge() {
  await aboveTheList(w, check, { set, fresh, told, at });
  // The rest is the list alone, with its twelve projects.
  await set("above", "today");
  await fresh();
}

run: try {
  await closeToMouse(w);
  if (process.argv.includes("--seven")) {
    await sevenLooks(w, check, { set, fresh });
    break run;
  }
  await edge();
  if (process.argv.includes("--above")) break run;
  part("The three parts");
  check("the parts from the top", await js(`[...document.querySelectorAll("[data-part]")].map(e=>e.dataset.part)`), ["favourites", "recent", CLUB, "group:Сайтове", "group:Уроци", "rest"]);
  check("their titles", await js(`[...document.querySelectorAll(".title,.group .name")].map(e=>e.textContent)`), ["Любими", "Последни", "Клуб", "Сайтове", "Уроци", "Без група"]);
  check("the favourites stand in the order that the window gives", await names('[data-part="favourites"]'), ["Рецепти", "Пробен магазин", "Календар на клуба"]);
  check("the five most recent that are not favourites", await names('[data-part="recent"]'), ["Семейно дърво", "Училищен сайт", "Речник на билките", "Архив със снимки", "Map Editor"]);
  check("a group by name", await names(`[data-part="${CLUB}"]`), ["Архив със снимки", "Календар на клуба", "Weather Station"]);
  check("those in no group are last", await names('[data-part="rest"]'), ["Каталог на книги", "Рецепти", "Семейно дърво"]);
  await js(`made.projects = made.projects.map(p=>({...p,favourite:null,lastFront:null}))`);
  check("a part with nothing in it is not drawn", await js(`[...document.querySelectorAll("[data-part]")].map(e=>e.dataset.part)`), [CLUB, "group:Сайтове", "group:Уроци", "rest"]);
  await fresh();
  await click(row(CLUB));
  check("a press folds a group, and the window is told", [await told(), await names(`[data-part="${CLUB}"]`), await js(`document.querySelector(${q(row(CLUB))}).getAttribute("aria-expanded")`)], ["сгъни групата „Клуб“", [], "false"]);
  await click(row(CLUB));
  check("another press unfolds it", [await told(), (await names(`[data-part="${CLUB}"]`)).length], ["разгъни групата „Клуб“", 3]);

  part("The numbers");
  const seen = (n) => js(`[...document.querySelectorAll('[data-project="${n}"]')].map(e=>e.querySelector(".numbers").innerText.replace(/\\s+/g,"").replace(/\\uFE0E/g,""))`);
  check("one works and one waits, each with its sign, wherever the project stands", await seen(2), ["▶1?1", "▶1?1"]);
  check("nothing at zero", await seen(3), [""]);
  await js(`made.numbers.set(3,{works:0,waits:4})`);
  check("only those that wait", await seen(3), ["?4"]);
  const tree = async () => (await w.send("Accessibility.getFullAXTree")).nodes.filter((n) => !n.ignored).map((n) => ({ role: n.role?.value, name: n.name?.value, ...Object.fromEntries((n.properties ?? []).map((p) => [p.name, p.value.value])) }));
  const heard = await tree();
  const items2 = heard.filter((n) => n.role === "treeitem");
  check("a screen reader hears a tree with its name", heard.filter((n) => n.role === "tree").map((n) => n.name), ["Проекти"]);
  check("it hears the parts as groups", ["Любими", "Последни", "Клуб", "Без група"].every((name) => heard.some((n) => n.role === "group" && n.name === name)));
  check("it hears the numbers with the name", items2.some((n) => n.name === "Училищен сайт работят: 1 · чакат те: 1"));
  check("it hears a group that can be folded, and the projects a level below", [items2.find((n) => n.name === "Клуб")?.expanded, items2.find((n) => n.name === "Клуб")?.level, items2.filter((n) => n.name?.startsWith("Weather Station")).map((n) => n.level)], [true, 1, [2]]);

  part("A folded group");
  const SITES = "group:Сайтове";
  const LESSONS = "group:Уроци";
  const sums = (which) => js(`document.querySelector(${q(row(which))}).querySelector("[data-numbers]")?.innerText.replace(/\\s+/g,"").replace(/\\uFE0E/g,"") ?? null`);
  const three = async () => [await sums(CLUB), await sums(SITES), await sums(LESSONS)];
  const heading = async (name) => (await tree()).filter((n) => n.role === "treeitem" && n.level === 1 && n.name?.startsWith(name)).map((n) => [n.name, n.expanded]);
  /** Where each row and each thing in a heading stands. */
  const shape = () => js(`[...document.querySelectorAll("[data-row],.group>*")].map(e=>{const b=e.getBoundingClientRect();return [b.x,b.y,b.width,b.height].map(n=>Math.round(n*100)/100).join(" ")})`);
  const rowsAt = () => js(`[...document.querySelectorAll("[data-row]")].map(e=>{const b=e.getBoundingClientRect();return [b.x,b.y,b.width,b.height].map(n=>Math.round(n*100)/100).join(" ")})`);
  await fresh();
  await w.mouse(900, 5);
  check("while they are open, no heading has sums", await three(), [null, null, null]);
  const openWith = await shape();
  check("an open one is heard by its name", await heading("Сайтове"), [["Сайтове", true]]);
  await js(`made.sums=false`);
  check("and stands the same when the window gives no sums", await shape(), openWith);
  await set("groups", "folded");
  const without = await rowsAt();
  check("folded, without the piece: no sums and no place for them", [await three(), await js(`document.querySelectorAll(".group .numbers").length`)], [[null, null, null], 0]);
  await js(`made.sums=true`);
  await sleep(60);
  check("folded: some work, some wait, nothing happens", await three(), ["▶4", "▶2?1", null]);
  check("the rows stand and are as high as without them", await rowsAt(), without);
  check("where nothing happens the heading is as without the piece", await js(`(()=>{const r=document.querySelector(${q(row(LESSONS))}).querySelector(".numbers");return [r.childElementCount,r.getBoundingClientRect().width]})()`), [0, 0]);
  check("a screen reader hears them with the name, and that it is folded", [await heading("Сайтове"), await heading("Клуб"), await heading("Уроци")], [[["Сайтове работят: 2 · чакат те: 1", false]], [["Клуб работят: 4", false]], [["Уроци", false]]]);
  await js(`made.numbers.set(9,{works:0,waits:1})`);
  check("one begins to wait inside: its folded group says so", await sums(LESSONS), "?1");
  await js(`document.querySelector(${q(row(CLUB))}).focus()`);
  await down();
  check("the keyboard goes from heading to heading, and not into the sums", [await at(), await js(`document.querySelectorAll(".group [data-numbers] [tabindex],.group [data-numbers][tabindex]").length`)], [SITES, 0]);
  const beforeEnter = await many();
  await enter();
  check("Enter unfolds it, and the sums give way to the rows", [(await many()) - beforeEnter, await told(), await at(), await sums(SITES), (await names(`[data-part="${SITES}"]`)).length], [1, "разгъни групата „Сайтове“", SITES, null, 3]);
  await leftKey();
  check("the arrow left folds it again, with them", [await at(), await sums(SITES)], [SITES, "▶2?1"]);
  await click(`${row(SITES)} [data-numbers]`);
  check("a press on them is a press on the heading", await told(), "разгъни групата „Сайтове“");
  await set("groups", "folded");
  await search("сайт");
  check("a narrowed list has no headings; who waits is said beside its name", [await js(`document.querySelectorAll(".group").length`), await names(".list"), await seen(2)], [0, ["Училищен сайт"], ["▶1?1"]]);
  await escape();
  check("after it the folded group has its sums again", await sums(SITES), "▶2?1");
  await js(`made.numbers.set(3,{works:12,waits:88});made.projects=made.projects.map(p=>p.group==="Сайтове"?{...p,group:"Сайтове на много дълго име на група"}:p);made.foldAll(true)`);
  const LONG = row("group:Сайтове на много дълго име на група");
  for (const width of [180, 260, 420]) {
    await set("width", width);
    const s = await js(`(()=>{const box=(e)=>e.getBoundingClientRect(),r=document.querySelector('${LONG}'),n=r.querySelector("[data-numbers]"),c=r.querySelector(".count"),m=r.querySelector(".name");
      return [box(r).height,box(n).height<=24,n.scrollWidth<=n.parentElement.clientWidth+1&&box(n).width>60,box(m).right<=box(n).left&&box(n).right<=box(c).left&&box(c).right<=box(r).right,c.scrollWidth<=c.clientWidth+1,box(m).width>20]})()`);
    check(`${width}: the sums and the count are whole, the name gives way, the row is as high as any`, s, [26, true, true, true, true, true]);
    if (width === 180) {
      check("180: the name is cut with dots", await js(`(()=>{const e=document.querySelector('${LONG}').querySelector(".name");return [e.scrollWidth>e.clientWidth,getComputedStyle(e).textOverflow]})()`), [true, "ellipsis"]);
      await click(`${LONG} .name`, "right");
      check("180: also with its sign in sight", await js(`(()=>{const box=(e)=>e.getBoundingClientRect(),r=document.querySelector('${LONG}');return r.querySelector(".more").checkVisibility()&&box(r.querySelector(".more")).right<=box(r.querySelector("[data-numbers]")).left&&box(r.querySelector(".count")).right<=box(r).right&&box(r).height===26})()`));
      await escape();
    }
  }
  await set("width", 260);
  await set("groups", "open");

  part("The project in front");
  await fresh();
  const marks = (n) => js(`[...document.querySelectorAll('[data-project="${n}"]')].map(e=>[getComputedStyle(e).fontWeight,getComputedStyle(e,"::before").width,e.getAttribute("aria-current")])`);
  check("it has a bar, stronger letters and a word for the screen reader", await marks(1), [["600", "3px", "true"], ["600", "3px", "true"]]);
  check("no other has them", await js(`[...document.querySelectorAll('[data-project]:not([data-project="1"])')].every(e=>getComputedStyle(e).fontWeight==="400"&&getComputedStyle(e,"::before").content==="none"&&!e.hasAttribute("aria-current"))`));
  const tip = (n) => js(`document.querySelector('[data-project="${n}"]').title`);
  check("the tip has the whole name and the folder", await tip(1), "Пробен магазин\nC:\\Проба\\Сайтове\\Пробен магазин");
  check("the tip of one without a tab says what a press does", (await tip(9)).split("\n")[2], "Сега няма таб. Натискането го отваря.");

  part("With the mouse");
  await click(row("rest/12"));
  check("a press opens the project", [await told(), await marks(12).then((all) => all.length > 0 && all.every((m) => m[2] === "true"))], ["отвори „Каталог на книги“", true]);
  await fresh();
  await click(row("recent/9"), "left", 2);
  check("a double press opens one project, once", await js(`made.told`), ["отвори „Map Editor“"]);
  await click('[data-do="add"]');
  check("add", await told(), "добави проект: тук се избира папка");

  await fresh();
  await w.mouse(1, 1);
  check("no row shows a sign at rest", await js(`[...document.querySelectorAll(".more")].filter(e=>e.checkVisibility()).length`), 0);
  await click(row("rest/12"), "right");
  check("the right button opens the menu and no project", [await many(), await items()], [0, ["open", "favourite", "group", "remove"]]);
  check("one row shows its sign, and only one", await js(`[...document.querySelectorAll(".more")].filter(e=>e.checkVisibility()).length`), 1);
  // On the name of another project, beside the menu and not under it.
  const beside = await js(`(()=>{const m=document.querySelector("[data-menu]").parentElement.getBoundingClientRect();const e=[...document.querySelectorAll("[data-project]")].find(e=>{const b=e.getBoundingClientRect();return b.bottom<m.top-4&&b.top>60});const b=e.getBoundingClientRect();return [b.x+40,b.y+13]})()`);
  for (const [type, buttons] of [["mouseMoved", 0], ["mousePressed", 1], ["mouseReleased", 0]]) await w.send("Input.dispatchMouseEvent", { type, x: beside[0], y: beside[1], button: buttons || type === "mouseReleased" ? "left" : "none", buttons, clickCount: 1 });
  await sleep(100);
  check("a press beside the menu closes it and opens nothing", [await has("[data-menu]"), await many()], [false, 0]);
  // The second row is above the first, so that the open menu does not lie on it.
  await click(row("recent/11"), "right");
  await click(row("favourites/10"), "right");
  await sleep(100);
  check("the right button on another row: its menu, and it stays", [await js(`document.querySelector("[role=menu]")?.ariaLabel`), await many()], ["Още за „Рецепти“", 0]);
  await escape();
  await js(`document.querySelector('${row("rest/12")}').scrollIntoView({block:"nearest"})`);
  await click(`${row("rest/12")} .name`, "right");
  await click('[data-menu="favourite"]');
  check("a favourite, and it goes last", [await told(), await names('[data-part="favourites"]')], ["добави в любими „Каталог на книги“", ["Рецепти", "Пробен магазин", "Календар на клуба", "Каталог на книги"]]);
  await click(row("favourites/12"), "right");
  await click('[data-menu="favourite"]');
  check("no more a favourite", [await told(), (await names('[data-part="favourites"]')).length], ["махни от любими „Каталог на книги“", 3]);

  await w.mouse(100, 100);
  const spot = await js(`(()=>{const e=document.querySelector('${row("rest/12")}');e.scrollIntoView({block:"nearest"});const b=e.getBoundingClientRect();return [b.x+40,b.y+13]})()`);
  await w.mouse(...spot);
  const before = await many();
  await click(`${row("rest/12")} .more`);
  check("the sign on the row opens the same menu and no project", [await many() - before, await items()], [0, ["open", "favourite", "group", "remove"]]);
  await click('[data-menu="group"]');
  check("the question for a group has the groups, none and a new one", await js(`[...document.querySelectorAll("dialog label")].map(e=>e.innerText.trim())`), ["Клуб", "Сайтове", "Уроци", "Без група", "Нова група"]);
  check("nothing to move yet", await js(`document.querySelector('[data-do="act"]').disabled`));
  await w.type('[data-field="group"]', "Книги");
  await click('dialog [data-do="act"]');
  check("into a new group", [await told(), await names('[data-part="group:Книги"]'), await has("dialog")], ["премести „Каталог на книги“ в група „Книги“", ["Каталог на книги"], false]);
  await click(row("group:Книги/12"), "right");
  await click('[data-menu="group"]');
  await w.type('[data-field="group"]', " клуб ");
  await click('dialog [data-do="act"]');
  check("a name that is there, with other capitals, is the same group", await told(), "премести „Каталог на книги“ в група „Клуб“");
  await click(row(`${CLUB}/12`), "right");
  await click('[data-menu="group"]');
  await click("dialog label:nth-of-type(3)");
  await click('dialog [data-do="act"]');
  check("into a group that is there", await told(), "премести „Каталог на книги“ в група „Уроци“");
  await click(row("group:Уроци/12"), "right");
  await click('[data-menu="out"]');
  check("out of its group", [await told(), await has(row("rest/12"))], ["извади „Каталог на книги“ от групата", true]);

  await click(row(CLUB), "right");
  check("the menu of a group", await items(), ["fold", "rename"]);
  await click('[data-menu="rename"]');
  await w.type('[data-field="name"]', "уроци");
  check("a name that another group has is not taken", [await js(`document.querySelector('[data-do="act"]').disabled`), await text("dialog [role=status]")], [true, "Вече има група с това име."]);
  await w.type('[data-field="name"]', "Кръжок");
  await click('dialog [data-do="act"]');
  check("a group gets another name", [await told(), (await names('[data-part="group:Кръжок"]')).length, await has(row(CLUB))], ["преименувай групата „Клуб“ на „Кръжок“", 3, false]);

  part("A removal asks first");
  await fresh();
  const all = () => js(`made.projects.length`);
  await click(row("rest/12"), "right");
  await click('[data-menu="remove"]');
  check("the window is asked what goes with it, and nothing is removed", [await told(), await all()], ["какво отива с „Каталог на книги“?", 12]);
  check("the question has the name, the words of the window and the folder", [await text("dialog h2"), await js(`document.querySelector('[data-is="goes"]').textContent`), await text("dialog .soft")], ["Да премахна ли „Каталог на книги“?", "От програмата излизат сесиите му, черновите и задачите му.\nПапката и файловете в нея остават.", "C:\\Проба\\Други\\Каталог на книги"]);
  check("the keyboard is on „Откажи“", await at(), "cancel");
  await enter();
  check("Enter there removes nothing", [await has("dialog"), await all(), await at()], [false, 12, "rest/12"]);
  await click(row("rest/12"), "right");
  await click('[data-menu="remove"]');
  await escape();
  check("Escape removes nothing", [await has("dialog"), await all()], [false, 12]);
  await set("slow", true);
  await click(row("rest/12"), "right");
  await click('[data-menu="remove"]');
  check("before the window has said what goes with it, there is nothing to agree with", [await js(`document.querySelector('[data-do="act"]').disabled`), await text("dialog p")], [true, "Проверявам какво отива с него…"]);
  await w.until(`!document.querySelector('[data-do="act"]').disabled`);
  await set("slow", false);
  await click('dialog [data-do="act"]');
  check("after a yes it is removed", [await told(), await all(), await has('[data-project="12"]')], ["премахни „Каталог на книги“", 11, false]);
  check("the keyboard is on the row that took its place", await at(), "rest/10");

  part("When the window cannot do it");
  await fresh();
  await set("refuses", true);
  const REFUSED = "Прозорецът не можа да го направи. Нищо не е променено.";
  await click(row("rest/12"));
  check("a press: its words stand above the list", [await text(".projects [role=alert]"), await marks(12).then((m) => m[0][2])], [REFUSED, null]);
  await click(row("rest/12"), "right");
  await click('[data-menu="remove"]');
  check("a removal: no yes without the words of the window", [await text("dialog [role=alert]"), await js(`document.querySelector('[data-do="act"]').disabled`)], [REFUSED, true]);
  await escape();
  await click(row("rest/12"), "right");
  await click('[data-menu="group"]');
  await w.type('[data-field="group"]', "Книги");
  await click('dialog [data-do="act"]');
  check("a group: the question stays with what was typed", [await text("dialog [role=alert]"), await js(`document.querySelector('[data-field="group"]').value`)], [REFUSED, "Книги"]);
  await escape();
  await set("refuses", false);
  await click(row("rest/12"));
  check("the next press that works takes the words away", await has(".projects [role=alert]"), false);

  part("The field");
  await fresh();
  for (const [words, expected] of [
    ["мап", ["Map Editor"]],
    ["магаз", ["Пробен магазин"]],
    ["МАГАЗ", ["Пробен магазин"]],
    ["magaz", ["Пробен магазин"]],
    ["weather", ["Weather Station"]],
    ["сайт учил", ["Училищен сайт"]],
    ["кат", ["Каталог на книги"]],
  ]) {
    await search(words);
    check(`„${words}“ leaves`, await names(".list"), expected);
  }
  await search("ка");
  const found = await js(`[...document.querySelectorAll(".list [data-project]")].map(e=>+e.dataset.project)`);
  check("one list, and no project twice", [await js(`[...document.querySelectorAll("[data-part]")].map(e=>e.dataset.part)`), found.length > 1, new Set(found).size === found.length, await has(".title")], [["found"], true, true, false]);
  check("how many are left is said", await text(".projects [role=status]"), `Намерени: ${found.length} от 12`);
  for (const [i, name] of (await names(".list")).entries()) {
    await click(row(`found/${found[i]}`));
    check(`a press on row ${i + 1} opens the project that is written on it`, await told(), `отвори „${name}“`);
  }
  await search("няма такъв");
  check("nothing found is said", [await names(".list"), await text(".projects [role=status]")], [[], "Няма проект с такова име."]);
  await escape();
  check("Escape gives the whole list back, with the keyboard in the field", [(await names(".list")).length > 12, await at(), await js(`document.querySelector('[data-field="search"]').value`)], [true, "search", ""]);
  await search("ка");
  await click('[data-do="clear"]');
  check("the sign does the same", [await at(), await has('[data-do="clear"]')], ["search", false]);
  const opened = await many();
  await search("ка");
  await enter();
  check("Enter with several left opens none and goes to the first", [(await many()) - opened, await at()], [0, `found/${found[0]}`]);
  await search("магаз");
  await enter();
  check("Enter with one left opens it", await told(), "отвори „Пробен магазин“");
  await search("");

  part("The keyboard");
  await fresh();
  await js(`document.querySelector('[data-field="search"]').focus()`);
  await tab();
  await tab();
  check("Tab comes to one row, that of the project in front", await at(), "favourites/1");
  check("the row with the keyboard is seen", await js(`(()=>{const s=getComputedStyle(document.activeElement);return [s.outlineStyle,s.outlineWidth]})()`), ["solid", "2px"]);
  const rows = await js(`[...document.querySelectorAll("[data-row]")].map(e=>e.dataset.row)`);
  await key("Home", "Home", 36);
  const walked = [await at()];
  for (let i = 1; i < rows.length; i++) {
    await down();
    walked.push(await at());
  }
  check("the arrow down goes over every row, in their order", walked, rows);
  await down();
  check("and stops at the last", await at(), rows.at(-1));
  await up();
  check("the arrow up", await at(), rows.at(-2));
  await key("Home", "Home", 36);
  const first = await at();
  await key("End", "End", 35);
  check("Home and End", [first, await at()], [rows[0], rows.at(-1)]);
  await focus(`${CLUB}/6`);
  await leftKey();
  check("the arrow left goes to the group of the project", await at(), CLUB);
  await leftKey();
  check("once more folds it, and the keyboard stays", [await told(), await at()], ["сгъни групата „Клуб“", CLUB]);
  await right();
  await right();
  check("the arrow right unfolds it, and then goes in", [await told(), await at()], ["разгъни групата „Клуб“", `${CLUB}/4`]);
  await enter();
  check("Enter opens", await told(), "отвори „Архив със снимки“");
  check("the keyboard stays on the project, though the parts have changed", await at(), `${CLUB}/4`);
  await focus("recent/8");
  await enter();
  check("also in „Последни“, where its row moves to the top", [await at(), (await names('[data-part="recent"]'))[0]], ["recent/8", "Речник на билките"]);
  // A window that cannot put the favourites in order: the list is as it was before that.
  await js(`made.orders=false`);
  await focus("favourites/5");
  await key("ContextMenu", "ContextMenu", 93);
  check("the key for a menu opens it, with the keyboard inside", [await items(), await at()], [["open", "favourite", "group", "out", "remove"], "open"]);
  await down();
  await enter();
  check("a favourite is taken out with the keyboard, which stays with the project", [await told(), await at()], ["махни от любими „Календар на клуба“", `${CLUB}/5`]);
  await key("F10", "F10", 121, 8);
  check("Shift+F10 opens it too", (await items()).length, 5);
  await escape();
  check("Escape closes it, and the keyboard is back on the row", [await has("[data-menu]"), await at()], [false, `${CLUB}/5`]);
  await js(`made.orders=true`);
  await focus(CLUB);
  await key("F2", "F2", 113);
  check("F2 renames a group, with its name marked", [await at(), await js(`getSelection().toString()||document.activeElement.value.slice(document.activeElement.selectionStart,document.activeElement.selectionEnd)`)], ["name", "Клуб"]);
  await w.send("Input.insertText", { text: "Кръжок" });
  await enter();
  check("Enter does it, and the keyboard is on the group", [await told(), await at()], ["преименувай групата „Клуб“ на „Кръжок“", "group:Кръжок"]);
  await focus("rest/12");
  await key("F10", "F10", 121, 8);
  await key("End", "End", 35);
  await enter();
  await sleep(100);
  await tab(true);
  await enter();
  check("a removal with the keyboard alone", [await told(), await all()], ["премахни „Каталог на книги“", 11]);

  part("Many projects");
  await fresh(60);
  check("the list scrolls by itself, and the page does not", await js(`(()=>{const l=document.querySelector(".list");return [l.scrollHeight>l.clientHeight+200,document.documentElement.scrollHeight<=innerHeight]})()`), [true, true]);
  check("eight groups", await js(`document.querySelectorAll('[data-part^="group:"]').length`), 8);
  await w.wheel(120, 400, 600);
  check("the wheel moves it", await js(`document.querySelector(".list").scrollTop>300`));
  const long = `[data-part^="group:"] [data-project="60"]`;
  await js(`made.projects = made.projects.map(p=>p.id===60?{...p,name:"Много дълго име на един проект, което не се побира на реда си"}:p)`);
  check("a long name is cut with dots, and is whole in the tip", await js(`(()=>{const e=document.querySelector('[data-project="60"]');const n=e.querySelector(".name");return [n.scrollWidth>n.clientWidth,getComputedStyle(n).textOverflow,e.title.split("\\n")[0]===n.textContent]})()`), [true, "ellipsis", true]);

  part("The widths");
  await js(`made.numbers.set(60,{works:12,waits:8});made.projects = made.projects.map(p=>p.id===60?{...p,favourite:0}:p)`);
  const names60 = {};
  for (const width of [180, 260, 420]) {
    await set("width", width);
    const s = await js(`(()=>{
      const box=(e)=>e.getBoundingClientRect(),p=box(document.querySelector(".projects")),l=document.querySelector(".list");
      const inside=(e)=>box(e).left>=p.left&&box(e).right<=p.right;
      const r=document.querySelector('[data-row="favourites/60"]'),n=r.querySelector("[data-numbers]");
      return {width:p.width,sideways:l.scrollWidth-l.clientWidth,all:[...document.querySelectorAll(".projects [data-numbers],.projects header button,.projects input,.projects .count")].every(inside),
        whole:n.scrollWidth<=n.parentElement.clientWidth+1&&box(n).width>40,name:box(r.querySelector(".name")).width}})()`);
    names60[width] = s.name;
    check(`${width}: nothing goes out sideways, the numbers and the signs are whole`, [s.width > width - 2, s.sideways, s.all, s.whole, s.name > 30], [true, 0, true, true, true]);
    await w.click(`${row("favourites/60")} .name`, "right");
    check(`${width}: with its sign the row still has its numbers`, await js(`(()=>{const r=document.querySelector('[data-row="favourites/60"]').getBoundingClientRect(),n=document.querySelector('[data-row="favourites/60"] [data-numbers]').getBoundingClientRect(),m=document.querySelector(".more:not([hidden])");return n.right<=r.right&&[...document.querySelectorAll('[data-row="favourites/60"] .more')].every(e=>e.checkVisibility()&&e.getBoundingClientRect().right<=n.left)})()`));
    await escape();
  }
  check("the name gives way", names60[180] < names60[260] && names60[260] < names60[420]);
  await set("width", 260);

  part("The colours");
  await fresh();
  const c = colours(w, check);
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await c.have("the list", look, theme, [
      [".projects", "backgroundColor", "side"],
      [".title", "color", "soft"],
      [".row.front", "backgroundColor", "chosen"],
      ['[data-field="search"]', "backgroundColor", "field"],
      ['[data-field="search"]', "borderTopColor", "field-line"],
    ]);
  }
  // Every text that is seen, with what is under it; `opacity` and a hint in a field count too.
  const LEAST = `(()=>{
    const pen=Object.assign(document.createElement("canvas"),{width:1,height:1}).getContext("2d",{willReadFrequently:true});
    const rgba=(c)=>{pen.clearRect(0,0,1,1);pen.fillStyle=c;pen.fillRect(0,0,1,1);const [r,g,b,a]=pen.getImageData(0,0,1,1).data;return [r,g,b,a/255]};
    const over=([r,g,b,a],[x,y,z])=>[r*a+x*(1-a),g*a+y*(1-a),b*a+z*(1-a),1];
    const ground=(e)=>{if(!e)return [255,255,255,1];const own=rgba(getComputedStyle(e).backgroundColor);return own[3]===1?own:over(own,ground(e.parentElement))};
    const light=(c)=>{const [r,g,b]=c.map(x=>x/255<=.04045?x/255/12.92:((x/255+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
    const ratio=(a,b)=>{const [x,y]=[light(a),light(b)];return (Math.max(x,y)+.05)/(Math.min(x,y)+.05)};
    let least=99,which="",seen=0;
    const roots=[...document.querySelectorAll(".projects,dialog[open],[popover]:popover-open")];
    for(const root of roots) for(const e of root.querySelectorAll("*")){
      if(!e.checkVisibility()||e.disabled) continue;
      const own=[...e.childNodes].some(n=>n.nodeType===3&&n.data.trim());
      const pseudo=e.matches("input[data-field]")&&!e.value?"::placeholder":null;
      if(!own&&!e.matches("input[data-field]")) continue;
      const s=getComputedStyle(e,pseudo);let o=Number(getComputedStyle(e).opacity);
      for(let p=e.parentElement;p;p=p.parentElement)o*=Number(getComputedStyle(p).opacity);
      const g=ground(e),t=rgba(s.color),r=ratio(over([...t.slice(0,3),t[3]*o],g).slice(0,3),g.slice(0,3));seen++;
      if(r<least){least=r;which=(e.className+" "+e.textContent).trim().slice(0,50)}
    }
    return [least,which,seen]})()`;
  let lowest = 99;
  const readable = async (what) => {
    const low = [];
    for (const [look, theme] of THEMES) {
      await c.choose(look, theme);
      const [least, which, seen] = await js(LEAST);
      lowest = Math.min(lowest, least);
      if (least < 4.5 || !seen) low.push(`${look}, ${theme}: ${least.toFixed(2)} ${which}`);
    }
    check(`${what}: every text is at 4.5 to 1 or more in the four combinations`, low, []);
  };
  await w.mouse(1, 1);
  await readable("the list");
  await set("groups", "folded");
  await readable("folded groups with their sums");
  await w.mouse(...(await js(`(()=>{const b=document.querySelector('[data-row="group:Сайтове"]').getBoundingClientRect();return [b.x+60,b.y+13]})()`)));
  await readable("a folded group under the mouse");
  await w.mouse(1, 1);
  await set("groups", "open");
  // The numbers on the row in front, on one under the mouse, and on both.
  await js(`made.numbers.set(1,{works:2,waits:3});made.numbers.set(9,{works:2,waits:3})`);
  await readable("the numbers on the row in front");
  const point = async (selector) => w.mouse(...(await js(`(()=>{const e=document.querySelector(${q(selector)});e.scrollIntoView({block:"nearest"});const b=e.getBoundingClientRect();return [b.x+60,b.y+13]})()`)));
  await point(row("recent/9"));
  await readable("a row under the mouse");
  await point(row("favourites/1"));
  await readable("the row in front under the mouse");
  await search("ка");
  await readable("the narrowed list");
  await search("няма такъв");
  await readable("nothing found");
  await search("");
  await click(row("rest/11"), "right");
  await readable("the menu, on its first line");
  await key("End", "End", 35);
  await readable("the menu, on the removal");
  await point('[data-menu="group"]');
  await readable("the menu under the mouse");
  await click('[data-menu="group"]');
  await readable("the question for a group");
  await escape();
  await click(row("rest/11"), "right");
  await click('[data-menu="remove"]');
  await sleep(50);
  await readable("the question before a removal");
  await escape();
  await set("refuses", true);
  await click(row("rest/11"));
  await readable("the words when the window refuses");
  await set("refuses", false);
  console.log(`     the lowest: ${lowest.toFixed(2)} to 1`);
  await c.choose("modern", "light");

  part("The seven looks of 2027");
  await sevenLooks(w, check, { set, fresh });
  await set("above", "today");

  part("The favourites are put in order");
  await fresh();
  const h = hand(w);
  const AS_IT_WAS = ["Рецепти", "Пробен магазин", "Календар на клуба"];
  const favourites = () => names('[data-part="favourites"]');
  const mark = () => js(`(()=>{const e=document.querySelector("[data-order-mark]");if(!e||e.hidden)return null;const b=e.getBoundingClientRect();return [Math.round(b.y+b.height/2),b.width>100]})()`);
  const bottom = (which) => js(`Math.round(document.querySelector(${q(row(which))}).getBoundingClientRect().bottom)`);
  const twoKeys = (way) => key(`Arrow${way}`, `Arrow${way}`, way === "Up" ? 38 : 40, 10);
  const spoken = async () => (await sleep(120), js(`document.querySelector("[data-order-words]")?.textContent ?? null`));
  await h.down(row("favourites/10"));
  await h.to(await h.spot(row("favourites/1"), 0, 5));
  check("a favourite is dragged: the mark stands under the one that it passes", await mark(), [await bottom("favourites/1"), true]);
  await h.up();
  check("let go, it stands there; the window heard one wish and no project was opened", [await favourites(), await js(`made.told`)], [["Пробен магазин", "Рецепти", "Календар на клуба"], ["премести „Рецепти“ на място 2 в любими"]]);
  check("the groups are as they were", await names(`[data-part="${CLUB}"]`), ["Архив със снимки", "Календар на клуба", "Weather Station"]);
  await click(row("favourites/5"));
  check("a press is still a press", await told(), "отвори „Календар на клуба“");
  await fresh();
  await h.down(row("favourites/10"));
  await h.by(3, 4, 3);
  await h.up();
  check("also with a hand that is not still", [await told(), await favourites()], ["отвори „Рецепти“", AS_IT_WAS]);
  await fresh();
  await h.down(row("favourites/10"));
  await h.to(await h.spot(row("favourites/5"), 0, 5));
  await escape();
  await h.up();
  check("Escape during the drag: nothing is moved and nothing is opened", [await favourites(), await many()], [AS_IT_WAS, 0]);
  await h.drag(row("favourites/10"), await h.spot(row(`${CLUB}/4`)));
  check("a favourite let go over a group stays where it was, and so does its group", [await favourites(), await many()], [AS_IT_WAS, 0]);
  for (const which of ["recent/11", `${CLUB}/4`, CLUB]) {
    await h.down(row(which));
    await h.by(0, 40);
    const seen = [await mark(), await js(`document.documentElement.dataset.orderDrag ?? null`)];
    await h.up();
    await sleep(50);
    check(`${which} is not dragged`, [seen, await favourites()], [[null, null], AS_IT_WAS]);
  }
  await fresh();
  await w.mouse(...(await h.spot(row("favourites/10"))));
  await h.down(`${row("favourites/10")} .more`);
  await h.by(0, 40);
  check("nor is it by its sign", await mark(), null);
  await h.up();
  await escape();
  await fresh();
  await focus("favourites/1");
  await twoKeys("Down");
  check("Ctrl+Shift+↓, and the keyboard stays with the project", [await favourites(), await at(), await spoken()], [["Рецепти", "Календар на клуба", "Пробен магазин"], "favourites/1", "„Пробен магазин“: място 3 от 3"]);
  await twoKeys("Up");
  await twoKeys("Up");
  check("Ctrl+Shift+↑ to the first place", [await favourites(), await at()], [["Пробен магазин", "Рецепти", "Календар на клуба"], "favourites/1"]);
  await focus(`${CLUB}/5`);
  const calls = await many();
  await twoKeys("Up");
  check("the keys do nothing in a group", [(await many()) - calls, await at()], [0, `${CLUB}/5`]);
  await fresh();
  const words = () => js(`[...document.querySelectorAll("[data-menu]")].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
  await click(row("favourites/1"), "right");
  check("the menu of a favourite in the middle", await words(), ["Отвори Enter", "Махни от любими", "По-нагоре Ctrl+Shift+↑", "По-надолу Ctrl+Shift+↓", "Премести в група…", "Извади от групата", "Премахни от програмата…"]);
  await click('[data-menu="up"]');
  await sleep(50);
  check("„По-нагоре“, and the keyboard is on the project", [await favourites(), await told(), await at()], [["Пробен магазин", "Рецепти", "Календар на клуба"], "премести „Пробен магазин“ на място 1 в любими", "favourites/1"]);
  await click(row("favourites/1"), "right");
  check("the first has no „По-нагоре“", await items(), ["open", "favourite", "down", "group", "out", "remove"]);
  await click('[data-menu="down"]');
  check("„По-надолу“", await favourites(), AS_IT_WAS);
  await click(row("group:Сайтове/1"), "right");
  check("in its group the same project has neither", await items(), ["open", "favourite", "group", "out", "remove"]);
  await escape();
  await search("пробен");
  await focus("found/1");
  await twoKeys("Down");
  check("in a narrowed list nothing is put in order", await many(), 2);
  await search("");
  await fresh();
  await set("refuses", true);
  await h.drag(row("favourites/10"), await h.spot(row("favourites/5"), 0, 5));
  check("a window that refuses says why, and the list is as it was", [await favourites(), await text('[role="alert"]')], [AS_IT_WAS, "Прозорецът не можа да го направи. Нищо не е променено."]);
  await set("refuses", false);
  await fresh();
  await js(`made.orders=false`);
  await h.down(row("favourites/10"));
  await h.to(await h.spot(row("favourites/5"), 0, 5));
  const unwished = await mark();
  await h.up();
  await focus("favourites/1");
  await twoKeys("Down");
  check("a window without this wish: no dragging and no keys", [unwished, await has('[role="alert"]'), await favourites(), (await js(`made.told`)).filter((one) => one.startsWith("премести"))], [null, false, AS_IT_WAS, []]);
  await js(`made.orders=true`);
  // More favourites than the list is high: it goes on under the drag.
  await fresh(60);
  await js(`made.projects=made.projects.map((p,i)=>i<45?{...p,favourite:i+1}:p)`);
  const [x, y] = await js(`(()=>{const b=document.querySelector(".list").getBoundingClientRect();return [b.x+60,b.bottom-5]})()`);
  await h.down(row("favourites/1"));
  await h.to([x, y]);
  await w.until(`document.querySelector('${row("favourites/45")}').getBoundingClientRect().bottom<=document.querySelector(".list").getBoundingClientRect().bottom+1`, 20_000);
  await h.to(await h.spot(row("favourites/45"), 0, 5));
  await h.up();
  check("the list goes on by itself to the last favourite, and the first lands after it", [(await favourites()).length, await told()], [45, `премести „${await js(`made.nameOf(1)`)}“ на място 45 в любими`]);

  part("The forms of the buttons");
  await fresh();
  const f = forms(w, check, c.choose, ".projects", SIGNS);
  await search("ка");
  await focus("found/12");
  await f.place("the head of the list");
  await search("");
  await click(row("rest/12"), "right");
  await click('[data-menu="group"]');
  await w.type('[data-field="group"]', "Книги");
  await f.place("the question for a group");
  await escape();
  await click(row("rest/12"), "right");
  await click('[data-menu="remove"]');
  await sleep(50);
  await f.place("the question before a removal");
  await escape();
  console.log(`     ${f.told()}`);

  part("Numbers that change");
  await fresh(60);
  await focus("group:Клуб/2").catch(() => {});
  const FIRST = await js(`document.querySelectorAll('[data-part^="group:"] [data-project]')[30].dataset.row`);
  await focus(FIRST);
  await js(`document.activeElement.scrollIntoView({block:"center"})`);
  const place = () => js(`(()=>{const l=document.querySelector(".list");return [l.scrollTop,l.scrollHeight,document.activeElement.dataset.row,...[...document.querySelectorAll("[data-row]")].map(e=>e.getBoundingClientRect().top)]})()`);
  const [stood, some] = [await place(), await js(`JSON.stringify([...made.numbers])`)];
  await set("speed", 30);
  const jumps = [];
  for (let i = 0; i < 20; i++) {
    await sleep(150);
    if (q(await place()) !== q(stood)) jumps.push(i);
  }
  check("thirty in a second: no row moves, the scroll and the keyboard stay", [jumps, (await js(`JSON.stringify([...made.numbers])`)) !== some], [[], true]);
  await set("groups", "folded");
  await focus("group:Клуб");
  const stoodFolded = await place();
  const jumpsFolded = [];
  for (let i = 0; i < 10; i++) {
    await sleep(150);
    if (q(await place()) !== q(stoodFolded)) jumpsFolded.push(i);
  }
  check("the same with every group folded", jumpsFolded, []);
  await set("groups", "open");
  await set("speed", 0);

  if (!process.argv.includes("--no-times")) {
    part("Times, in milliseconds: the work with the layout, then until the frame is drawn");
    const middle = (l) => [...l].sort((a, b) => a - b)[Math.floor(l.length / 2)];
    const measure = (act, undo) => js(`(async()=>{
      const frame=()=>new Promise(r=>requestAnimationFrame(()=>{const c=new MessageChannel();c.port1.onmessage=()=>r();c.port2.postMessage(0)}));
      const all=[];
      for(let i=0;i<20;i++){
        await frame();await frame();
        const t=performance.now();
        ${act};
        await Promise.resolve();await Promise.resolve();
        document.querySelector(".list")?.getBoundingClientRect();
        const work=performance.now()-t;
        await frame();all.push([work,performance.now()-t]);
        ${undo};
      }
      return all})()`);
    const type = (words) => `(()=>{const e=document.querySelector('[data-field="search"]');e.value=${q(words)};e.dispatchEvent(new Event("input",{bubbles:true}))})()`;
    for (const count of [60, 300]) {
      await fresh(count);
      for (const [what, act, undo] of [
        ["first draw", `made.use(${count})`, ""],
        ["one letter", type("а"), type("")],
        ["one number", `made.numbers.set(2,{works:i%9+1,waits:1})`, ""],
      ]) {
        const rounds = [];
        for (let i = 0; i < 3; i++) {
          const all = await measure(act, undo);
          rounds.push([0, 1].map((n) => `${middle(all.map((a) => a[n])).toFixed(1)} (${Math.max(...all.map((a) => a[n])).toFixed(1)})`).join(" / "));
        }
        console.log(`     ${count} projects, ${what}: ${rounds.join("; ")}`);
      }
    }
    part("The processor at rest, seconds of it in 20 seconds, the window with all its processes");
    await fresh(60);
    await js(`document.activeElement.blur()`);
    const busy = () => family(w.pid).reduce((sum, p) => sum + p.busy, 0);
    for (let round = 0; round < 3; round++)
      for (const speed of [0, 30]) {
        await set("speed", speed);
        await sleep(1500);
        const [from, t] = [busy(), Date.now()];
        await sleep(20_000);
        const took = busy() - from;
        console.log(`     ${speed ? "30 numbers a second" : "nothing changes    "}: ${((took / (Date.now() - t)) * 20_000).toFixed(2)}`);
      }
    await set("speed", 0);
  }
  check("no error on the page", w.problems, []);
} catch (why) {
  failed++;
  console.log(`FAIL the trial stopped: ${why.stack}`);
  console.log(w.problems.join("\n"));
} finally {
  const processes = family(w.pid);
  await w.close();
  check("nothing of the window is left running", (await left(processes)).map((p) => p.name), []);
}
console.log(`\n${passed} ok, ${failed} failed`);
process.exitCode = failed ? 1 : 0;
