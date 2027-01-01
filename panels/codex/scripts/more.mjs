// A message while Codex works, the line of the limits and a file by `@`, in the built trial
// window: `npm run trial:more`. With a folder as an argument the pictures of the window are kept
// there. Codex is played by the stand-in, and the clipboard of Windows is not touched.
import { existsSync, readdirSync, readFileSync, unlinkSync } from "node:fs";
import { join, resolve } from "node:path";
import { family, left, open, sleep } from "./window.mjs";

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
let tab = 0;
const q = JSON.stringify;
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const all = (selector, what = "innerText") => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.${what})`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
const press = async (name) => {
  await w.until(`document.querySelector("[data-do=${name}]")?.disabled===false`);
  await w.click(`[data-do=${name}]`);
};
const enter = () => w.key("Enter", "Enter", 13);
const escape = () => w.key("Escape", "Escape", 27);
const down = () => w.key("ArrowDown", "ArrowDown", 40);
const up = () => w.key("ArrowUp", "ArrowUp", 38);
const back = () => w.key("Backspace", "Backspace", 8);
const to = (side, modifiers) => w.key(`Arrow${side}`, `Arrow${side}`, side === "Left" ? 37 : 39, modifiers);
const ready = () => appears(".panel[data-ready=true]");
const works = () => appears(".panel[data-turn=works]");
const draft = () => w.js(`document.querySelector(".write textarea").value`);
const caret = () => w.js(`(()=>{const l=document.querySelector(".write textarea");return [l.selectionStart,l.selectionEnd]})()`);
const box = (selector) => w.js(`(()=>{const b=document.querySelector(${q(selector)}).getBoundingClientRect();return {top:b.top,bottom:b.bottom,left:b.left,right:b.right,height:b.height}})()`);
const reads = (words, inside = ".list") => w.until(`document.querySelector(${q(inside)})?.innerText.includes(${q(words)})`, 60_000);

async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await ready();
  await w.until(`document.querySelector("[data-is=limits]")&&!document.querySelector("[data-is=limits]").innerText.includes("чете се")`);
  await w.click(".write textarea");
}
async function say(line) {
  await w.type(line);
  await enter();
}
async function clear() {
  await w.click(".write textarea");
  await w.key("KeyA", "a", 65, 2);
  await w.key("Delete", "Delete", 46);
}
function home(n) {
  const plays = join(w.place, "plays");
  return join(plays, readdirSync(plays)[0], `${n}`);
}
const asked = (n, method) =>
  readFileSync(join(home(n), "record.jsonl"), "utf8")
    .split("\n")
    .filter((l) => l.startsWith("client "))
    .map((l) => JSON.parse(l.slice(7)))
    .filter((m) => m.method === method)
    .map((m) => m.params);
/** What was sent as text, for this turn or this addition. */
const given = (n, method, which = -1) => asked(n, method).at(which).input[0].text;
const names = () => all("[data-menu=files] [data-file]", "dataset.file");
/** Until the list is of these letters. */
const listed = (letters) => appears(`[data-menu=files][data-letters="${letters}"]`);
const marks = () => all(".marks mark");
const paths = () => all("[data-is=files] li");
/** Where the marks stand over the letters: the same rows and the same height as the line. */
const over = () => w.js(`(()=>{const l=document.querySelector(".write textarea"),m=document.querySelector(".marks>div");return Math.abs(l.scrollHeight-m.scrollHeight-(parseFloat(getComputedStyle(l).paddingTop)*2))<3})()`);

try {
  w = await open(pictures);
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });

  console.log("A message while Codex works");
  await begin("more");
  check("before a turn there is only „Изпрати“", [await has("[data-do=say]"), await has("[data-do=add]"), await has("[data-do=stop]")], [true, false, false]);
  const place = await box("[data-do=say]");
  await say("подреди снимките");
  await works();
  const stop = await box("[data-do=stop]");
  check("the stop stands where „Изпрати“ stood", Math.abs(stop.right - place.right) < 1);
  check("the button says what it does", await text("[data-do=add]"), "Добави сега");
  check("beside the stop, on its row", [(await box("[data-do=add]")).right < stop.left, Math.abs((await box("[data-do=add]")).top - stop.top) < 1], [true, true]);
  check("without a text there is nothing to add", await w.js(`document.querySelector("[data-do=add]").disabled`));
  check("the line says it too", await w.js(`document.querySelector(".write textarea").placeholder`), "Codex работи. Enter добавя към текущата работа.");
  await reads("Датата обаче");
  await w.type("махни и копията");
  await enter();
  await appears("[data-middle=true]");
  check("the answer above it goes on, and is not taken for finished", await w.js(`document.querySelectorAll(".answer[data-over=false]").length`), 1);
  check("the line is free again", await draft(), "");
  await w.until(`!document.querySelector(".person .soft")`);
  check("it stands in the conversation, marked", await text("[data-middle=true]"), "добавено, докато Codex работеше махни и копията");
  const before = await w.js(`(()=>{const l=[...document.querySelector(".list").children];return l.findIndex(e=>e.matches("[data-middle=true]"))})()`);
  check("where it was sent: below what Codex had said", before >= 3);
  await w.picture("1-message-in-the-middle-sent");
  await reads("Видях какво добави: „махни и копията“");
  const order = await w.js(`(()=>{const l=[...document.querySelector(".list").children];return [l.findIndex(e=>e.matches("[data-middle=true]")),l.findIndex(e=>e.innerText.includes("Видях какво добави"))]})()`);
  check("and it stays there, above the answer that takes it up", [order[0] === before, order[1] > order[0]], [true, true]);
  await w.picture("1-message-in-the-middle");
  await w.type("и видеата");
  await press("add");
  await reads("Видях какво добави: „и видеата“");
  check("the button does the same", (await all("[data-middle=true]")).length, 2);
  check("one turn, and two additions to it", [asked(1, "turn/start").length, asked(1, "turn/steer").length], [1, 2]);
  await w.until(`document.querySelector(".panel").dataset.turn==="none"`, 60_000);
  check("no answer is left as if it still came", await w.js(`document.querySelectorAll(".answer[data-over=false]").length`), 0);
  check("„Изпрати“ is back in its place", Math.abs((await box("[data-do=say]")).right - place.right) < 1);

  console.log("A message that comes too late");
  await begin("late");
  await say("подреди снимките");
  await works();
  await reads("Започвам");
  await w.type("махни и копията");
  await enter();
  await appears("[data-is=why-not-added]");
  check("the page says why", await text("[data-is=why-not-added]"), "Ходът вече свърши и съобщението не беше добавено. Текстът е в полето: „Изпрати“ започва с него нов ход.");
  check("the text is in the line again", await draft(), "махни и копията");
  check("the conversation does not show it as said", [await has("[data-middle=true]"), await text("[data-is=not-added]")], [false, "Съобщение по средата на хода не беше добавено. Текстът му е върнат в полето."]);
  await sleep(500);
  check("nothing went by itself", [asked(2, "turn/start").length, asked(2, "turn/steer").length], [1, 1]);
  await w.picture("5-too-late");
  await w.type("!");
  check("with the next letter the notice is gone", await has("[data-is=why-not-added]"), false);
  await enter();
  await works();
  check("the person sends it as a new turn", given(2, "turn/start"), "махни и копията!");

  console.log("How much of the limits is used");
  await go(1);
  const line = () => text("[data-is=limits]");
  const mark = () => w.js(`document.querySelector("[data-is=limits]")?.dataset.mark`);
  const WHOLE = /^Използвано от лимита: 38% за 5 часа \(отначало \S+ \d\d\.\d\d, \d\d:00\) · 12% за седмица \(отначало \S+ \d\d\.\d\d, \d\d:00\) · прочетено \S+ \d\d\.\d\d, \d\d:\d\d$/;
  check("one line with the numbers of Codex, until when, and when it was read", WHOLE.test(await line()) || (await line()));
  check("one row, below the choices", [(await box("[data-is=limits]")).height < 26, (await box("[data-is=limits]")).top >= (await box(".row")).bottom], [true, true]);
  check("read at the opening and after the turn", asked(1, "account/rateLimits/read").length, 2);
  await sleep(3000);
  check("and by no clock", asked(1, "account/rateLimits/read").length, 2);
  await press("details");
  check("whole behind „Подробности“ too", (await text("[data-is=limits-whole]")).includes("38% за 5 часа"));
  await press("details");
  await begin("told");
  await say("а");
  await w.until(`document.querySelector("[data-is=limits]").innerText.includes("61%")`);
  check("a number that Codex sends by itself, beside those from before", [/61% за 5 часа/.test(await line()), /12% за седмица/.test(await line())], [true, true]);
  await begin("little");
  check("little is left: marked and not cut", [(await line()).startsWith("Остава малко. Използвано от лимита: 86%"), await mark()], [true, "little"]);
  check("it stands whole", await w.js(`(()=>{const l=document.querySelector("[data-is=limits]");return l.scrollWidth<=l.clientWidth&&getComputedStyle(l).whiteSpace==="normal"&&getComputedStyle(l).color!==getComputedStyle(document.querySelector(".rules")).color})()`));
  await w.picture("2-limits-little");
  await begin("reached");
  check("reached", [(await line()).startsWith("Лимитът е стигнат. Използвано от лимита: 100%"), await mark()], [true, "reached"]);
  check("and the page forbids nothing: Codex decides", (await w.type("а"), await w.js(`document.querySelector("[data-do=say]").disabled`)), false);
  await begin("unlimited");
  check("an account with no limit says so", [await line(), await mark()], ["За този акаунт Codex не дава лимит.", ""]);
  await begin("unread");
  check("a reading that fails gives no number", await line(), "Codex не каза колко от лимита е използвано.");
  await press("details");
  check("and says why behind „Подробности“", (await text("[data-is=limits-whole]")).includes("the network is down"));
  await press("details");
  await begin("account");
  await appears("[data-is=limits]");
  await say("а");
  await appears("[data-hold=accountChanged]");
  check("not while the account is not confirmed", await has("[data-is=limits]"), false);
  await press("seen");
  await w.until(`document.querySelector("[data-is=limits]")?.innerText.includes("%")`);
  check("after „Видях“ it is read for the new one", asked(tab, "account/rateLimits/read").length >= 2);

  console.log("A file by @");
  await begin("more");
  const n = tab;
  const project = join(home(n), "Моят проект");
  await w.type("поща az@ab");
  check("an address opens no list", await has("[data-menu=files]"), false);
  await clear();
  await w.type("виж @");
  check("the sign alone only asks for letters", await text("[data-menu=files]"), "Файл от проекта: напиши няколко букви от името му.");
  await w.type("списък");
  await listed("списък");
  check("two of one name, told apart by their folders", (await names()).toSorted(), ["бележки/списък.md", "снимки/списък.md"]);
  check("the first is chosen, and the keyboard is in the line", [await w.js(`document.querySelector("[aria-selected=true]")===document.querySelector("[data-file]")`), await w.js(`document.activeElement.tagName`)], [true, "TEXTAREA"]);
  await w.picture("3-files");
  await down();
  const second = (await names())[1];
  check("the arrow goes to the second", await w.js(`document.querySelector("[aria-selected=true]").dataset.file`), second);
  await down();
  check("and round to the first", await w.js(`document.querySelector("[aria-selected=true]").dataset.file`), (await names())[0]);
  await up();
  await enter();
  check("Enter chooses it and sends nothing", [await draft(), asked(n, "turn/start").length, await has("[data-menu=files]")], [`виж @${second} `, 0, false]);
  check("it is marked as one piece", [await marks(), await over()], [[`@${second}`], true]);
  const whole = join(project, second);
  check("under the line stands its whole path", await paths(), [whole]);
  check("and what Codex gets", (await text("[data-is=files] p")), "Codex получава този път, а не съдържанието. Ако му потрябва, сам отваря файла.");
  await w.picture("3-file-chosen");

  await back();
  check("the first Backspace takes the space", await draft(), `виж @${second}`);
  await back();
  check("the second takes the whole name and its path", [await draft(), await marks(), await paths()], ["виж ", [], []]);
  await w.key("KeyZ", "z", 90, 2);
  check("Ctrl+Z brings it back whole", [await draft(), await marks(), await paths()], [`виж @${second}`, [`@${second}`], [whole]]);
  const end = 5 + second.length;
  await to("Left");
  check("the arrow goes over it at once", await caret(), [4, 4]);
  await to("Right");
  check("and back", await caret(), [end, end]);
  await to("Left", 8);
  check("with Shift it is selected whole", await caret(), [4, end]);
  await to("Right");
  await w.js(`document.querySelector(".write textarea").setSelectionRange(8,8)`);
  await sleep(100);
  check("the caret does not stay inside", [4, end].includes((await caret())[0]));
  await w.js(`document.querySelector(".write textarea").setSelectionRange(${end},${end})`);
  await w.key("Backspace", "Backspace", 8, 2);
  check("Ctrl+Backspace leaves no half of it", [await marks(), (await draft()).includes("@")], [[], false]);

  await clear();
  await w.type("виж @рила");
  await listed("рила");
  check("found by letters of its name", await names(), ["бележки/пътуване до Рила.md"]);
  await escape();
  check("Esc closes and leaves the sign as it was typed", [await draft(), await has("[data-menu=files]")], ["виж @рила", false]);
  await w.type("я");
  check("and it stays closed for this sign", await has("[data-menu=files]"), false);
  await clear();
  await w.type("виж @рила");
  await listed("рила");
  await w.click("[data-file]");
  check("the mouse chooses too, and the keyboard is back", [await draft(), await w.js(`document.activeElement.tagName`)], ["виж @пътуване до Рила.md ", "TEXTAREA"]);
  await w.type("и @readme");
  await listed("readme");
  await w.key("Tab", "Tab", 9);
  await w.type("само тях");
  const TEXT = "виж @пътуване до Рила.md и @README.md само тях";
  check("two files in one line", [await draft(), (await marks()).length, (await paths()).length], [TEXT, 2, 2]);
  await enter();
  await reads("само тях");
  const [one, two] = [join(project, "бележки/пътуване до Рила.md"), join(project, "README.md")];
  await works();
  check("Codex gets the whole paths in the text, and nothing of what is in them", asked(n, "turn/start")[0].input.map((part) => [part.type, part.text]), [["text", `виж "${one}" и "${two}" само тях`]]);
  check("the conversation shows what was typed and the paths", [await text(".person .text"), await all(".person [data-is=file]")], [TEXT, [`Файл: ${one}`, `Файл: ${two}`]]);
  check("the line is empty and has no path under it", [await draft(), await paths()], ["", []]);
  await w.type("и @план");
  await listed("план");
  await enter();
  await enter();
  await appears("[data-middle=true]");
  await w.until(`!document.querySelector(".person .soft")`);
  check("a file goes in the middle of a turn too", given(n, "turn/steer"), `и "${join(project, "план за снимките.md")}" `);

  console.log("What is not offered");
  await clear();
  await w.type("@env");
  await listed("env");
  check("no keys, only the example for them", await names(), [".env.example"]);
  await clear();
  await w.type("@config");
  await listed("config");
  check("nothing of git, and the list says what it leaves out", [await names(), await text("[data-is=no-files]")], [[], "Няма файл с тези букви. Ключовете във файлове .env и папката .git не се предлагат."]);
  await clear();
  await w.type("@скриптове");
  await listed("скриптове");
  check("a folder is not a file", (await names()), ["скриптове/подреди.py"]);
  await press("stop");
  await ready();

  await clear();
  await w.type("@списък");
  await listed("списък");
  await enter();
  const gone = (await paths())[0];
  // `rmSync` of this Node passes over a name in Cyrillic in silence.
  unlinkSync(gone);
  await enter();
  await appears(".panel header [role=alert]");
  check("a file that is gone stops the line, and nothing is lost", [(await text(".panel header [role=alert]")).includes("вече не е в папката"), (await draft()).startsWith("@"), await paths(), asked(n, "turn/start").length], [true, true, [gone], 1]);
  // The line above the conversation is the window's: the panel shows its head only for this.
  await w.click("#own");
  await appears(".panel header [role=alert]");
  check("and it is said also when the line above is the window's", await w.js(`document.querySelectorAll(".panel [data-is=state],.panel [data-do=details]").length`), 0);
  await w.click("#own");
  await appears(".panel [data-is=state]");
  await clear();

  await begin("thousand");
  // How many searches are on the way at once, seen where they leave the page.
  await w.js(`(()=>{window.ways=[0,0,0];const old=window.fetch;window.fetch=(...a)=>{if(!String(a[0]).includes("find_files"))return old(...a);
    ways[0]++;ways[2]++;ways[1]=Math.max(ways[1],ways[0]);return old(...a).finally(()=>ways[0]--)}})()`);
  await w.type("@лист");
  await listed("лист");
  check("of a thousand the first 50 are shown, and it says so", [(await names()).length, await text("[data-is=more-files]")], [50, "Това са първите. Напиши още букви за останалите."]);
  check("the list stays inside the panel", (await box("[data-menu=files]")).top >= (await box(".panel")).top);
  await up();
  await sleep(100);
  check("the last one is brought in sight", await w.js(`(()=>{const b=document.querySelector("[aria-selected=true]").getBoundingClientRect(),m=document.querySelector("[data-menu=files]").getBoundingClientRect();return b.bottom<=m.bottom+1&&b.top>=m.top-1})()`));
  await w.type(" 1199");
  check("with a space the list is closed", await has("[data-menu=files]"), false);
  await clear();
  await w.type("@лист1199");
  await listed("лист1199");
  await w.until(`document.querySelectorAll("[data-file]").length===1`);
  check("letters of a name with a space in it", await names(), ["листове/лист 1199.txt"]);
  check("while the person typed, one search at a time", await w.js("[ways[1],ways[2]>1]"), [1, true]);

  await begin("unfound");
  await w.type("@рила");
  await appears("[data-is=no-search]");
  check("a search that fails says why", await text("[data-is=no-search]"), "Файловете не могат да бъдат потърсени. Codex отказа: the files cannot be read");
  await escape();
  await clear();

  console.log("In the smallest window");
  await go(n);
  // The tabs of the trial window would leave no room for the panel.
  for (let one = 1; one <= tab; one++) if (one !== n) await w.click(`[data-tab="${one}"] [data-do=close]`);
  await w.send("Emulation.setDeviceMetricsOverride", { width: 480, height: 420, deviceScaleFactor: 1, mobile: false });
  await w.click(".write textarea");
  await w.type("виж @спис");
  await listed("спис");
  await enter();
  await sleep(200);
  check("the marks lie on the letters", await over());
  const LONG = "и виж дали всички редове от този дълъг текст стоят точно там, където са и под знаците на името, когато полето е тясно. ";
  await w.insert(LONG);
  await sleep(200);
  check("also in a long text of several rows", [await over(), await w.js(`document.querySelector(".write textarea").scrollHeight>70`)], [true, true]);
  await w.type("подреди");
  await enter();
  await works();
  const [adds, stops] = [await box("[data-do=add]"), await box("[data-do=stop]")];
  check("the stop is in sight, at the right", [stops.bottom <= 420, stops.right <= 480, stops.right > 440, adds.left >= 0], [true, true, true, true]);
  await w.picture("4-smallest");
  await press("stop");
  await w.send("Emulation.clearDeviceMetricsOverride");
  check("no error in the page", w.problems, []);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
  await w?.picture("failed");
} finally {
  if (w) {
    const processes = family(w.pid);
    await w.close();
    check("nothing is left of the window", await left(processes), []);
    check("nor of its folder", existsSync(w.place), false);
  }
}
console.log(failed ? `${failed} of ${checks} failed` : `all ${checks} passed`);
process.exit(failed ? 1 : 0);

function go(n) {
  return w.click(`[data-tab="${n}"] [data-do=front]`);
}
