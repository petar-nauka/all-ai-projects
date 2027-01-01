// Links in a terminal, in the built trial window: `npm run trial:links`. A helper program writes
// made-up addresses and paths. No browser is opened: the window says what it would have opened. The
// clipboard is played by the page. An argument is a folder for pictures of the window.
import { existsSync, mkdirSync, mkdtempSync, symlinkSync, writeFileSync } from "node:fs";
import { rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { colours } from "./colours.mjs";
import { pasted } from "./pasted.mjs";
import { checks, steady, until } from "./wait.mjs";
import { leftOver, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const all = checks();
const { check, after } = all;

const place = mkdtempSync(join(tmpdir(), "desk-terminal-trial-връзки тук-"));
console.log(`     the folder of this run: ${place}`);
const work = join(place, "work");
const file = join(work, "pasted.txt");
const LONG = `https://example.com/${"дълъг-адрес/".repeat(4)}${"long-address/".repeat(16)}край`;
const SAYS = "Тук пише какво щеше да отвори прозорецът. Нищо не се отваря наистина.";
const [CTRL, SHIFT, ALT] = [2, 8, 1];

let w;
let mouse = { x: 5, y: 5 };
const send = (type, more = {}) => w.send("Input.dispatchMouseEvent", { type, ...mouse, ...more });
const move = async (to, modifiers = 0, buttons = 0) => {
  mouse = to;
  await w.js(`window.mine=[${to.x},${to.y}]`);
  await send("mouseMoved", { modifiers, buttons });
};
const down = (modifiers = 0) => send("mousePressed", { button: "left", buttons: 1, clickCount: 1, modifiers });
const up = (modifiers = 0) => send("mouseReleased", { button: "left", buttons: 0, clickCount: 1, modifiers });
const press = async (modifiers = 0) => {
  await down(modifiers);
  await up(modifiers);
};
const ctrl = (is) =>
  w.send("Input.dispatchKeyEvent", { type: is ? "rawKeyDown" : "keyUp", key: "Control", code: "ControlLeft", windowsVirtualKeyCode: 17, modifiers: is ? CTRL : 0 });
/** The middle of the sign that is `more` after the beginning of this text on the screen. */
const at = async (n, text, more = 1) => {
  const found = await w.js(`(()=>{const s=${w.at(n, ".xterm-screen")},b=s.getBoundingClientRect(),r=[...s.querySelector(".xterm-rows").children].map(r=>r.innerText.replaceAll("\\u00a0"," "));
    const y=r.findIndex(r=>r.includes(${JSON.stringify(text)}));if(y<0)return null;
    const high=b.height/r.length,wide=${w.at(n, ".xterm-rows")}.querySelector("span")?1:0;
    const m=document.createRange(),row=s.querySelector(".xterm-rows").children[y];
    let left=r[y].indexOf(${JSON.stringify(text)})+${more};
    for(const span of row.querySelectorAll("span")){const l=span.textContent.length;if(left<l){m.setStart(span.firstChild,left);m.setEnd(span.firstChild,left+1);const c=m.getBoundingClientRect();return {x:c.x+c.width/2,y:c.y+c.height/2}}left-=l}
    return null})()`);
  if (!found) throw new Error(`not on the screen: ${text}`);
  return found;
};
/** The text over which the mark is, read from the letters under it; `null` without a mark. */
const marked = (n = 2) =>
  w.js(`(()=>{const all=[...${w.at(n, "")}.querySelectorAll(".mark")];if(!all.length)return null;
    const rows=[...${w.at(n, ".xterm-rows")}.children];
    return all.map(k=>{const b=k.getBoundingClientRect(),row=rows.find(r=>{const c=r.getBoundingClientRect();return Math.abs(c.y-b.y)<3});let t="";
      for(const s of row.querySelectorAll("span"))for(let i=0;i<s.firstChild.length;i++){const m=document.createRange();m.setStart(s.firstChild,i);m.setEnd(s.firstChild,i+1);const c=m.getBoundingClientRect(),x=c.x+c.width/2;if(x>b.left&&x<b.right)t+=s.textContent[i]}
      return t}).join("")})()`);
const text = (n, inside) => w.js(`${w.at(n, inside)}?.innerText ?? null`);
const opened = () => w.js(`document.querySelector("#opened").innerText`);
const question = (n = 2) =>
  w.js(`(()=>{const q=${w.at(n, ".question")};return q&&{host:q.querySelector("[data-is=host]")?.innerText,network:q.querySelector("[data-is=network]")?.innerText??null,address:q.querySelector("[data-is=address]")?.innerText,written:q.querySelector("[data-is=written]")?.innerText??null}})()`);
const answer = async (name, n = 2) => {
  await w.click(`[data-place="${n}"] .question [data-do=${name}]`);
  await w.until(`!${w.at(n, ".question")}`);
};
/** With Ctrl over this text: what is marked, once the disk has answered too. */
const over = async (words, more, n = 2) => {
  // What was said of an earlier press can lie over the line.
  await w.js(`${w.at(n, "[data-do=hush]")}?.click()`);
  await w.until(`!${w.at(n, "[data-do=hush]")}`);
  await move(await at(n, words, more), CTRL);
  await w.calm();
  return marked(n);
};
/** A press with Ctrl on this text, and the question is there. */
const asks = async (words, more) => {
  await over(words, more);
  await press(CTRL);
  await until("the question", question);
};
const program = pasted(() => w, all, file, 2);
const add = async (program) => {
  await w.js(`(()=>{const s=document.querySelector("#program");s.value="${program}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
};
/** How often a text was searched, and the disk asked. */
const searched = () => w.js(`window.searches`);
const disk = () => w.js(`performance.getEntriesByType("resource").filter(e=>decodeURIComponent(e.name).endsWith("|find_in_folder")).length`);

try {
  mkdirSync(work, { recursive: true });
  writeFileSync(join(place, "outside.txt"), "x");
  mkdirSync(join(place, "beside"));
  writeFileSync(join(place, "beside", "outside.txt"), "x");
  symlinkSync(join(place, "beside"), join(work, "link-out"), "junction");
  w = await open(pictures, place);
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await w.send("Emulation.setDeviceMetricsOverride", { width: 1100, height: 800, deviceScaleFactor: 1, mobile: false });
  await w.js(`(()=>{window.searches=0;const m=String.prototype.matchAll;String.prototype.matchAll=function(...a){window.searches++;return m.apply(this,a)};
    window.asks=0;window.confirm=()=>{window.asks++;return false};window.open=()=>{window.asks++;return null};
    navigator.clipboard.writeText=async t=>{if(window.noCopy)throw new Error(t);window.copied=t}})()`);
  // The real mouse can lie over the window, and tells of itself, without Ctrl, when something under
  // it changes. Only the mouse of this script is heard.
  await w.js(`for(const t of ["mousemove","mouseover","mouseout","mouseenter","mouseleave"])window.addEventListener(t,e=>{if(window.mine&&(Math.abs(e.clientX-window.mine[0])>1||Math.abs(e.clientY-window.mine[1])>1)){window.strange=(window.strange??0)+1;e.stopImmediatePropagation()}},true)`);
  const { choose } = colours(w, () => {});
  await add("links-helper");
  await w.click(`[data-panel="1"] [data-do=close]`);
  await w.line(2, "<ready>");

  console.log("The mouse without Ctrl");
  await move(await at(2, "https://example.com/docs"));
  for (const words of ["Update(", "Дълъг", "Зад думи", "file:///"]) await move(await at(2, words));
  await after("nothing is marked, nothing is searched, the disk is not asked", w.calm, async () => [await marked(), await searched(), await disk()], [null, 0, 0]);
  await move(await at(2, "документацията"));
  await after("words that the program marked: no line, no pointer", w.calm, () => w.js(`(()=>{const s=[...${w.at(2, "")}.querySelectorAll(".xterm-rows span")].find(s=>s.innerText.includes("документацията"));return [getComputedStyle(s).textDecorationLine,getComputedStyle(${w.at(2, ".xterm")}).cursor]})()`), ["none", "text"]);
  await press();
  await after("a press there does nothing", w.calm, async () => [await question(), await opened(), await w.js("window.asks")], [null, SAYS, 0]);

  console.log("The mouse with Ctrl");
  await move(await at(2, "https://example.com/docs", 8));
  await ctrl(true);
  await check("the key alone is enough: the whole address, without the period after it", () => marked(), "https://example.com/docs/start?lang=bg#top");
  await check("the pointer of a link, and a hint", () => w.js(`[getComputedStyle(${w.at(2, ".xterm")}).cursor,${w.at(2, ".hint")}.innerText]`), ["pointer", "Ctrl и щракване: първо пита, после отваря в браузъра"]);
  await w.picture("1-address");
  await ctrl(false);
  await after("Ctrl let go: nothing", w.calm, () => marked(), null);
  await move(mouse, CTRL | SHIFT);
  await w.calm();
  const withShift = await marked();
  await move(mouse, CTRL | ALT);
  await after("with Shift or Alt too: nothing", w.calm, async () => [withShift, await marked()], [null, null]);
  await move(mouse, CTRL);
  await move({ x: 5, y: 5 }, CTRL);
  await after("away from the terminal: nothing", w.calm, () => marked(), null);
  let mark = await over("Прочетох");
  check("over other words: nothing", mark, null);

  console.log("The question");
  await over("https://example.com/docs", 8);
  await down(CTRL);
  await after("with the button down nothing yet", w.calm, () => question(), null);
  await up(CTRL);
  await check("a press asks, and shows the whole address and the computer", () => question(), { host: "example.com", network: null, address: "https://example.com/docs/start?lang=bg#top", written: null });
  await after("nothing was opened", w.calm, opened, SAYS);
  await ctrl(false);
  const buttons = () => w.js(`[...${w.at(2, ".question")}.querySelectorAll("button")].map(b=>b.dataset.control+" "+b.innerText)`);
  await check("three quiet buttons, and the first changes nothing", buttons, ["quiet Не я отваряй", "quiet Отвори в браузъра", "quiet Копирай адреса"]);
  await check("the first one has the keys", () => w.js("document.activeElement.dataset.do"), "no");
  for (const theme of ["light", "dark"]) {
    await choose("modern", theme);
    await w.picture(`2-question-${theme}`);
  }
  mark = await over("Update(src/App", 9);
  check("under the question nothing is marked", mark, null);
  await answer("no");
  const free = async () => [await question(), await opened(), await w.js(`document.activeElement===${w.at(2, "textarea")}`)];
  await check("“Не я отваряй”: nothing is opened, and the terminal has the keys", free, [null, SAYS, true]);
  await asks("https://example.com/docs", 8);
  await w.key("Escape", "Escape", 27);
  await check("Esc is the same", free, [null, SAYS, true]);
  await over("https://example.com/docs", 8);
  await press(CTRL);
  await w.key("Enter", "Enter", 13); // at once: here the question is not waited for
  await after("Enter, pressed at once, is the same", w.calm, async () => (await free())[1], SAYS);
  await asks("https://example.com/docs", 8);
  await answer("copy");
  await check("“Копирай адреса”: copied, said, not opened", async () => [await w.js("window.copied"), await text(2, ".notice .words"), await opened()], ["https://example.com/docs/start?lang=bg#top", "Адресът е копиран.", SAYS]);
  await asks("https://example.com/docs", 8);
  await answer("yes");
  await check("“Отвори в браузъра”: the window is given the same address", opened, "Щеше да отвори в браузъра: https://example.com/docs/start?lang=bg#top");
  await over("https://example.com/docs", 8);
  await down(CTRL);
  await move(await at(2, "Прочетох"), CTRL, 1);
  await up(CTRL);
  await after("a press that is taken away from it asks nothing", w.calm, () => question(), null);
  await w.js("window.noCopy=true");
  await asks("https://example.com/docs", 8);
  await answer("copy");
  await check("a copy that fails is said without the address", () => text(2, ".notice .words"), "Адресът не е копиран.");
  await w.js("opens(true,true,true)");
  await asks("https://example.com/docs", 8);
  await answer("yes");
  await check("a window that refuses: said without the address", async () => [await text(2, ".notice .words"), await question()], ["Адресът не се отвори.", null]);
  await w.js("opens(true,true)");
  await over("https://example.com/docs", 8);
  await w.js(`document.querySelector("#text").focus()`);
  await press(CTRL);
  await check("a press while another field has the keys asks too", async () => !!(await question()));
  await answer("no");
  await program.nothing("the program got none of this");

  console.log("Long, Cyrillic, behind words");
  await over("дълъг-адрес", 20);
  await check("a long one is marked over its rows", async () => [await marked(), await w.js(`${w.at(2, "")}.querySelectorAll(".mark").length>1`)], [LONG, true]);
  await press(CTRL);
  let asked = await until("the question", question);
  check("and is whole in the question, as it is opened and as it is written", [asked.address, asked.written], [new URL(LONG).href, LONG]);
  await answer("no");
  await asks("https://пример", 9);
  await check("a Cyrillic name has the form of the network beside it", () => question(), { host: "пример.example", network: "xn--e1afmkfd.example", address: "https://xn--e1afmkfd.example/%D0%BF%D1%8A%D1%82", written: "https://пример.example/път" });
  await w.picture("3-question-cyrillic");
  await answer("no");
  mark = await over("документацията", 3);
  check("words that the program marked are marked", mark, "документацията");
  await press(CTRL);
  await check("the question shows the address", () => question(), { host: "example.org", network: null, address: "https://example.org/real?x=1", written: null });
  await check("and never the words", async () => /документацията/.test(await text(2, ".question")), false);
  await answer("no");
  await asks("https://example.com/known", 9);
  await check("words that are another address: the true one", async () => [(await question()).address, /known/.test(await text(2, ".question"))], ["https://example.net/other", false]);
  await answer("yes");
  await check("and that one is given", opened, "Щеше да отвори в браузъра: https://example.net/other");

  console.log("The path of a file");
  const whole = (path) => join(work, path);
  const says = (path, line, column) => `Щеше да отвори файла ${path}, ред ${line ?? "не е казан"}, знак ${column ?? "не е казан"}. Целият път: ${whole(path.replaceAll("/", "\\"))}`;
  mark = await over("Update(src/App", 12);
  check("with a line and a column: marked with them", mark, "src/App.svelte:42:7");
  await check("the hint says what a press does", () => text(2, ".hint"), "Ctrl и щракване: отваря src/App.svelte, ред 42, знак 7");
  await choose("modern", "dark");
  await w.picture("4-path");
  await press(CTRL);
  await check("a press gives it to the window and asks nothing", async () => [await question(), await opened()], [null, says("src/App.svelte", 42, 7)]);
  mark = await over("Edited Нова папка", 14);
  check("with a space and Cyrillic letters, without quotes", mark, "Нова папка/бележки 1.md");
  await press(CTRL);
  await check("  given without a line", opened, says("Нова папка/бележки 1.md"));
  await over('File "', 9);
  await press(CTRL);
  await check("from the root of the disk, in quotes, with `\\` and a line", opened, says("src/App.svelte", 12));
  mark = await over("връзка: src\\App.svelte", 12);
  check("a file that the program marks with `file:`: its words are read as a path", mark, "src\\App.svelte");
  await press(CTRL);
  await check("  and the file of the words is given", opened, says("src/App.svelte"));

  console.log("What is not opened");
  const before = await opened();
  for (const [what, words, more] of [
    ["`file:` behind words", "настройките", 3],
    ["`javascript:` behind words", "натисни", 3],
    ["`file:` behind words that are an address", "https://example.com/not-this", 9],
    ["`file:` as a text", "○ file:///C:/Windows/win.ini", 22],
    ["a name and a password", "https://name:word", 22],
    ["a path that is not there", "src/none.md", 5],
    ["a file out of the folder", "..\\outside.txt", 5],
    ["a file out of the folder through a link", "link-out\\outside.txt", 11],
  ]) {
    mark = await over(words, more);
    await press(CTRL);
    await after(what, w.calm, async () => [mark, await question(), await opened()], [null, null, before]);
  }
  check("the two files out of the folder are there", [existsSync(join(work, "..", "outside.txt")), existsSync(join(work, "link-out", "outside.txt"))], [true, true]);

  console.log("A program that has asked for the mouse");
  await program.nothing("the program got none of this either");
  await program.obeys("m", "<mouse on>");
  await asks("https://example.com/docs", 8);
  // Something that comes too late for this is seen by the next check of what it got.
  await after("Ctrl and a press on a link: the question, and the program is not told", w.calm, async () => [!!(await question()), program.now()], [true, ""]);
  await answer("no");
  await move(await at(2, "Прочетох"), CTRL);
  await press(CTRL);
  await program.gets("Ctrl and a press beside a link: the program is told", /^\x1b\[<16;\d+;\d+M\x1b\[<16;\d+;\d+m$/);
  await move(await at(2, "https://example.com/docs", 8));
  await press();
  await program.gets("a press on a link without Ctrl: the program is told", /^\x1b\[<0;\d+;\d+M\x1b\[<0;\d+;\d+m$/);
  await program.obeys("n", "<mouse off>");

  console.log("What was here before");
  const drag = async (modifiers) => {
    await move(await at(2, "Прочетох", 0), modifiers);
    await down(modifiers);
    await move(await at(2, "https://example.com/docs", 7), modifiers, 1);
    await up(modifiers);
    await w.js("[window.copied,window.noCopy]=[null,false]");
    await w.key("KeyC", "c", 67, 2);
    return w.until("window.copied");
  };
  const right = (text) => /^Прочетох https:\/{0,2}$/.test(text) || text;
  let copied = await drag(0);
  check("a text is marked with the mouse and copied", right(copied));
  copied = await drag(CTRL);
  check("also with Ctrl held, begun beside a link", right(copied));
  await w.js("opens(false,true)");
  await w.drawn();
  let marks = [await over("https://example.com/docs", 8), await over("документацията", 3), await over("Update(src/App", 12)];
  check("a window that opens no addresses: none is marked, a path is", marks, [null, null, "src/App.svelte:42:7"]);
  await w.js("opens(true,false)");
  await w.drawn();
  const times = await disk();
  marks = [await over("Update(src/App", 12), (await disk()) - times, await over("https://example.com/docs", 8)];
  check("a window that opens no files: no path is marked, the disk is not asked, an address is", marks, [null, 0, "https://example.com/docs/start?lang=bg#top"]);
  await w.js("opens(true,true)");
  await w.key("KeyC", "c", 67, 2);
  await w.until(`!!${w.at(2, "[data-stage=ended]")}`);
  marks = [await over("https://example.com/docs", 8), await over("Update(src/App", 12)];
  check("after the end of the program its text is as before", marks, ["https://example.com/docs/start?lang=bg#top", "src/App.svelte:42:7"]);
  await asks("https://example.com/docs", 8);
  await w.click(`[data-place="2"] [data-do=start]`);
  await check("a new start takes the question away", () => question(), null);
  await w.started(2);
  await w.line(2, "<ready>");

  console.log("A small panel, and above the screen");
  const size = async (width, height) => {
    await w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
    await w.until(`innerWidth===${width}&&innerHeight===${height}`);
    await w.fits(2);
    await steady("the screen", () => w.rows(2));
  };
  await asks("дълъг-адрес", 20);
  await size(560, 640);
  await check("in a small panel the question is scrolled and not cut, and its buttons are reached", () => w.js(`(()=>{const q=${w.at(2, ".question")},p=${w.at(2, ".place")}.getBoundingClientRect(),b=q.getBoundingClientRect(),y=q.querySelector("[data-do=yes]");y.scrollIntoView();const r=y.getBoundingClientRect();
    return [b.top>=p.top,b.bottom<=p.bottom,r.top>=b.top&&r.bottom<=b.bottom,[...q.querySelectorAll("pre")].every(e=>e.scrollWidth<=e.clientWidth&&e.scrollHeight<=e.clientHeight+1)]})()`), [true, true, true, true]);
  await answer("no");
  await size(1100, 800);
  await move({ x: 500, y: 600 });
  for (let i = 0; i < 20; i++) await send("mouseWheel", { deltaX: 0, deltaY: -100 });
  await steady("the rows above the screen", () => w.rows(2));
  marks = [await over("https://example.com/docs", 8), await over("документацията", 3), await over("Update(src/App", 12)];
  check("scrolled up: an address, words that a program marked and a path", marks, ["https://example.com/docs/start?lang=bg#top", "документацията", "src/App.svelte:42:7"]);
  await program.type("f");
  await w.line(2, /\?b=c#d src\/App\.svelte:\d+:7 и текст$/);
  const moving = [];
  for (let i = 0; i < 20; i++) moving.push(await marked());
  const wrong = moving.filter((mark) => mark !== null && !/^(https:\/\/example\.com\/\S+|src\/App\.svelte:\d+:7)$/.test(mark));
  check("while lines run under the mouse the mark is on what is there", wrong, []);
  await check("xterm.js asked and opened nothing", () => w.js("window.asks"), 0);
  check("no error on the page", w.problems, []);
  console.log(`     the real mouse told of itself ${await w.js("window.strange??0")} times`);
} catch (e) {
  all.failed++;
  console.log(`FAIL ${e.stack}`);
  await w?.picture("failed").catch(() => {});
}
await w?.close(false, true).catch((e) => check("the window closes", `${e}`));
await check("nothing is left of the window", leftOver, []);
// The link goes first and as a link, so that what it leads to is removed only as a part of this folder.
await rm(join(work, "link-out"), { recursive: false, force: true }).catch(async () => (await import("node:fs/promises")).rmdir(join(work, "link-out")));
await rm(place, { recursive: true, force: true, maxRetries: 20, retryDelay: 500 });
check("the folder of this run is gone", existsSync(place), false);
process.exit(all.finish(67));
