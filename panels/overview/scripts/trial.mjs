// Opens the built trial window and works in it: `npm run trial`. The window is real; every
// event is made up, and the notices are written down and not shown. The debugging port is open
// only for these starts. With a folder as an argument the pictures of the window are kept there.
// `-- --no-times` leaves out the measuring, a minute and a half; `-- --left` tries only the part for
// the left edge.
// `npm run trial -- --real` does one thing instead: it presses the button for one real notice.
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { forms, ROWS } from "../../files/scripts/forms.mjs";
import { leftSide } from "./left.mjs";
import { family, left, open, sleep } from "./window.mjs";

const real = process.argv.includes("--real");
const given = process.argv.slice(2).find((a) => !a.startsWith("--"));
const pictures = given && resolve(given);
let failed = 0;
function check(what, seen, expected = true) {
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

let w;
const has = (selector) => w.js(`!!document.querySelector(${JSON.stringify(selector)})`);
const text = (selector) => w.js(`document.querySelector(${JSON.stringify(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const appears = (selector) => w.until(`document.querySelector(${JSON.stringify(selector)})`);
const said = () => text("[data-is=said]");
/** Presses a button of the strip and waits until its event is on the page. */
async function event(name) {
  await w.js(`document.querySelector("[data-is=said]").textContent`);
  const before = await w.js("(window.count=(window.count??0)+1)");
  await w.js(`window.__TAURI_INTERNALS__.invoke("event",{name:${JSON.stringify(name)}}).then(s=>{window.last=s;window.arrived=${before}})`);
  await w.until(`window.arrived===${before}`, 30_000);
  await sleep(name === "many" ? 1500 : 120);
  return w.js("window.last");
}
/** As the user does it, with the mouse. */
async function press(name) {
  await w.click(`[data-event=${name}]`);
  await sleep(150);
}
const tab = (n) => text(`[data-tab="${n}"] [data-numbers]`);
const numbers = (n) =>
  w.js(`(()=>{const t=document.querySelector('[data-tab="${n}"]');return [+(t.querySelector("[data-works]")?.dataset.works??0),+(t.querySelector("[data-waits]")?.dataset.waits??0),t.dataset.colour??null]})()`);
const group = (name) => w.js(`(()=>{const h=document.querySelector("[data-part=${name}]");return h?[...h.nextElementSibling.querySelectorAll("[data-row]")].map(r=>r.dataset.row):[]})()`);
const y = (key) => w.js(`(()=>{const r=document.querySelector('[data-row="${key}"]');return r?Math.round(r.getBoundingClientRect().top-document.querySelector(".list").getBoundingClientRect().top):null})()`);
const y2 = (selector) => w.js(`(()=>{const r=document.querySelector(${JSON.stringify(selector)});return r?Math.round(r.getBoundingClientRect().top-document.querySelector(".list").getBoundingClientRect().top):null})()`);
const focused = () => w.js(`document.activeElement?.dataset?.row??null`);
const scrolled = () => w.js(`document.querySelector(".list").scrollTop`);
const written = () => w.js(`[...document.querySelectorAll("[data-notice]")].map(b=>[b.innerText.trim(),b.closest("li").dataset.back==="true"])`);
const choose = (name, value) => w.js(`(()=>{const s=document.querySelector("[data-do=${name}]");s.value=${JSON.stringify(value)};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
// The window is opened again on the way: always the present one.
const present = { js: (...a) => w.js(...a), send: (...a) => w.send(...a) };
const buttons = forms(present, check, async (look, theme) => {
  await choose("look", look);
  await choose("theme", theme);
  await sleep(150);
  // The names of the projects stand for the rows of the window.
}, ".overview", {}, [...ROWS, "data-name"]);
const middle = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];
/** How the mark of a session is drawn: its words, its look and its sign. */
const drawn = (n) => w.js(`(m=>[m.querySelector("span").innerText,m.dataset.look,m.querySelector("i").innerText])(document.querySelector('aside [data-mark="${n}"]'))`);
const colour = (n) => w.js(`getComputedStyle(document.querySelector('aside [data-mark="${n}"] i')).color`);

/** A row in the middle of the list, with the mouse over it. */
async function over() {
  const [key, px, py] = await w.js(`(()=>{const l=document.querySelector(".list").getBoundingClientRect();const e=document.elementFromPoint(l.x+200,l.y+l.height/2).closest("[data-row]");return [e.dataset.row,l.x+200,l.y+l.height/2]})()`);
  await w.mouse(px, py);
  return key;
}

async function theRealOne() {
  w = await open();
  await event("plan");
  const held = () => w.js(`window.__TAURI_INTERNALS__.invoke("real_notices").catch(String)`);
  console.log(`     Windows holds before: ${await held()}`);
  await w.click("[data-do=real]");
  await appears("[data-is=real]");
  console.log(`     the button says: ${await text("[data-is=real]")}`);
  await sleep(1500);
  console.log(`     Windows holds after: ${await held()}`);
  await w.click("[data-do=real-back]");
  await sleep(1000);
  console.log(`     Windows holds after it is taken back: ${await held()}`);
  await w.close();
}

/** At each change on the page: what stands for several projects is what their tabs say together. */
const COMPARE = `(()=>{
  window.sums={turns:0,wrong:[]};
  const of=(e)=>["works","waits"].map(n=>+(e?.querySelector("[data-"+n+"]")?.dataset[n]??0));
  const look=()=>{
    const all=[...document.querySelectorAll("[data-together]")];
    if(!all.length) return;
    sums.turns++;
    for(const e of all){
      const each=[...new Set(e.dataset.together.split(" ").filter(Boolean))].map(n=>of(document.querySelector('[data-tab="'+n+'"]')));
      const should=[0,1].map(i=>each.reduce((sum,one)=>sum+one[i],0)),seen=of(e);
      if(seen+""!==should+"") sums.wrong.push(e.dataset.together+": "+seen+" for "+should);
    }
  };
  new MutationObserver(look).observe(document.querySelector("#app"),{subtree:true,childList:true,characterData:true,attributes:true});
})()`;
const together = () => w.js(`(()=>{const e=document.querySelector("[data-together]");const n=e.querySelector("[data-numbers]");return n?[n.innerText.replace(/\\s+/g,"").replace(/\\uFE0E/g,""),n.title,n.ariaLabel,n.role]:null})()`);
const name = async (projects) => {
  await w.js(`(()=>{const e=document.querySelector("[data-do=group]");e.value=${JSON.stringify(projects)};e.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await sleep(50);
};

async function several() {
  console.log("Several projects together");
  await w.click('[data-tab="overview"]');
  await event("plan");
  await name("1 2 3");
  const said = (both, words) => [both, words, words, "img"];
  check("the sums of three, with a sign and words each", await together(), said("▶4?1", "работят: 4 · чакат те: 1"));
  await name("2 3");
  check("only those that work", await together(), said("▶2", "работят: 2"));
  await event("ask");
  await name("1 2 3");
  check("one begins to wait: the sum follows", await together(), said("▶3?2", "работят: 3 · чакат те: 2"));
  await event("answer");
  check("one is answered: the sum follows", await together(), said("▶4?1", "работят: 4 · чакат те: 1"));
  await name("1 1 2 1");
  check("a project named twice is counted once", await together(), said("▶3?1", "работят: 3 · чакат те: 1"));
  await name("1 99");
  check("one that the picture does not know counts as none", await together(), said("▶2?1", "работят: 2 · чакат те: 1"));
  await name("99");
  check("such a one alone draws nothing", await together(), null);
  await name("4 5");
  check("two where nothing happens draw nothing", await together(), null);
  await name("");
  check("an empty list draws nothing", await together(), null);
  // The words of a sum are made on the page, those of a project in the library: they are the same.
  await name("1 4");
  const [, sum] = await together();
  check("the words of a sum are those of the library", sum, await w.js(`document.querySelector('[data-tab="1"] [data-numbers]').title`));
  await name("1");
  const pair = `[document.querySelector("[data-together] [data-numbers]"),document.querySelector('[data-project="1"] [data-numbers]')]`;
  check("a list of one draws what the project itself draws", await w.js(`(()=>{const [a,b]=${pair};return a.outerHTML===b.outerHTML})()`));
  await name("1 2");
  const wrong = [];
  for (const look of ["modern", "2026"])
    for (const theme of ["light", "dark"]) {
      await choose("look", look);
      await choose("theme", theme);
      await sleep(150);
      const [high, ...differ] = await w.js(`(()=>{const [a,b]=${pair};
        const drawn=(e)=>[e,...e.querySelectorAll("*")].map(x=>{const s=getComputedStyle(x);return ["color","fontSize","fontWeight","fontFamily","lineHeight","borderTopWidth","borderTopStyle","borderTopColor","borderTopLeftRadius","paddingLeft","marginRight","columnGap","height"].map(p=>p+" "+s[p]).join(", ")});
        const [x,y]=[drawn(a),drawn(b)];return [a.getBoundingClientRect().height,...x.filter((one,i)=>one!==y[i]),...(x.length===y.length?[]:["another number of parts"])]})()`);
      if (high > 24 || differ.length) wrong.push(`${look}, ${theme}: ${high} high; ${differ.join(" | ")}`);
    }
  await choose("look", "modern");
  await choose("theme", "system");
  check("the look of a sum is that of a project in both looks, light and dark, and not over 24 high", wrong, []);
  await name("1 2 3");
}

async function all() {
  w = await open(pictures);
  await w.js(COMPARE);
  console.log("The start, with nothing said yet");
  await appears("[data-group=waits]");
  // The part for the left edge has checks of its own, and Tab must not come to it here.
  await w.click("[data-do=left]");
  check("the projects are in the list, with nothing above them", [await has(".list > [data-part=projects] [data-project='5']"), await y2("[data-part=projects]"), await has(".list .none")], [true, 0, false]);
  check("the switch has the three variants and starts at the second", await w.js(`[[...document.querySelector("#forms").options].map(o=>o.text),document.querySelector("#forms").value,document.documentElement.dataset.forms??"none"]`), [["1: с тънка линия", "2: само думи", "3: като във VS Code"], "plain", "none"]);
  await buttons.place("the start, with every number at nothing");
  await w.click("[data-do=together]");
  await sleep(100);
  check("without them it is said that nothing waits", [await text(".list .none"), await has("[data-part=projects]")], ["Сега нищо не чака решение от теб.", false]);
  await w.click("[data-do=together]");
  await sleep(100);
  check("no tab has a number", await has("[data-numbers]"), false);

  await w.click('[data-tab="1"]');
  await appears('aside [data-mark="1"]');
  check("a session that nobody has started says so", await drawn(1), ["Не е пускана", "not-started", "◇"]);
  await w.picture("0-never-started");
  await w.click('[data-tab="overview"]');

  console.log("The picture of the plan");
  await press("plan");
  check("five tabs with their two numbers and colour", [await numbers(1), await numbers(2), await numbers(3), await numbers(4), await numbers(5)], [
    [2, 1, "waits"],
    [1, 0, "works"],
    [1, 0, "works"],
    [0, 0, null],
    [0, 0, null],
  ]);
  check("the numbers have a sign each and words", [await tab(1), await w.js(`document.querySelector('[data-numbers="1"]').title`)], ["▶︎2 ?1", "работят: 2 · чакат те: 1"]);
  check("the parts in the order of the plan", await w.js(`[...document.querySelectorAll("[data-group]")].map(b=>b.innerText.replace(/\\s+/g," ").trim())`), ["Чакат те 1", "Грешки 0", "Готови за преглед 0", "Работят 4"]);
  const row = await text('[data-row="s3"]');
  for (const part of ["Пробен магазин", "Текстове", "Класиране", "Claude, служебен", "Чака те: отговор", "Да включим ли съвместими продукти?", "от "]) check(`the row says: ${part}`, row.includes(part));
  check("one event, one notice, with the project and the kind", await written(), [["Пробен магазин Текстове: Чака те", false]]);
  await w.picture("1-plan");
  await buttons.place("the picture of the plan");

  console.log("A wait");
  await press("ask");
  check("it is in the first part, and a permission stands above a question that waits longer", await group("waits"), ["s1", "s3"]);
  check("and is counted once", [await numbers(1), (await group("works")).includes("s1")], [[1, 2, "waits"], false]);
  check("the list stays at its top, where it is seen", await scrolled(), 0);
  check("its question is shown", (await text('[data-row="s1"] .question')), "Да изпълня ли „npm test“ в папката?");
  await w.picture("2-ask");

  console.log("There and back");
  await w.click('[data-row="s1"]');
  await appears('[data-open="1"]');
  check("a press leads to the session", await text("[data-open] h2"), "Пробен магазин · Търсене");
  await sleep(300);
  check("its notice is taken back, the other stays", await written(), [["Пробен магазин Търсене: Чака те", true], ["Пробен магазин Текстове: Чака те", false]]);
  check("only one source speaks, so nothing lies behind", await has("[data-open] summary"), false);
  await event("codex");
  check("no notice was given for the session in front meanwhile", (await written()).length, 3);
  await w.click("[data-do=back]");
  await sleep(200);
  check("back in the list, on the same row", await focused(), "s1");

  console.log("The keys");
  await w.key("ArrowDown", "ArrowDown", 40);
  check("the arrow goes down, to what Codex asks", await focused(), "s5");
  await w.key("ArrowUp", "ArrowUp", 38);
  check("and up", await focused(), "s1");
  await w.key("ArrowDown", "ArrowDown", 40);
  await w.key("ArrowDown", "ArrowDown", 40);
  await w.key("ArrowDown", "ArrowDown", 40);
  check("and down, into the next part", (await group("works")).includes(await focused()));
  await w.key("End", "End", 35);
  await w.key("ArrowDown", "ArrowDown", 40);
  check("at the end it stays", await focused(), await w.js(`[...document.querySelectorAll("[data-row]")].at(-1).dataset.row`));
  const last = await focused();
  await w.key("Enter", "Enter", 13);
  await appears(`[data-open="${last.slice(1)}"]`);
  check("Enter leads to the session", true);
  await w.click('[data-tab="1"]');
  await w.click('[data-session="3"]');
  await w.click("[data-open] summary");
  check("what lies behind the mark, on request", await w.js(`[...document.querySelectorAll('[data-behind="3"] li')].map(l=>l.innerText)`), ["Чака те: отговор", "Чака те: въпрос по задачата"]);
  await w.picture("3-session");
  await w.key("KeyJ", "J", 74, 10);
  await sleep(300);
  check("Ctrl+Shift+J opens the first decision that waits", [await focused(), await y("s1") >= 0], ["s1", true]);

  console.log("Each event of the strip");
  await event("plan");
  check("„Сесия започва работа“", [await event("begin"), await numbers(1)], ["Пробен магазин · Преглед: започна да работи.", [3, 1, "waits"]]);
  await event("ask");
  await event("answer");
  check("„Отговорено е“: the oldest wait is over", [await group("waits"), await numbers(1)], [["s1"], [3, 1, "waits"]]);
  await event("fail");
  check("„Грешка“", [await group("failed"), await text('[data-row="s2"] .state')], [["s2"], "Грешка: лимитът е достигнат"]);
  await event("end");
  check("„Приключва“", [await group("review"), await text('[data-row="s3"] .state')], [["s3"], "Готово"]);
  await event("account");
  check("„Акаунтът я задържа“", (await text('[data-row="s4"] .state')), "Чака те: влязъл е друг акаунт");
  await event("codex");
  check("„Codex: две искания“", await text('[data-row="s5"] .state'), "Чака те: искане от Codex (и още 1)");
  await w.picture("4-events");
  await w.click('[data-tab="3"]');
  await appears('[data-session="13"]');
  check("a missing name is shown as missing", (await text('[data-session="13"] b')), "сесия без име");

  console.log("Done, stopped and ended are told apart");
  await event("plan");
  await event("end");
  const told = (await written()).length;
  await event("stop");
  check("what the user stopped himself gives no notice", (await written()).length, told);
  await w.click('[data-tab="1"]');
  await appears('aside [data-mark="1"]');
  check("one is done, one was stopped, one was never started", [await drawn(1), await drawn(2), await drawn(4)], [["Готово", "over", "✓"], ["Спряна от теб", "stopped", "■"], ["Не е пускана", "not-started", "◇"]]);
  check("not by the word alone: another colour too", await colour(1) !== await colour(2));
  await event("close");
  check("one whose program ended", await drawn(1), ["Приключила", "closed", "–"]);
  await w.picture("4b-states");

  await several();
  console.log("The notices");
  await w.click('[data-tab="overview"]');
  await event("plan");
  const count = (await written()).length;
  await w.click("[data-do=notices]");
  await sleep(200);
  check("switched off: what was shown is taken back", (await written()).every(([, back]) => back));
  await event("ask");
  check("and nothing new is given", (await written()).length, count);
  await w.click("[data-do=notices]");
  await sleep(200);
  await event("ask");
  check("switched on again: only what is new", (await written()).length, count + 1);
  await w.click("[data-notice]");
  await appears('[data-open="2"]');
  check("a press on a notice leads to its session", true);
  check("the diagnostic numbers are not on the page", await has("[data-diagnostic]"), false);
  await w.click("[data-do=diagnostic]");
  check("and in the diagnostic view they are", await text("[data-diagnostic]"), "Задачи в работа: 2 · подадени: 0 · живи процеси: 5 · в опашката: 2");
  await w.click("[data-do=diagnostic]");

  console.log("A row in front keeps its place");
  await w.click('[data-tab="overview"]');
  await event("many");
  check("a thousand sessions: the counts", await w.js(`[...document.querySelectorAll("[data-group] b")].map(b=>+b.innerText)`), [200, 0, 0, 400]);
  await w.js(`document.querySelector(".list").scrollTop=6000`);
  await sleep(200);
  const looked = await over();
  let at = await y(looked);
  const moves = [];
  for (const name of ["answer", "answer", "answer", "ask", "fail", "fail", "end", "codex", "account", "begin"]) {
    await event(name);
    moves.push((await y(looked)) - at);
  }
  // The browser puts a scrolled list on whole points of the screen, so less than one is lost.
  check("under the mouse: nothing moves while ten come and go", moves.filter((by) => Math.abs(by) > 1), []);
  check("and it does not creep", new Set(moves).size <= 2);
  await w.mouse(5, 5);
  const seen = await w.js(`(()=>{const l=document.querySelector(".list").getBoundingClientRect();return [...document.querySelectorAll("[data-row]")].find(r=>r.getBoundingClientRect().top>=l.top).dataset.row})()`);
  at = await y(seen);
  for (const name of ["answer", "ask", "ask"]) await event(name);
  check("nothing under the mouse: the first row in sight stays", Math.abs((await y(seen)) - at) <= 1);

  await w.key("KeyJ", "J", 74, 10);
  await sleep(300);
  for (let i = 0; i < 3; i++) await w.key("ArrowDown", "ArrowDown", 40);
  const near = await focused();
  at = await y(near);
  const top = [];
  for (const name of ["answer", "answer", "fail", "fail"]) {
    await event(name);
    top.push((await y(near)) - at);
  }
  check("near the top, with the keyboard: also when those above it go", top, [0, 0, 0, 0]);
  check("and the keyboard is still on it", await focused(), near);
  const room = () => w.js(`document.querySelector("[data-part=waits]").offsetTop`);
  check("the room that this needs is above the list, and only that much", (await room()) > 0 && (await scrolled()) === 0);
  await w.picture("5-many");
  while ((await group("waits")).includes(near)) await event("answer");
  check("when it goes itself, the next one takes its place and the keyboard", [Math.abs((await y(await focused())) - at) <= 1, (await focused()) !== near, (await group("waits")).includes(await focused())], [true, true, true]);

  await w.key("ArrowDown", "ArrowDown", 40);
  check("a key of the person gives the room back", await room(), 0);

  console.log("The return to the same place");
  await w.mouse(5, 5);
  await w.js(`document.querySelector(".list").scrollTop=9000`);
  await sleep(200);
  const one = await over();
  at = await y(one);
  const [cx, cy] = await w.js(`(()=>{const b=document.querySelector('[data-row="${one}"]').getBoundingClientRect();return [b.x+200,b.y+b.height/2]})()`);
  for (const [type, buttons] of [["mousePressed", 1], ["mouseReleased", 0]]) await w.send("Input.dispatchMouseEvent", { type, x: cx, y: cy, button: "left", buttons, clickCount: 1 });
  await appears(`[data-open="${one.slice(1)}"]`);
  await event("answer");
  await event("ask");
  await event("fail");
  await w.mouse(5, 5);
  await w.click("[data-do=back]");
  await sleep(500);
  check("the row that was pressed stands where it was, though three changed", [Math.abs((await y(one)) - at) <= 1, await focused()], [true, one]);

  await w.key("KeyJ", "J", 74, 10);
  await sleep(300);
  let [first, second] = await group("waits");
  await w.key("Enter", "Enter", 13);
  await appears(`[data-open="${first.slice(1)}"]`);
  await event("answer");
  await w.click("[data-do=back]");
  await sleep(500);
  check("the one that was opened is answered: back on the next that waits", [(await group("waits"))[0], await focused(), await scrolled()], [second, second, 0]);

  for (const _ of "123") await event("end");
  const over3 = await group("review");
  await w.js(`document.querySelector("[data-group=review]").click()`);
  await w.key("ArrowDown", "ArrowDown", 40);
  first = await focused();
  second = over3[over3.indexOf(first) + 1];
  await w.key("Enter", "Enter", 13);
  await appears(`[data-open="${first.slice(1)}"]`);
  await sleep(300);
  await w.click("[data-do=back]");
  await sleep(500);
  check("the finished one that was opened is seen and gone: back on the next", [(await group("review")).includes(first), await focused(), (await y(second)) > 0], [false, second, true]);

  await w.js(`document.activeElement.blur(),document.querySelector(".list").scrollTop=0`);
  const under = (await group("waits"))[3];
  const [ux, uy] = await w.js(`(()=>{const b=document.querySelector('[data-row="${under}"]').getBoundingClientRect();return [b.x+200,b.y+b.height/2]})()`);
  await w.mouse(ux, uy);
  await sleep(200);
  at = await y(under);
  await event("answer");
  check("at the top: the row under the mouse stays when one above it goes", Math.abs((await y(under)) - at) <= 1);
  await w.mouse(5, 5);

  console.log("One list: what waits, then the projects");
  const parts = () => w.js(`[...document.querySelectorAll(".list [data-part]")].map(e=>e.dataset.part)`);
  const project = (n) => y2(`[data-project="${n}"]`);
  const byHand = async (selector) => { await w.js(`document.querySelector(${JSON.stringify(selector)}).scrollIntoView({block:"center"})`); await sleep(150); };
  await press("ten");
  await sleep(200);
  check("nothing waits: the projects begin at the top", [await parts(), await y2("[data-part=projects]"), await scrolled()], [["projects"], 0, 0]);
  await w.picture("9-ten-empty");
  await w.mouse(...(await w.js(`(()=>{const b=document.querySelector('[data-project="3"]').getBoundingClientRect();return [b.x+300,b.y+b.height/2]})()`)));
  await event("four");
  await sleep(200);
  check("four begin to wait: they are seen at the top, also with the mouse on a project", [await parts(), await group("waits"), await scrolled()], [["waits", "works", "projects"], ["s1", "s5", "s8", "s12"], 0]);
  check("one scroll, and nothing is cut", await w.js(`(()=>{const l=document.querySelector(".list");const inner=[...l.querySelectorAll("*")].filter(e=>e.scrollHeight>e.clientHeight+1&&/auto|scroll/.test(getComputedStyle(e).overflowY)).length;
    const last=document.querySelector('[data-project="10"]');l.scrollTop=1e9;const end=last.getBoundingClientRect().bottom<=l.getBoundingClientRect().bottom+1;l.scrollTop=0;
    const four=[...l.querySelectorAll("[data-row]")].slice(0,4).every(r=>r.querySelector(".question")?.scrollHeight<=r.querySelector(".question")?.clientHeight+1);return [inner,end,four]})()`), [0, true, true]);
  await sleep(150);
  await w.mouse(5, 5);
  await w.picture("9-ten-four");
  check("the button that the window gives is in the line on top", await w.js(`!!document.querySelector(".overview > header [data-do=add]")`));
  await w.send("Emulation.setDeviceMetricsOverride", { width: 1100, height: 520, deviceScaleFactor: 1, mobile: false });
  await byHand('[data-project="8"]');
  at = await project(8);
  await event("answer");
  await event("answer");
  check("scrolled to the projects: they stay while rows above come and go", Math.abs((await project(8)) - at) <= 1);
  await w.click('[data-project="8"] [data-do=open]');
  await appears("[data-open]");
  await event("fail");
  await event("codex");
  await w.click("[data-do=back]");
  await sleep(400);
  check("the way back finds the project where it was, in a longer list", Math.abs((await project(8)) - at) <= 1);
  await w.click('[data-project="8"] input');
  at = await project(8);
  await w.send("Input.insertText", { text: "abc" });
  await w.key("ArrowDown", "ArrowDown", 40);
  await w.key("Home", "Home", 36);
  check("the keys of the list leave a field in the projects alone", [await w.js("document.activeElement.selectionStart"), await w.js("document.activeElement.value"), await w.js("document.activeElement.closest('[data-project]')?.dataset.project")], [0, "abc", "8"]);
  await event("ask");
  check("and what is written in them does not move", Math.abs((await project(8)) - at) <= 1);
  await press("ten");
  await w.js(`document.activeElement.blur(),document.querySelector(".list").scrollTop=0`);
  await sleep(100);
  await w.click('[data-project="1"] input');
  await w.mouse(5, 5);
  at = [await project(1), await scrolled()];
  await event("four");
  check("also at the top of the list, when the first ones begin to wait above it", [at[1], Math.abs((await project(1)) - at[0]) <= 1, await w.js("document.activeElement.closest('[data-project]')?.dataset.project")], [0, true, "1"]);
  await w.key("KeyJ", "J", 74, 10);
  await sleep(300);
  check("Ctrl+Shift+J leads from there to the first that waits", [await focused(), (await y(await focused())) >= 0], [(await group("waits"))[0], true]);
  await w.key("End", "End", 35);
  check("End goes to the last row and not into the projects", await focused(), await w.js(`[...document.querySelectorAll("[data-row]")].at(-1).dataset.row`));
  await w.send("Emulation.clearDeviceMetricsOverride");
  await w.mouse(5, 5);

  console.log("The smallest window, long names, the looks");
  await event("plan");
  await press("long");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 720, height: 520, deviceScaleFactor: 1, mobile: false });
  await sleep(300);
  await w.js(`document.querySelector(".list").scrollTop=0`);
  const wide = (selector) => w.js(`[...document.querySelectorAll(${JSON.stringify(selector)})].filter(e=>e.scrollWidth>e.clientWidth+1||e.getBoundingClientRect().right>innerWidth+1).length`);
  check("nothing is wider than the window", [await wide("html"), await wide(".list"), await wide("[data-row]"), await wide("nav, nav button")], [0, 0, 0, 0]);
  check("the first decision is in sight", await w.js(`(()=>{const r=document.querySelector("[data-part=waits]").nextElementSibling.querySelector("[data-row]").getBoundingClientRect();const l=document.querySelector(".list").getBoundingClientRect();return r.top>=l.top&&r.bottom<=l.bottom})()`));
  check("a long name leaves room for the session, and is whole on request", await w.js(`(()=>{const r=document.querySelector('[data-row="s2"]');return [r.querySelector(".session").clientWidth>=30,r.querySelector("[title]").title.length>60]})()`), [true, true]);
  check("and the task is still named", await w.js(`document.querySelector('[data-row="s3"] .task').clientWidth>=60`));
  await w.picture("6-small");
  await buttons.place("the smallest window");
  await press("long");
  await w.send("Emulation.clearDeviceMetricsOverride");
  await event("fail");
  await event("end");
  /** The least contrast between a text of the list and what is under it. */
  const contrast = () =>
    w.js(`(()=>{const c=document.createElement("canvas").getContext("2d",{willReadFrequently:true});
      const rgb=v=>{c.clearRect(0,0,1,1);c.fillStyle=v;c.fillRect(0,0,1,1);return [...c.getImageData(0,0,1,1).data]};
      const light=v=>{const [r,g,b]=rgb(v).map(x=>(x/=255)<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
      const under=e=>{for(;e;e=e.parentElement){const v=getComputedStyle(e).backgroundColor;if(rgb(v)[3]===255)return light(v)}return 1};
      let least=99;for(const e of document.querySelectorAll(".overview .state,.overview .soft,.overview .question,.overview h3,.overview b,.overview .sign,[data-numbers] span")){const a=light(getComputedStyle(e).color),b=under(e);least=Math.min(least,(Math.max(a,b)+.05)/(Math.min(a,b)+.05))}return least})()`);
  const grounds = [];
  for (const look of ["modern", "2026", "none"])
    for (const theme of ["light", "dark"]) {
      await choose("look", look);
      await choose("theme", theme);
      await sleep(100);
      grounds.push(await w.js(`getComputedStyle(document.querySelector(".overview")).backgroundColor`));
      const least = await contrast();
      check(`${look}, ${theme}: every text can be read (contrast ${least.toFixed(1)})`, least >= 4.5);
      await w.picture(`7-${look}-${theme}`);
    }
  console.log(`     ${buttons.told()}`);
  check("light and dark are two grounds in each look", [grounds[0] !== grounds[1], grounds[2] !== grounds[3], grounds[4] !== grounds[5]], [true, true, true]);
  check("no problem in the page", w.problems, []);

  console.log("The next start");
  await event("plan");
  await event("fail");
  await event("begin");
  const place = w.place;
  let processes = family(w.pid);
  const [turns, wrong] = await w.js(`[sums.turns,sums.wrong]`);
  check(`at each of ${turns} changes on the page a sum is what its projects say together`, [turns > 50, wrong.slice(0, 5)], [true, []]);
  await w.close({ keep: true });
  check("the cross ends everything", await left(processes), []);
  const kept = readFileSync(join(place, "kept.json"), "utf8");
  check("no name and no text is written down", ["Пробен", "Класиране", "npm", "@"].filter((t) => kept.includes(t)), []);
  w = await open(pictures, place);
  await appears('[data-row="s1"]');
  check("what failed is shown as from before", await text('[data-row="s1"] .state'), "Грешка (отпреди)");
  await w.click('[data-tab="1"]');
  await appears('[data-mark="2"]');
  check("the sessions of before, with the words of the library", await w.js(`[1,2,3,4,5].map(n=>document.querySelector('aside [data-mark="'+n+'"] span').innerText)`), [
    "Грешка (отпреди)",
    "Още не се знае. Преди затварянето работеше",
    "Още не се знае. Преди затварянето те чакаше",
    "Още не се знае. Преди затварянето работеше",
    "Още не се знае",
  ]);
  check("„Работи“ is nowhere, and no number", [await w.js(`[...document.querySelectorAll("[data-mark] span")].some(s=>s.innerText.trim()==="Работи")`), await has("[data-numbers]")], [false, false]);
  check("no notice for what was", (await written()).length, 0);
  await w.picture("8-restart");
  await w.close();

  await edge();
  if (process.argv.includes("--no-times")) return;
  console.log("Measured");
  w = await open();
  await appears("[data-group=waits]");
  /** From the event to the frame after the mark was drawn, seen from the page. */
  const times = (name, back, rounds) =>
    w.js(`(async()=>{const say=n=>window.__TAURI_INTERNALS__.invoke("event",{name:n});const all=[];
      const wait=()=>+document.querySelector("[data-group=waits] b").innerText;
      for(let i=0;i<${rounds};i++)for(const n of ["${name}","${back}"]){const was=wait();const from=performance.now();void say(n);
        await new Promise(done=>{const look=()=>wait()!==was?requestAnimationFrame(()=>{const c=new MessageChannel();c.port1.onmessage=()=>done();c.port2.postMessage(0)}):requestAnimationFrame(look);look()});
        all.push(performance.now()-from);await new Promise(r=>setTimeout(r,60))}return all})()`);
  for (const [scene, title] of [["plan", 25], ["many", 1000]]) {
    await event(scene);
    await w.js(`document.querySelector(".list").scrollTop=0`);
    const all = await times("ask", "answer", 50);
    const sorted = [...all].sort((a, b) => a - b);
    console.log(`     from an event to its mark on the screen, ${title} sessions, ${all.length} events, ms: median ${Math.round(middle(all))}, 95 of 100 under ${Math.round(sorted[94])}, longest ${Math.round(sorted.at(-1))}`);
  }
  for (const [scene, title] of [["plan", 25], ["many", 1000]]) {
    await event(scene);
    await sleep(5000);
    const busy = () => family(w.pid).reduce((n, p) => n + p.busy, 0);
    const before = busy();
    const from = Date.now();
    await sleep(20_000);
    const spent = busy() - before;
    processes = family(w.pid);
    const sum = (what) => processes.reduce((n, p) => n + p[what], 0);
    console.log(`     at rest with ${title} sessions, ${Math.round((Date.now() - from) / 1000)} s: ${((spent / ((Date.now() - from) / 1000)) * 100).toFixed(1)}% of one core; one reading of the memory: ${sum("own")} MB of its own in ${processes.length} processes, working set ${sum("set")} MB`);
  }
  await w.close();
  check("nothing is left", await left(processes), []);
}

async function edge() {
  w = await open(pictures);
  await appears("[data-group=waits]");
  const processes = family(w.pid);
  await leftSide(w, check, { event, choose, appears, has, text });
  await w.close();
  check("the cross ends everything", await left(processes), []);
}

try {
  await (real ? theRealOne() : process.argv.includes("--left") ? edge() : all());
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
console.log(failed ? `${failed} failed` : "all passed");
process.exitCode = failed ? 1 : 0;
