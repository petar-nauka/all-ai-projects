// Pictures for a program in a terminal, in the built trial window: `npm run trial:pictures`. The
// clipboard is not read and not written: the page is given what a clipboard would give, and what
// Windows says of a dropped file. The pictures are made up. An argument is a folder for pictures
// of the window.
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, statSync, truncateSync, writeFileSync } from "node:fs";
import { rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { deflateSync } from "node:zlib";
import { pasted } from "./pasted.mjs";
import { checks, tail, until } from "./wait.mjs";
import { leftOver, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const [BEGIN, END] = ["\x1b[200~", "\x1b[201~"];
const MB = 1024 * 1024;
const all = checks();
const { check, after } = all;

/** A real PNG of one colour. */
function png(wide, high) {
  const crcOf = (bytes) => {
    let crc = ~0;
    for (const byte of bytes) {
      crc ^= byte;
      for (let i = 0; i < 8; i++) crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
    }
    return ~crc >>> 0;
  };
  const part = (name, data) => {
    const all = Buffer.concat([Buffer.alloc(4), Buffer.from(name), data, Buffer.alloc(4)]);
    all.writeUInt32BE(data.length);
    all.writeUInt32BE(crcOf(all.subarray(4, -4)), all.length - 4);
    return all;
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(wide);
  head.writeUInt32BE(high, 4);
  head.set([8, 2], 8);
  const row = Buffer.concat([Buffer.alloc(1), Buffer.alloc(wide * 3, 0x55)]);
  const rows = deflateSync(Buffer.concat(Array(high).fill(row)));
  return Buffer.concat([Buffer.from("\x89PNG\r\n\x1a\n", "latin1"), part("IHDR", head), part("IDAT", rows), part("IEND", Buffer.alloc(0))]);
}
const PICTURE = png(320, 200);

let w;
const place = mkdtempSync(join(tmpdir(), "desk-terminal-trial-снимки тук-"));
console.log(`     the folder of this run: ${place}`);
const folder = join(place, "pictures");
const kept = (n) => (existsSync(folder) ? readdirSync(folder) : []).filter((f) => f.startsWith(`picture-trial-${n}.`)).map((f) => join(folder, f));
const file = join(place, "work", "pasted.txt");
/** The program that takes pastes, in panel 2 and later in panel 3 too. */
const second = pasted(() => w, all, file, 2);
const third = pasted(() => w, all, second, 3);
/** A path as it goes in. */
const path = (of) => `${BEGIN}"${of}"${END}`;
const focus = (n) => w.js(`${w.at(n, "textarea")}.focus()`);
const enter = () => w.key("Enter", "Enter", 13);
const add = async (n, program, line) => {
  await w.js(`(()=>{const s=document.querySelector("#program");s.value=${JSON.stringify(program)};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.line(n, line);
};
const bytes = (data) => `Uint8Array.from(atob("${data.toString("base64")}"),c=>c.charCodeAt(0))`;
/** What the clipboard would give: a text, and files with their kinds. */
const paste = (n, { text, files = [] }) =>
  w.js(`(()=>{const d=new DataTransfer();${text === undefined ? "" : `d.setData("text/plain",${JSON.stringify(text)});`}
    ${files.map(([data, type]) => `d.items.add(new File([${bytes(data)}],"image.png",{type:"${type}"}));`).join("")}
    ${w.at(n, "textarea")}.dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}))})()`);
/** What Tauri says to the page when Windows drops files over the middle of a panel. */
const drop = (n, paths) =>
  w.js(`(()=>{const b=${w.at(n, ".screen")}.getBoundingClientRect(),r=devicePixelRatio;
    return window.__TAURI_INTERNALS__.invoke("plugin:event|emit_to",{target:{kind:"Webview",label:"main"},event:"tauri://drag-drop",
      payload:{paths:${JSON.stringify(paths)},position:{x:(b.x+b.width/2)*r,y:(b.y+b.height/2)*r}}})})()`);
const notice = (n) => w.js(`${w.at(n, ".notice .words")}?.innerText ?? null`);
/** The line that comes next, after the last one was closed. Read and closed in one: a line that is no
 * refusal goes by itself after 8 seconds. */
const said = async (n) => {
  const text = await w.until(`(()=>{const e=${w.at(n, ".notice .words")},text=e?.innerText;if(text)${w.at(n, "[data-do=hush]")}.click();return text})()`);
  await w.until(`!${w.at(n, ".notice")}`);
  return text;
};
const refuses = async (what, n, how, words) => {
  const before = readdirSync(folder).length;
  await how();
  const line = await said(n);
  check(`${what}: refused in words`, words.test(line) || line);
  await second.nothing("  and nothing goes in, nothing is kept", () => [readdirSync(folder).length], [before]);
};
const last = (n) => w.js(`window.lastLines("trial-${n}",100)`);

try {
  mkdirSync(folder);
  w = await open(pictures, place);
  await w.idle(1);
  await add(2, "paste-helper", "<ready>");

  console.log("A paste into a program that is given pictures");
  await focus(2);
  // When the line about it comes and when it goes, by the clock of the page.
  await w.js(`(()=>{window.lines=[];const now=()=>!!${w.at(2, ".notice")};let is=now();new MutationObserver(()=>now()!==is&&(is=!is,window.lines.push(performance.now()))).observe(document.body,{childList:true,subtree:true})})()`);
  await paste(2, { files: [[PICTURE, "image/png"]] });
  // Typed at once, before the picture is on the disk.
  await w.type("ab");
  await enter();
  const line = await until("the line about it", () => notice(2));
  await w.line(2, "<Enter>");
  const hides = (n) =>
    w.js(`(()=>{const a=${w.at(n, ".notice")}.getBoundingClientRect(),r=[...${w.at(n, ".xterm-rows")}.children].findLast(r=>r.innerText.trim()).getBoundingClientRect();return a.top<r.bottom&&r.top<a.bottom})()`);
  await check("the line does not hide the last rows, on a screen that is almost empty", () => hides(2), false);
  await w.picture("1-pasted");
  const [one, ...others] = kept(2);
  check("there is one file, with the same picture", [others.length, readFileSync(one).equals(PICTURE)], [0, true]);
  check("its path has a space and Cyrillic letters", / /.test(one) && /[а-я]/.test(one));
  await second.gets("the path goes in as one paste with quotes, with no Enter, before what was typed after it", `${path(one)}ab\r`);
  check("a line says what happened", line, "Картината е запазена като файл и пътят ѝ е поставен. Enter не е натиснат.");
  const stood = await w.until(`window.lines.length>1&&window.lines[1]-window.lines[0]`);
  check("  and it goes by itself", (stood > 7000 && stood < 12_000) || stood);
  const size = await w.js(`${w.at(2, ".screen")}.clientHeight`);
  for (const [name, data, type, end] of [["JPEG", Buffer.from("ffd8ffe000104a464946", "hex"), "image/jpeg", ".jpg"], ["GIF", Buffer.from("GIF89a...."), "image/gif", ".gif"], ["WebP", Buffer.from("RIFF....WEBPVP8 "), "image/webp", ".webp"]]) {
    const before = kept(2);
    await paste(2, { files: [[data, type]] });
    await said(2);
    const one = kept(2).find((f) => !before.includes(f));
    await second.gets(`${name}: a file of its kind, and its path`, path(one), () => [one?.endsWith(end)], [true]);
  }
  await paste(2, { text: "само текст" });
  await second.gets("a text goes in as before", `${BEGIN}само текст${END}`);
  let before = kept(2).length;
  await paste(2, { text: "клетка\tот таблица", files: [[PICTURE, "image/png"]] });
  await second.gets("a text with a picture of it: the text", `${BEGIN}клетка\tот таблица${END}`, () => [kept(2).length], [before]);
  await after("  and nothing is said", w.calm, () => notice(2), null);

  console.log("The right button; what the clipboard would give is played by the page");
  await w.js(`(()=>{navigator.clipboard.readText=async()=>window.clip??"";
    navigator.clipboard.read=async()=>{window.reads=(window.reads??0)+1;return window.empty?[]:[{types:["text/html","image/png"],getType:async t=>new Blob([${bytes(PICTURE)}],{type:t})}]}})()`);
  const right = async (n) => {
    const [x, y] = await w.js(`(()=>{const b=${w.at(n, ".screen")}.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
    await w.mouse("mousePressed", x, y, "right");
    await w.mouse("mouseReleased", x, y, "right");
  };
  before = kept(2);
  await right(2);
  await said(2);
  const fromButton = kept(2).find((f) => !before.includes(f));
  await second.gets("a picture: its path", path(fromButton));
  await w.js(`window.clip="текст"`);
  await right(2);
  await second.gets("a text: the text, and no picture is asked for", `${BEGIN}текст${END}`, async () => [await w.js(`window.reads`)], [1]);
  await w.js(`[window.clip,window.empty]=["",true]`);
  await right(2);
  await second.nothing("nothing in the clipboard: nothing", async () => [await notice(2)], [null]);

  console.log("A file dropped from Windows");
  const mine = join(place, "work", "Моя снимка O'K.PNG");
  const bare = join(process.env.SystemRoot, "none.webp");
  writeFileSync(mine, PICTURE);
  before = kept(2).length;
  await drop(2, [mine]);
  const stays = await said(2);
  check("the line says that the file stays", stays, "Пътят на картината е поставен, файлът остава, където е. Enter не е натиснат.");
  await second.gets("its own path goes in, and nothing is copied", path(mine), () => [kept(2).length], [before]);
  await drop(2, [bare]);
  await said(2);
  await second.gets("a path with no space goes in with no quotes", `${BEGIN}${bare}${END}`);

  console.log("What is refused");
  await refuses("a file that is no picture", 2, () => drop(2, [join(place, "work", "notes.txt")]), /^Тук стават само картини PNG, JPEG, GIF и WebP\. Нищо не е поставено\.$/);
  await refuses("two files", 2, () => drop(2, [mine, mine]), /^Картините се дават една по една\./);
  await refuses("two pictures", 2, () => paste(2, { files: [[PICTURE, "image/png"], [PICTURE, "image/png"]] }), /^Картините се дават една по една\./);
  await refuses("a copied file that is no picture", 2, () => paste(2, { files: [[Buffer.from("x"), "application/pdf"]] }), /^Тук стават само картини/);
  await refuses("a picture of another kind", 2, () => paste(2, { files: [[Buffer.from("<svg/>"), "image/svg+xml"]] }), /^Това не е картина PNG, JPEG, GIF или WebP\. Нищо не е поставено\.$/);
  const large = `(()=>{const d=new DataTransfer(),b=new Uint8Array(${20 * MB}+EXTRA);b.set(${bytes(PICTURE)});d.items.add(new File([b],"image.png",{type:"image/png"}));
    ${w.at(2, "textarea")}.dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}))})()`;
  const sent = () => w.js(`performance.getEntriesByType("resource").filter(e=>decodeURIComponent(e.name).endsWith("|keep_picture")).length`);
  const times = await sent();
  await refuses("a byte over 20 MB", 2, () => w.js(large.replace("EXTRA", "1")), /^Картината е по-голяма от 20 MB\. Нищо не е поставено\.$/);
  await after("  the page does not even send it", w.calm, async () => [times > 0, await sent()], [true, times]);
  const straight = await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-terminal|keep_picture",new Uint8Array(${20 * MB + 1}),{headers:{place:"trial-2"}}).then(()=>"kept",e=>e)`);
  check("  the Rust side refuses it too", straight, "Картината е по-голяма от 20 MB.");
  before = kept(2);
  const from = Date.now();
  await w.js(large.replace("EXTRA", "0"));
  await w.until(`!!${w.at(2, ".notice")}`);
  const took = Date.now() - from;
  await said(2);
  const whole = kept(2).find((f) => !before.includes(f));
  await second.gets("exactly 20 MB go in", path(whole), () => [statSync(whole).size], [20 * MB]);
  console.log(`     20 MB in about ${took} ms`);
  const size2 = kept(2).reduce((sum, f) => sum + statSync(f).size, 0);
  truncateSync(whole, 20 * MB + 200 * MB - size2 - PICTURE.length + 1);
  const full = { files: [[PICTURE, "image/png"]] };
  await refuses("over 200 MB for all of one terminal", 2, () => paste(2, full), /^Запазените картини на този терминал не може да са повече от 200 MB\. Нищо не е поставено\.$/);
  await check("the terminal keeps its size under a line", () => w.js(`${w.at(2, ".screen")}.clientHeight`), size);

  console.log("The removal");
  await add(3, "paste-helper", "<ready>");
  await paste(3, full);
  await said(3);
  await third.gets("another terminal gets its own", path(kept(3)[0]));
  await w.js(`window.forgetPictures("trial-2")`);
  await check("the pictures of this terminal are gone, those of another stay", () => [kept(2).length, kept(3).length], [0, 1]);
  check("the dropped file is where it was", readFileSync(mine).equals(PICTURE));
  await paste(2, full);
  await w.until(`!!${w.at(2, ".notice")}`);
  await check("the line does not hide the last rows of a full screen", () => hides(2), false);
  await said(2);
  await second.gets("and there is room again", path(kept(2)[0]), () => [kept(2).length], [1]);

  console.log("Programs that get none");
  await second.obeys("-", "<paste off>");
  await refuses("a program that has stopped understanding a paste, a picture", 2, () => paste(2, full), /^Програмата сега не приема поставяне\. Нищо не е поставено\./);
  await refuses("  a dropped file", 2, () => drop(2, [mine]), /^Програмата сега не приема поставяне\./);
  // A prompt of its width now: PowerShell draws a letter in the wrong place at one that was made narrower.
  await focus(1);
  await w.type("'нов ред'");
  await enter();
  await w.line(1, "нов ред");
  await w.idle(1);
  const prompt = (await last(1)).trimEnd();
  await refuses("a plain PowerShell, a picture", 1, () => paste(1, full), /^Този терминал приема само текст, без картини и файлове\. Нищо не е поставено\.$/);
  await drop(1, [mine]);
  await w.until(`!!${w.at(1, ".notice")}`);
  await w.picture("2-refused");
  const dropped = await said(1);
  check("  a dropped file", /само текст/.test(dropped) || dropped);
  const letter = async () => {
    await focus(1);
    await w.type("y");
    await until("the letter at the prompt", () => last(1), (text) => text.trimEnd().endsWith("y"));
  };
  await after("  its line is as it was", letter, async () => (await last(1)).trimEnd(), `${prompt} y`);
  await w.key("Backspace", "Backspace", 8);
  await w.idle(1);
  await focus(3);
  await w.key("KeyC", "c", 67, 2);
  await w.until(`!!${w.at(3, "[data-stage=ended]")}`);
  await refuses("a program that has ended", 3, () => paste(3, full), /^Тук няма работеща програма\./);
  await w.click(`[data-place="3"] [data-do=start]`);
  await w.started(3);
  await w.line(3, "<ready>");
  const had = kept(3);
  await paste(3, full);
  await said(3);
  await third.gets("started again: it is given them", path(kept(3).find((f) => !had.includes(f))));

  console.log("Alt+V, at which the program reads the clipboard itself");
  await w.click(`[data-panel="3"] [data-do=close]`);
  await check("a panel closed for good leaves none", () => kept(3).length, 0);
  await add(4, "keys-helper", "<ready>");
  await focus(4);
  const keys = tail(join(place, "work", "keys.txt"));
  for (const [layout, key] of [["the English", "v"], ["the Bulgarian", "ж"]]) {
    await w.key("KeyV", key, 86, 1);
    await check(`with ${layout} layout on the page: the key V with Alt`, keys.now, "86 118 alt\n");
    keys.took("86 118 alt\n");
  }
  // The other way in which a program can read its keys: as a terminal of Unix writes them.
  await focus(2);
  await w.key("KeyV", "ж", 86, 1);
  await second.gets("a program that reads signs and not keys: ESC and v", "\x1bv");
  await second.nothing("and no program got more than this");
  await focus(1);
  await w.type(`$k=Add-Type -PassThru -Name K -Namespace T -MemberDefinition '[DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint t);'; 'layout {0:X4}' -f ($k::GetKeyboardLayout(0).ToInt64() -band 0xffff)`);
  await enter();
  const on = await w.line(1, /^layout [0-9A-F]{4}$/);
  console.log(`     Windows had the ${on === "layout 0402" ? "Bulgarian" : on === "layout 0409" ? "English" : "other"} layout on (${on}); it is only read`);
  check("no error on the page", w.problems, []);
  await w.close();
} catch (e) {
  all.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
await check("nothing is left of the window", leftOver, []);
// `rmSync`, which the window script uses, leaves a folder with Cyrillic letters and says nothing
// (Node 24.12). This is the folder that this run made above.
await rm(place, { recursive: true, force: true, maxRetries: 20, retryDelay: 500 });
process.exit(all.finish(59));
