// The text of a terminal over the closing of the window: `npm run trial:kept`. The built trial
// window is closed, ended suddenly and opened again on the same data. All of it is made up, in
// a temporary folder. With `measure` it only measures one keeping, with `rest` the use of a core
// while nothing is written, with `fails` only the starts that fail; another argument is a folder
// for pictures.
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { family } from "./programs.mjs";
import { checks, pause, steady, until } from "./wait.mjs";
import { leftOver, open } from "./window.mjs";

const what = process.argv.slice(2).find((a) => ["measure", "rest", "fails"].includes(a));
const folder = process.argv.slice(2).find((a) => a !== what);
const pictures = folder && resolve(folder);
/** The same as `KEEP_EVERY` in src/screen.svelte.ts. */
const EVERY = 20_000;
const all = checks();
const { check, after } = all;

let w;
const enter = () => w.key("Enter", "Enter", 13);
const focus = (n) => w.js(`${w.at(n, "textarea")}.focus()`);
const say = async (n, text) => {
  await focus(n);
  await w.type(text);
  await enter();
};
const last = (n, count = 6000) => w.js(`window.lastLines("trial-${n}",${count})`);
const file = (n, end = "kept") => join(w.place, "kept", `terminal-trial-${n}.${end}`);
const body = (n) => readFileSync(file(n), "utf8").split("\n").slice(1).join("\n");
const plain = (text) => text.replace(/\x1b\[[\d;]*m/g, "");
const files = () => (existsSync(join(w.place, "kept")) ? readdirSync(join(w.place, "kept")).sort() : []);
const note = (n) => w.js(`${w.at(n, ".earlier")}?.innerText.replace(/\\s+/g," ").trim() ?? null`);
/** How many times a program was started or given something. */
const runs = () => w.js(`performance.getEntriesByType("resource").filter(e=>/\\|(open|write)$/.test(decodeURIComponent(e.name))).length`);
const start = (n) => w.click(`[data-place="${n}"] [data-do=start]`);
/** A start that works: what is on the screen then is of this program. */
const begin = async (n) => {
  await start(n);
  await w.started(n);
};
/** All that the page had to read or write of kept texts, in its order, is done, and is drawn. What has
 * changed since the last keeping is written by this too. */
const turns = async () => {
  await w.js("keepTerminals().then(()=>true)");
  await w.calm();
};
const wrote = (n) => statSync(file(n)).mtimeMs;
const add = async (n, program) => {
  await w.js(`(()=>{const s=document.querySelector("#program");s.value=${JSON.stringify(program)};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.started(n);
};
/** Gives the time at which the window was closed. */
const again = async (hard = false) => {
  const { place } = w;
  await w.close(hard, true);
  const closed = Date.now();
  w = await open(pictures, place);
  return closed;
};
const theEarlier = (count) => w.until(`document.querySelectorAll(".earlier").length===${count}`);
const theme = (name) => w.js(`(()=>{const s=document.querySelector("#theme");s.value="${name}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
/** Each letter of a line on the screen with its look, for comparing before and after. */
const looks = (n, word) =>
  w.js(`(()=>{const r=[...${w.at(n, ".xterm-rows")}.children].find(r=>r.innerText.includes(${JSON.stringify(word)}));
    return r&&[...r.children].filter(s=>s.innerText.trim()).map(s=>{const c=getComputedStyle(s);return [s.innerText.trimEnd(),c.color,c.backgroundColor,c.fontWeight,c.webkitTextFillColor]})})()`);

async function trials() {
  const opened = Date.now();
  w = await open(pictures);
  console.log(`     the folder of this run: ${w.place}`);
  await w.idle(1);
  const SENTENCE = "Щъркелът ѝ каза: „Ю“ № 5 — € 漢字 🙂";
  // Wrapped in a narrow panel and not in a wider one, and more than ten of them.
  await say(1, `1..20 | % { "дълъг $_ " + ('ю' * 40) }`);
  await say(1, `Write-Output ('${SENTENCE.slice(0, -2)}' + [char]::ConvertFromUtf32(0x1F642))`);
  await say(1, `"$([char]27)[1;38;2;200;60;20mцветно$([char]27)[0m обикновено"`);
  await w.line(1, "цветно обикновено");
  await add(2, "colours-helper");
  await w.line(2, "<ready>");
  await add(3, "screen-helper");
  await w.line(3, "<screen>");
  for (const n of [1, 2, 3]) await w.fits(n);
  const texts = async () => [await last(1), await last(2), await last(3)];
  const threeLooks = async () => [await looks(1, "цветно об"), await looks(2, "зелено"), await looks(2, "добавен")];
  const early = files().filter((name) => statSync(join(w.place, "kept", name)).mtimeMs < opened + EVERY);
  check("nothing is written while less than the stated time has passed", early, []);
  // Something new, so that there is something to write at the closing.
  const newest = Date.now();
  await say(1, `"преди края"`);
  await w.line(1, "преди края");
  await w.idle(1);
  const before = await steady("the text of the three", texts);
  const colours = await threeLooks();

  console.log("The window is closed as by its cross, and opened again");
  const closed = await again();
  await theEarlier(3);
  await after("one file for each terminal, and no unfinished one", w.calm, files, [1, 2, 3].map((n) => `terminal-trial-${n}.kept`));
  check("it was written at the closing", (wrote(1) >= newest && wrote(1) <= closed) || [newest, wrote(1), closed]);
  await check("each terminal shows what it showed", texts, before);
  check("letters, wide signs and emoji among it", before[0].includes(SENTENCE));
  await check("with the colours it had", threeLooks, colours);
  check("a program with the whole screen: its screen, and not the line from before it", [before[2].includes("Програма на цял екран"), before[2].includes("от преди")], [true, false]);
  await check("a line says what it is, with the day and the hour", async () => /^↺ Текст отпреди затварянето, запазен на \d\d\.\d\d\.\d{4} г\. в \d\d:\d\d ч\. Сега тук нищо не работи\.$/.test(await note(1)) || (await note(1)));
  await after("nothing was started", w.calm, async () => [await w.stage(1), await runs()], ["ended", 0]);
  await focus(1);
  await w.type("изтрий всичко");
  await enter();
  await after("nothing can be typed into it", w.calm, async () => [await last(1), await runs()], [before[0], 0]);
  await w.js(`navigator.clipboard.writeText=async t=>{window.copied=t}`);
  const [x, y] = await w.js(`(()=>{const r=[...${w.at(1, ".xterm-rows")}.children].findLast(r=>r.innerText.trimEnd()==="цветно обикновено").getBoundingClientRect();return [r.x+12,r.y+r.height/2]})()`);
  for (const count of [1, 2]) for (const type of ["mousePressed", "mouseReleased"]) await w.mouse(type, x, y, "left", count);
  await w.key("KeyC", "c", 67, 2);
  await check("it can be marked and copied", () => w.js(`window.copied`), "цветно");
  for (const name of ["light", "dark"]) {
    await theme(name);
    await w.drawn();
    await w.picture(`1-before-a-start-${name}`);
  }

  console.log("A start after it, both ways");
  await begin(1); // PowerShell: the text stays above
  await w.idle(1);
  await say(1, `"след пускането"`);
  await w.line(1, "след пускането");
  await w.idle(1);
  const above = (await last(1)).split("\r\n");
  const at = above.findIndex((l) => l.startsWith("──── Дотук е текст отпреди затварянето, "));
  check("above: the earlier text, a line, and what the program draws", [above.slice(0, at).join("\r\n"), above.slice(at).includes("след пускането")], [before[0], true]);
  check("the program got nothing but what was typed after the start", above.slice(at).filter((l) => l.includes("изтрий") || l.includes("[?")).length, 0);
  await check("the line about the earlier text is gone", () => note(1), null);
  await begin(2); // the helper: taken away
  await w.line(2, "<ready>");
  const ends = (text) => text.split("\r\n").map((l) => l.trimEnd());
  await check("away: only what the program draws", async () => ends(await last(2)), ends(before[1]));
  // Up past the empty rows, so that the line between the two is seen.
  const [cx, cy] = await w.js(`(()=>{const b=${w.at(1, ".xterm-screen")}.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
  for (let i = 0; i < 6; i++) await w.send("Input.dispatchMouseEvent", { type: "mouseWheel", x: cx, y: cy, deltaX: 0, deltaY: -100 });
  await steady("the rows of the first panel", () => w.rows(1));
  for (const name of ["light", "dark"]) {
    await theme(name);
    await w.drawn();
    await w.picture(`2-after-a-start-${name}`);
  }

  console.log("Not kept, and forgotten");
  await w.click(`[data-panel="2"] [data-do=keep]`);
  const old = body(2);
  await w.js(`window.closeTerminal("trial-3")`);
  await after("a closed terminal leaves its text", turns, () => plain(body(3)).includes("<screen>"));
  await w.click(`[data-panel="3"] [data-do=close]`);
  await after("forget removes the file of its place alone", turns, files, ["terminal-trial-1.kept", "terminal-trial-2.kept"]);
  await w.js(`window.forget("trial-2")`);
  await add(4, "helper");
  await w.line(4, "<ready>");
  await say(4, "echo тайна");
  await w.line(4, "<тайна>");
  await w.js(`(window.closeTerminal("trial-4"),window.forget("trial-4"))`);
  await after("closed and forgotten at once: it does not come back", turns, files, ["terminal-trial-1.kept"]);
  await w.click(`[data-panel="4"] [data-do=close]`);
  await again();
  await theEarlier(1);
  await after("a place that is not kept is not written, at the closing either", turns, () => [old.length > 0, files()], [true, ["terminal-trial-1.kept"]]);
  await after("and opens empty", w.calm, async () => [await last(2), await note(2)], ["", null]);
  // Of the empty rows under the earlier text some may be gone; that is what they are for.
  const full = (lines) => lines.map((l) => l.trimEnd()).filter(Boolean);
  await check("the text of two times is there together, after the terminal was wider and narrower", async () => full((await last(1)).split("\r\n")).slice(0, full(above).length), full(above));

  console.log("A file that is damaged");
  const { place } = w;
  await w.close(false, true);
  writeFileSync(file(1), readFileSync(file(1)).subarray(0, 200));
  w = await open(pictures, place);
  await theEarlier(1);
  await check("it is told and not shown", async () => [await note(1), await last(1)], ["! Запазеният текст е повреден или в друг вид и не е показан.", ""]);
  await w.picture("3-damaged");
  await again();
  await w.until(`window.told(1).waiting`);
  await after("and told once", turns, async () => [await note(1), files()], [null, ["terminal-trial-1.damaged"]]);

  console.log("A sudden end, by its process number");
  await begin(1);
  await w.idle(1);
  await say(1, `"записано"`);
  await w.line(1, "записано");
  const from = Date.now();
  await until("the file of the first terminal", () => files().includes("terminal-trial-1.kept"));
  const written = wrote(1);
  // By the time of the file itself, and not by when this script saw it.
  check("written while the program runs, within the stated time", written - from < EVERY + 3000 || written - from);
  await say(1, `"загубено"`);
  await w.line(1, "загубено");
  await pause(Math.max(0, written + EVERY / 4 - Date.now()), "a quarter of the stated time, in which nothing may be written");
  check("and not again before that time has passed", [wrote(1) === written, plain(body(1)).includes("загубено")], [true, false]);
  await again(true);
  await theEarlier(1);
  const lost = async () => [(await last(1)).includes("записано"), (await last(1)).includes("загубено"), wrote(1) === written];
  await check("what was kept is there, whole; what came after it is lost", lost, [true, false, true]);
  check("no error on the page", w.problems, []);
  await w.close();
}

/** Starts that fail: the text from before stays in the panel and in its file. */
async function fails() {
  w = await open(pictures);
  console.log(`     the folder of this run: ${w.place}`);
  const told = (n) => w.js(`window.told(${n})`);
  const said = (n) => w.js(`${w.at(n, ".earlier [data-is=said]")}?.innerText.trim() ?? null`);
  const whole = (n) => readFileSync(file(n), "utf8");
  /** Another program at the same place, as when a session is opened again. */
  const change = async (n, program) => {
    await w.js(`(()=>{const s=document.querySelector('[data-panel="${n}"] [data-do=program]');s.value=${JSON.stringify(program)};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
    await w.until(`window.told(${n}).waiting&&window.told(${n}).earlier`);
  };
  /** The program has ended, and the text from before is back. */
  const back = (n) => w.until(`window.told(${n}).stage==="ended"&&!window.told(${n}).waiting&&window.told(${n}).earlier`);
  const failing = async (n) => {
    await start(n);
    await back(n);
  };
  /** The late one has written its words and still runs, in one look at the page: it ends 5 seconds later. */
  const words = () => w.until(`${w.at(2, ".xterm-rows")}?.innerText.includes("приключва с код 1.")&&window.told(2).stage`);
  const FAILED = { stage: "ended", code: 1, waiting: false, startFailed: true, earlier: true };
  const OVER = /^↺ Пускането не успя: програмата приключи с код 1\. Текстът долу е отпреди това, запазен на (\d\d\.\d\d\.\d{4} г\. в \d\d:\d\d ч\.) Сега тук нищо не работи\. Какво написа програмата сега:/;
  const ERROR = "Грешка: няма такъв разговор: 00000000-0000.\nПомощната програма приключва с код 1.";
  const BEFORE = /запазен на (.*? ч\.)/;

  await w.idle(1);
  await say(1, `"$([char]27)[1;38;2;200;60;20mцветно$([char]27)[0m обикновено"`);
  await w.line(1, "цветно обикновено");
  await w.idle(1);
  await add(2, "helper");
  await w.line(2, "<ready>");
  await say(2, "echo Щъркелът ѝ каза № 5");
  await w.line(2, "<Щъркелът ѝ каза № 5>");
  for (const n of [1, 2]) await w.fits(n);
  const two = async () => [await last(1), await last(2)];
  const whole2 = await steady("the text of the two", two);
  await again();
  await theEarlier(2);
  await until("the text of the two", two, (now) => now.join() === whole2.join());
  const shown = [null, ...whole2];
  const kept = [null, whole(1), whole(2)];
  const when = [null, (await note(1)).match(BEFORE)?.[1], (await note(2)).match(BEFORE)?.[1]];
  const colours = await looks(1, "цветно об");
  check("before the failed starts both texts are there", [shown[1].includes("цветно обикновено"), shown[2].includes("<Щъркелът ѝ каза № 5>")], [true, true]);

  for (const [n, how] of [[2, "away"], [1, "above"]]) {
    console.log(`A program that ends at once with code 1, "${how}"`);
    await change(n, "failing-helper");
    await check("the text is there under the other program too", () => last(n), shown[n]);
    for (const time of ["the first time", "a second time in a row"]) {
      await failing(n);
      await check(`${time}: the earlier text is on the screen, whole and alone`, () => last(n), shown[n]);
      await after(`${time}: and in its file, not one byte changed`, turns, () => whole(n) === kept[n]);
      await check(`${time}: the panel says that the start failed, and of when the text is`, async () => (await note(n))?.match(OVER)?.[1] ?? (await note(n)), when[n]);
      await check(`${time}: the words of the program are apart from it`, () => said(n), ERROR);
      await check(`${time}: the window is told`, () => told(n), FAILED);
    }
    const asked = await runs();
    await focus(n);
    await w.type("изтрий всичко");
    await enter();
    await after("nothing can be typed into it", w.calm, async () => [await last(n), await told(n), (await runs()) - asked], [shown[n], FAILED, 0]);
  }
  await check("with the colours it had", () => looks(1, "цветно об"), colours);
  for (const name of ["light", "dark"]) {
    await theme(name);
    await w.drawn();
    await w.picture(`4-after-a-failed-start-${name}`);
  }
  await w.click(`[data-panel="2"] [data-do=head]`);
  await check("a window with a line of its own can offer a new conversation at once", () => w.js(`[...document.querySelectorAll('[data-place="2"] .own button')].map(b=>b.innerText)`), ["Нов разговор", "Пусни отново"]);
  await w.drawn();
  await w.picture("5-the-line-of-the-window");
  await w.click(`[data-panel="2"] [data-do=head]`);

  console.log("Closed and opened once more");
  await again();
  await theEarlier(2);
  await check("both texts are there, and of the same time", async () => [await last(1), await last(2), (await note(1)).match(BEFORE)?.[1], (await note(2)).match(BEFORE)?.[1]], [shown[1], shown[2], when[1], when[2]]);
  check("and in their files", [whole(1) === kept[1], whole(2) === kept[2]], [true, true]);
  await after("no other file", turns, files, ["terminal-trial-1.kept", "terminal-trial-2.kept"]);

  console.log("The window ends in the middle of a start that fails");
  for (const [hard, how] of [[true, "suddenly"], [false, "by its cross"]]) {
    await change(2, "failing-late-helper");
    await start(2);
    const stage = await words();
    check(`${how}: the program was still running`, stage, "alive");
    await again(hard);
    await theEarlier(2);
    await check(`${how}: the earlier text is in the file and on the screen`, async () => [whole(2) === kept[2], await last(2), files().length], [true, shown[2], 2]);
  }

  console.log("The panel is hidden while its program fails");
  await start(2);
  await words();
  await w.click(`[data-panel="2"] [data-do=show]`);
  await back(2);
  await w.click(`[data-panel="2"] [data-do=show]`);
  await w.line(2, "<Щъркелът ѝ каза № 5>");
  await check("the text is there when it is shown", async () => [await last(2), await told(2), whole(2) === kept[2]], [shown[2], FAILED, true]);

  console.log("A program that cannot be started");
  // A program that has just ended can hold its folder for a moment.
  const moved = (from, to) => until(`the folder ${from} to be free`, () => (renameSync(join(w.place, from), join(w.place, to)), true));
  await moved("work", "work-away");
  await start(2);
  await w.until(`window.told(2).stage==="failed"`);
  await moved("work-away", "work");
  await check("the earlier text is shown, and no code is said", async () => [await last(2), /^↺ Пускането не успя\. Текстът долу е отпреди това, запазен на [^:]*:\d\d ч\. Сега тук нищо не работи\.$/.test(await note(2)) || (await note(2)), (await told(2)).startFailed, whole(2) === kept[2]], [shown[2], true, true, true]);

  console.log("Something was typed into a start that ends with an error");
  await w.click(`[data-panel="1"] [data-do=above]`);
  await change(1, "powershell");
  await begin(1);
  await w.idle(1);
  await say(1, `"напечатано"`);
  await w.line(1, "напечатано");
  await w.idle(1);
  await say(1, "exit 5");
  await w.until(`window.told(1).stage==="ended"`);
  const both = await until("the end of the program in the file", () => plain(body(1)), (text) => text.includes("exit 5"));
  const at = both.indexOf(`──── Дотук е текст отпреди затварянето, ${when[1]} ────`);
  check("the file has the earlier text, a line, and what was typed under it", [both.slice(0, at).trimEnd() === plain(kept[1].split("\n").slice(1).join("\n")).trimEnd(), both.slice(at).includes("напечатано"), both.slice(at).includes("exit 5")], [true, true, true]);
  await check("the panel shows the program as it ended, and does not say that the start failed", async () => [(await last(1)).includes("exit 5"), await note(1), (await told(1)).startFailed], [true, null, false]);

  console.log("A start that works");
  await change(2, "helper");
  const from = Date.now();
  await begin(2);
  const runsNow = Date.now();
  await w.line(2, "<ready>");
  await pause(Math.max(0, from + EVERY - 8000 - Date.now()), "a part of the stated time, in which the earlier text has to stay");
  // By the times of the file: a computer that is slow here is no fault of the panel.
  check("the earlier text is in the file while the start can still fail", whole(2) === kept[2] || wrote(2) - from >= EVERY);
  await until("a new text in the file", () => whole(2) !== kept[2]);
  const [least, most] = [wrote(2) - from, wrote(2) - runsNow];
  check("then the new text takes its place, once the stated time has passed", (least >= EVERY && most < EVERY + 5000) || [least, most]);
  await check("and only the new one", () => [plain(body(2)).includes("<ready>"), plain(body(2)).includes("Щъркелът")], [true, false]);
  const more = Date.now();
  await say(2, "echo още");
  await w.line(2, "<още>");

  console.log("A person stops a new start of a program that has worked");
  await w.click(`[data-place="2"] [data-do=end]`);
  await w.click(`[data-place="2"] .question [data-do=yes]`);
  await w.until(`window.told(2).stage==="ended"`);
  // At its end, and not by the clock: that would come later.
  await check("what it showed is kept at its end", () => plain(body(2)).includes("<още>") && wrote(2) - more < EVERY);
  await turns();
  const [worked, workedFile] = [await last(2), whole(2)];
  await begin(2);
  await w.line(2, "<ready>");
  await w.click(`[data-place="2"] [data-do=end]`);
  await w.click(`[data-place="2"] .question [data-do=yes]`);
  await back(2);
  await turns();
  await check("the text from before that start is back, and the file is as it was", async () => [await last(2), whole(2) === workedFile], [worked, true]);
  await check("it is said to be stopped, and not failed", async () => [(await note(2))?.startsWith("↺ Пускането беше спряно. Текстът долу е отпреди това,") || (await note(2)), (await told(2)).startFailed], [true, false]);

  console.log("A place with no text from before");
  await w.js(`(()=>{const s=document.querySelector("#program");s.value="failing-helper";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.until(`document.querySelector('[data-place="3"]')&&window.told(3).stage==="ended"`);
  await check("the words of the program are all there is: in the terminal and in the file", async () => [(await last(3)).includes("няма такъв разговор"), plain(body(3)).includes("няма такъв разговор"), await note(3), await told(3)], [true, true, null, { ...FAILED, earlier: false }]);
  check("no error on the page", w.problems, []);
  await w.close();
}

const middle = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];
const three = (list, unit) => `${list.map((n) => n.toFixed(1)).join(", ")} ${unit}; median ${middle(list).toFixed(1)}, peak ${Math.max(...list).toFixed(1)}`;

async function numbers() {
  w = await open(pictures);
  await w.idle(1);
  // As many lines as a terminal holds, wide, in Cyrillic and in colours.
  await say(1, `1..5200 | % { "$([char]27)[32mред $_$([char]27)[0m " + ('водород ' * 14) }; 'край на многото'`);
  await w.line(1, "край на многото", { flows: true });
  await w.idle(1);
  const times = [];
  for (let i = 0; i < 3; i++) {
    await say(1, `"още ${i}"`);
    await w.line(1, `още ${i}`);
    await w.idle(1);
    times.push(await w.js(`(async()=>{const t=performance.now();let long=0,at=t;const on=()=>{const n=performance.now();long=Math.max(long,n-at);at=n;run&&channel.port2.postMessage(0)};let run=true;const channel=new MessageChannel();channel.port1.onmessage=on;on();await window.keepTerminals();run=false;return [performance.now()-t,long]})()`));
  }
  const lines = plain(body(1)).split("\n");
  check("a full terminal: the last 5000 lines and the screen", [lines.length >= 5000, lines.at(-2) !== undefined, plain(body(1)).includes("край на многото")], [true, true, true]);
  console.log(`     ${lines.length} lines, ${Math.round(statSync(file(1)).size / 1024)} KB`);
  console.log(`     one keeping of a full terminal, from the call to the disk: ${three(times.map((t) => t[0]), "ms")}`);
  console.log(`     the longest time the page stood still in it: ${three(times.map((t) => t[1]), "ms")}`);
  // The lines go on moving while they are read.
  await say(1, `1..3000 | % { "поток $_" }; 'край на потока'`);
  await w.line(1, /^поток \d{3}$/);
  const early = await w.js(`window.keepTerminals().then(()=>true)`);
  const read = plain(body(1)).split("\n");
  const numbers = (word) => read.filter((l) => l.startsWith(`${word} `)).map((l) => Number(l.split(" ")[1]));
  const inOrder = (list) => list.every((n, i) => n === list[0] + i);
  const [older, newer] = [numbers("ред"), numbers("поток")];
  const passed = Number((await w.rows(1)).findLast((r) => /^поток \d+$/.test(r))?.split(" ")[1]);
  check("kept while lines go by: none is missing and none is twice", [early, older.length > 3000, inOrder(older), newer.length > 0, inOrder(newer)], [true, true, true, true, true]);
  console.log(`     ${older.length} lines were read; the program was at line ${newer.at(-1)} at the beginning and at ${passed} after it`);
  await w.line(1, "край на потока", { flows: true });
  await w.idle(1);
  const full = await last(1);
  await again();
  const shown = await w.js(`(async()=>{const t=performance.now();while(!(await window.lastLines("trial-1",3)).includes("край на потока")){if(performance.now()-t>60000)throw new Error("waited 60 s for the text of before");await new Promise(r=>setTimeout(r,5))}return performance.now()-t+t})()`); // fixed: asks again every 5 ms, and measures
  console.log(`     its text is there ${shown.toFixed(0)} ms after the page began to load`);
  // The line about the text takes some rows of the screen, so as many of the oldest go.
  const [now, was] = [(await last(1)).split("\r\n"), full.split("\r\n")];
  check("and all of it comes back, but for a few of the oldest lines", [now.join() === was.slice(-now.length).join(), was.length - now.length <= 10], [true, true]);
  console.log(`     ${was.length - now.length} of the oldest lines are not there`);
  await w.close();
}

async function rest() {
  w = await open(pictures);
  await w.idle(1);
  const ids = family(w.pid).map((p) => p.id);
  const used = () => {
    const ask = `(Get-Process -Id ${ids} -ErrorAction SilentlyContinue | % { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum`;
    return Number(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", ask], { encoding: "utf8" }).trim().replace(",", "."));
  };
  // Longer than the time between two keepings, so that the last one is over.
  await pause(EVERY + 3000, "the last keeping is over: rest is measured");
  const found = { on: [], off: [] };
  for (let i = 0; i < 3; i++)
    for (const mode of ["on", "off"]) {
      if ((await w.js(`document.querySelector('[data-panel="1"] [data-do=keep]').checked`)) !== (mode === "on")) await w.click(`[data-panel="1"] [data-do=keep]`);
      await pause(500, "the change itself is not measured");
      const [from, begun] = [used(), Date.now()];
      await pause(6000, "the time that is measured");
      found[mode].push(((used() - from) / (Date.now() - begun)) * 100);
    }
  for (const mode of ["on", "off"]) console.log(`     one terminal at rest, keeping ${mode}: ${three(found[mode], "% of one core")}`);
  await w.close();
}

try {
  if (what) await { measure: numbers, rest, fails }[what]();
  else {
    await trials();
    await fails();
  }
} catch (e) {
  all.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
await check("nothing is left of the window", leftOver, []);
process.exit(all.finish(what ? undefined : 74));
