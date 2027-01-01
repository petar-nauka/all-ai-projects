// A file or a picture of the project that the window gives to a conversation: `npm run trial:given`.
// With a folder as an argument the pictures of the window are kept there. Codex is played by the
// stand-in, and the clipboard is not touched.
import { existsSync, readdirSync, readFileSync } from "node:fs";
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
const q = JSON.stringify;
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const all = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.textContent.replace(/\\s+/g," ").trim())`);
const line = () => w.js(`document.querySelector(".write textarea").value`);
const caret = () => w.js(`(()=>{const t=document.querySelector(".write textarea");return [t.selectionStart,t.selectionEnd]})()`);
const marks = () => all(".marks mark");
const paths = () => all("[data-is=files] code");
const names = () => all(".pictures .called span");
const count = (n) => w.until(`document.querySelectorAll(".pictures li").length===${n}`);
const enter = () => w.key("Enter", "Enter", 13);
const look = (theme) => w.js(`(()=>{for(const s of document.querySelectorAll(".look select"))if([...s.options].some((o)=>o.value===${q(theme)})){s.value=${q(theme)};s.dispatchEvent(new Event("change",{bubbles:true}))}})()`);
const homes = () => readdirSync(join(w.place, "homes")).sort((a, b) => a - b).map((key) => readFileSync(join(w.place, "homes", key), "utf8"));
const asked = (method, n = 1) =>
  readFileSync(join(homes()[n - 1], "record.jsonl"), "utf8").split("\n").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7))).filter((m) => m.method === method).map((m) => m.params);
const inputs = () => asked("turn/start").map((p) => p.input.map((one) => one.text ?? one.url));
/** What the window calls, with its answer or the words of the refusal. */
const call = (what, path, place = "trial-1") => w.js(`window.desk.${what}(${q(place)},${q(path)}).then(a=>a,e=>[e instanceof Error,e.message])`);
/** Through the row of the trial window, as the user does it. */
async function give(path) {
  await w.js(`(()=>{const s=document.querySelector("#given");s.value=${q(path)};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#give");
  await w.until(`document.querySelector("[data-is=given]").textContent`);
  return w.js(`document.querySelector("[data-is=given]").textContent`);
}
const GIVEN = "Дадено е на разговора. Нищо не е изпратено.";
let last = 0;
async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.until(`document.querySelector('[data-tab="${++last}"].front')&&document.querySelector(".panel[data-ready=true]")`);
}
async function empty() {
  for (let n = (await names()).length; n; n--) await w.click(".pictures li:first-child [data-do=detach]");
  await w.click(".write textarea");
  await w.key("KeyA", "a", 65, 2);
  await w.key("Delete", "Delete", 46);
}

try {
  w = await open(pictures);
  await w.send("Emulation.setDeviceMetricsOverride", { width: 900, height: 640, deviceScaleFactor: 1, mobile: false });
  await begin("given");
  const home = homes()[0];
  const project = join(home, "Моят проект");
  const whole = (path) => join(project, path);

  console.log("A file in the line");
  check("into an empty line, although nobody was in it", [await give("план за снимките.md"), await line(), await marks()], [GIVEN, "@план за снимките.md ", ["@план за снимките.md"]]);
  check("the path that Codex gets stands under the line", await paths(), [whole("план за снимките.md")]);
  check("the keyboard is not taken", await w.js(`document.activeElement.id`), "give");
  await w.click(".write textarea");
  await w.insert("виж и ");
  check("the caret stood behind it", await line(), "@план за снимките.md виж и ");
  for (let i = 0; i < 6; i++) await w.key("ArrowLeft", "ArrowLeft", 37);
  check("at the caret, in the middle", [await give("бележки/списък.md"), await line(), await caret()], [GIVEN, "@план за снимките.md @списък.md виж и ", [32, 32]]);
  check("another of the same name is told by its folder", [await give("снимки/списък.md"), await line()], [GIVEN, "@план за снимките.md @списък.md @снимки/списък.md виж и "]);
  check("each is one piece", [await marks(), await paths()], [["@план за снимките.md", "@списък.md", "@снимки/списък.md"], ["план за снимките.md", "бележки/списък.md", "снимки/списък.md"].map(whole)]);
  await sleep(150);
  await w.picture("line-with-files");
  await w.click(".write textarea");
  await w.key("End", "End", 35);
  for (let i = 0; i < 6; i++) await w.key("Backspace", "Backspace", 8);
  await w.key("Backspace", "Backspace", 8);
  await w.key("Backspace", "Backspace", 8);
  check("Backspace takes it whole, as one that was chosen from the list", [await line(), (await marks()).length], ["@план за снимките.md @списък.md ", 2]);
  check("nothing was sent, and Codex was asked for nothing", [asked("turn/start").length, asked("fuzzyFileSearch").length], [0, 0]);
  await w.insert("сравни ги");
  await enter();
  await w.until(`document.querySelector(".person")&&document.querySelector(".panel[data-turn=none]")`);
  check("the Enter of the person sends the whole paths", inputs().at(-1), [`"${whole("план за снимките.md")}" "${whole("бележки/списък.md")}" сравни ги`]);

  console.log("The marked part of a text, and the list of @");
  await w.insert("едно две три");
  await w.js(`document.querySelector(".write textarea").setSelectionRange(5,8)`);
  await give("бележки/списък.md");
  check("a marked text is not replaced", await line(), "едно две @списък.md три");
  await empty();
  await w.type("виж @рила");
  await w.until(`document.querySelector("[data-menu=files] [data-file]")`);
  check("a call while the list is open closes it and leaves the letters", [await call("nameFile", "бележки/списък.md"), await line(), await has("[data-menu=files]")], ["put", "виж @рила @списък.md ", false]);
  await empty();

  console.log("What is refused");
  const REFUSED = [
    ["../Друг проект/чужда бележка.md", "Файлът не е в папката на проекта."],
    [join(home, "Друг проект", "чужда бележка.md"), "Файлът не е в папката на проекта."],
    ["връзка/чужда бележка.md", "Това е връзка към място извън папката на проекта."],
    [".env", "Файловете .env пазят ключове и не се дават на сесия."],
    ["скриптове/.env", "Файловете .env пазят ключове и не се дават на сесия."],
    [".git/config", "Файловете в папката .git не се дават на сесия."],
    ["бележки", "Това е папка, а не файл."],
    ["няма.md", "Файлът вече го няма или не се чете."],
  ];
  for (const [path, why] of REFUSED) {
    check(`${path.startsWith(home) ? "a whole path of another project" : path}: refused in words`, await call("nameFile", path), [true, why]);
    const name = path.split(/[\\/]/).at(-1);
    check("and as a picture too", await call("addPicture", path), [true, `${name}: ${why}`]);
  }
  check("the line is as it was", [await line(), await has(".pictures"), await has("[data-is=refused]")], ["", false, false]);
  check("a whole path of this project is taken", [await call("nameFile", whole("README.md")), await line()], ["put", "@README.md "]);
  await empty();

  console.log("A picture");
  await w.click(".write textarea");
  await w.insert("какво има тук");
  check("a picture stands above the line, with its name", [await give("снимки/Изгрев.png"), await names(), await line()], [GIVEN, ["Изгрев.png"], "какво има тук"]);
  check("it is drawn", await w.js(`(()=>{const i=document.querySelector(".pictures img");return i.complete&&i.naturalWidth>0})()`));
  await sleep(200);
  await w.picture("line-with-picture");
  await look("dark");
  await sleep(200);
  await w.picture("line-with-picture-dark");
  await look("light");
  check("nothing was sent", asked("turn/start").length, 1);
  check("a file that only calls itself a picture", await give("снимки/договор.png"), "договор.png: не е добавен. Стават само картини PNG, JPEG, GIF и WebP.");
  check("one that is too large", await give("снимки/огромна.png"), "огромна.png: не е добавена. Картината е по-голяма от 8 MB.");
  check("one of another folder", await give("../Друг проект/чужда.png"), "чужда.png: Файлът не е в папката на проекта.");
  check("one behind a link that leads out", await give("връзка/чужда.png"), "чужда.png: Това е връзка към място извън папката на проекта.");
  check("they are not in the message", [await names(), await has("[data-is=refused]")], [["Изгрев.png"], false]);
  await w.click(".write textarea");
  await enter();
  await w.until(`document.querySelectorAll(".person").length===2&&document.querySelector(".panel[data-turn=none]")`);
  const bytes = readFileSync(whole("снимки/Изгрев.png")).toString("base64");
  check("the Enter of the person sends it, as it is on the disk", inputs().at(-1), ["какво има тук", `data:image/png;base64,${bytes}`]);
  const five = ["Изгрев.png", "Изгрев 2.png", "Изгрев 3.png", "Изгрев 4.png", "Изгрев 5.png"];
  check("five at once, in their order", [await w.js(`Promise.all(${q(five)}.map(n=>window.desk.addPicture("trial-1","снимки/"+n)))`), await names()], [Array(5).fill("put"), five]);
  check("the sixth is refused", [await give("снимки/Изгрев.png"), (await names()).length], ["Най-много 5 картини с едно съобщение. Една картина не е добавена.", 5]);
  await empty();
  await w.js(`void (window.last=window.desk.addPicture("trial-1","снимки/Изгрев.png"))`);
  await enter();
  await w.until(`document.querySelectorAll(".person").length===3&&document.querySelector(".panel[data-turn=none]")`);
  check("an Enter right after waits for the picture", [await w.js(`window.last`), inputs().at(-1)], ["put", [`data:image/png;base64,${bytes}`]]);

  console.log("A conversation that is not on the page, and one that does not run");
  await w.click(".write textarea");
  await w.insert("после");
  await begin("echo");
  const slow = [five[1], five[0], ...five.slice(2)];
  check("a file, a picture and a sixth picture go to the one that is named", [await call("nameFile", "README.md"), await w.js(`Promise.all(${q([...slow, five[0]])}.map(n=>window.desk.addPicture("trial-1","снимки/"+n).then(a=>a,e=>e.message)))`)], ["put", [...Array(5).fill("put"), "Най-много 5 картини с едно съобщение. Една картина не е добавена."]]);
  check("the one on the page gets nothing", [await line(), await has(".pictures")], ["", false]);
  await w.click('[data-tab="1"] [data-do=front]');
  await w.until(`document.querySelector(".pictures")`);
  check("in the order in which they were given, although the first is the largest", await names(), slow);
  check("they are there when it comes back, behind what was typed", [await line(), (await names()).length, await marks()], ["после @README.md ", 5, ["@README.md"]]);
  check("nothing was sent", asked("turn/start").length, 3);
  check("no such conversation", [await call("nameFile", "README.md", "trial-9"), await call("addPicture", "снимки/Изгрев.png", "trial-9")], ["notRunning", "notRunning"]);
  await w.js(`document.querySelector("#own").click()`);
  await w.click("[data-own=end]");
  await w.until(`document.querySelector(".panel [data-do=end-yes]")||document.querySelector("[data-own=start]")`);
  if (await has("[data-do=end-yes]")) await w.click("[data-do=end-yes]");
  await w.until(`document.querySelector("[data-own=start]")`);
  check("one whose server has ended gets nothing", [await call("nameFile", "README.md"), await call("addPicture", "снимки/Изгрев.png"), await line()], ["notRunning", "notRunning", "после @README.md "]);
  check("nothing on the disk was changed", [existsSync(whole("снимки/Изгрев.png")), readdirSync(join(home, "Друг проект")).sort()], [true, ["чужда бележка.md", "чужда.png"]]);
  check("the page had no error", w.problems, []);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
} finally {
  if (w) {
    const these = family(w.pid);
    await w.close();
    check("nothing is left of the window", await left(these), []);
  }
}
console.log(`${checks - failed} of ${checks} checks passed`);
process.exit(failed ? 1 : 0);
