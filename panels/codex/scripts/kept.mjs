// A conversation that is shown again after the window was closed: `npm run trial:kept`. With a
// folder as an argument the pictures of the window are kept there. Codex is played by the
// stand-in. The clipboard of Windows is not touched and no browser is opened.
import { existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { family, left, open, sleep } from "./window.mjs";
import { NAME } from "../../../words/both.ts";

const pictures = process.argv[2] && resolve(process.argv[2]);
let failed = 0;
let checks = 0;
function check(what, seen, expected = true) {
  checks++;
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

let w;
const q = JSON.stringify;
const DOT = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const all = (selector, what = `textContent.replace(/\\s+/g," ").trim()`) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.${what})`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const says = (words) => w.until(`document.querySelector(".list").textContent.includes(${q(words)})`);
const line = () => w.js(`document.querySelector(".write textarea").value`);
const enter = () => w.key("Enter", "Enter", 13);
const go = (n) => w.click(`[data-tab="${n}"] [data-do=front]`);
/** Goes from tab to tab in one breath: the page is drawn between, and nothing from outside can come. */
const flick = (tabs) =>
  w.js(`(async()=>{const seen=[];for(const n of ${q(tabs)}){document.querySelector('[data-tab="'+n+'"] [data-do=front]').click();for(let i=0;i<20;i++)await null;seen.push(+document.querySelector(".tab.front").dataset.tab)}return seen})()`);
const servers = () => family(w.pid).filter((p) => p.name === "desk-codex-stand-in.exe").length;
const size = (width, height) => w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
const seen = (selector) =>
  w.js(`(()=>{const e=document.querySelector(${q(selector)});if(!e)return false;const b=e.getBoundingClientRect();const o=document.elementFromPoint(b.x+b.width/2,b.y+b.height/2);return b.top>=0&&b.bottom<=innerHeight&&(e===o||e.contains(o))})()`);

let tab = 0;
async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await appears(".panel[data-ready=true]");
}
async function write(words) {
  await w.click(".write textarea");
  await w.insert(words);
}
async function say(words) {
  await write(words);
  await enter();
}
async function turn(words) {
  const before = await w.js(`document.querySelectorAll(".person").length`);
  await say(words);
  await w.until(`document.querySelectorAll(".person").length>${before}&&document.querySelector(".panel[data-turn=none]")`);
}
const paste = () =>
  w.js(`(()=>{const d=new DataTransfer();const b=Uint8Array.from(atob("${DOT}"),c=>c.charCodeAt(0));
    d.items.add(new File([b],"снимка.png",{type:"image/png"}));
    document.querySelector(".write textarea").dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}))})()`);

const kept = (n, end = "kept") => join(w.place, "kept", `codex-trial-${n}.${end}`);
const onDisk = (n, end) => (existsSync(kept(n, end)) ? readFileSync(kept(n, end), "utf8") : "");
/** The folders of the scenes, in the order of the tabs. */
const homes = () => {
  const place = join(w.place, "homes");
  return readdirSync(place).sort((a, b) => a - b).map((key) => readFileSync(join(place, key), "utf8"));
};
const asked = (n, method) =>
  readFileSync(join(homes()[n - 1], "record.jsonl"), "utf8").split("\n").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7))).filter((m) => m.method === method).map((m) => m.params);
async function reopen({ hard = false, between = () => {}, more = {} } = {}) {
  const these = family(w.pid);
  await w.close(hard, true);
  check(`the window is closed${hard ? " as in a crash" : ""}, and nothing of it runs`, await left(these), []);
  between();
  w = await open(pictures, w.place, { DESK_CODEX_TRIAL_FRESH: "", ...more });
  await size(1000, 820);
  await sleep(300);
}
const look = (theme) => w.js(`(()=>{const s=[...document.querySelectorAll(".look select")];const pick=(v)=>{const one=s.find((e)=>[...e.options].some((o)=>o.value===v));if(!one)return false;one.value=v;one.dispatchEvent(new Event("change",{bubbles:true}));return true};return pick("${theme}")})()`);
const LONG = Array.from({ length: 300 }, (_, n) => `стар ${n} ${"дума ".repeat(400)}`.trim());
/** As the bridge writes one that was too long, with the sum of the changed text; much of it is older. */
function cut() {
  const [first, ...rest] = onDisk(1).split("\n");
  const one = JSON.parse(rest.find((line) => line.includes('"наново"')));
  const old = LONG.map((text) => JSON.stringify({ ...one, text }));
  const body = [rest[0].replace('"cut":false', '"cut":true'), ...old, ...rest.slice(1)].join("\n");
  let sum = 0xcbf29ce484222325n;
  for (const byte of Buffer.from(body)) sum = BigInt.asUintN(64, (sum ^ BigInt(byte)) * 0x100000001b3n);
  writeFileSync(kept(1), `${first.replace(/ [0-9a-f]+$/, "")} ${sum.toString(16).padStart(16, "0")}\n${body}`);
}
const WHEN = /^↺ Разговор отпреди затварянето, запазен на \d\d\.\d\d\.\d{4} г\. в \d\d:\d\d ч\. Сега тук нищо не работи\.$/;

try {
  w = await open(pictures);
  await size(1000, 820);

  console.log("A conversation with a formatted answer, a picture and a request that waits");
  await begin("by-words");
  check("a new one starts at once, with no line about before", [servers(), await has("[data-is=earlier]")], [1, false]);
  await paste();
  await appears(".pictures li");
  await turn("small");
  await turn("Втори въпрос");
  await turn("formats");
  await say("ask-command");
  await appears("[data-do=accept]");
  await write("недописан ред");
  await sleep(1500);
  const page = () => w.js(`document.querySelector(".answer .page").innerHTML`);
  const before = { page: await page(), persons: await all(".person"), model: await text("[data-is=model]"), account: await text("[data-is=account]") };
  check("what waits is on the disk already", /"state":"waiting"/.test(onDisk(1)));
  check("and what is typed", onDisk(1, "line").includes("недописан ред"));

  // The second one is for another account, the third is not kept.
  await begin("echo");
  await turn("за другия акаунт");
  await w.click("#other");
  await w.click("#keep");
  await begin("echo");
  await turn("тайна дума");
  await w.click("#keep");
  await go(1);
  await reopen();

  console.log("Opened again");
  await go(1);
  await appears("[data-is=earlier]");
  check("nothing has started", servers(), 0);
  check("the line says what it is, and since when", WHEN.test(await text("[data-is=from]")), true);
  check("the head says it too", await text("[data-is=state]"), "Отпреди затварянето");
  check("the answer is formatted as it was", await page(), before.page);
  check("what was written is there, and where a picture stood", [await all(".person"), before.persons[0].includes("Картина: снимка.png")], [before.persons, true]);
  check("the model and the account are those it had", [await text("[data-is=model]"), await text("[data-is=account]")], [before.model, before.account]);
  check("the request is no longer in force", await all(".did[data-state]"), ["Искане за разрешение, вече не е в сила, остана без отговор: команда: Remove-Item -Recurse .\\стари-снимки"]);
  check("and has nothing to press", [await has("[data-do=accept]"), await has("[data-do=decline]"), await has("[data-request]")], [false, false, false]);
  check("the turn is interrupted", (await all(".list > p")).at(-1), `Ходът е прекъснат. ${NAME} беше затворен по средата му. Нищо не се изпраща повторно само.`);
  check("what was typed is in the line, and cannot be sent yet", [await line(), await w.js(`document.querySelector("[data-do=say]").disabled`)], ["недописан ред", true]);
  await enter();
  check("also not with Enter", [await line(), servers()], ["недописан ред", 0]);
  check("nothing is said of who approves now", await has("[data-is=rules]"), false);
  check("the two buttons are in sight", [await seen("[data-do=go-on]"), await seen("[data-do=fresh-now]"), await has("[data-do=start]")], [true, true, false]);
  await look("light");
  await sleep(200);
  await w.picture("1-kept-light");
  await look("dark");
  await sleep(200);
  await w.picture("2-kept-dark");
  await look("light");
  check("how the command ended is not known, and that is what stands there", (await all(".did"))[0], "Команда, започна, краят ѝ не се знае: Remove-Item -Recurse .\\стари-снимки");
  await size(900, 560);
  await sleep(200);
  check("the request that is no longer in force is in the picture", await seen(".did[data-state=gone]"));
  await w.picture("3-request-no-longer-in-force");
  await size(480, 420);
  await sleep(200);
  check("in the smallest window the buttons and the conversation are in sight", [await seen("[data-do=go-on]"), await seen("[data-do=fresh-now]"), await w.js(`document.querySelector(".list").clientHeight>=24`)], [true, true, true]);
  await size(1000, 820);
  await w.click("#own");
  check("a window with a line of its own says the same and has no „Пусни отново“", [await text("[data-own=state]"), await text("[data-own=model]"), await has("[data-own=start]"), await seen("[data-do=go-on]")], ["Отпреди затварянето", before.model, false, true]);
  await w.click("#own");
  const time = onDisk(1).split("\n")[0];
  await sleep(1200);

  console.log("„Продължи“, while the person reads");
  const at = () => w.js(`(()=>{const e=[...document.querySelectorAll(".person .text")].find(e=>e.textContent==="Втори въпрос");const l=document.querySelector(".list");return [Math.round(e.getBoundingClientRect().top),l.scrollHeight-l.scrollTop-l.clientHeight>=40]})()`);
  // Small enough for the question to stand at the top while there is something under it.
  await size(1000, 480);
  await sleep(200);
  await w.js(`(()=>{const l=document.querySelector(".list");const e=[...document.querySelectorAll(".person .text")].find(e=>e.textContent==="Втори въпрос");l.scrollTop+=e.getBoundingClientRect().top-l.getBoundingClientRect().top-30})()`);
  await sleep(200);
  const [read, up] = await at();
  check("something stands under what is read", up);
  await w.click("[data-do=go-on]");
  await appears(".panel[data-ready=true]");
  await sleep(300);
  const [now] = await at();
  check("what is read has not moved on the screen, though the line above it is gone", Math.abs(now - read) <= 2 || [read, now], true);
  await size(1000, 820);
  check("the server is one and returned to the same conversation", [servers(), asked(1, "thread/resume").map((p) => p.threadId), asked(1, "thread/start").length], [1, ["conversation-1"], 1]);
  check("the line of before the closing is gone", await has("[data-is=earlier]"), false);
  check("Codex gave the conversation back", [(await all(".person .text")).slice(0, 2), (await all(".list > p")).at(-1)], [["small", "Втори въпрос"], "Codex е пуснат отново и върна разговора. Той помни 3 хода от него."]);
  check("the request is answered by nobody", asked(1, "turn/start").length, 4);
  check("what was typed still waits", await line(), "недописан ред");
  await enter();
  await says("недописан ред");
  await appears(".panel[data-turn=none]");
  check("the next message goes to the same conversation", asked(1, "turn/start").at(-1).threadId, "conversation-1");
  await sleep(400);
  check("and is kept, with a time of its own", [onDisk(1).includes("недописан ред"), onDisk(1).split("\n")[0] !== time, onDisk(1, "line")], [true, true, ""]);

  console.log("Another account");
  await go(2);
  await appears("[data-is=other-account]");
  check("it is said before anything starts", [await text("[data-is=other-account]"), servers()], ["! Воден е с акаунта Codex Работа, а сега сесията е с Codex Лична. Codex пази разговорите на всеки акаунт отделно и може да не намери този.", 1]);
  await w.picture("4-another-account");
  await w.click("[data-do=go-on]");
  await appears("[data-problem=return]");
  check("Codex does not have it there: it is said, and it stays to be read", [await text("[data-problem=return] p"), await all(".person .text")], ["Този разговор не може да бъде продължен: Codex вече не го отваря. Запазеното остава тук само за четене.", ["за другия акаунт"]]);

  console.log("One that is not kept");
  await go(3);
  await appears("[data-is=earlier]");
  check("nothing of it is shown", [await all(".person"), await has("[data-is=from]")], [[], false]);
  check("nor on the disk", readdirSync(join(w.place, "kept")).filter((name) => name.includes("trial-3")), []);
  check("its words are in no kept file", readdirSync(join(w.place, "kept")).some((name) => readFileSync(join(w.place, "kept", name), "utf8").includes("тайна дума")), false);

  console.log("A sudden end");
  await go(1);
  await say("long");
  await says("3. Дъжд");
  await sleep(400);
  await reopen({ hard: true, between: () => rmSync(join(homes()[0], "conversation-1.json")) });
  await go(1);
  await appears("[data-is=from]");
  check("the message is there and its turn is interrupted", [(await all(".person .text")).at(-1), (await all(".list > p")).at(-1).startsWith("Ходът е прекъснат."), servers()], ["long", true, 0]);

  console.log("A conversation that Codex no longer knows");
  const persons = await all(".person .text");
  const file = onDisk(1);
  await w.click("[data-do=go-on]");
  await appears("[data-problem=return]");
  await w.until(`document.querySelector(".panel[data-stage=ended]")`);
  check("it is said in words, with a new conversation offered", [await text("[data-problem=return] p"), await text("[data-problem=return] button")], ["Този разговор не може да бъде продължен: Codex вече не го отваря. Запазеното остава тук само за четене.", "Започни нов разговор"]);
  check("the copy stays, on the page and on the disk", [await all(".person .text"), onDisk(1) === file, await has("[data-is=from]")], [persons, true, true]);
  await w.picture("5-cannot-be-continued");
  await w.click("[data-problem=return] button");
  await appears(".panel[data-ready=true]");
  check("the new one is empty", [await all(".person"), await has("[data-is=earlier]")], [[], false]);
  check("and the old one is on the disk until something is said", onDisk(1) === file);
  await turn("наново");
  await sleep(400);
  check("then the new one takes its place", [onDisk(1).includes("наново"), onDisk(1).includes("Втори въпрос")], [true, false]);

  console.log("A damaged file");
  await reopen({ between: () => writeFileSync(kept(1), onDisk(1).slice(0, -5)) });
  await go(1);
  await appears("[data-is=unread]");
  check("it is told, and nothing of it is shown", [await text("[data-is=unread]"), await all(".person"), servers()], ["! Запазеният разговор не може да бъде прочетен. Файлът е повреден или е от друг вид. Преместен е настрани и няма да се показва.", [], 0]);
  await w.picture("6-damaged");
  await w.click("[data-do=go-on]");
  await appears(".panel[data-ready=true]");
  check("Codex still has it", await all(".person .text"), ["наново"]);
  await reopen({ between: cut });
  await go(1);
  await appears("[data-is=from]");
  check("it was told once", await has("[data-is=unread]"), false);
  // Read from the first that is drawn, while the older part is still being added above it.
  const [first, top] = await w.js(`(()=>{const l=document.querySelector(".list");l.scrollTop=0;const r=l.getBoundingClientRect();window.read=[...l.children].find((e)=>e.getBoundingClientRect().bottom>r.top+20);return [document.querySelectorAll(".person").length,read.getBoundingClientRect().top]})()`);
  await w.until(`document.querySelectorAll(".person").length>=${LONG.length + 1}`);
  await sleep(200);
  check("a long one is drawn from its end", first < LONG.length || first, true);
  check("then all of it, in its order", (await all(".person .text")).map((one) => one.split(" ").slice(0, 2).join(" ")), [...LONG.map((_, n) => `стар ${n}`), "наново"]);
  const moved = await w.js(`read.isConnected ? Math.abs(read.getBoundingClientRect().top - ${top}) : "gone"`);
  check("and what is read meanwhile does not move", moved <= 2 || moved, true);
  check("one whose beginning was left out says so", await text("[data-is=cut]"), "Най-старата част липсва: разговорът беше твърде дълъг.");

  console.log("„Нов разговор“, and a tab that is closed for good");
  await w.click("[data-do=fresh-now]");
  await appears(".panel[data-ready=true]");
  check("it begins empty", [await all(".person"), asked(1, "thread/start").length], [[], 3]);
  for (const n of [1, 2, 3]) await w.click(`[data-tab="${n}"] [data-do=close]`);
  await w.until(`!document.querySelector("[data-tab]")`);
  await sleep(500);
  check("nothing of what was kept is left, the damaged one too", readdirSync(join(w.place, "kept")), []);

  console.log("A computer without Codex");
  await begin("by-words");
  const n = tab;
  await turn("small");
  await write("недописан ред");
  await sleep(1500);
  const whole = { page: await w.js(`document.querySelector(".answer .page").innerHTML`), file: onDisk(n) };
  const turnsOf = () => readdirSync(join(w.place, "plays")).flatMap((window) => readdirSync(join(w.place, "plays", window)).map((one) => join(w.place, "plays", window, one, "record.jsonl"))).filter(existsSync).reduce((sum, file) => sum + readFileSync(file, "utf8").split("\n").filter((l) => l.startsWith("client ") && l.includes('"turn/start"')).length, 0);
  const were = turnsOf();
  await reopen({ more: { DESK_CODEX_TRIAL_NO_CODEX: "1" } });
  await go(n);
  await appears("[data-is=missing]");
  check("one line says it", await text("[data-is=missing]"), "! Codex не е намерен на този компютър. Докато го няма, нищо не може да се изпрати.");
  check("and so does the line above", [await text("[data-is=state]"), await w.js(`document.querySelector("[data-is=state]").dataset.mark`)], ["Codex не е намерен", "bad"]);
  check("the conversation is there to be read", [await w.js(`document.querySelector(".answer .page")?.innerHTML`), await all(".person .text"), WHEN.test(await text("[data-is=from]"))], [whole.page, ["small"], true]);
  check("what was typed is in the line, and cannot be sent", [await line(), await w.js(`document.querySelector("[data-do=say]").disabled`)], ["недописан ред", true]);
  await w.click(".write textarea");
  await w.key("End", "End", 35);
  await w.insert(" и още");
  await enter();
  check("also not with Enter, and what is typed now stays too", [await line(), servers()], ["недописан ред и още", 0]);
  check("a new conversation, which would take its place, is not offered", [await has("[data-do=go-on]"), await has("[data-do=fresh-now]")], [true, false]);
  await look("light");
  await sleep(200);
  await w.picture("7-without-codex-light");
  await look("dark");
  await sleep(200);
  await w.picture("8-without-codex-dark");
  await look("light");
  await w.click("[data-do=go-on]");
  await w.until(`document.querySelector(".panel header [role=alert]")`);
  check("„Продължи“ looks again, and says that nothing has started", [await text(".panel header [role=alert]"), servers(), await all(".person .text"), await has("[data-is=missing]")], ["Codex не е намерен на този компютър. Нищо не е пуснато.", 0, ["small"], true]);
  check("nothing was sent, and what is kept is as it was", [turnsOf(), onDisk(n) === whole.file], [were, true]);
  await sleep(1500);
  check("the longer line is kept", onDisk(n, "line").includes("недописан ред и още"));

  console.log("Codex is there again, in the same window");
  writeFileSync(join(w.place, "codex"), "");
  await w.click("[data-do=go-on]");
  await appears(".panel[data-ready=true]");
  check("the same conversation goes on", [await has("[data-is=missing]"), await text("[data-is=state]"), await all(".person .text"), await line()], [false, "Готов", ["small"], "недописан ред и още"]);
  await w.click(".write textarea");
  await enter();
  await w.until(`document.querySelectorAll(".person").length===2&&document.querySelector(".panel[data-turn=none]")`);
  check("and takes what was typed, once", [(await all(".person .text")).at(-1), turnsOf(), await line()], ["недописан ред и още", were + 1, ""]);

  console.log("A panel that comes, goes and comes again before the first word of its conversation");
  await begin("by-words");
  const m = tab;
  await turn("small");
  await write("недописан ред");
  await w.until(`document.querySelector("[data-tab='${m}']")`);
  await sleep(1500);
  await begin("echo");
  check("the line is on the disk", onDisk(m, "line").includes("недописан ред"));
  await reopen({ hard: true });
  check("each time the other panel is on the page, with no word of the bridge between", await flick([m, m + 1, m]), [m, m + 1, m]);
  await appears("[data-is=earlier]");
  check("the line is in the field", await line(), "недописан ред");
  await sleep(1500);
  check("and stays there and on the disk", [await line(), onDisk(m, "line").includes("недописан ред")], ["недописан ред", true]);

  console.log("The page is loaded again, and the bridge goes on");
  await w.js("window.old = true");
  await w.send("Page.reload");
  await w.until(`!window.old && document.querySelector("[data-tab='${m}']")`);
  await go(m);
  await appears("[data-is=earlier]");
  check("the line is in the field", await line(), "недописан ред");
  await sleep(1500);
  check("and stays there and on the disk", [await line(), onDisk(m, "line").includes("недописан ред")], ["недописан ред", true]);

  console.log("Something else is typed before the first word");
  await w.js("window.old = true");
  await w.send("Page.reload");
  await w.until(`!window.old && document.querySelector("[data-tab='${m}']")`);
  await w.js(`(async()=>{document.querySelector("[data-tab='${m}'] [data-do=front]").click();for(let i=0;i<20;i++)await null;const t=document.querySelector(".write textarea");t.value="друго";t.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await appears("[data-is=earlier]");
  check("the kept line stands below it", await line(), "друго\nнедописан ред");
  await sleep(1500);
  check("and both are on the disk", [await line(), JSON.parse(onDisk(m, "line").split("\n")[1]).text], ["друго\nнедописан ред", "друго\nнедописан ред"]);
  check("the page had no error", w.problems, []);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
} finally {
  if (w) {
    const these = family(w.pid);
    await w.close();
    check("nothing is left of the window", await left(these), []);
    check("nor of its folder", existsSync(w.place), false);
  }
}
console.log(`${checks - failed} of ${checks} checks passed`);
process.exit(failed ? 1 : 0);
