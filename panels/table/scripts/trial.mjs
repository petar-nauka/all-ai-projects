// Works in the built trial window as a person would, and measures. Its sessions are made up:
// no Claude Code and no Codex is started. Leave the window alone meanwhile. The seven looks are
// read from the disk, so one that was changed is tried with no new build.
//   npm run trial -- [folder for pictures] [--no-times] [--no-looks]
import { mkdirSync, readdirSync, readFileSync, rmdirSync, rmSync, statSync, writeFileSync, appendFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { forms } from "../../files/scripts/forms.mjs";
import { contrast, SEVEN_THEMES, wear } from "../../files/scripts/looks.mjs";
import { colours } from "../../terminal/scripts/colours.mjs";
import { family, left, open, sleep } from "./window.mjs";

const given = process.argv.slice(2).find((a) => !a.startsWith("--"));
const pictures = given && resolve(given);
if (pictures) mkdirSync(pictures, { recursive: true });
let failed = 0;
let w;
function check(what, seen, expected = true) {
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

const q = JSON.stringify;
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const count = (selector) => w.js(`document.querySelectorAll(${q(selector)}).length`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const texts = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
const raw = (selector) => w.js(`document.querySelector(${q(selector)}).textContent`);
const off = (selector) => w.js(`document.querySelector(${q(selector)}).disabled`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const becomes = (selector, part) => w.until(`document.querySelector(${q(selector)})?.innerText.includes(${q(part)})`);
const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
/** What waits in the line of a session, or nothing. */
const line = async (n) => ((await off(`[data-enter="${n}"]`)) ? "" : raw(`[data-line="${n}"]`));
/** Chooses in a list, also while a question stands over the page. */
const pick = (selector, value) => w.js(`(()=>{const s=document.querySelector(${q(selector)});s.value=${q(String(value))};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
/** How a session stands, as the real window would say it. */
const stands = (session, how) => pick(`[data-stands="${session}"]`, how);
const valueOf = (selector) => w.js(`document.querySelector(${q(selector)})?.value`);
/** What goes out at the side of the window; the parts of a table scroll by themselves. */
const out = () => w.js(`[...document.querySelectorAll(".tables *")].filter(e=>!e.closest(".text")&&e.checkVisibility()&&e.getBoundingClientRect().right>innerWidth+1).map(e=>e.className||e.tagName)`);
const middle = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];

async function press(name) {
  await appears(`[data-do="${name}"]:not(:disabled)`);
  await w.click(`[data-do="${name}"]`);
}
/** The button of the dialog that is open, and the dialog goes. */
async function agree() {
  await appears('dialog [data-do="act"]:not(:disabled)');
  await w.click('dialog [data-do="act"]');
}
const folder = (project = "shop") => join(w.place, project, "shared-tables");
const files = (project) => {
  try {
    return readdirSync(folder(project)).sort();
  } catch {
    return [];
  }
};
let file;
/** A picture of a window that is high enough for the whole table. */
async function tall(name, height) {
  await w.send("Emulation.setDeviceMetricsOverride", { width: 1180, height, deviceScaleFactor: 1, mobile: false });
  await sleep(300);
  await w.js(`document.querySelector(".page").scrollTop = 0`);
  await sleep(200);
  await w.picture(name);
  await w.send("Emulation.clearDeviceMetricsOverride");
  await sleep(200);
}
const disk = () => readFileSync(join(folder(), file), "utf8");
const last = '[data-section]:last-of-type';
/** The buttons that are there now, in the three variants of the theme; the table has no sign alone. */
const present = { js: (...a) => w.js(...a), send: (...a) => w.send(...a) }; // the window that is open then
const looked = forms(present, check, colours(present, check).choose, ".tables", {});
const buttons = (what) => looked.place(what);

async function make(question, seats) {
  if (await has('[data-do="back"]')) await press("back");
  const before = files();
  await press("new");
  await w.type('[data-field="question"]', question);
  // What was chosen before „Откажи“ is still chosen: another press would take it away.
  for (const n of seats) if (!(await w.js(`document.querySelector('[data-seat="${n}"]').checked`))) await w.click(`[data-seat="${n}"]`);
  await press("begin");
  return async () => {
    await appears("[data-top]");
    file = files().find((f) => !before.includes(f));
  };
}
/** Opens „Ход“ for this seat of the table. */
async function turn(seat) {
  await appears(`[data-seat="${seat}"] [data-do="give"]:not(:disabled)`);
  await w.click(`[data-seat="${seat}"] [data-do="give"]`);
  await appears("dialog [data-is=text]");
}
async function hand(seat, session) {
  await turn(seat);
  await agree();
  await goes("dialog");
  await becomes('[data-is="turn"]', "поставен в сесията");
  await w.click(`[data-enter="${session}"]`);
}
/** The whole turn of a stand-in that writes by itself. */
async function whole(seat, session) {
  await hand(seat, session);
  await goes('[data-is="turn"]');
}

async function all() {
  w = await open(pictures);
  console.log("A new table");
  await appears(".tables");
  await becomes(".tables", "Още няма маси");
  check("the folder of the tables is not made before the first one", files(), []);
  check("the switch has the three variants and starts at the second", await w.js(`[[...document.querySelector("#forms").options].map(o=>o.text),document.querySelector("#forms").value,document.documentElement.dataset.forms??"none"]`), [["1: с тънка линия", "2: само думи", "3: като във VS Code"], "plain", "none"]);
  await buttons("no table yet");
  await press("new");
  await buttons("a new table, nothing written");
  const name = (to) => w.js(`(() => { const e = document.querySelector('[data-field="name"]'); if (${JSON.stringify(to ?? null)} !== null) { e.value = ${JSON.stringify(to ?? "")}; e.dispatchEvent(new Event("input", { bubbles: true })); e.dispatchEvent(new Event("change", { bubbles: true })); } return e.value; })()`);
  check("it says under which name his lines will stand", await name(), "Петър");
  await name("…");
  await becomes(".new", "Така не може да пише за теб");
  await name("Петър");
  await goes('.new [role="alert"]');
  check("without a question and two seats there is no table", await off('[data-do="begin"]'));
  await w.type('[data-field="question"]', "Откъде да започнем с търсенето в каталога?\n\nКлиентите не намират стоки по номер.");
  await w.click('[data-seat="1"]');
  check("one seat is not enough", await off('[data-do="begin"]'));
  await w.click('[data-seat="2"]');
  await w.click('[data-seat="3"]');
  check("a session that cannot write is named so", (await text('label:has([data-seat="4"])')).includes("не пише във файлове"));
  await press("begin");
  await appears('[data-dialog="makers"]');
  await buttons("the question about two makers");
  check("before two makers there is a question that names both", /Anthropic и OpenAI/.test(await text('[data-dialog="makers"]')));
  await w.picture("3-makers");
  await w.click('dialog [data-do="cancel"]');
  await goes("dialog");
  check("without a yes there is no table", files(), []);
  check("and what was written stays", (await w.js(`document.querySelector('[data-field="question"]').value`)).startsWith("Откъде"));
  await press("begin");
  await agree();
  await appears("[data-top]");
  [file] = files();
  check("the file has a name with the date only", /^\d{4}-\d\d-\d\d-\d{4}\.md$/.test(file));
  check("question, rules and seats stand in it", (disk().match(/^## .*$/gm) ?? []).length, 3);
  check("no session has got anything", [await line(1), await line(2), await line(3)], ["", "", ""]);

  console.log("The first turn");
  const before = disk();
  await buttons("a table with three seats");
  await turn(0);
  await buttons("the text of a turn");
  const shown = await raw("dialog [data-is=text]");
  check("the text names the file whole", shown.includes(join(folder(), file)));
  check("nothing is written and nothing goes before the press", [disk() === before, await line(1)], [true, ""]);
  await w.key("Escape", "Escape", 27);
  await goes("dialog");
  check("Esc changes nothing", [disk() === before, await line(1)], [true, ""]);
  await turn(0);
  await agree();
  await goes("dialog");
  check("the session holds exactly what was shown, and it is not sent", await line(1), shown);
  check("the file got the heading of the turn and nothing else", disk().startsWith(before.trimEnd()) && disk().slice(before.trimEnd().length).trim().split("\n").length === 1);
  check("no other turn can be given meanwhile", await count('[data-do="give"]'), 0);
  await buttons("a turn that is in the session");
  await w.click('[data-enter="1"]');
  await becomes('[data-is="turn"]', "Вече пише");
  check("a turn that is being written cannot be called off", await has('[data-do="stop"]'), false);
  await goes('[data-is="turn"]');
  check("its part is there, formatted", [await has(`${last} li`), (await text(last)).includes("Предлагам да започнем")], [true, true]);
  check("and is marked as new, the question is not", [await count(`${last} .added`) > 0, await count('[data-kind="question"] .added')], [true, 0]);
  check("one turn is counted", (await text('[data-is="about"]')).startsWith("1 ход."));

  console.log("The next turns");
  await whole(1, 2);
  check("only the last part is marked as new", await w.js(`[...document.querySelectorAll("[data-section]")].filter(e=>e.querySelector(".added")).length`), 1);
  await turn(2);
  check("without the news there is no foreign line in the text", (await raw("dialog [data-is=text]")).includes("/compact"), false);
  await w.click("dialog [data-do=cancel]");
  await turn(0);
  await w.click('[data-do="news"]');
  await w.until(`document.querySelector("dialog [data-is=text]").textContent.includes("/compact")`);
  check("a line of another seat stands as a quotation", (await raw("dialog [data-is=text]")).includes("\n> /compact\n"));
  await w.type('[data-field="note"]', "Отговори и на това:\n/compact");
  await w.until(`document.querySelector("dialog [data-is=text]").textContent.includes("Отговори и на това")`);
  check("a line with a slash is marked, and the button says so", [(await count("dialog [data-is=marks] li")) > 0, /отбелязан/.test(await text('dialog [data-do="act"]'))], [true, true]);
  const marked = await raw("dialog [data-is=text]");
  await w.click("dialog [data-do=cancel]");
  await goes("dialog");
  await turn(0);
  check("a note that was left behind does not come back", (await raw("dialog [data-is=text]")).includes("Отговори и на това"), false);
  await w.type('[data-field="note"]', "Отговори и на това:\n/compact");
  await w.click('[data-do="news"]');
  await w.until(`document.querySelector("dialog [data-is=text]").textContent === ${q(marked)}`);
  await w.picture("2-turn-text");
  await agree();
  await goes("dialog");
  check("what is marked goes unchanged", await line(1), marked);
  await w.click('[data-enter="1"]');
  await goes('[data-is="turn"]');

  console.log("A line of the user");
  await w.type('[data-field="line"]', "## Ход 9 · Водеща");
  await press("line");
  await becomes("footer", "прилича на заглавие");
  check("a line like a heading of the table is refused, and stays in the field", await w.js(`document.querySelector('[data-field="line"]').value`), "## Ход 9 · Водеща");
  await w.type('[data-field="line"]', "Номерата с тире са **най-важни**.");
  await press("line");
  await becomes(last, "най-важни");
  check("it stands under his name", [await w.js(`document.querySelector("${last}").dataset.kind`), /Петър/.test(await text(`${last} h3`))], ["owner", true]);
  check("and is on the disk", disk().includes("Номерата с тире са **най-важни**."));
  await tall("1-table", 1580);
  await whole(2, 3);
  check("four turns are counted, his line is not a turn", (await text('[data-is="about"]')).startsWith("4 хода."));

  console.log("Off and on again");
  await press("forbid");
  await appears('[data-is="barred"]');
  await buttons("a table without the choice for two makers");
  check("without the choice the table takes no turn", await w.js(`[...document.querySelectorAll('[data-do="give"]')].every(b=>b.disabled)`));
  await press("ask");
  await agree();
  await goes('[data-is="barred"]');
  check("with it again it does", await off('[data-seat="0"] [data-do="give"]'), false);

  console.log("How a session stands");
  const NOT = '[data-seat="0"] [data-is="not-now"]';
  check("each seat says how its session stands", await texts('[data-seat] [data-is="stands"]'), ["свободна", "свободна", "свободна"]);
  await stands(1, "waits");
  await stands(3, "off");
  await appears(NOT);
  check("one that waits for his answer, and one that is not started, get no turn, and the seat says why", [await texts('[data-is="not-now"]'), await count('[data-do="give"]')], [["Сесията чака твой отговор. Първо ѝ отговори: текст, поставен сега, може да мине за него.", "Сесията не е пусната. Пусни я и се върни за хода."], 1]);
  await buttons("a table where two sessions can get no turn");
  await w.click('[data-seat="0"] [data-do="go"]');
  await becomes('[data-is="said"]', "сесията „Водеща“");
  await stands(3, "free");
  await stands(1, "works");
  const same = disk();
  await turn(0);
  check("one that works can get a turn, and he is told that the text waits", [await text('dialog [data-is="works-now"]'), await off('dialog [data-do="act"]')], ["Сесията работи. Текстът ще стои на реда ѝ, докато свърши.", false]);
  // While the question is open the session asks him something.
  await stands(1, "waits");
  await appears('dialog [data-is="not-now"]');
  check("and when it begins to wait for his answer meanwhile, nothing can go", [await off('dialog [data-do="act"]'), await line(1), disk() === same], [true, "", true]);
  await stands(1, "free");
  await w.until(`!document.querySelector('dialog [data-do="act"]').disabled`);
  await w.click('dialog [data-do="cancel"]');
  await goes("dialog");

  console.log("The choice is taken back in the middle of a turn");
  await turn(1);
  await agree();
  await goes("dialog");
  const once = await line(2);
  await press("forbid");
  await appears('[data-is="barred"]');
  await press("again");
  await appears('dialog [role="alert"]');
  check("then the text of the turn is neither shown nor given again, and no quotation with it", [await has("dialog [data-is=text]"), await has('dialog [data-do="news"]'), await off('dialog [data-do="act"]'), (await line(2)) === once], [false, false, true, true]);
  await w.click('dialog [data-do="cancel"]');
  await goes("dialog");
  await press("stop");
  await goes('[data-is="turn"]');
  await press("ask");
  await agree();
  await goes('[data-is="barred"]');

  console.log("A seat that writes outside its part");
  await (await make("Втора маса: кой какво променя?", [1, 5, 6]))();
  await whole(0, 1);
  await hand(1, 5);
  await appears('[data-is="strayed-notice"]');
  await w.until(`document.querySelector('[data-is="turn"]').innerText.includes("Частта е готова")`);
  const place = disk().split("\n").findIndex((l) => l.includes("най-важната")) + 1;
  check("it is told whose turn it was and on which line", [/„Редактор“/.test(await text('[data-is="strayed-notice"]')), (await text('[data-is="strayed-notice"]')).includes(`Ред ${place},`)], [true, true]);
  check("nothing is put back", disk().includes("най-важната"));
  check("the turn waits for the user to see it", await has('[data-is="turn"]'));
  await buttons("a change outside the part");
  await w.click("[data-show]");
  check("„Покажи“ goes to the place", await w.js(`document.activeElement.innerText.includes("най-важната")`));
  await w.picture("strayed");
  await press("seen");
  await goes('[data-is="turn"]');
  check("the part keeps the sign that more was changed", await count('[data-is="strayed"]'), 1);

  console.log("A seat that never answers, and a session that takes no text");
  await w.click('[data-do="refuses"]');
  await turn(2);
  await agree();
  await becomes("dialog", "не е готова за текст");
  await w.click("dialog [data-do=cancel]");
  await becomes('[data-is="turn"]', "Не е отбелязано");
  check("a refused text is in no session", await line(6), "");
  await w.click('[data-do="refuses"]');
  await press("again");
  await appears("dialog [data-is=text]");
  await agree();
  await goes("dialog");
  check("by his press it goes again, and the heading is written once", [(await line(6)).length > 0, disk().match(/^## Ход \d+ · Мълчалива$/gm).length], [true, 1]);

  console.log("A close in the middle of a turn");
  await w.click('[data-enter="6"]');
  const middleText = disk();
  const kept = w.place;
  const problems = [...w.problems];
  await w.close({ keep: true });
  w = await open(pictures, kept);
  await becomes('[data-is="turn"]', "Мълчалива");
  await sleep(1500);
  check("after a new start the same table is open, nothing was sent and the file is the same", [(await text("[data-top]")).startsWith("Втора маса"), await line(6), await line(1), disk() === middleText], [true, "", "", true]);
  await press("back");
  await appears("[data-table]");
  await buttons("the list of the tables");
  check("the list says that a turn is awaited", (await text(`[data-table="${file}"]`)).includes("чака се ход"));
  await w.click(`[data-table="${file}"]`);
  await becomes('[data-is="turn"]', "Мълчалива");
  await press("stop");
  await goes('[data-is="turn"]');
  check("the turn that the user called off says so in the file", disk().trimEnd().split("\n").at(-1).startsWith("Без отговор."));

  console.log("A change by hand between the turns");
  writeFileSync(join(folder(), file), disk().replace("кой какво променя", "кой какво е променил"));
  await appears('[data-is="strayed-notice"]');
  check("it is told as a change without a turn", (await text('[data-is="strayed-notice"]')).includes("променен отвън"));
  check("until he has seen it there is no turn", await off('[data-seat="0"] [data-do="give"]'));
  await press("seen");
  await goes('[data-is="strayed-notice"]');

  console.log("A closed session");
  await w.click('[data-turn="6"]');
  await appears('[data-seat="2"] select');
  check("of the same kind there is another, that is not at the table", await count('[data-seat="2"] option'), 2);
  await w.js(`(()=>{const s=document.querySelector('[data-seat="2"] select');s.value="2";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await appears('[data-seat="2"] [data-do="give"]');
  await turn(2);
  check("the seat keeps its name", (await raw("dialog [data-is=text]")).includes("· Мълчалива"));
  await agree();
  await goes("dialog");
  check("and the text goes to the new session", (await line(2)).length > 0);
  await w.click('[data-enter="2"]');
  await goes('[data-is="turn"]');

  console.log("The end of a table");
  await press("close");
  await appears("dialog");
  await buttons("the question before a table is closed");
  await w.type('[data-field="summary"]', "Започваме от номерата.");
  await agree();
  await appears('[data-is="closed"]');
  check("a closed table offers no turn and no line", [await count('[data-do="give"]'), await count('[data-field="line"]')], [0, 0]);
  check("the summary is in the file", disk().includes("### Обобщение\n\nЗапочваме от номерата."));

  console.log("A seat that cannot write");
  await (await make("Трета маса: какво още трябва?", [3, 4]))();
  const third = file;
  await hand(1, 4);
  await becomes('[data-is="said"]', "отговори в разговора");
  await buttons("an answer that waits to be taken");
  await press("answer");
  await w.until(`document.querySelector('[data-field="answer"]')?.value.includes("24 заявки")`);
  await buttons("the answer before it goes on the table");
  const untouched = disk();
  check("its answer is shown and is not yet on the table", untouched.includes("24 заявки"), false);
  await agree();
  await goes('[data-is="turn"]');
  check("at his press it stands under its heading, with the end", /## Ход 1 · Проверка\n\nПрочетох масата[\s\S]*Край на ход 1\.\n$/.test(disk()));

  console.log("A conversation that may write in files, and answers there");
  await (await make("Четвърта маса: какво липсва?", [1, 7]))();
  await turn(1);
  await agree();
  await goes("dialog");
  check("its answer can be taken from the conversation, though it may write by itself", await has('[data-do="answer"]'));
  await w.click('[data-enter="7"]');
  await becomes('[data-is="turn"] [data-is="stands"]', "работи");
  check("not while it works", await off('[data-do="answer"]'));
  await becomes('[data-is="said"]', "отговори в разговора");
  await stands(7, "waits");
  await appears('[data-is="asks"]');
  check("and not while it asks him something, which the turn says", [await off('[data-do="answer"]'), await text('[data-is="asks"]')], [true, "Сесията чака твой отговор, преди да продължи с хода."]);
  await stands(7, "free");
  await press("answer");
  await w.until(`document.querySelector('[data-field="answer"]')?.value.includes("Липсва едно")`);
  check("he is asked whether it is the answer of this turn, and nothing is written before his press", [(await text("dialog")).includes("Виж дали е за този ход"), disk().includes("Липсва едно")], [true, false]);
  await agree();
  await goes('[data-is="turn"]');
  check("then it stands under its heading, with the end", /## Ход 1 · Съветник\n\nПрочетох масата[\s\S]*Край на ход 1\.\n$/.test(disk()));

  console.log("Words that try to be more than words");
  await press("back");
  file = third;
  await w.click(`[data-table="${file}"]`);
  await becomes("[data-top]", "Трета маса");
  await hand(0, 3);
  await goes('[data-is="turn"]');
  await turn(1);
  await agree();
  await goes("dialog");
  appendFileSync(join(folder(), file), '\n<img src=x onerror="document.title=1"> <script>document.title=2</script> [тук](https://example.com/a) ![снимка](https://example.com/b.png)\n\nКрай на ход 3.\n');
  await goes('[data-is="turn"]');
  check("tags are shown as text, links and pictures lead nowhere", [await count(`${last} :is(img,script)`), await count(`${last} [href],${last} [src]`), (await text(last)).includes("<script>")], [0, 0, true]);
  const address = await w.js("location.href");
  await w.click(`${last} [data-link]`);
  await sleep(300);
  check("a press on a link opens nothing", await w.js("location.href"), address);

  console.log("Another project, and a small window");
  const pageOf = (n) => join(w.place, "data", `page-${n}.json`);
  // What cannot be read, and what cannot be written: a folder stands where the file must be.
  mkdirSync(pageOf(2));
  await w.click('[data-tab="2"]');
  await becomes(".tables", "Още няма маси");
  check("a place that cannot be read is told", (await text('.tables > [role="alert"]')).startsWith("Къде беше и какво беше написал тук не можа да се прочете."));
  check("the choice for two makers is of the project alone", await has('[data-is="allowed"]'), false);
  await w.click('[data-tab="1"]');
  await appears("[data-top]");
  check("back in the first one the same table is open", (await text("[data-top]")).startsWith("Трета маса"));
  await sleep(600);
  rmSync(pageOf(1));
  mkdirSync(pageOf(1));
  await w.type('[data-field="line"]', "Ред, който не се пази.");
  await becomes('.tables > [role="alert"]', "не се пази след затваряне");
  rmdirSync(pageOf(1));
  await w.type('[data-field="line"]', "Ред, който още не е на масата.");
  await goes('.tables > [role="alert"]');
  check("when it can be written again, it is, and the complaint goes", JSON.parse(readFileSync(pageOf(1), "utf8")).line, "Ред, който още не е на масата.");
  rmdirSync(pageOf(2));

  console.log("As he left it");
  problems.push(...w.problems);
  await w.close({ keep: true });
  w = await open(pictures, kept);
  await appears('[data-field="line"]');
  check("after a new start the table is open, with the line that he did not put on it", [(await text("[data-top]")).startsWith("Трета маса"), await valueOf('[data-field="line"]'), disk().includes("още не е на масата")], [true, "Ред, който още не е на масата.", false]);
  await w.click('[data-tab="2"]');
  await press("new");
  await w.type('[data-field="question"]', "Въпрос, който още пиша.");
  await w.click('[data-seat="22"]');
  await w.click('[data-seat="21"]');
  await sleep(700);
  problems.push(...w.problems);
  await w.close({ keep: true });
  w = await open(pictures, kept);
  await appears('[data-field="line"]');
  await w.click('[data-tab="2"]');
  await appears('[data-field="question"]');
  check("and a new table that he had begun: the question and the seats in their order", [await valueOf('[data-field="question"]'), await texts('label:has([data-seat]:checked)')], ["Въпрос, който още пиша.", ["Статии Codex · Служебен · OpenAI свободна 2", "Картини Codex · Служебен · OpenAI свободна 1"]]);
  await press("cancel");
  await w.click('[data-tab="1"]');
  await appears('[data-field="line"]');
  await w.type('[data-field="line"]', "");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 720, height: 520, deviceScaleFactor: 1, mobile: false });
  await sleep(300);
  check("at 720 × 520 nothing goes out at the side", await out(), []);
  check("and some of the talk is in sight", (await w.js(`document.querySelector(".page").clientHeight`)) > 60);
  await w.picture("small");
  await buttons("the smallest window");
  console.log(`     ${looked.told()}`);
  await w.send("Emulation.clearDeviceMetricsOverride");
  for (const theme of ["dark", "light"]) {
    await w.js(`(()=>{const s=document.querySelector("#theme");s.value="${theme}";s.dispatchEvent(new Event("change"))})()`);
    await sleep(200);
    await w.picture(`theme-${theme}`);
  }

  if (!process.argv.includes("--no-looks")) await looks();
  if (!process.argv.includes("--no-times")) await times();

  check("no error on the page", [...problems, ...w.problems], []);
  const processes = family(w.pid);
  const root = w.place;
  await w.close({ keep: true });
  check("nothing runs after the window", await left(processes), []);
  check("no word of a table is outside its file", leaks(root, ["най-честата заявка", "Номерата с тире са", "Клиентите не намират"]), []);
  // Only now the data goes.
  w = await open(undefined, root);
  await w.close();
}

/** The page in the seven looks, light and dark: its words, its edges, and pictures of it. */
async function looks() {
  console.log("The seven looks");
  const bad = {};
  let least = [99];
  /** One place of the page in all of them; `inside` is what is read there. */
  const all = async (name, inside) => {
    for (const [look, theme] of SEVEN_THEMES) {
      await wear(w, look, theme, { panels: ["table"], around: "body{background:var(--page);color:var(--text)}" });
      const [[words, which], , seen] = await w.js(contrast(inside));
      if (words < least[0]) least = [words, `${look} ${theme}, ${name}: ${which}`];
      const gone = inside === "dialog" ? await w.js(`(d=>[...d.querySelectorAll("*")].filter(e=>e.checkVisibility()&&e.getBoundingClientRect().right>d.getBoundingClientRect().right+0.5).map(e=>e.className||e.tagName))(document.querySelector("dialog"))`) : await out();
      if (words < 4.5 || gone.length || seen < 5) (bad[`${look} ${theme}`] ??= []).push([name, words, which, gone, seen]);
      await w.picture(`look-${look}-${theme}-${name}`);
    }
    await wear(w, null, "light", { panels: [] });
  };
  const show = async (title) => {
    if (await has('[data-do="back"]')) await press("back");
    await w.until(`[...document.querySelectorAll("[data-table]")].some(e=>e.innerText.includes(${q(title)}))`);
    file = await w.js(`[...document.querySelectorAll("[data-table]")].find(e=>e.innerText.includes(${q(title)})).dataset.table`);
    await w.click(`[data-table="${file}"]`);
    await becomes("[data-top]", title);
  };
  await w.send("Emulation.setDeviceMetricsOverride", { width: 1180, height: 1500, deviceScaleFactor: 1, mobile: false });
  await show("Откъде да започнем");
  await stands(2, "waits");
  await stands(3, "off");
  // The whole page is in the picture as far as it goes, with his line and the code of the last part.
  await w.js(`document.querySelector('[data-kind="owner"]').scrollIntoView({block:"center"})`);
  await all("table", ".tables");
  await stands(2, "free");
  await stands(3, "free");
  await stands(1, "works");
  await press("forbid");
  await appears('[data-is="barred"]');
  await all("barred", ".tables");
  await press("ask");
  await all("makers", "dialog");
  await agree();
  await goes('[data-is="barred"]');
  await turn(0);
  await w.click('[data-do="news"]');
  await w.type('[data-field="note"]', "Отговори и на това:\n/compact");
  await appears("dialog [data-is=marks]");
  await all("turn", "dialog");
  await w.click('dialog [data-do="cancel"]');
  await stands(1, "free");
  await press("back");
  await all("list", ".tables");
  await press("new");
  await w.type('[data-field="question"]', "Откъде да започнем?");
  await w.click('[data-seat="1"]');
  await all("new", ".tables");
  await press("cancel");
  console.log(`     the lowest contrast of a word: ${least.join(", ")}`);
  check("in seven looks, light and dark, every word is read at 4.5 to 1 or more and nothing goes out at the side", bad, {});
  await w.send("Emulation.clearDeviceMetricsOverride");
}

/** The files of the trial outside the tables that hold one of these, in UTF-8 or UTF-16. */
function leaks(root, words) {
  const wanted = words.flatMap((x) => [Buffer.from(x), Buffer.from(x, "utf16le")]);
  return readdirSync(root, { recursive: true })
    .map(String)
    .filter((f) => !f.includes("shared-tables"))
    .filter((f) => {
      const path = join(root, f);
      try {
        return statSync(path).isFile() && wanted.some((x) => readFileSync(path).includes(x));
      } catch {
        return false;
      }
    });
}

async function times() {
  console.log("Times");
  await (await make("Дълга маса за измерване", [1, 2]))();
  const part = "Ред с думи за **измерване** на дълга маса, какъвто би писала една сесия.\n- точка с `код`\n\n";
  const found = [];
  for (let round = 0; round < 3; round++) {
    await turn(round % 2);
    await agree();
    await goes("dialog");
    const path = join(folder(), file);
    const size = statSync(path).size;
    const want = 200 * 1024;
    // The first part makes the table 200 KB long; the others are as long as a real answer.
    const body = part.repeat(Math.max(20, Math.ceil((want - size) / Buffer.byteLength(part))));
    appendFileSync(path, `\n${body}`);
    await becomes('[data-is="turn"]', "Вече пише");
    await sleep(1500);
    const seen = w.js(`new Promise(r=>{const look=()=>document.querySelector('[data-is="turn"]')?requestAnimationFrame(look):requestAnimationFrame(()=>r(Date.now()));look()})`);
    await sleep(200 + round * 130);
    const from = Date.now();
    appendFileSync(path, `\nКрай на ход ${round + 1}.\n`);
    found.push((await seen) - from);
  }
  console.log(`     a table of ${Math.round(statSync(join(folder(), file)).size / 1024)} KB, from the end of a turn on the disk to the screen: ${found.join(", ")} ms; median ${middle(found)}, peak ${Math.max(...found)}`);
  check("a long table says its size and gives advice", /\d знака.*започни нова/.test(await text('[data-is="long"]')));
  check("the last turn is in sight, also after a very long one", await w.js(`(()=>{const p=document.querySelector(".page").getBoundingClientRect(),t=[...document.querySelectorAll("[data-section] h3")].at(-1).getBoundingClientRect();return t.top>=p.top-2&&t.bottom<=p.bottom})()`));
  await w.picture("long");
  await sleep(5000);
  const used = [];
  for (let round = 0; round < 3; round++) {
    const sum = () => family(w.pid).reduce((all, p) => all + p.busy, 0);
    const [from, at] = [sum(), Date.now()];
    await sleep(20_000);
    used.push(((sum() - from) / ((Date.now() - at) / 1000)) * 100);
  }
  console.log(`     the processor at rest with this table open, % of one core: ${used.map((n) => n.toFixed(2)).join(", ")}; median ${middle(used).toFixed(2)}, peak ${Math.max(...used).toFixed(2)}`);
}

try {
  await all();
} catch (why) {
  failed++;
  console.log(`FAIL ${why.stack}`);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
console.log(failed ? `${failed} failed` : "all passed");
process.exit(failed ? 1 : 0);
