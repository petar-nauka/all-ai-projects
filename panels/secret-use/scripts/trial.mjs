// Works in the built trial window as a person would, on a desktop of Windows that nobody sees. The
// library, `desk-secret` and the commands are real programs; the sessions are played by a stand-in,
// every secret is made up, and the clipboard is a stand-in too.
//   npm run trial -- [folder for pictures]
import { appendFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { forms } from "../../files/scripts/forms.mjs";
import { contrast, SEVEN_THEMES, wear } from "../../files/scripts/looks.mjs";
import { colours, THEMES } from "../../terminal/scripts/colours.mjs";
import { checks, pause } from "../../terminal/scripts/wait.mjs";
import { W } from "../src/words.ts";
import { SIGNS } from "./signs.mjs";
import { leftOver, open } from "./window.mjs";
import { NAME } from "../../../words/both.ts";

const pictures = process.argv[2] && resolve(process.argv[2]);
if (pictures) mkdirSync(pictures, { recursive: true });
const all = checks();
const { check, after } = all;
const part = (name) => console.log(`\n${name}`);
const q = JSON.stringify;

/** The made-up values that the window begins with. */
const VALUES = ["example-shop-key-not-real", "example-site-password-not-real", "example-news-key-not-real"];
const [CATALOGUE, NEWS] = [0, 1];

let w = await open(pictures);
const js = (what) => w.js(what);
const text = (selector) => js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim() ?? null`);
const has = (selector) => js(`!!document.querySelector(${q(selector)})`);
const texts = (selector) => js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
/** The stand-in session does something, and the keyboard stays where it is. */
const play = (name, how) => js(`window.__TAURI_INTERNALS__.invoke(${q(name)},${q(how)}).then(()=>null,String)`);
const asks = (which, what) => play("session_asks", { which, what });
const active = () => js(`document.activeElement?.id||document.activeElement?.dataset.do||("body" in (document.activeElement?.dataset??{})?"the question":document.activeElement?.tagName)`);
const typed = () => js(`document.querySelector("#terminal").value`);
/** What the session got for its last request. */
const got = () => js(`(()=>{const e=[...document.querySelectorAll("[data-got]")].at(-1);return e.innerText.trim()})()`);
const code = () => js(`[...document.querySelectorAll("[data-got]")].at(-1).dataset.code ?? null`);
const title = () => text("[data-question] [data-title]");
const armed = () => w.until(`document.querySelector("[data-question]")?.dataset.ready==="true"`);
/** Reads the command to its end, as he must. */
const ready = async () => {
  await armed();
  await js(`(()=>{const e=document.querySelector("[data-question] [data-end-of-command]");e.scrollIntoView({block:"nearest"})})()`);
  await w.until(`document.querySelector("[data-question]").dataset.read==="true"`);
};
const say = async (what) => {
  // „Не“ does not wait for the end of the command.
  await (what === "no" ? armed() : ready());
  await w.click(`[data-question] [data-do=${what}]`);
};
const off = () => js(`[...document.querySelectorAll("[data-question] .ways button")].filter(e=>e.getAttribute("aria-disabled")==="true").map(e=>e.dataset.do)`);
/** How long a command took is not for a trial: on a loaded computer it is longer. */
const brief = (words) => words.replace(/за (по-малко от секунда|\d+ сек)\.?$/, "за …");
const lines = (kind) => texts(`.corner li[data-${kind}] > p`);
const onPage = () => js(`(()=>{const t=document.documentElement.outerHTML+[...document.querySelectorAll("textarea")].map(e=>e.value).join("\\n");return ${q(VALUES)}.filter(v=>t.includes(v))})()`);
const page = (which) => js(`(()=>{const e=document.querySelector("#page");e.value=${q(which)};e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
/** The mouse is on nothing. */
const away = () => w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 5, y: 5 });
const wide = async (width, height = 700) => {
  await w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  await w.until(`innerWidth===${width}`);
  await w.drawn();
};
/** From now on: when each question came and could be answered, and all that a reader of the screen is told. */
const follow = () =>
  js(`(()=>{window.seen={};window.told=[];let last;const look=()=>{
    const e=document.querySelector("[data-question]"),s=document.querySelector("[data-aloud] span");
    if(s!==last){last=s;if(s.textContent) told.push(s.textContent)}
    if(!e) return;
    const one=seen[e.dataset.question]??={came:performance.now(),early:0};
    if(e.dataset.ready!=="true"&&!one.early){one.early=1;for(const b of e.querySelectorAll(".ways button")) b.click()}
    if(e.dataset.ready==="true") one.ready??=performance.now()};
    new MutationObserver(look).observe(document.querySelector("main"),{subtree:true,childList:true,characterData:true,attributes:true});look()})()`);

try {
  part("A question comes while he writes");
  await follow();
  await w.click("#terminal");
  await w.send("Input.insertText", { text: "git " });
  await asks(CATALOGUE, "usual");
  await check("which session wants which secret", title, "Сесия „Каталог“ иска да ползва „Ключ за магазина“");
  await check("which project and which folder", async () => /^Проект „Магазин“, папка [A-Z]:\\.*\\projects\\Магазин$/.test(await text("[data-place]")));
  await check("the program with its full path, and each argument by itself", async () => {
    const [program, ...rest] = await texts("[data-question] [data-word]");
    return [/^[A-Z]:\\.*\\tools\\shop\.exe$/.test(program), rest];
  }, [true, ["say", "SHOP_KEY"]]);
  await check("three answers, and the first is the one for this time", () => texts("[data-question] .ways button"), ["Само този път", "До края на сесията", "Не"]);
  await check("what the longer one means", () => text("[data-until]"), "„До края на сесията“: сесията ще ползва тази тайна и в други команди, без да пита.");
  await check("the warnings of the library", async () => (await texts("[data-warning]")).map((one) => one.split(" ").slice(0, 4).join(" ")), ["Командата получава тайната и", "Тя може да чете", "Сесията вижда какво изписва"]);
  await check("how long it waits", () => text("[data-left]"), "Без отговор след 10 мин. сесията получава отказ.");
  await after("the keyboard is where it was", () => w.drawn(), active, "terminal");
  for (const key of ["KeyS", "Space", "Enter"]) await w.key(key);
  await w.key("Enter", undefined, 20);
  await w.key("Space", undefined, 20);
  await check("keys go to the terminal, those held down too", async () => (await typed()).replaceAll("\n", "/"), `git s /${"/".repeat(20)}${" ".repeat(20)}`);
  await check("a short command is seen whole at once: nothing to scroll", () => js(`[document.querySelector("[data-question]").dataset.read,document.querySelector("[data-question] [data-body]").scrollTop]`), ["true", 0]);
  await ready();
  await check("and none of them was an answer", async () => [await code(), await has("[data-question]")], [null, true]);
  const first = await js(`Object.values(seen)[0]`);
  check("each button was pressed at once, and only after a second it works", [first.early, first.ready - first.came >= 990, first.ready - first.came < 5000], [1, true, true]);
  await check("the terminal is under it and most of it is seen", () => js(`(()=>{const c=document.querySelector(".corner").getBoundingClientRect(),m=document.querySelector("main").getBoundingClientRect(),t=document.querySelector("#terminal").getBoundingClientRect();return [c.width*c.height<m.width*m.height/2,c.bottom<=t.top]})()`), [true, true]);
  await w.picture("01-question-light");
  await say("once");
  await check("the answer goes to the session, the output without the value", async () => {
    const said = await got();
    return [said.includes("код 0"), said.includes("plain [Ключ за магазина]"), said.includes("error [Ключ за магазина]!")];
  }, [true, true, true]);
  await check("after a press with the mouse the keyboard is still in the terminal", active, "terminal");
  await check("the line says how it ended", async () => (await lines("ended")).map(brief), ["Сесия „Каталог“ ползва „Ключ за магазина“ Завърши за …"]);
  await check("no value on the page", onPage, []);
  await check("and after a while the line is gone", () => has(".corner li"), false);

  part("With the keyboard");
  await asks(CATALOGUE, "fails");
  await ready();
  await check("a reader of the screen hears the same words again: it is another question", () => js(`told.map(t=>t.startsWith("Сесия „Каталог“"))`), [true, true]);
  await js(`document.querySelector("#terminal").value=""`);
  /** Enter goes down in the terminal, and then the keyboard comes to the button while it is held. */
  const enter = (type, more = {}) => w.send("Input.dispatchKeyEvent", { type, code: "Enter", key: "Enter", windowsVirtualKeyCode: 13, ...(type === "keyUp" ? {} : { text: "\r" }), ...more });
  const space = (type, more = {}) => w.send("Input.dispatchKeyEvent", { type, code: "Space", key: " ", windowsVirtualKeyCode: 32, ...(type === "keyUp" ? {} : { text: " " }), ...more });
  for (const [name, press] of [["Enter", enter], ["Space", space]]) {
    await w.click("#terminal");
    await press("keyDown");
    await js(`document.querySelector("[data-question] [data-do=once]").focus()`);
    for (let i = 0; i < 10; i++) await press("keyDown", { autoRepeat: true });
    await press("keyUp");
    await w.drawn();
    await check(`${name} that was held down since the terminal is no answer`, async () => [await code(), await has("[data-question]")], [null, true]);
  }
  await w.click("#terminal");
  await w.key("KeyA");
  await js(`document.querySelector("#reach").click()`);
  await check("a key of the window brings the keyboard to the question", active, "the question");
  await w.key("Escape");
  await check("Escape takes it back and answers nothing", async () => [await active(), await code(), await has("[data-question]")], ["terminal", null, true]);
  await js(`document.querySelector("#reach").click()`);
  for (let i = 0; i < 3; i++) await w.key("Tab");
  await check("Tab goes from the command over the answers", active, "no");
  const before = await typed();
  await enter("keyDown");
  for (let i = 0; i < 10; i++) await enter("keyDown", { autoRepeat: true });
  await check("Enter pressed on „Не“ is a no", async () => [(await got()).includes("the user said no"), await has("[data-question]")], [true, false]);
  await after("while it is held it writes nothing in the terminal", () => w.drawn(), typed, before);
  await enter("keyUp");
  await check("and then the keyboard is in the terminal again", async () => [await active(), (await typed()) === before], ["terminal", true]);

  part("A box of the window is open");
  await w.click("#terminal");
  await js(`document.querySelector("#closes").click()`);
  await w.until(`document.activeElement.id==="stay"`);
  const saidBefore = await js("told.length");
  await asks(CATALOGUE, "usual");
  await w.until(`!!document.querySelector("[data-question]")`);
  await pause(1500, "longer than the second after which a question can be answered");
  await check("a question that comes under it waits: the keyboard is in the box, and no answer works", async () => [await active(), await off()], ["stay", ["once", "until-the-end", "no"]]);
  await check("nothing under a box is read aloud, so it is not said yet", () => js("told.length"), saidBefore);
  await w.click("[data-question] [data-do=once]");
  await after("a press there is not for the question", () => w.drawn(), async () => [await code(), await has("dialog[open]")], [null, true]);
  /** He presses twice where he had to press once. */
  const twice = (selector) => js(`(async()=>{window.closedAt=performance.now();document.querySelector("#stay").click();await new Promise(r=>requestAnimationFrame(r));const b=document.querySelector(${q(selector)});b.click();return [!!document.querySelector("dialog"),b.getAttribute("aria-disabled")]})()`);
  const second = await twice("[data-question] [data-do=once]");
  check("the box closes, and the second press of a double one finds no answer that works", second, [false, "true"]);
  const again = await js(`(async()=>{while(document.querySelector("[data-question]").dataset.ready!=="true") await new Promise(r=>requestAnimationFrame(r));return performance.now()-closedAt})()`);
  check("nor does a slower one: from the box it is a whole second again", [again >= 990, again < 10_000], [true, true]);
  await check("now it is said, once", () => js(`told.slice(${saidBefore})`), ["Сесия „Каталог“ иска да ползва „Ключ за магазина“. Чака отговора ти."]);
  await after("nor did the press answer", () => w.drawn(), async () => [await code(), await has("[data-question]")], [null, true]);
  await ready();
  await js(`document.querySelector("[data-question] [data-do=once]").focus()`);
  await js(`document.querySelector("#closes").click()`);
  await w.until(`document.activeElement.id==="stay"&&document.querySelector("[data-question]").dataset.ready==="false"`);
  await enter("keyDown");
  await w.until(`!document.querySelector("dialog")`);
  for (let i = 0; i < 10; i++) await enter("keyDown", { autoRepeat: true });
  await armed();
  for (let i = 0; i < 10; i++) await enter("keyDown", { autoRepeat: true });
  await enter("keyUp");
  await check("Enter that closed the box and is still down is no answer either, though the keyboard is on „Само този път“", async () => [await active(), await code(), await has("[data-question]")], ["once", null, true]);
  await w.key("Escape");
  await check("Escape goes past the box to the terminal", active, "terminal");
  await say("once");
  await check("and then he answers as always", async () => (await got()).includes("код 0"));

  part("A long command");
  await asks(CATALOGUE, "long");
  await armed();
  await check("„Не“ works, and the two that say yes wait for the end", off, ["once", "until-the-end"]);
  await check("it is said why", () => text("[data-to-the-end]"), "Прочети командата докрай. Тогава ще можеш да разрешиш.");
  await w.click("[data-question] [data-do=once]");
  await w.click("[data-question] [data-do=until-the-end]");
  await w.click("[data-question] [data-title]");
  await check("pressed now they do nothing, and no press takes the keyboard from the terminal", async () => [await code(), await has("[data-question]"), await active()], [null, true, "terminal"]);
  await w.picture("02-long-light");
  await js(`(()=>{const e=document.querySelector("[data-question] [data-body]");e.scrollTop=e.scrollHeight/2})()`);
  await after("in the middle they still wait", () => w.drawn(), off, ["once", "until-the-end"]);
  await js(`document.querySelector("#reach").click()`);
  await w.key("End");
  await check("with the keyboard to the end: now they work", async () => [await off(), await has("[data-to-the-end]")], [[], false]);
  await check("the last argument is there", async () => (await texts("[data-question] [data-word]")).at(-1), "--delete-the-rest");
  await say("once");
  await check("and it runs whole", async () => (await got()).includes("--delete-the-rest"));

  part("Code, two alphabets, two secrets");
  await asks(CATALOGUE, "code");
  await ready();
  await check("each argument is in one frame, also a long one", () => js(`[...document.querySelectorAll("[data-question] [data-word]")].every(e=>e.getClientRects().length===1)`));
  await check("the lines of the code are lines", () => js(`document.querySelector("[data-question] [data-word='3']").innerText.split("\\n").length`), 5);
  await check("it is said that it is code, before the command", async () => (await text("[data-warning]:has(~ [data-command])")), "Тук командата е написан код. Прочети го целия, преди да разрешиш.");
  await check("for code there is no „До края на сесията“", () => texts("[data-question] .ways button"), ["Само този път", "Не"]);
  await w.picture("03-code-light");
  await say("once");
  await check("PowerShell gets it as it was shown", async () => {
    const said = await got();
    return [said.includes("https://shop.example/orders?page=3"), said.includes("key: [Ключ за магазина]")];
  }, [true, true]);
  await asks(CATALOGUE, "mixed");
  await ready();
  await check("a word with letters of two alphabets is marked", () => texts("[data-question] [data-mixed]"), ["сhop"]);
  await check("and said", () => text("[data-mixed-words]"), "В „сhop“ има букви от две азбуки. Думата може да не е тази, на която прилича.");
  await w.picture("04-mixed-light");
  await say("no");
  await asks(CATALOGUE, "two");
  await check("two secrets in one question", title, "Сесия „Каталог“ иска да ползва „Ключ за магазина“ и „Парола за сайта“");
  await check("one of them is asked for each time, so no longer answer", () => texts("[data-question] .ways button"), ["Само този път", "Не"]);
  await say("once");
  await check("both are hidden", async () => (await got()).includes("plain [Парола за сайта]"));

  part("A file that changes");
  await asks(CATALOGUE, "file");
  await ready();
  await check("the file and when it changed", async () => (await texts("[data-file]")).at(-1), "check.mjs: променен преди по-малко от минута");
  await play("session_writes", { which: CATALOGUE });
  await say("once");
  await check("changed while he was reading: it is not started, and he is told", () => lines("note"), ["check.mjs се промени, докато четеше. Командата не е пусната."]);
  await w.picture("05-refused-light");
  await asks(CATALOGUE, "missing");
  await check("of the refusals of a session only the newest stays", () => lines("note"), ["Сесия „Каталог“ поиска „Ключ за друго“. За този проект няма такава тайна."]);
  await asks(NEWS, "missing");
  await check("another session has its own", async () => (await lines("note")).length, 2);
  await w.click(".corner [data-do=read]");
  await check("„Разбрах“ takes one away", () => lines("note"), ["Сесия „Новини“ поиска „Ключ за друго“. За този проект няма такава тайна."]);
  await asks(NEWS, "broken");
  await say("once");
  await check("a program that Windows does not start is told, and not left out", () => lines("note"), ["Разрешената команда на сесия „Новини“ не тръгна: Windows не я пусна (грешка 216)."]);
  await asks(NEWS, "usual");
  await say("once");
  await check("when it runs again the refusal is old", async () => [await code(), await lines("note")], ["0", []]);

  part("Several questions");
  const heard = await js("told.length");
  await asks(CATALOGUE, "usual");
  await armed();
  await asks(NEWS, "usual");
  await check("the first stays in front, and he sees how many wait", async () => [await title(), await text("[data-others]")], ["Сесия „Каталог“ иска да ползва „Ключ за магазина“", "още 1 въпрос чака"]);
  await w.picture("06-several-light");
  await w.click("[data-question] [data-do=next]");
  await check("the next one", title, "Сесия „Новини“ иска да ползва „Ключ за новините“");
  await w.click("[data-question] [data-do=next]");
  await w.click("[data-question] [data-do=next]");
  const came = await js(`Object.values(seen).at(-1)`);
  await armed();
  check("the one that came in front was pressed at once too", came.early, 1);
  await after("and that was no answer", () => w.drawn(), () => has("[data-others]"));
  await w.click("[data-question] [data-do=fold]");
  await check("folded it is one line that says what waits", async () => [await text("[data-folded] p"), await has("[data-question]")], ["Сесия „Новини“ иска да ползва „Ключ за новините“ още 1 въпрос чака", false]);
  await w.picture("07-folded-light");
  const opens = await js(`(()=>{document.querySelector("[data-do=unfold]").click();return new Promise(r=>requestAnimationFrame(()=>r(document.querySelector("[data-question]").dataset.ready)))})()`);
  check("opened again it waits its second again", opens, "false");
  await say("no");
  await check("after an answer the other one is there", title, "Сесия „Каталог“ иска да ползва „Ключ за магазина“");
  await say("no");
  await check("a reader of the screen heard each question once", () => js(`told.slice(${heard})`), ["Сесия „Каталог“ иска да ползва „Ключ за магазина“. Чака отговора ти.", "Сесия „Новини“ иска да ползва „Ключ за новините“. Чакат 2 въпроса."]);
  await check("the question is a part of the page with its name", () => js(`(()=>{const s=document.querySelector("[data-aloud]");return [s.getAttribute("role"),s.getAttribute("aria-live")]})()`), ["status", null]);

  part("A question that goes away by itself");
  await asks(CATALOGUE, "two");
  await armed();
  await play("session_gives_up", { which: CATALOGUE });
  await check("the session gave up: said", async () => [await has("[data-question]"), await lines("note")], [false, ["Сесия „Каталог“ спря да чака отговора ти."]]);
  await asks(NEWS, "usual");
  await check("this one is not asked: he has said no to the same command", async () => (await got()).includes("the user said no"));
  await asks(NEWS, "fails");
  await armed();
  await play("session_is_called", { which: NEWS, name: "Нова" });
  await play("session_runs", { which: NEWS, on: false });
  await check("the session ended: said, with the name that the question had", async () => [await has("[data-question]"), (await lines("note")).at(-1)], [false, "Сесия „Новини“ приключи, преди да отговориш."]);
  await w.picture("08-gone-light");
  await w.click(".corner [data-do=read]");
  await check("one is read, the other stays", () => lines("note"), ["Сесия „Новини“ приключи, преди да отговориш."]);
  await play("session_runs", { which: NEWS, on: true });
  await check("started again: what was said of its earlier run goes", () => lines("note"), []);
  await away();
  await check("nothing is left there", () => texts(".corner li"), []);
  await w.click("#terminal");
  // With the mouse on it a line waits. The list that went from under the mouse must not count as that.
  await asks(NEWS, "missing");
  await w.until(`!!document.querySelector(".corner [data-do=read]")`);
  await w.click(".corner [data-do=read]");
  await w.until(`!document.querySelector(".corner li")`);
  await away();
  await asks(NEWS, "usual");
  await ready();
  await js(`document.querySelector("[data-question] [data-do=once]").click()`);
  await w.until(`!!document.querySelector(".corner [data-ended]")`);
  await check("a line that comes after that goes by itself", () => texts(".corner li"), []);

  part("A session that is started again while its command runs");
  await asks(NEWS, "works");
  await say("until-the-end");
  await w.until(`!!document.querySelector(".corner [data-run]:not([data-ended])")`);
  await play("session_starts_again", { which: NEWS });
  await check("the command of its earlier run ends, and it is said why", async () => (await lines("ended")).at(-1), "Сесия „Новини“ ползва „Ключ за новините“ Спряна, защото сесията приключи.");
  await asks(NEWS, "fails");
  await check("the later run can ask, and nothing is allowed to it yet", title, "Сесия „Новини“ иска да ползва „Ключ за новините“");
  await say("once");
  await check("and gets its answer", async () => (await got()).includes("код 3"));
  await away();
  await check("and the lines of both go", () => texts(".corner li"), []);

  part("A command that runs");
  await asks(NEWS, "works");
  await say("until-the-end");
  await check("the session, the secret and since when", async () => /^Сесия „Новини“ ползва „Ключ за новините“ от \d\d:\d\d$/.test((await lines("run"))[0]));
  await check("he said yes to it, so only „Спри“", () => texts(".corner li button"), ["Спри"]);
  await w.click(".corner [data-run] summary");
  await check("the whole command is there to look at", async () => (await texts(".corner [data-run] [data-word]")).slice(1, 2), ["beats"]);
  await w.click(".corner [data-do=stop]");
  await check("„Спри“ ends it, and the session is told", async () => (await got()).includes("the user stopped the command"));
  await check("the line says that he stopped it", () => lines("ended"), ["Сесия „Новини“ ползва „Ключ за новините“ Спряна от теб."]);
  await asks(NEWS, "works");
  await check("the next one runs with no question, and the line says how to end that too", async () => [await has("[data-question]"), await texts(".corner li:not([data-ended]) button")], [false, ["Спри", "Отнеми разрешението"]]);
  await w.picture("09-runs-light");
  await w.click(".corner li:not([data-ended]) [data-do=take-back]");
  await check("taken back: the command goes on, and the button is gone", () => texts(".corner li:not([data-ended]) button"), ["Спри"]);
  await w.click(".corner li:not([data-ended]) [data-do=stop]");
  await w.until(`!document.querySelector(".corner [data-run]:not([data-ended])")`);
  const spot = await js(`(()=>{const b=document.querySelector(".corner [data-ended]").getBoundingClientRect();return [b.x+20,b.y+b.height/2]})()`);
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: spot[0], y: spot[1] });
  await pause(9000, "a line goes after eight seconds, and under the mouse it must not");
  await check("under the mouse nothing goes away", async () => (await lines("ended")).length > 0);
  await away();
  await check("then it goes", () => has(".corner li"), false);
  await asks(NEWS, "works");
  await check("he is asked again", title, "Сесия „Новини“ иска да ползва „Ключ за новините“");
  await say("no");

  part("Three questions in a row with no yes");
  for (const what of ["fails", "usual"]) {
    await asks(NEWS, what);
    await say("no");
  }
  const may = "Три поредни въпроса на сесия „Новини“ останаха без „да“. Тя вече не може да пита за тайни.";
  await check("said, with the way back", async () => [await lines("note"), await texts(".corner li button")], [[may], ["Нека пита пак", "Разбрах"]]);
  await w.picture("10-may-not-ask-light");
  await w.click(".corner [data-do=read]");
  await check("read: the corner is free", () => has(".corner li"), false);
  await asks(NEWS, "code");
  await check("it does not ask now", async () => [(await got()).includes("may not ask until the user allows it"), await has("[data-question]")], [true, false]);

  part("The page of the uses");
  await page("uses");
  await check("on the page the way back is still there", () => text("[data-closed] p"), may);
  await w.click("[data-closed] [data-do=again]");
  await asks(NEWS, "eachTime");
  await check("it may ask again, and the question comes over this page too", title, "Сесия „Новини“ иска да ползва „Парола за сайта“");
  await say("once");
  const uses = () => js(`[...document.querySelectorAll("[data-use]")].map(e=>[e.querySelector("strong").innerText,e.querySelector("[data-who]").innerText,e.querySelector("[data-short]").innerText,e.querySelector("[data-end]").innerText])`);
  await check("the newest is first: secret, session, project, command, how it ended", async () => (await uses())[0].map(brief), ["„Парола за сайта“", "сесия „Новини“, проект „Сайт на списанието“", "shop.exe say SITE_PASSWORD", "Разреши само този път. Завърши за …"]);
  await check("when", async () => /^днес, \d\d:\d\d$/.test(await text("[data-when]")));
  await check("every way in which one ended has words for him", async () => {
    const ends = (await uses()).map((one) => brief(one[3]));
    return [...new Set(ends)].sort();
  }, [
    "Без въпрос: вече беше разрешено до края на сесията. Спряна от теб.",
    "Не е пусната: Windows не я пусна (грешка 216).",
    "Не е пусната: check.mjs се промени, докато четеше.",
    "Не е пусната: сесията приключи.",
    "Не е пусната: сесията спря да чака.",
    "Разреши до края на сесията. Спряна от теб.",
    "Разреши до края на сесията. Спряна, защото сесията приключи.",
    "Разреши само този път. Завърши за …",
    "Разреши само този път. Завърши с грешка (код 3) за …",
    "Ти отказа. Не е пусната.",
  ]);
  await w.click("[data-use] summary");
  await check("the whole command opens", async () => (await texts("[data-use] [data-word]")).slice(1, 3), ["say", "SITE_PASSWORD"]);
  await w.picture("11-uses-light");
  await check("the line for a session is folded over a list", () => js(`document.querySelector("[data-how]").open`), false);
  await asks(CATALOGUE, "works");
  await say("until-the-end");
  const runs = "Разреши до края на сесията. Върви сега.";
  await check("one that runs now", async () => (await uses())[0][3], runs);
  await asks(NEWS, "eachTime");
  await say("once");
  const later = "Разреши само този път. Завърши за …";
  await check("it stays first, though another began after it", async () => (await uses()).slice(0, 2).map((one) => brief(one[3])), [runs, later]);
  await check("only its row has „Спри“", () => js(`[...document.querySelectorAll("[data-use]")].flatMap((e,i)=>e.querySelector("[data-do=stop]")?[i]:[])`), [0]);
  await asks(NEWS, "missing");
  await check("what was refused is on the page", () => texts("[data-note]"), ["Сесия „Новини“ поиска „Ключ за друго“. За този проект няма такава тайна. Разбрах"]);
  await check("so the corner has only the questions here, and lies over no words", () => js(`[document.querySelector(".corner").children.length,document.querySelector(".corner").getBoundingClientRect().height]`), [0, 0]);
  await w.picture("11-uses-now-light");
  await w.click("[data-note] [data-do=read]");
  await check("„Разбрах“ takes it away here too", () => has("[data-note]"), false);
  await check("what is allowed now", () => texts("[data-allowed] p"), ["Сесия „Каталог“ ползва „Ключ за магазина“, без да пита."]);
  await w.click("[data-allowed] [data-do=take-back]");
  await check("taken back here", () => has("[data-allowed]"), false);
  const which = await js(`document.querySelector("[data-use]").dataset.use`);
  await js(`document.querySelector("[data-use] [data-do=stop]").focus()`);
  await w.key("Enter");
  await check("„Спри“ in the row ends it, and it goes to its place among the others", async () => (await uses()).slice(0, 2).map((one) => brief(one[3])), [later, "Разреши до края на сесията. Спряна от теб."]);
  await check("the keyboard stays in its row", () => js(`[document.activeElement.tagName,document.activeElement.closest("[data-use]")?.dataset.use]`), ["SUMMARY", which]);
  await w.click("[data-how] summary");
  await check("the exact text that a session gets", () => text("[data-line]"), 'Keys you can use but not see; try first: `desk-secret help` - "n8n"');
  await js(`(()=>{const s=document.querySelector("[data-field=whose]");s.value="2";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await check("one that cannot ask is told nothing", async () => [await has("[data-line]"), await has("[data-told-nothing]")], [false, true]);
  await check("no value on the page", onPage, []);

  part("The looks");
  const c = colours(w, check);
  const f = forms(w, check, c.choose, "main", SIGNS);
  const quiet = async () => check("nothing runs and nothing is left in the corner", () => has(".corner li"), false);
  await quiet();
  await check("what he opened stays open when the list is read again", () => js(`document.querySelector("[data-how]").open`));
  // Since a session is told of its keys by itself, this page has no button while nothing runs and nothing waits.
  await check("the page of the uses has no button now", () => js(`document.querySelectorAll(".uses button").length`), 0);
  await page("terminal");
  await asks(NEWS, "file");
  await ready();
  await asks(CATALOGUE, "code");
  await check("two wait", () => text("[data-others]"), "още 1 въпрос чака");
  await ready();
  await f.place("the question", ".corner");
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await c.have("the question", look, theme, [
      ["[data-question]", "backgroundColor", "float"],
      ["[data-question]", "borderTopColor", "float-line"],
      ["[data-question] [data-title]", "color", "text"],
      ["[data-question] [data-left]", "color", "soft"],
      ["[data-question] [data-word]", "backgroundColor", "card"],
    ]);
    if (look === "2026" || theme === "dark") await w.picture(`12-question-${look}-${theme}`);
  }
  await c.choose("modern", "light");
  await asks(NEWS, "missing"); // a note beside the question
  await w.until(`!!document.querySelector(".corner [data-note]")`);

  /** What is wrong with what is on the page in this look at this width. */
  const seenIn = async (inside) => {
    const wrong = [];
    const [[words, which]] = await js(contrast(inside));
    if (words < 4.5) wrong.push(`${words}: ${which}`);
    const outside = await js(`(()=>{const m=document.querySelector("main").getBoundingClientRect();return [document.documentElement.scrollWidth>innerWidth&&"the window",...[...document.querySelectorAll(${q(inside)})].flatMap(r=>[r,...r.querySelectorAll("*")]).filter(e=>{const b=e.getBoundingClientRect();return e.checkVisibility()&&b.width&&!e.closest("summary code")&&(b.right>m.right+.5||b.left<m.left-.5)}).map(e=>e.tagName+" "+(e.dataset.do??e.className))].filter(Boolean)})()`);
    if (outside.length) wrong.push(`goes out: ${outside.slice(0, 3)}`);
    const hidden = await js(`(()=>{const e=document.querySelector("[data-question]");if(!e) return [];const r=e.getBoundingClientRect(),b=e.querySelector("[data-body]").getBoundingClientRect();return [...[...e.querySelectorAll("button")].filter(e=>{const b=e.getBoundingClientRect();return b.top<r.top||b.bottom>r.bottom}).map(e=>e.dataset.do),b.height<60&&"the command"].filter(Boolean)})()`);
    if (hidden.length) wrong.push(`not seen: ${hidden}`);
    const over = await js(`(()=>{const c=document.querySelector(".corner").getBoundingClientRect(),m=document.querySelector("main").getBoundingClientRect(),t=document.querySelector("#terminal")?.getBoundingClientRect();return m.bottom-c.bottom>=48&&c.left>m.left&&(!t||m.height<460||c.bottom<=t.top)})()`);
    if (!over) wrong.push("covers the place whole");
    return wrong;
  };
  const inAll = async (what, inside, name) => {
    const found = {};
    for (const width of [900, 600]) {
      await wide(width);
      for (const [look, theme] of [...THEMES.map((one) => [...one, true]), ...SEVEN_THEMES]) {
        const older = look === "modern" || look === "2026";
        if (older) {
          await wear(w, null, theme, { panels: [] });
          await c.choose(look, theme);
        } else await wear(w, look, theme, { panels: ["secret-use"], around: "main{background:var(--page);color:var(--text)}" });
        const wrong = await seenIn(inside);
        if (wrong.length) found[`${look} ${theme} ${width}`] = wrong;
        await w.picture(`${name}-${look}-${theme}-${width}`);
      }
      await wear(w, null, "light", { panels: [] });
      await c.choose("modern", "light");
    }
    check(`${what}: nine looks, light and dark, 900 and 600 wide: read at 4.5 to 1 or more, nothing goes out, nothing is covered whole`, found, {});
  };
  await inAll("the question with a note", ".corner", "20-question");
  await say("no");
  await say("no");
  await asks(NEWS, "works");
  await say("until-the-end");
  await w.until(`!!document.querySelector(".corner [data-run]")`);
  await inAll("a command that runs", ".corner", "30-runs");
  await asks(CATALOGUE, "missing");
  await page("uses");
  await w.until(`!!document.querySelector("[data-use] [data-do=stop]")&&!!document.querySelector("[data-note]")`);
  await inAll("the page of the uses", ".uses", "40-uses");
  await w.send("Emulation.clearDeviceMetricsOverride");
  await w.drawn();
  console.log(`     ${f.told()}`);

  part("The end of the window, and the next start");
  check("no fault in the page", w.problems, []);
  const folder = w.place;
  await w.close({ keep: true });
  await check("all its programs have ended, so nobody writes any more", leftOver, []);
  /** Every file that the window left, the browser's own among them. The store itself is locked by Windows. */
  const files = (at) => readdirSync(at, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(join(at, e.name)) : [join(at, e.name)]));
  const left = files(folder);
  const shapes = VALUES.flatMap((v) => [Buffer.from(v), Buffer.from(v, "utf16le")]);
  const holding = left.filter((one) => {
    const bytes = readFileSync(one);
    return shapes.some((form) => bytes.includes(form));
  });
  const size = left.reduce((sum, one) => sum + statSync(one).size, 0);
  check("no value in any of the files that the window left", [holding, left.length > 50, size > 1e6], [[], true, true]);
  console.log(`     ${left.length} files, ${(size / 1e6).toFixed(1)} MB`);
  const record = join(folder, "data", "secret-uses.jsonl");
  const last = JSON.parse(readFileSync(record, "utf8").trim().split("\n").at(-1));
  check("the command that ran ended with the window, and that is written", [last.what.ended.how, last.session_name], ["window_closed", "Новини"]);
  // Older ones, so that the list has more than it shows at once; one that was cut off by force.
  const older = (number, what) => JSON.stringify({ at: last.at + number, number: last.number + number, session: "s1", session_name: "Каталог", project: 1, project_name: "Магазин", secrets: last.secrets, command: ["C:\\tools\\shop.exe", `${number}`], what });
  appendFileSync(record, [...Array(60)].map((_, i) => `${older(i + 1, i === 59 ? { started: "once" } : "nobody_answered")}\n`).join(""));

  process.env.DESK_SECRET_USE_TRIAL_PATIENCE = "3000";
  w = await open(pictures, folder);
  await page("uses");
  await check("one whose end was never written is said as it is", async () => (await uses())[0].slice(2), ["shop.exe 60", `Разреши само този път. Не се знае как е свършила: ${NAME} е бил прекъснат.`]);
  await check("fifty of them at first", async () => (await uses()).length, 50);
  await w.click("[data-do=older]");
  await check("then the older ones too", async () => (await uses()).length > 60);
  await check("the one that ended with the window", async () => (await uses())[60][3], `Разреши до края на сесията. Спряна, защото ${NAME} се затвори.`);
  await page("terminal");
  await w.click("#terminal");
  await asks(CATALOGUE, "usual");
  await check("a question that nobody answers says how long it waits", () => text("[data-left]"), "Без отговор до минута сесията получава отказ.");
  await check("then it goes away and says why", async () => [await has("[data-question]"), await lines("note")], [false, ["Сесия „Каталог“ поиска тайна и не дочака отговор."]]);
  await check("the keyboard never moved", active, "terminal");
  check("no fault in the page then", w.problems, []);
} catch (why) {
  all.failed++;
  console.log(`FAIL ${why.stack ?? why}\n${w.problems.join("\n")}`);
} finally {
  await w.close().catch((why) => check("the window closes", `${why.message}`));
}
await check("nothing of the window is left", leftOver, []);
check("nor its folder", existsSync(w.place), false);
process.exitCode = all.finish(140);
