// Pictures that are pasted or dropped into a message: `npm run trial:pictures`. With a folder as
// an argument the pictures of the window are kept there. Codex is played by the stand-in. The
// clipboard of Windows is neither read nor written: the page gets an event with made-up data. A
// drop is told to the window in place of Windows.
import { mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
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
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const all = (selector, what = `textContent.replace(/\\s+/g," ").trim()`) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.${what})`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
/** The larger view, with the picture in it: before that it takes no place. */
const opened = () => w.until(`document.querySelector("dialog[data-is=picture][open] img")?.getBoundingClientRect().height>50`);
const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
const line = () => w.js(`document.querySelector(".write textarea").value`);
const enter = () => w.key("Enter", "Enter", 13);
const escape = () => w.key("Escape", "Escape", 27);
const tab = (modifiers) => w.key("Tab", "Tab", 9, modifiers);
/** The hour in the name of a pasted one is left out. */
const plain = (all) => all.map((one) => one.replace(/поставена в \d\d:\d\d( ч\.)?/, "поставена"));
const names = async () => plain(await all(".pictures .called span"));
const count = (n) => w.until(`document.querySelectorAll(".pictures li").length===${n}`);
const refused = () => all("[data-is=refused] p");
const on = () => w.js(`document.activeElement?.dataset.do ?? document.activeElement?.localName`);
const look = (theme) => w.js(`(()=>{for(const s of document.querySelectorAll(".look select"))if([...s.options].some((o)=>o.value===${q(theme)})){s.value=${q(theme)};s.dispatchEvent(new Event("change",{bubbles:true}))}})()`);

/** Made-up pictures, drawn by the page itself: name, kind, width, height. */
const draw = (key, type, width, height) =>
  w.js(`(async()=>{const c=document.createElement("canvas");c.width=${width};c.height=${height};const x=c.getContext("2d");
    x.fillStyle="#eef2f8";x.fillRect(0,0,c.width,c.height);x.fillStyle="#2b5fc1";x.fillRect(0,0,c.width,c.height/12);
    x.fillStyle="#1b1f24";x.font=c.height/16+"px Segoe UI";for(let i=0;i<9;i++)x.fillText("${key}, измислен ред "+(i+1),c.width/20,c.height*(0.2+i*0.085));
    const b=new Uint8Array(await (await new Promise(r=>c.toBlob(r,"${type}"))).arrayBuffer());(window.made??={})["${key}"]=b;
    let s="";for(let i=0;i<b.length;i+=30000)s+=String.fromCharCode(...b.subarray(i,i+30000));return btoa(s)})()`);
/** What a paste gives the page: [name, kind, key of a drawn one or the bytes as numbers]. */
const paste = (files, words = "") =>
  w.js(`(()=>{const d=new DataTransfer();${words ? `d.setData("text/plain",${q(words)});` : ""}
    for(const [name,type,data,length] of ${q(files)}){let b=typeof data==="string"?window.made[data]:new Uint8Array(length??data.length);if(typeof data!=="string")b.set(data);d.items.add(new File([b],name,{type}))}
    const e=new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true});document.querySelector(".write textarea").dispatchEvent(e);return e.defaultPrevented})()`);
const PNG = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
const drag = (is, paths, x, y) => w.js(`window.__TAURI_INTERNALS__.invoke("trial_drag",${q({ is, paths, x, y })})`);
const middle = (selector) => w.js(`(()=>{const b=document.querySelector(${q(selector)}).getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
const homes = () => readdirSync(join(w.place, "homes")).sort((a, b) => a - b).map((key) => readFileSync(join(w.place, "homes", key), "utf8"));
const asked = (n, method) =>
  readFileSync(join(homes()[n - 1], "record.jsonl"), "utf8").split("\n").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7))).filter((m) => m.method === method).map((m) => m.params);
const sent = (params) => params.input.map((one) => one.text ?? one.url);
let last = 0;
async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++last}"].front`);
  await appears(".panel[data-ready=true]");
}
async function empty() {
  for (let n = (await names()).length; n; n--) await w.click(".pictures li:first-child [data-do=detach]");
  await w.click(".write textarea");
  await w.key("KeyA", "a", 65, 2);
  await w.key("Delete", "Delete", 46);
}
/** The files under this folder that hold these bytes. */
function holding(folder, bytes, found = []) {
  for (const one of readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, one.name);
    if (one.isDirectory()) holding(path, bytes, found);
    else
      try {
        if (statSync(path).size < 200e6 && readFileSync(path).includes(bytes)) found.push(path.slice(w.place.length + 1));
      } catch {
        // The browser has it open for itself alone: its locks, and the cookies, of which there are none.
        if (!/LOCK$|Cookies/.test(one.name)) found.push(`not read: ${path}`);
      }
  }
  return found;
}

try {
  w = await open(pictures, undefined, { DESK_CODEX_TRIAL_DROPS: "1" });
  await w.send("Emulation.setDeviceMetricsOverride", { width: 900, height: 640, deviceScaleFactor: 1, mobile: false });
  await begin("by-words");
  const shot = await draw("екран", "image/png", 1280, 720);
  const photo = await draw("снимка", "image/jpeg", 600, 900);
  const web = await draw("страница", "image/webp", 320, 200);
  const gif = Buffer.from("R0lGODlhAQABAIAAAP///wAAACwAAAAAAQABAAACAkQBADs=", "base64");
  const files = join(w.place, "от проводника");
  mkdirSync(files);
  const file = (name, bytes) => (writeFileSync(join(files, name), bytes), join(files, name));

  console.log("A paste");
  await w.click(".write textarea");
  await w.insert("виж тези");
  check("a picture is taken, and the browser does nothing more with it", await paste([["image.png", "image/png", "екран"]]));
  await count(1);
  const kb = `${Math.round(Buffer.from(shot, "base64").length / 1024)} KB`;
  check("a screenshot has a name of its own, and its size", plain(await all(".pictures .called")), [`поставена 1280 × 720, ${kb}`]);
  check("the small picture is that one", await w.js(`(()=>{const i=document.querySelector(".pictures img");return [i.naturalWidth,i.naturalHeight]})()`), [1280, 720]);
  check("a text is left to the browser", [await paste([], "само текст"), (await names()).length], [false, 1]);
  check("of both the text wins", [await paste([["image.png", "image/png", "екран"]], "клетка от таблица"), (await names()).length], [false, 1]);
  check("what is typed stays", await line(), "виж тези");
  await paste([["вчера.jpg", "image/jpeg", "снимка"]]);
  await count(2);
  check("one that was copied as a file keeps its name", (await names())[1], "вчера.jpg");
  await sleep(200);
  await w.picture("1-two-pasted");

  console.log("What is refused");
  await paste([["стара.bmp", "image/bmp", [0x42, 0x4d], 5000]]);
  await appears("[data-is=refused]");
  check("another kind", await refused(), ["стара.bmp: не е добавен. Стават само картини PNG, JPEG, GIF и WebP."]);
  await paste([["договор.png", "image/png", [0x25, 0x50, 0x44, 0x46], 5000]]);
  await w.until(`document.querySelector("[data-is=refused]")?.innerText.includes("договор")`);
  check("one that only calls itself a picture", await refused(), ["договор.png: не е добавен. Стават само картини PNG, JPEG, GIF и WebP."]);
  await paste([["голяма.png", "image/png", PNG, 8 * 1024 * 1024 + 1]]);
  await w.until(`document.querySelector("[data-is=refused]")?.innerText.includes("голяма")`);
  check("one that is too large", await refused(), ["голяма.png: не е добавена. Картината е по-голяма от 8 MB."]);
  await paste([["счупена.png", "image/png", PNG, 5000]]);
  await w.until(`document.querySelector("[data-is=refused]")?.innerText.includes("счупена")`);
  check("one that cannot be opened", await refused(), ["счупена.png: не е добавена. Файлът е повреден и не се отваря като картина."]);
  check("the message is as it was", [await names(), await line()], [["поставена", "вчера.jpg"], "виж тези"]);
  await paste([["три.webp", "image/webp", "страница"], ["бележки.txt", "text/plain", [65]], ["четири.png", "image/png", "екран"], ["пет.png", "image/png", "екран"], ["шест.png", "image/png", "екран"]]);
  await count(5);
  await w.until(`document.querySelectorAll("[data-is=refused] p").length===2`);
  check("five stand in the order in which they came", await names(), ["поставена", "вчера.jpg", "три.webp", "четири.png", "пет.png"]);
  check("the sixth and the text file are named", await refused(), ["бележки.txt: не е добавен. Стават само картини PNG, JPEG, GIF и WebP.", "Най-много 5 картини с едно съобщение. Една картина не е добавена."]);
  await sleep(200);
  await w.picture("2-refused");

  console.log("The larger view and the cross");
  await w.js(`document.querySelector(".pictures li:last-child [data-do=detach]").focus()`);
  await tab(8);
  check("the keyboard reaches the small picture", await on(), "enlarge");
  await enter();
  await opened();
  check("a press shows it larger, with its size", [await text("dialog p"), await w.js(`document.querySelector("dialog img").getBoundingClientRect().width>500`)], [`пет.png 1280 × 720, ${kb}`, true]);
  check("the whole of it is in the window", await w.js(`(()=>{const b=document.querySelector("dialog").getBoundingClientRect(),i=document.querySelector("dialog img").getBoundingClientRect(),r=document.querySelector("dialog .buttons").getBoundingClientRect();return b.top>=0&&b.bottom<=innerHeight&&b.right<=innerWidth&&r.bottom<=b.bottom&&Math.abs(i.width/i.height-1280/720)<0.02})()`));
  await look("dark");
  await sleep(200);
  await w.picture("3-larger");
  await look("light");
  for (let i = 0; i < 3; i++) await tab();
  check("the keyboard stays in it", await w.js(`!document.querySelector(".write textarea").matches(":focus")&&!document.querySelector(".pictures :focus")`));
  await escape();
  await goes("dialog");
  check("Escape closes it, and the keyboard is where it was", [await on(), (await names()).length], ["enlarge", 5]);
  await w.click(".pictures li:nth-child(2) [data-do=enlarge]");
  await opened();
  check("a tall one fits too", await w.js(`(()=>{const b=document.querySelector("dialog").getBoundingClientRect(),i=document.querySelector("dialog img").getBoundingClientRect(),r=document.querySelector("dialog .buttons").getBoundingClientRect();return b.top>=0&&b.bottom<=innerHeight&&i.top>=b.top&&r.bottom<=b.bottom})()`));
  await w.click("[data-do=picture-remove]");
  await goes("dialog");
  check("it can be taken away from there", [await names(), await on()], [["поставена", "три.webp", "четири.png", "пет.png"], "textarea"]);
  check("then what was refused is no news", await has("[data-is=refused]"), false);
  await w.js(`document.querySelector(".pictures li:nth-child(3) [data-do=detach]").focus()`);
  await enter();
  await count(3);
  check("the cross takes it away, also from the keyboard", await names(), ["поставена", "три.webp", "пет.png"]);

  console.log("A send");
  await w.click(".write textarea");
  await enter();
  await w.until(`document.querySelector(".person")&&document.querySelector(".panel[data-turn=none]")`);
  check("Codex gets the text and the same bytes, in their order", sent(asked(1, "turn/start").at(-1)), ["виж тези", `data:image/png;base64,${shot}`, `data:image/webp;base64,${web}`, `data:image/png;base64,${shot}`]);
  check("the names stand in the conversation", plain(await all(".person .with")), ["Картина: поставена", "Картина: три.webp", "Картина: пет.png"]);
  check("the line is empty", [await line(), await has(".pictures")], ["", false]);
  await paste([["image.png", "image/png", "екран"]]);
  await enter();
  await w.until(`document.querySelectorAll(".person").length===2&&document.querySelector(".panel[data-turn=none]")`);
  check("Enter right after a paste waits for the picture", sent(asked(1, "turn/start").at(-1)), [`data:image/png;base64,${shot}`]);
  await w.click(".write textarea");
  await w.insert("с нея");
  await paste([["счупена.png", "image/png", PNG, 5000]]);
  await enter();
  await appears("[data-is=refused]");
  await sleep(1700);
  check("and one that is refused only now holds the message", [asked(1, "turn/start").length, await line()], [2, "с нея"]);
  await enter();
  await w.until(`document.querySelectorAll(".person").length===3&&document.querySelector(".panel[data-turn=none]")`);
  check("the next Enter sends it without the picture", [sent(asked(1, "turn/start").at(-1)), await has("[data-is=refused]")], [["с нея"], false]);

  await paste([["image.png", "image/png", "екран"], ["image.png", "image/png", "страница"], ["image.png", "image/png", "екран"]]);
  await count(3);
  await w.click(".pictures li:nth-child(2) [data-do=detach]");
  await count(2);
  await w.click(".pictures li:nth-child(2) [data-do=detach]");
  await count(1);
  check("of several with one name the cross takes its own", await w.js(`document.querySelector(".pictures img").naturalWidth`), 1280);
  await paste([["image.png", "image/png", "страница"]]);
  await count(2);
  await w.click(".pictures li:nth-child(1) [data-do=detach]");
  await count(1);
  check("also the first", await w.js(`document.querySelector(".pictures img").naturalWidth`), 320);
  await empty();

  console.log("While Codex works");
  await w.click(".write textarea");
  await w.insert("wait");
  await enter();
  await appears(".panel[data-turn=works]");
  await paste([["image.png", "image/png", "екран"]]);
  await count(1);
  await w.insert("ето как изглежда");
  await enter();
  await w.until(`document.querySelectorAll(".person").length===5`);
  await appears(".panel[data-turn=none]");
  check("it goes to the turn that goes on, with the picture", [asked(1, "turn/steer").map(sent), asked(1, "turn/start").length], [[["ето как изглежда", `data:image/png;base64,${shot}`]], 4]);

  console.log("A drop");
  const [x, y] = await middle(".list");
  const one = file("от проводника.jpg", Buffer.from(photo, "base64"));
  await drag("over", [], x, y);
  await appears("[data-is=held]");
  check("while it is held over the panel the page says what a drop does", await text("[data-is=held]"), "Пусни картината тук, за да я добавиш към съобщението.");
  await drag("gone", [], 0, 0);
  await goes("[data-is=held]");
  const [barX, barY] = await middle("#add");
  await drag("over", [], barX, barY);
  await sleep(150);
  check("not when it is held elsewhere", await has("[data-is=held]"), false);
  await drag("dropped", [one], barX, barY);
  await sleep(300);
  check("and a drop elsewhere adds nothing", await has(".pictures"), false);
  // Listened to by the page beside the panel: what it is told and what it can ask for.
  await w.js(`(()=>{const {invoke,transformCallback}=window.__TAURI_INTERNALS__;window.asks=[];const real=window.fetch;window.fetch=(a,b)=>{window.asks.push([String(a),b&&typeof b.body==="string"?b.body:""]);return real(a,b)}})()`);
  await w.js(`document.querySelector("[data-do=model]").focus()`);
  await drag("over", [], x, y);
  await appears("[data-is=held]");
  await drag("dropped", [one], x, y);
  await count(1);
  check("a drop on the panel adds it, and the keyboard is in the line", [await names(), await has("[data-is=held]"), await on()], [["от проводника.jpg"], false, "textarea"]);
  check("the page asked for a number", await w.js(`window.asks.filter(([a])=>a.includes("take_dropped")).map(([,b])=>Object.keys(JSON.parse(b)))`), [["number"]]);
  check("the same number is given once", await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|take_dropped",JSON.parse(window.asks.find(([a])=>a.includes("take_dropped"))[1])).then(()=>"given",(e)=>e)`), "unread");
  const folder = join(files, "папка.png");
  mkdirSync(folder);
  await drag("dropped", [file("тайна.png", "password: измислена"), folder, file("огромна.png", Buffer.concat([Buffer.from(PNG), Buffer.alloc(8 * 1024 * 1024)])), join(files, "няма.png"), file("анимация.gif", gif)], x, y);
  await count(2);
  check("what is no picture is refused in words, and the rest is taken", [await names(), await refused()], [
    ["от проводника.jpg", "анимация.gif"],
    ["тайна.png: не е добавен. Стават само картини PNG, JPEG, GIF и WebP.", "папка.png: не е добавен. Стават само картини PNG, JPEG, GIF и WebP.", "огромна.png: не е добавена. Картината е по-голяма от 8 MB.", "няма.png: не е добавен. Файлът не можа да бъде прочетен."],
  ]);
  // The refusals have been in sight long enough.
  await sleep(1700);
  await enter();
  await w.until(`document.querySelectorAll(".person").length===6&&document.querySelector(".panel[data-turn=none]")`);
  check("Codex gets it as it is on the disk", sent(asked(1, "turn/start").at(-1)), [`data:image/jpeg;base64,${photo}`, `data:image/gif;base64,${gif.toString("base64")}`]);

  console.log("A model that takes no pictures, and care");
  await paste([["image.png", "image/png", "екран"]]);
  await count(1);
  await w.click("[data-do=model]");
  await appears("[data-model=stand-in-mini]");
  await w.click("[data-model=stand-in-mini]");
  await appears("[data-is=blind]");
  check("it is said, and it is not sent", [await text("[data-is=blind]"), await w.js(`document.querySelector("[data-do=say]").disabled`)], ["Моделът stand-in-mini не приема картини. Избери друг или ги махни.", true]);
  await empty();
  // A part from the middle: the beginning is the same in many pictures.
  await sleep(500);
  const bytes = Buffer.from(shot, "base64").subarray(3000, 3060);
  const found = [...holding(w.place, bytes), ...holding(w.place, Buffer.from(shot.slice(6000, 6080)))];
  const home = homes()[0].slice(w.place.length + 1);
  check("no file of the window holds a pasted picture; only the stand-in, as Codex, wrote what it got", found.filter((path) => !path.startsWith(home)), []);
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
