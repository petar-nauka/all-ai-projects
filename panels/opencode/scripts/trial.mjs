// Opens the built trial window and works in it: `npm run trial`. The window and the relay are real;
// OpenCode is played by `desk-opencode-play`, and the model by a service of the window itself.
// With a folder as an argument the pictures of the window are kept there.
import { mkdirSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { family, left, open, sleep } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
if (pictures) mkdirSync(pictures, { recursive: true });
const q = JSON.stringify;
const KEY = "sk-made-up-KEY-444";
const count = { all: 0, failed: 0 };
function check(what, seen, expected = true) {
  count.all++;
  const ok = q(seen) === q(expected);
  if (!ok) count.failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${q(expected)}\n     seen     ${q(seen)}`}`);
}

let w;
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()??null`);
const all = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
const reads = (words) => w.until(`document.querySelector(".list")?.innerText.includes(${q(words)})`);
const state = (words) => w.until(`document.querySelector("[data-is=state]")?.innerText===${q(words)}`);
const value = () => w.js(`document.querySelector(".write textarea").value`);
async function press(name) {
  await w.until(`document.querySelector("[data-do=${name}]")?.disabled===false`);
  await w.click(`[data-do=${name}]`);
}
async function say(line) {
  await w.click(".write textarea");
  await w.type(line);
  await w.key("Enter", "Enter", 13);
}
async function named(name) {
  await w.js(`(()=>{const s=document.querySelector("#name");s.value=${q(name)};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await sleep(300);
}
const played = () => family(w.pid).filter((p) => p.name === "desk-opencode-play.exe").length;
const cost = () => w.js(`+(document.querySelector("[data-is=cost]")?.dataset.cost??-1)`);
const ONE = 12_000 * 150 + 900 * 500;

try {
  w = await open(pictures);

  console.log("Nothing starts by itself");
  await w.until(`[...document.querySelectorAll(".panel button")].some(b=>b.innerText.includes("плаща се"))`);
  await sleep(1500);
  check("no OpenCode is there before a press", played(), 0);
  check("the button says that it is paid", (await all(".panel button")).filter((one) => one.includes("плаща се")).length > 0);
  check("who will answer is said before the start", await text("[data-is=model]"), "Отговаря: glm-5.3-flash, през Ollama");
  await w.picture("01-before");
  await w.js(`[...document.querySelectorAll(".panel button")].find(b=>b.innerText.includes("плаща се")).id="begin"`);
  await w.click("#begin");
  await state("Готов");
  check("one OpenCode", played(), 1);
  check("what a helper can spend is said before the first message", (await text("[data-is=first]"))?.includes("Помощник, който си разрешил, може да работи и да харчи и след края на отговора."));
  check("nothing is spent", [await cost(), await text("[data-is=cost]")], [0, "Още нищо не е похарчено в този разговор."]);
  await w.picture("02-ready");

  console.log("A command");
  await say("команда");
  await appears("[data-request]");
  await state("Чака теб");
  check("what a no does is said, and only so", [(await text("[data-is=about-request]")), await w.js(`[...document.querySelectorAll("[data-request] .soft")].filter(e=>e.offsetParent&&e.innerText.includes("продължава")).length`)], ["„До края на сесията“ е за точно тези думи. Какво прави самият скрипт зад тях, не се проверява. След „Откажи“ OpenCode спира целия ход.", 0]);
  check("the title of the button too", await w.js(`document.querySelector("[data-do=decline]").title`), "Отказва, и OpenCode спира хода");
  await w.picture("03-command");
  await press("accept");
  await reads("В папката има два файла");
  await state("Готов");
  check("the cost is that of the questions", [await cost(), await text("[data-is=cost]")], [2 * ONE, "Дотук около 0,0045 $, по цени от 31.12"]);
  await say("команда");
  await press("decline");
  await reads("OpenCode спира хода след „Откажи“");

  console.log("A change, and one outside");
  await say("промяна");
  await appears("[data-request]");
  await w.picture("04-change");
  await press("accept");
  await reads("Готово, заглавието е ново.");
  await say("навън");
  await appears("[data-is=outside]");
  await w.picture("05-outside");
  await press("decline");
  await state("Готов");

  console.log("Until the end of the session");
  await say("команда");
  await appears("[data-request]");
  await w.picture("05b-until-the-end");
  await press("accept-session");
  await appears("[data-is=until-end]");
  check("it stands over the conversation", await text("[data-is=until-end] summary"), "Разрешено до края на сесията: 1");
  await state("Готов");
  const asked = (await all("[data-request]")).length;
  await say("команда");
  await state("Готов");
  check("the same words ask no more", (await all("[data-request]")).length, asked);
  await w.js(`document.querySelector("[data-is=until-end]").open = true`);
  await press("take-back");
  await goes("[data-is=until-end]");
  await say("команда");
  await appears("[data-request]");
  await press("decline");

  console.log("A script and a search");
  await say("скрипт");
  await appears("[data-request]");
  check("in a script a no ends one step", await w.js(`document.querySelector("[data-do=decline]").title`), "Отказва само тази стъпка на скрипта");
  await w.picture("06-script");
  await press("decline");
  await sleep(300);
  await press("accept");
  await reads("Разрешени стъпки: 1.");
  await say("търси");
  await appears("[data-request]");
  check("a search says what it looks for", (await text("[data-request] h3")).startsWith("OpenCode иска да търси „семена“ в текста на файловете"), true);
  await press("accept");
  await reads("Думата е в план.md");

  console.log("A helper goes on after the answer");
  await say("помощник");
  await press("accept");
  await appears("[data-is=rest]");
  await state("Още работи");
  const during = await cost();
  check("it is said that it works and can cost", await text("[data-is=rest] p"), "Отговорът свърши, но още работи: 1 помощник. Това може да се плаща.");
  await w.picture("07-after-the-answer");
  await reads("Помощникът свърши");
  await goes("[data-is=rest]");
  check("the cost grew after the answer", (await cost()) > during);
  check("the helper says what it did", (await text("[data-is=helper]")).startsWith("Помощник „Провери връзките“: свърши"));
  await say("помощник");
  await press("accept");
  await appears("[data-is=rest]");
  await press("stop-rest");
  await reads("Спря останалото след отговора.");
  await state("Спрян, готов за съобщение");
  check("no OpenCode is left", played(), 0);
  const stopped = await cost();
  await sleep(4000);
  check("and nothing more is spent", await cost(), stopped);
  await w.picture("08-stopped");

  console.log("The next message starts it again and is kept");
  await say("здравей отново");
  await appears("[data-is=wakes]");
  await state("Пуска се пак…");
  check("the message stands there, and the line is free", [(await all(".list .person")).at(-1), await value()], ["здравей отново изпраща се…", ""]);
  await w.click(".write textarea");
  await w.type("докато чакам");
  await w.picture("09-wakes");
  await reads("Получих: „здравей отново“");
  check("what was typed meanwhile is still in the line", await value(), "докато чакам");
  await w.js(`(()=>{const t=document.querySelector(".write textarea");t.select()})()`);
  await w.key("Delete", "Delete", 46);

  console.log("A stop in the middle, and in the middle of the new start");
  await say("дълго");
  await reads("Ред 3 от");
  check("in a turn the line says why nothing is sent", (await w.js(`document.querySelector(".write textarea").placeholder`)).startsWith("OpenCode не приема съобщение, докато върви ход."));
  await w.picture("10-long");
  await press("stop");
  await state("Спрян, готов за съобщение");
  await say("едно важно");
  await appears("[data-is=wakes]");
  await press("stop");
  await goes("[data-is=wakes]");
  check("what did not leave is in the line again", await value(), "едно важно");
  await w.picture("11-back");
  await w.js(`(()=>{const t=document.querySelector(".write textarea");t.select()})()`);
  await w.key("Delete", "Delete", 46);

  console.log("A command that stays");
  await say("остава");
  await appears("[data-is=background]");
  await press("accept");
  await appears("[data-is=rest]");
  check("it is named", (await text("[data-is=rest] p")).includes("1 команда"));
  await press("stop-rest");
  await goes("[data-is=rest]");

  console.log("What the service refuses, and what it does not count");
  await say("отказ 402");
  await appears("[data-problem=refused]");
  check("the credit", await text("[data-problem=refused]"), "Ollama отказа заради плащането: най-често кредитът е свършил.");
  await w.picture("12-credit");
  await say("без брой");
  await w.until(`+document.querySelector("[data-is=cost]").dataset.unknown>0`);
  check("and what is known is then the least", (await text("[data-is=cost]")).startsWith("Дотук поне "));
  check("an unknown cost is said with its most", /За 1 въпрос не е известно: най-много още 0,0\d+ \$/.test(await text("[data-is=cost]")), true);
  await w.picture("13-unknown");
  await state("Готов");

  console.log("It ends by itself");
  await say("падни");
  await appears("[data-problem=ended]");
  check("its last words", (await text("[data-problem=ended]")).includes("последни думи"));
  await w.picture("14-ended");
  await press("go-on");
  await state("Готов");
  await say("още");
  await reads("Получих: „още“");

  console.log("A conversation that nobody sees");
  await say("друг");
  await appears("[data-problem=strayed]");
  check("it is said, and that it can go on", (await text("[data-problem=strayed]")).includes("„Продължи“"));
  await w.picture("14-strayed");
  await press("go-on");
  await state("Готов");
  await say("пак");
  await reads("Получих: „пак“");

  console.log("Details, narrow and low");
  await press("details");
  await w.picture("15-details");
  check("the price is there", (await text("[data-is=price]")).startsWith("Цена на Ollama от 31.12: 0,15 $"));
  await press("details");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 480, height: 420, deviceScaleFactor: 1, mobile: false });
  await say("команда");
  await appears("[data-request]");
  await sleep(300);
  await w.picture("16-small");
  check("the buttons of the request are in sight", await w.js(`(()=>{const b=document.querySelector("[data-do=accept]").getBoundingClientRect();return b.top>=0&&b.bottom<=innerHeight})()`));
  await press("cancel");
  await w.send("Emulation.clearDeviceMetricsOverride");

  console.log("Why there is none");
  for (const [name, problem, words] of [["version", "version", "На компютъра е OpenCode 2.7.0."], ["nokey", "key", "Няма ключ за Ollama"]]) {
    await named(name);
    await w.until(`[...document.querySelectorAll(".panel button")].some(b=>b.innerText.includes("Пусни"))`);
    await w.js(`[...document.querySelectorAll(".panel button")].find(b=>b.innerText.includes("Пусни")).id="begin-${name}"`);
    await w.click(`#begin-${name}`);
    await appears(`[data-problem=${problem}]`);
    check(name, (await text(`[data-problem=${problem}]`)).startsWith(words));
    await w.picture(`17-${name}`);
  }
  await named("missing");
  await sleep(500);
  await w.picture("17-missing");
  check("without OpenCode it is said", await text("[data-is=state]"), "OpenCode не е намерен");
  await named("play");

  console.log("In English");
  await w.js(`globalThis.deskLanguage=()=>"en"`);
  await named("version");
  await named("play");
  await w.picture("18-english");

  console.log("Closed and opened again");
  const before = await cost();
  const processes = family(w.pid);
  const place = w.place;
  const problems = [...w.problems];
  await w.close(false, true);
  check("nothing is left running", (await left(processes)).map((p) => p.name), []);
  check("the settings of OpenCode are gone", readdirSync(join(place, "opencode", "settings")), []);
  const files = readdirSync(place, { recursive: true }).map((name) => join(place, name)).filter((file) => !file.includes("webview") && statSync(file).isFile());
  check("the key is in no file", files.filter((file) => readFileSync(file).includes(KEY)), []);
  w = await open(pictures, place);
  await state("Отпреди затварянето");
  check("what was said is there, and no OpenCode", [await has(".list .person"), played()], [true, 0]);
  await w.picture("19-again");
  await w.js(`[...document.querySelectorAll(".panel button")].find(b=>b.innerText.includes("Продължи")).id="go"`);
  await w.click("#go");
  await state("Готов");
  check("the cost goes on from where it was", await cost(), before);
  check("no fault on the page", [...problems, ...w.problems], []);
} catch (e) {
  count.failed++;
  console.log(`BROKE OFF: ${e.stack}`);
  await w?.picture("99-broke-off");
} finally {
  await w?.close().catch((e) => console.log(`not closed: ${e}`));
}
console.log(`${count.all} checks, ${count.failed} failed`);
process.exit(count.failed ? 1 : 0);
