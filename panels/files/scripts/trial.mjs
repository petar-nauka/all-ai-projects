// Opens the built trial window on generated folders and works in it: `npm run trial`.
// The mouse and the keys go through the debugging port of WebView2, which is open only for
// these starts. Everything is made in a temporary folder and removed at the end; with a folder
// as an argument the pictures of the window are kept there.
import { execFileSync, spawn } from "node:child_process";
import { appendFileSync, chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, renameSync, rmdirSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { createServer as createHttp } from "node:http";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { crc32, deflateSync } from "node:zlib";
import { colours, THEMES } from "../../terminal/scripts/colours.mjs";
import { PATIENCE } from "../../terminal/scripts/wait.mjs";
import { forms } from "./forms.mjs";
import { contrast, pictureOf, SEVEN_THEMES, wear } from "./looks.mjs";

const panel = resolve(import.meta.dirname, "..");
/** Another build of the same window, to measure one beside the other. */
const program = process.env.DESK_FILES_TRIAL_PROGRAM ?? join(panel, "target/release/desk-files-trial.exe");
const pictures = process.argv[2] && resolve(process.argv[2]);
const place = mkdtempSync(join(tmpdir(), "desk-files-trial-"));
// Written down before anything else, so that a run that was ended can still be cleaned up after.
const folders = join(panel, "target/trial-folders.txt");
appendFileSync(folders, `${new Date().toISOString()} made ${place}\n`);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
/** For one question to the page, which may be a whole search through 10,000 files on a busy computer. */
const LONGEST = 600_000;

let failed = 0;
let passed = 0;
function check(what, seen, expected = true) {
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  ok ? passed++ : failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

/** Waits for an answer, and not for ever: a window or a program that is silent is a failure. */
const soon = (what, answer, ms = PATIENCE) => {
  let timer;
  const late = new Promise((_, no) => (timer = setTimeout(() => no(new Error(`no answer: ${what}`)), ms)));
  return Promise.race([answer, late]).finally(() => clearTimeout(timer));
};

const freePort = () =>
  new Promise((r) => {
    const s = createServer().listen(0, "127.0.0.1", () => {
      const { port } = s.address();
      s.close(() => r(port));
    });
  });

/** Another program: it does on the disk what it is told and answers when that was done. */
const OTHER = `
import ctypes, json, os, sys, time
def write(path, text): open(path, "wb").write(text.encode("utf-8"))
def many(folder, count, pause):
    for i in range(count):
        write(os.path.join(folder, f"много {i:03}.md"), "текст")
        time.sleep(pause)
held = {}
def hold(path, text):
    k = ctypes.WinDLL("kernel32", use_last_error=True)
    k.CreateFileW.restype = ctypes.c_void_p
    h = ctypes.c_void_p(k.CreateFileW(path, 0x40000000, 0, None, 2, 0x80, None))
    data = text.encode("utf-8"); n = ctypes.c_ulong()
    assert k.WriteFile(h, data, len(data), ctypes.byref(n), None)
    k.FlushFileBuffers(h); held[path] = (k, h)
def free(path): k, h = held.pop(path); k.CloseHandle(h)
def anew(path, text): os.remove(path); write(path, text)
does = dict(write=write, many=many, hold=hold, free=free, anew=anew, rename=os.rename, remove=os.remove, folder=os.mkdir, unfolder=os.rmdir)
for line in sys.stdin:
    what, *given = json.loads(line)
    begun = time.time()
    try: does[what](*given); error = None
    except Exception as e: error = repr(e)
    print(json.dumps([begun * 1000, time.time() * 1000, error]), flush=True)
`;
function another() {
  const child = spawn("py", ["-X", "utf8", "-u", "-c", OTHER], { stdio: ["pipe", "pipe", "inherit"] });
  running.push(child);
  const waiting = [];
  let rest = "";
  child.stdout.on("data", (d) => {
    const lines = (rest + d).split("\n");
    rest = lines.pop();
    for (const line of lines) waiting.shift()(JSON.parse(line));
  });
  const tell = async (...what) => {
    const answer = new Promise((r) => {
      waiting.push(r);
      child.stdin.write(`${JSON.stringify(what)}\n`);
    });
    const [begun, done, error] = await soon(`the other program, ${what[0]}`, answer);
    if (error) throw new Error(`the other program: ${what[0]}: ${error}`);
    return { begun, done };
  };
  return { tell, end: () => child.stdin.end() };
}

const running = [];
/** Starts the window. `chosen` is the answer in place of the folder dialog. `hosts` says where the
 * browser looks for the names of sites. With `locked`, what the rules of the page refuse is kept
 * in `refused`, and is no error. */
async function start(chosen, data = join(place, "данни"), { hosts, locked = false } = {}) {
  const port = await freePort();
  const env = {
    ...process.env,
    DESK_FILES_TRIAL_DATA_DIR: data,
    DESK_FILES_TRIAL_CHOSEN: chosen,
    DESK_FILES_TRIAL_LINKS: `${data} връзки.txt`,
    // Gets the number of the program itself.
    DESK_QUIET_PID_FILE: `${data} номер.txt`,
    // Never the Recycle Bin of the user.
    DESK_FILES_TRIAL_BIN: `${data} кошче`,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}${hosts ? ` --host-resolver-rules="${hosts}"` : ""}`,
  };
  mkdirSync(env.DESK_FILES_TRIAL_BIN, { recursive: true });
  rmSync(env.DESK_QUIET_PID_FILE, { force: true });
  // On a desktop of Windows that is not shown: `child` is the launcher, project-desk/quiet/README.md.
  const child = spawn(resolve(import.meta.dirname, "../../../quiet/target/release/desk-quiet.exe"), [program], { env, stdio: "ignore" });
  running.push(child);
  const ended = new Promise((r) => child.on("exit", r));
  let target;
  for (const from = Date.now(); !target && Date.now() - from < PATIENCE; ) {
    try {
      target = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === "page");
    } catch {}
    if (!target) await sleep(50);
  }
  if (!target) throw new Error("the window did not open");
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  let id = 0;
  const asked = [];
  const refused = [];
  const waiting = new Map();
  ws.onmessage = (m) => {
    const d = JSON.parse(m.data);
    waiting.get(d.id)?.(d.result ?? d);
    if (d.method === "Runtime.exceptionThrown") check("no error on the page", d.params.exceptionDetails.exception?.description, null);
    if (d.method === "Runtime.consoleAPICalled" && d.params.type === "error") check("no error in the console", d.params.args.map((a) => a.value ?? a.description).join(" "), null);
    if (d.method === "Network.requestWillBeSent") {
      const { url, method } = d.params.request;
      // Before a call to the Rust side the browser sometimes asks whether it may.
      if (method !== "OPTIONS" || !url.startsWith("http://ipc.localhost/")) asked.push(url);
    }
    if (d.method === "Log.entryAdded" && d.params.entry.level === "error" && locked) refused.push(d.params.entry.text);
    else if (d.method === "Log.entryAdded" && d.params.entry.level === "error") check("no error in the log", d.params.entry.text, null);
  };
  // A press that closes the window can end it before the browser has answered to the press.
  let gone = false;
  ws.onclose = () => {
    gone = true;
    for (const answer of waiting.values()) answer({ gone });
  };
  const send = (method, params = {}) =>
    soon(
      `${method} ${params.expression ?? ""}`,
      new Promise((r) => {
        if (gone) return r({ gone });
        waiting.set(++id, r);
        ws.send(JSON.stringify({ id, method, params }));
      }),
      LONGEST,
    );
  const js = async (expression) => {
    const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.gone) throw new Error(`the window is gone: ${expression}`);
    if (r.error) throw new Error(`${expression}: ${r.error.message}`);
    if (r.exceptionDetails) throw new Error(`${expression}: ${r.exceptionDetails.exception?.description}`);
    return r.result.value;
  };
  const until = async (expression) => {
    for (const from = Date.now(); Date.now() - from < PATIENCE; await sleep(25)) if (await js(`!!(${expression})`)) return;
    // What there was instead: a failure that comes once in many runs is otherwise not understood.
    const says = await js(`document.body.innerText.replace(/\\s+/g," ").slice(0,600)`);
    await picture(`late-${port}`);
    throw new Error(`waited too long for ${expression}; picture late-${port}; the window shows: ${says}`);
  };
  const click = async (selector) => {
    await until(`document.querySelector(${JSON.stringify(selector)})`);
    const [x, y] = await js(
      `(()=>{const e=document.querySelector(${JSON.stringify(selector)});e.scrollIntoView({block:"nearest",inline:"nearest"});const b=e.getBoundingClientRect(),top=Math.max(0,b.y),low=Math.min(innerHeight,b.bottom);return [b.x+Math.min(b.width/2,60),(top+low)/2]})()`,
    );
    const mouse = (type, buttons) => send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
    await mouse("mousePressed", 1);
    await mouse("mouseReleased", 0);
    await sleep(50);
  };
  // modifiers: 2 is Ctrl, 8 is Shift
  const key = async (code, name, number, modifiers = 0) => {
    const k = { code, key: name, windowsVirtualKeyCode: number, modifiers };
    await send("Input.dispatchKeyEvent", { type: name === "Enter" ? "keyDown" : "rawKeyDown", ...(name === "Enter" && { text: "\r" }), ...k });
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
    await sleep(50);
  };
  const type = async (text) => {
    await send("Input.insertText", { text });
    await sleep(50);
  };
  const picture = async (name, dark = false) => {
    if (!pictures) return;
    const features = [{ name: "prefers-color-scheme", value: dark ? "dark" : "light" }];
    await send("Emulation.setEmulatedMedia", { features });
    await sleep(120);
    const { data } = await send("Page.captureScreenshot");
    writeFileSync(join(pictures, `${name}.png`), Buffer.from(data, "base64"));
    await send("Emulation.setEmulatedMedia", { features: [] });
  };
  await send("Runtime.enable");
  await send("Log.enable");
  await until(`document.querySelector("#sample")`);
  const cross = () => execFileSync("taskkill", ["/PID", `${child.pid}`], { stdio: "ignore" }); // without /F: the cross of the window
  const close = async () => {
    cross();
    await soon("the window closes", ended);
    ws.close();
    await sleep(500);
  };

  // What a person does, by the names on the screen.
  const row = (path) => `[data-path=${JSON.stringify(path)}]`;
  const find = (path) =>
    js(`(async()=>{const l=document.querySelector(".list"); if(!l) return false;
      for(let y=0;y<=l.scrollHeight;y+=l.clientHeight){
        if(document.querySelector(${JSON.stringify(row(path))}))return true;
        l.scrollTop=y; await new Promise(r=>requestAnimationFrame(()=>setTimeout(r)));}
      return !!document.querySelector(${JSON.stringify(row(path))})})()`);
  const pick = async (path) => {
    // The rows may still be on their way.
    let there = false;
    for (const from = Date.now(); !there && Date.now() - from < PATIENCE; ) there = (await find(path)) || (await sleep(50));
    if (!there) throw new Error(`no row ${path}`);
    await click(row(path));
  };
  const front = () => js(`document.querySelector(".tab.front")?.dataset.doc`);
  const open = async (path) => {
    await pick(path);
    await until(`document.querySelector(".tab.front")?.dataset.doc===${JSON.stringify(path)} && !/Отваря/.test(document.querySelector(".state").innerText)`);
    await sleep(60);
  };
  const saying = () => js(`document.querySelector(".state").innerText`);
  const save = async () => {
    await key("KeyS", "с", 83, 2);
    await until(`!/Записва/.test(document.querySelector(".state").innerText)`);
  };
  const end = () => key("End", "End", 35, 2);
  const typeAtEnd = async (text) => {
    await click(".text .cm-content");
    await end();
    await type(text);
  };
  const shown = () => js(`document.querySelector(".text .cm-content").innerText`);
  /** The addresses that the window would have opened in the browser. */
  const links = () => (existsSync(env.DESK_FILES_TRIAL_LINKS) ? readFileSync(env.DESK_FILES_TRIAL_LINKS, "utf8").trim().split("\n") : []);
  const pid = Number(readFileSync(env.DESK_QUIET_PID_FILE, "utf8"));
  return { child, pid, port, links, send, asked, refused, js, until, click, key, type, picture, close, cross, ended, pick, open, front, saying, save, typeAtEnd, shown, find };
}

const rows = `[...document.querySelectorAll(".row[data-path]")].map(r=>r.dataset.path)`;
const count = `document.querySelectorAll(".row").length`;
const text = (selector) => `document.querySelector(${JSON.stringify(selector)})?.innerText`;
const tabs = `[...document.querySelectorAll(".tab")].map(t=>t.dataset.doc)`;
/** In a window so low that not all fits: which of these buttons cannot be scrolled into sight and
 * pressed there, and whether anything of the place is drawn over the line under the editor. */
const hiddenButtons = (place) => `(()=>{const at=document.querySelector("${place}"),low=document.querySelector(".editor footer").getBoundingClientRect();
  const over=[...at.querySelectorAll("*")].some(e=>{for(let p=e.parentElement;p!==at.parentElement;p=p.parentElement)if(getComputedStyle(p).overflowY!=="visible")return false;return e.getBoundingClientRect().bottom>low.top+1});
  const hidden=[...at.querySelectorAll("button[data-way]")].filter(b=>{b.scrollIntoView({block:"nearest"});const r=b.getBoundingClientRect();return r.bottom>low.top+1||!b.contains(document.elementFromPoint(r.x+r.width/2,r.bottom-3))}).map(b=>b.dataset.way);
  return {hidden,over,texts:Math.round(at.querySelector(".both").getBoundingClientRect().height)>=90}})()`;
const call = (command, given) =>
  `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(given)}).then(()=>"allowed",e=>e?.code??"refused")`;
const BOM = "\u{feff}";

const parts = {
  async tree() {
    const root = join(place, "Дърво");
    const w = await start(root);
    await w.picture("1-start");
    await w.click("#choose");
    await w.until(`${rows}.length>3`);
    check("only the first level is there", (await w.js(rows)).every((p) => !p.includes("/")));
    const folder = "Много файлове";
    await w.pick(folder);
    await w.until(`document.querySelector(".all").offsetHeight>=10000*26`);
    const most = await w.js(`Math.ceil(document.querySelector(".list").clientHeight/26)+13`);
    check(`10,000 files, no more than ${most} rows on the page`, (await w.js(count)) <= most);
    await w.js(`document.querySelector(".list").scrollTop=130000`);
    await sleep(100);
    check("in the middle too", await w.js(`${count}<=${most} && ${rows}.length>10`));
    await w.picture("2-tree");
    await w.js(`document.querySelector(".list").focus()`);
    await w.key("End", "End", 35);
    const last = await w.js(`document.querySelector(".row.chosen").dataset.path`);
    check("End goes to the last row and shows it", (await w.js(rows)).includes(last) && !last.startsWith(`${folder}/`));
    await w.find(folder);
    await w.click(`[data-path="${folder}"]`);
    check("a click closes the folder", (await w.js(rows)).some((p) => p.startsWith(`${folder}/`)), false);

    await w.key("ArrowRight", "ArrowRight", 39);
    await w.until(`${rows}.some(p=>p.startsWith("${folder}/"))`);
    await w.key("ArrowRight", "ArrowRight", 39);
    const inside = await w.js(`document.querySelector(".row.chosen").dataset.path`);
    check("the right arrow opens and steps in", inside.startsWith(`${folder}/`));
    await w.key("ArrowDown", "ArrowDown", 40);
    check("the down arrow goes on", (await w.js(`document.querySelector(".row.chosen").dataset.path`)) !== inside);
    await w.key("ArrowLeft", "ArrowLeft", 37);
    check("the left arrow goes to the folder", await w.js(`document.querySelector(".row.chosen").dataset.path`), folder);
    await w.key("ArrowLeft", "ArrowLeft", 37);
    check("and closes it", (await w.js(rows)).some((p) => p.startsWith(`${folder}/`)), false);

    check("a junction is shown as a link", await w.js(`(()=>{const r=document.querySelector('[data-path="Навън"]');return [r.classList.contains("link"),r.innerText.includes("връзка")]})()`), [true, true]);
    await w.pick("Навън");
    check("and is not opened", (await w.js(rows)).some((p) => p.startsWith("Навън/")), false);
    await w.close();
  },

  async edit() {
    const root = join(place, "Дърво");
    const w = await start(root, join(place, "данни 2"));
    await w.click("#choose");
    await w.pick("Особени случаи");
    for (const [name, mark, end] of [["С BOM.md", BOM, null], ["Редове CRLF.md", "", "\r\n"], ["Редове LF.md", "", "\n"]]) {
      const path = `Особени случаи/${name}`;
      const before = readFileSync(join(root, path));
      await w.open(path);
      check(`${name}: opened and saved`, await w.saying(), "✓ Записано");
      await w.typeAtEnd("Нов ред: ѝ, „кавички“ и №");
      check("the bar says that it is not saved", await w.saying(), "● Не е записано");
      await w.key("Enter", "Enter", 13);
      await w.type("край");
      await w.save();
      check("Ctrl+S on a Bulgarian layout saves", await w.saying(), "✓ Записано");
      const after = readFileSync(join(root, path));
      const ending = end ?? (before.includes("\r\n") ? "\r\n" : "\n");
      check("the bytes on disk: what was, and only the new text", after.equals(Buffer.concat([before, Buffer.from(`Нов ред: ѝ, „кавички“ и №${ending}край`)])));
      check("BOM as before", after.toString().startsWith(BOM), mark === BOM);
    }

    const [one, two] = ["Особени случаи/Редове LF.md", "Особени случаи/С BOM.md"];
    const disk = readFileSync(join(root, one));
    await w.open(one);
    await w.typeAtEnd(" НЕЗАПИСАНО");
    await w.open(two);
    check("another tab shows another text", (await w.shown()).includes("НЕЗАПИСАНО"), false);
    await w.open(one);
    check("text that is not saved stays", (await w.shown()).includes("НЕЗАПИСАНО"));
    check("three tabs, no file twice", (await w.js(tabs)).length, 3);
    await w.click(".text .cm-content");
    await w.key("KeyZ", "з", 90, 2);
    check("Ctrl+Z on a Bulgarian layout", [(await w.shown()).includes("НЕЗАПИСАНО"), await w.saying()], [false, "✓ Записано"]);
    await w.key("KeyF", "ф", 70, 2);
    check("Ctrl+F opens the search, in Bulgarian", await w.js(`document.querySelector(".cm-search input")?.placeholder`), "Търси");
    await w.type("край");
    await w.key("Enter", "Enter", 13);
    check("and finds", (await w.js(`document.querySelectorAll(".cm-searchMatch").length`)) > 0);
    await w.picture("3-editor");
    await w.picture("4-editor-dark", true);
    await w.key("Escape", "Escape", 27);

    await w.typeAtEnd(" още");
    await w.click(".tab.front .close");
    check("closing asks first", await w.js(text("dialog p")), "„Редове LF.md“ има незаписан текст.");
    await w.picture("5-closing");
    await w.click("[data-answer=stay]");
    check("stay keeps it", [(await w.js(tabs)).includes(one), (await w.shown()).endsWith(" още")], [true, true]);
    await w.click(".tab.front .close");
    await w.click("[data-answer=drop]");
    check("without saving: the tab goes, the disk stays", [(await w.js(tabs)).includes(one), readFileSync(join(root, one)).equals(disk)], [false, true]);

    const old = "Особени случаи/Стара кодировка windows-1251.txt";
    const oldBytes = readFileSync(join(root, old));
    await w.open(old);
    check("windows-1251: for viewing only, and why", [await w.saying(), (await w.js(text(".band"))).includes("не е в UTF-8")], ["Само за преглед", true]);
    check("wrong letters are not hidden", (await w.shown()).includes("\u{fffd}"));
    await w.click("[data-do='1251']");
    await w.until(`document.querySelector("[data-do=utf8]")`);
    const read = (await w.shown()).split("\n").filter(Boolean)[0];
    check("windows-1251 reads correctly", new TextDecoder("windows-1251").decode(oldBytes).includes(read) && /[а-я]{3}/.test(read));
    await w.typeAtEnd("ОПИТ");
    await w.save();
    check("it cannot be typed in or saved", [(await w.shown()).includes("ОПИТ"), readFileSync(join(root, old)).equals(oldBytes)], [false, true]);
    await w.picture("6-viewing");
    await w.open("Особени случаи/Необичайно голям файл.md");
    check("25 MB: only the beginning, for viewing", /голям.*само за преглед.*само началото/s.test(await w.js(text(".band"))));

    chmodSync(join(root, two), 0o444);
    await w.open(two);
    await w.typeAtEnd(" само за четене");
    await w.save();
    check("a read-only file: an error, and the text stays", [/само за четене.*Текстът ти е тук/.test(await w.js(text("footer .bad"))), (await w.shown()).includes(" само за четене"), await w.saying()], [true, true, "● Не е записано"]);
    chmodSync(join(root, two), 0o666);
    await w.save();
    check("and is saved when it can be", await w.saying(), "✓ Записано");

    await w.typeAtEnd(" последно");
    w.cross();
    await w.until(`document.querySelector("[data-leave=save]")`);
    check("the cross of the window asks first", (await w.js(text("dialog p"))).includes("„С BOM.md“"));
    await w.click("[data-leave=save]");
    await w.ended;
    check("save and go: the text is on the disk", readFileSync(join(root, two), "utf8").endsWith(" последно"));
  },

  async conflict() {
    const root = join(place, "Конфликти");
    mkdirSync(root);
    const start0 = `${BOM}едно\r\nдве\r\nтри\r\n`;
    const other = `${BOM}едно\r\nДРУГАТА ПРОГРАМА\r\nтри\r\n`;
    // In a file longer than the window, without a click into the text first.
    writeFileSync(join(root, "дълъг.md"), "ред\r\n".repeat(400));
    const names = ["мое", "копие", "диск", "два пъти", "същото", "изтрит", "развален"].map((n) => `${n}.md`);
    for (const n of names) writeFileSync(join(root, n), start0);
    const on = (n) => readFileSync(join(root, n), "utf8");
    const w = await start(root, join(place, "данни 3"));
    await w.click("#choose");
    /** A new file moves the rows below it, also just before a click. The tree has it soon. */
    const calm = () => sleep(800);
    /** Opens, types, lets another program write, and saves. */
    const meet = async (n, theirs) => {
      await calm();
      await w.open(n);
      await w.typeAtEnd("МОЕТО");
      theirs();
      await w.save();
    };
    const theirs = (n, t = other) => () => writeFileSync(join(root, n), t);

    await w.open("дълъг.md");
    await w.key("End", "End", 35, 2);
    await w.type("край");
    await w.save();
    check("a long file: it can be typed in as soon as it is open", on("дълъг.md") === `${"ред\r\n".repeat(400)}край`);
    const at = () => w.js(`Math.round(document.querySelector(".cm-scroller").scrollTop)`);
    await w.js(`document.querySelector(".cm-scroller").scrollTop=3000`);
    await sleep(100);
    const before = await at();
    await w.open("мое.md");
    await w.open("дълъг.md");
    await sleep(100);
    check("back in its tab: the same place in the text", [before > 2000, Math.abs((await at()) - before) < 30], [true, true]);
    await w.click(".tab.front .close");
    await w.click(".tab.front .close");

    await meet("мое.md", theirs("мое.md"));
    check("changed on disk: nothing is written", on("мое.md"), other);
    check("it is said", (await w.js(text(".say"))).includes("Друга програма е променила файла"));
    await w.until(`document.querySelectorAll(".cm-mergeView .cm-changedLine").length>1`);
    check("both texts are shown, with the difference", await w.js(`[...document.querySelectorAll(".cm-mergeView .cm-content")].map(e=>[e.innerText.includes("ДРУГАТА ПРОГРАМА"),e.innerText.includes("МОЕТО")])`), [[true, false], [false, true]]);
    await w.picture("7-conflict");
    await w.picture("8-conflict-dark", true);
    // The window of the program has more above and under the editor than this one: 300 leaves
    // here about what 520, its smallest, leaves there.
    for (const height of [520, 300]) {
      await w.send("Emulation.setDeviceMetricsOverride", { width: 720, height, deviceScaleFactor: 1, mobile: false });
      await sleep(300);
      check(`720 by ${height}: every way can be reached, and none lies on the line of the file`, await w.js(hiddenButtons(".conflict")), { hidden: [], over: false, texts: true });
      await w.picture(`conflict-low-${height}`);
    }
    await w.send("Emulation.clearDeviceMetricsOverride");
    await sleep(200);
    await w.save();
    check("Ctrl+S again writes nothing either", on("мое.md"), other);
    await w.click("[data-way=later]");
    check("back to the text: mine is there and not saved", [(await w.shown()).includes("МОЕТО"), await w.saying(), on("мое.md")], [true, "● Не е записано", other]);
    await w.save();
    await w.click("[data-way=mine]");
    await w.until(`!document.querySelector(".conflict")`);
    check("write mine: mine is on the disk, with BOM and CRLF", [on("мое.md"), await w.saying()], [`${start0}МОЕТО`, "✓ Записано"]);
    await w.typeAtEnd(" ОЩЕ");
    await w.save();
    check("and the next save goes on from there", on("мое.md"), `${start0}МОЕТО ОЩЕ`);

    writeFileSync(join(root, "копие (моето копие).md"), "заето");
    await meet("копие.md", theirs("копие.md"));
    await w.click("[data-way=copy]");
    await w.until(`document.querySelectorAll('[data-doc="копие (моето копие 2).md"]').length`);
    check("save a copy: a free name, mine in it, with BOM and CRLF", [on("копие (моето копие 2).md"), on("копие (моето копие).md"), on("копие.md")], [`${start0}МОЕТО`, "заето", other]);
    await calm();
    await w.open("копие.md");
    check("the tab of the file shows the disk", [(await w.shown()).includes("ДРУГАТА ПРОГРАМА"), await w.saying()], [true, "✓ Записано"]);

    await meet("диск.md", theirs("диск.md"));
    await w.click("[data-way=disk]");
    check("take the disk: its text is in the editor, and the disk is as it was", [(await w.shown()).includes("ДРУГАТА ПРОГРАМА"), (await w.shown()).includes("МОЕТО"), await w.saying(), on("диск.md")], [true, false, "✓ Записано", other]);
    await w.click(".text .cm-content");
    await w.key("KeyZ", "z", 90, 2);
    check("Ctrl+Z brings mine back", [(await w.shown()).includes("МОЕТО"), await w.saying()], [true, "● Не е записано"]);

    await meet("два пъти.md", theirs("два пъти.md"));
    const third = `${BOM}ТРЕТА ВЕРСИЯ\r\n`;
    writeFileSync(join(root, "два пъти.md"), third);
    await w.click("[data-way=mine]");
    await w.until(`document.querySelector(".cm-mergeView .cm-content").innerText.includes("ТРЕТА ВЕРСИЯ")`);
    check("changed again meanwhile: the new difference, nothing written", on("два пъти.md"), third);
    await w.click("[data-way=later]");

    await meet("същото.md", theirs("същото.md", `${start0}МОЕТО`));
    check("the other program wrote the same: no question", [await w.js(`!!document.querySelector(".conflict")`), await w.saying()], [false, "✓ Записано"]);

    await meet("изтрит.md", () => unlinkSync(join(root, "изтрит.md")));
    check("the file is gone: said, and not made silently", [(await w.js(text(".say"))).includes("вече го няма"), existsSync(join(root, "изтрит.md"))], [true, false]);
    await w.click("[data-way=again]");
    await w.until(`!document.querySelector(".conflict")`);
    check("made again with my text", on("изтрит.md"), `${start0}МОЕТО`);

    await meet("развален.md", () => writeFileSync(join(root, "развален.md"), Buffer.from([0xc2, 0xee, 0xe4, 0xe0])));
    check("it is no longer UTF-8: only a copy is offered", await w.js(`[...document.querySelectorAll("[data-way]")].map(b=>b.dataset.way)`), ["copy", "later"]);
    await w.click("[data-way=copy]");
    await w.until(`document.querySelectorAll('[data-doc="развален (моето копие).md"]').length`);
    check("the copy has mine, the file is as the other left it", [on("развален (моето копие).md"), readFileSync(join(root, "развален.md")).length], [`${start0}МОЕТО`, 4]);
    check("no temporary file is left", readdirSync(root).filter((n) => n.endsWith(".tmp")), []);
  },

  async names() {
    const root = join(place, "Имена");
    mkdirSync(join(root, "Папка/Вътре"), { recursive: true });
    mkdirSync(join(root, "node_modules"));
    writeFileSync(join(root, "Папка/Вътре/Водород и клетки.md"), "текст");
    writeFileSync(join(root, "node_modules/водород.md"), "");
    const w = await start(root, join(place, "данни 4"));
    await w.click("#choose");
    const enter = async (name) => {
      await w.js(`document.querySelector("#desk-files-name").select()`);
      await w.type(name);
      await w.key("Enter", "Enter", 13);
      await sleep(150);
    };
    await w.pick("Папка");
    await w.click("[data-do=folder]");
    await enter("Нова папка с име");
    check("a new folder in the chosen one", existsSync(join(root, "Папка/Нова папка с име")));
    await w.click("[data-do=file]");
    await enter("Бележка.md");
    const made = "Папка/Нова папка с име/Бележка.md";
    check("a new file in it, opened", [existsSync(join(root, made)), await w.front()], [true, made]);
    await w.typeAtEnd("мой текст");
    await w.click(`[data-path="${made}"]`);
    await w.key("F2", "F2", 113);
    check("F2 selects the name without its extension", await w.js(`(()=>{const i=document.activeElement;return i.value.slice(i.selectionStart,i.selectionEnd)})()`), "Бележка");
    await enter("Друго име.md");
    const renamed = "Папка/Нова папка с име/Друго име.md";
    check("renamed, and the tab with its text follows", [existsSync(join(root, renamed)), await w.front(), (await w.shown()).includes("мой текст")], [true, renamed, true]);
    await w.pick("Папка");
    await w.key("F2", "F2", 113);
    await enter("Архив");
    check("a folder renamed: the tab follows", await w.front(), renamed.replace("Папка/", "Архив/"));
    await w.save();
    check("and saves to the new place", readFileSync(join(root, renamed.replace("Папка/", "Архив/")), "utf8"), "мой текст");

    await w.click("[data-do=file]");
    await enter("CON.md");
    check("a name that Windows refuses is explained", await w.js(text(".tree .bad")), "„CON“ е запазено от Windows. Избери друго име.");
    await enter("../вън.md");
    check("a name that leads out makes nothing outside", [existsSync(join(root, "../вън.md")), existsSync(join(root, "вън.md"))], [false, false]);
    await w.key("Escape", "Escape", 27);
    writeFileSync(join(root, "Ново отвън.md"), "");
    await w.click("[data-do=refresh]");
    await w.until(`${rows}.includes("Ново отвън.md")`);
    check("the button reads the folders again", true);

    await w.key("KeyP", "п", 80, 2);
    await w.type("клетки водо");
    await w.until(`document.querySelectorAll("#desk-hits li").length`);
    check("Ctrl+P finds by parts of the name, not in node_modules", await w.js(`[...document.querySelectorAll("#desk-hits li")].map(l=>l.innerText)`), ["Водород и клетки.md Архив/Вътре"]);
    await w.picture("9-quick-open");
    await w.key("Enter", "Enter", 13);
    await w.until(`document.querySelector(".tab.front").dataset.doc==="Архив/Вътре/Водород и клетки.md"`);
    check("Enter opens it", [await w.js(`!!document.querySelector("dialog")`), await w.shown()], [false, "текст"]);

    const mark = { size: 1, modified: null, sha256: "0".repeat(64), stamp: "" };
    for (const [what, command, given, code] of [
      ["read outside the folder", "plugin:desk-files|read", { root: 1, path: "../../x" }, "outsideRoot"],
      ["read a full path", "plugin:desk-files|read", { root: 1, path: "C:\\Windows\\win.ini" }, "outsideRoot"],
      ["save outside", "plugin:desk-files|save", { root: 1, path: "../x", version: mark, text: "" }, "outsideRoot"],
      ["use a folder that was not allowed", "plugin:desk-files|read", { root: 99, path: "x" }, "unknownRoot"],
      ["allow a folder itself", "plugin:desk-files|allow", { folder: "C:\\" }, "refused"],
      ["run a program", "plugin:shell|execute", { program: "cmd", args: [] }, "refused"],
      ["change the title", "plugin:window|set_title", { value: "x" }, "refused"],
    ])
      check(`the page may not: ${what}`, await w.js(call(command, given)), code);
    await w.close();
  },

  /** The tabs of the open files have a line of their own, and the one in front is in sight. */
  async room() {
    const root = join(place, "Табове");
    mkdirSync(root);
    const names = ["Водород и горивни клетки.md", "Бележки от срещата.md", "План за пролетта.md", "Въпроси към колегите.md", "Списък с източници.md", "Чернова на увода.md", "Идеи.md", "Снимки за корицата.md"];
    for (const name of names) writeFileSync(join(root, name), `# ${name}\n\nТекст.\n`);
    const w = await start(root, join(place, "данни табове"));
    const wide = async (width, height = 800) => {
      await w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
      await sleep(250);
    };
    /** Where the tabs are, and what covers them or stands under them. */
    const facts = () =>
      w.js(`(()=>{
        const row=document.querySelector(".tabs"),r=row.getBoundingClientRect(),all=[...row.children].map(t=>t.getBoundingClientRect());
        const front=row.querySelector(".front").getBoundingClientRect(), whole=b=>b.left>=r.left-1&&b.right<=r.right+1;
        const hit=b=>row.contains(document.elementFromPoint(b.left+b.width/2,b.top+b.height/2));
        const send=document.querySelector("[data-do=send]").getBoundingClientRect();
        return {tabs:all.length, whole:all.filter(whole).length, covered:all.filter(whole).filter(b=>!hit(b)).length, front:whole(front)&&hit(front),
          bar:row.offsetHeight-row.clientHeight, under:send.top>=r.bottom-1, buttons:document.querySelectorAll("[data-do^=tabs-]").length, page:document.documentElement.scrollWidth<=innerWidth}})()`);
    await w.click("#choose");
    await wide(1280);
    for (const name of names.slice(0, 4)) await w.open(name);
    const four = { tabs: 4, whole: 4, covered: 0, front: true, bar: 0, under: true, buttons: 0, page: true };
    check("four open files: every tab is whole, nothing covers it, no scroll bar", await facts(), four);
    await w.click(".text .cm-content");
    await w.key("KeyA", "а", 65, 2);
    check("with something marked, and the button to send it ready", [await w.js(`document.querySelector("[data-do=send]").disabled`), await facts()], [false, four]);
    check("the path of the file in front", await w.js(text(".where")), names[3]);
    await w.picture("tabs-four");
    await wide(900);
    for (const name of names) {
      await w.open(name);
      const { front, covered, bar, tabs, buttons } = await facts();
      const n = names.indexOf(name) + 1;
      if (n > 4) check(`${n} files: the one just opened is in sight`, { front, covered, bar, tabs }, { front: true, covered: 0, bar: 0, tabs: n });
      if (n === names.length) check("the row can be moved by its two buttons", buttons, 2);
    }
    await w.open(names[0]);
    check("back to the first one by a press in the tree: in sight", (await facts()).front);
    await w.click("[data-do=tabs-right]");
    const moved = await w.js(`document.querySelector(".tabs").scrollLeft`);
    check("the button moves the row, and the text stays the same", [moved > 0, await w.front()], [true, names[0]]);
    await w.click("[data-do=tabs-left]");
    check("and back", await w.js(`document.querySelector(".tabs").scrollLeft`), 0);
    await wide(1600);
    await w.open(names[7]);
    for (const width of [900, 720]) {
      await wide(width, 520);
      const { front, covered, bar, under, page } = await facts();
      check(`the window made ${width} wide: the tab in front is in sight`, { front, covered, bar, under, page }, { front: true, covered: 0, bar: 0, under: true, page: true });
    }
    await w.picture("tabs-720");
    await w.typeAtEnd("х");
    check("the dot of the text that is not saved does not push it out", (await facts()).front);
    await w.save();

    console.log("The buttons above the tree");
    const tools = () =>
      w.js(`(()=>{const b=[...document.querySelectorAll(".tools button")].filter(b=>b.offsetWidth).map(b=>b.getBoundingClientRect()), t=document.querySelector(".tools").getBoundingClientRect();
        return {lines:new Set(b.map(b=>Math.round(b.top))).size, inside:b.every(b=>b.right<=t.right), width:Math.round(t.width), said:[...document.querySelectorAll(".tools button")].filter(b=>b.offsetWidth).map(b=>b.ariaLabel??b.innerText)}})()`);
    const smallest = await tools();
    check("at 720 by 520 they are in one line: four signs, and the menu with the rest", smallest, { lines: 1, inside: true, width: 160, said: ["Нов файл", "Нова папка", "Още", "Прочети отново", "Търси във файловете"] });
    for (const width of [160, 200, 239, 241, 280]) {
      await w.js(`document.querySelector(".tree").style.width="${width}px"`);
      await sleep(80);
      const { lines, inside } = await tools();
      if (width < 241) check(`a tree of ${width} points: one line`, { lines, inside }, { lines: 1, inside: true });
      else check(`a tree of ${width} points: nothing is cut`, inside);
    }
    // The controls of the seven are higher and wider. Just over the limit, where the words come out of
    // the menu, the last sign fell on a second row by itself.
    for (const [look, theme] of SEVEN_THEMES.filter(([, theme]) => theme === "light")) {
      // Over the editor, for the pictures: the column itself stays 160 points here.
      await wear(w, look, theme, { panels: ["files"], around: ".tree{z-index:1}" });
      const seen = {};
      for (const width of [160, 240, 241, 250, 280]) {
        await w.js(`document.querySelector(".tree").style.width="${width}px"`);
        await sleep(40);
        const { lines, inside, said } = await tools();
        if (lines !== 1 || !inside || said.includes("Преименувай") !== width > 240) seen[width] = { lines, inside, said };
        if (width === 250) await w.picture(`tools-${look}`);
      }
      check(`${look}: the buttons are in one line at 160, 240, 241, 250 and 280 points`, seen, {});
    }
    await wear(w, null, "system", { panels: [] });
    await w.js(`document.querySelector(".tree").style.width="160px"`);
    await w.click("[data-do=more]");
    await w.until(`document.querySelector("[role=menu]")`);
    check("the menu holds the rest", await w.js(`[...document.querySelectorAll("[role=menuitem]")].map(b=>b.querySelector("span").innerText)`), ["Нова папка", "Преименувай", "Изтрий", "Прочети отново", "Търси във файловете"]);
    await w.picture("tools-folded");
    await w.click("[data-menu=inside]");
    await w.until(`document.querySelector("[data-inside]")`);
    check("a choice in it works, and it is gone", await w.js(`!document.querySelector("[role=menu]")`));
    await w.close();
  },

  /** The head of the editor in every look. In the seven of 2027 the tabs stand in the head of the
   * place, or right under it, and there is no row with the path; the window of Project Desk lays its
   * own head over the first row, so the room that it needs is free. */
  async head() {
    const root = join(place, "Глава");
    mkdirSync(join(root, "Още"), { recursive: true });
    const names = ["README.md", "discount.ts", "Бележки от срещата.md", "Още/README.md", "План за пролетта.md", "Въпроси към колегите.md", "Идеи.md", "Чернова на увода.md"];
    for (const name of names) writeFileSync(join(root, name), `# Кошница\n\nТук се смятат цените и отстъпките. Описанието е в [rules.json](rules.json).\n\n- **Код:** важи до датата.\n`);
    const w = await start(root, join(place, "данни глава"));
    // The widths are those of the editor alone. What the window writes in its head is drawn here too, for the pictures.
    await w.js(`document.head.append(Object.assign(document.createElement("style"),{textContent:".places{grid-template-columns:160px minmax(0,1fr)!important}"}))`);
    const wide = async (width) => {
      await w.send("Emulation.setDeviceMetricsOverride", { width: width + 161, height: 420, deviceScaleFactor: 1, mobile: false });
      await sleep(200);
    };
    const UNDER = { project: 32, glass: 36, console: 28 };
    const name = `.editor{position:relative}.editor::before{content:"Редактор";position:absolute;z-index:1;inset:0 0 auto;height:var(--f-part-head);display:flex;align-items:center;padding:var(--f-part-head-pad);border-bottom:var(--f-part-head-line);font:var(--f-part-name);letter-spacing:var(--f-label-space);text-transform:var(--f-label-case);color:var(--f-part-name-ink);pointer-events:none}`;
    const put = (look, theme) => wear(w, look, theme, { panels: ["files"], around: UNDER[look] ? name : "" });
    const facts = () =>
      w.js(`(()=>{
        const at=e=>e.getBoundingClientRect(), all=s=>[...document.querySelectorAll(s)], hit=e=>{const b=at(e);return e.contains(document.elementFromPoint(b.left+b.width/2,b.top+b.height/2))};
        const E=at(document.querySelector(".editor")), top=at(document.querySelector(".top")), row=document.querySelector(".tabs"), R=at(row), seen=e=>!!e&&e.checkVisibility({opacityProperty:true});
        const front=row.querySelector(".front"), F=at(front), send=document.querySelector("[data-do=send]"), apart=getComputedStyle(send.parentElement).position==="absolute", tools=all(".top [data-do=send], .top [data-do=preview]").filter(e=>seen(e)&&!(apart&&e===send)), T=tools.map(at);
        const rest=[...all(".tab").map(at).map(b=>Math.min(b.right,R.right)), ...all("[data-do^=tabs-]").map(e=>at(e).right), ...T.map(b=>b.right)];
        const head=parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--f-part-head"));
        return {head, height:Math.round(top.height), one:T.every(b=>b.top<R.bottom&&b.bottom>R.top), free:Math.floor(E.right-Math.max(...rest)), toolsFree:Math.floor(E.right-Math.max(...T.map(b=>b.right))), left:Math.floor(Math.min(...T.map(b=>b.left))-E.left),
          inHead:T.every(b=>b.top>=E.top&&b.bottom<=E.top+head), row:Math.round(R.top-E.top), path:seen(document.querySelector(".where")), tools:tools.map(e=>e.dataset.do+(hit(e)?"":" covered")),
          front:F.left>=R.left-1&&F.right<=R.right+1&&hit(front.querySelector(".pick"))&&hit(front.querySelector(".close")), tabs:R.width>=96, tabsAt:[...row.children].map(e=>[Math.round(at(e).left),Math.round(at(e).width)]), arrows:all("[data-do^=tabs-]").length,
          corner:!apart?null:!seen(send)?"":hit(send)&&at(send).bottom<=at(document.querySelector(".editor > footer")).top&&at(send).top>=top.bottom&&at(send).right<=E.right?"in the corner of the text":"covered or out", page:document.querySelector(".top").scrollWidth<=document.querySelector(".top").clientWidth}})()`);
    const closes = () => w.js(`[...document.querySelectorAll(".tab:not(.front) .close")].slice(0,2).map(e=>getComputedStyle(e.parentElement).opacity)`);
    const mark = async (some) => {
      await w.js(`document.querySelector(".text .cm-content").focus()`);
      await w.key(...(some ? ["KeyA", "а", 65, 2] : ["Home", "Home", 36, 2]));
      await w.until(`document.querySelector("[data-do=send]").disabled===${!some}`);
    };
    const away = () => w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 60, y: 400 });
    const take = async (what, whole) => {
      if (!pictures) return;
      await pictureOf(w, join(pictures, `head-${what}.png`), whole ? ".editor" : ".top");
      if (!whole) await pictureOf(w, join(pictures, `foot-${what}.png`), ".editor > footer");
    };
    await w.click("#choose");
    await wide(440);
    await w.open("discount.ts");
    await w.typeAtEnd("х");
    await w.open("README.md");
    await w.open("Бележки от срещата.md");
    await w.open("README.md");

    const c = colours(w, check);
    const older = async (what) => {
      for (const [look, theme] of THEMES) {
        await c.choose(look, theme);
        const { path, one, tools } = await facts();
        check(`${look}, ${theme}, ${what}: the tabs, and under them the path and the buttons`, [path, one, tools.map((t) => t.split(" ")[0]), await closes()], [true, false, ["send", "preview"], ["1", "1"]]);
        await take(`${look}-${theme}-${what}`);
      }
    };
    /** `more`: with the text marked the button to send it stands in the head too. */
    const stood = {};
    const seven = async (what, more) => {
      for (const [look, theme] of SEVEN_THEMES) {
        await put(look, theme);
        const f = await facts();
        const told = { path: f.path, tools: f.tools, front: f.front, tabs: f.tabs, page: f.page };
        const should = { path: false, tools: more && UNDER[look] ? ["send", "preview"] : ["preview"], front: true, tabs: true, page: true };
        const before = (stood[`${look} ${what.replace("-marked", "").replace("marked", "three")}`] ??= {});
        if (more) check(`${look}, ${theme}, ${what}: the marking has moved no tab`, [f.tabsAt, f.arrows], before[theme]);
        else before[theme] = [f.tabsAt, f.arrows];
        if (UNDER[look]) check(`${look}, ${theme}, ${what}: the buttons in the head beside its name and its own button, the tabs under it`, { ...told, inHead: f.inHead, room: f.toolsFree >= UNDER[look], name: f.left >= 78, row: f.row }, { ...should, inHead: true, room: true, name: true, row: f.head });
        else check(`${look}, ${theme}, ${what}: the tabs and the buttons in one row, as high as the head, the end of it free`, { ...told, one: f.one, height: f.height, room: f.free >= 44, send: f.corner }, { ...should, one: true, height: f.head, room: true, send: more ? "in the corner of the text" : "" });
        await take(`${look}-${theme}-${what}`, true);
      }
    };
    await away();
    await older("three");
    await seven("three");
    for (const [look, theme] of SEVEN_THEMES) {
      await put(look, theme);
      const [words, signs, seen] = await w.js(contrast(".top, .editor > footer"));
      check(`${look}, ${theme}: the words 4.5 and the signs 3 on their ground: ${words}, ${signs}, ${seen} seen`, [words[0] >= 4.5, signs[0] >= 3, seen > 5], [true, true, true]);
      const rest = await closes();
      const at = await w.js(`(()=>{const b=document.querySelector('.tab[data-doc="discount.ts"]').getBoundingClientRect();return [b.x+20,b.y+b.height/2]})()`);
      await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: at[0], y: at[1] });
      await sleep(30);
      const over = (await closes())[0];
      const [wordsOver] = await w.js(contrast(".tab"));
      await away();
      await w.js(`document.querySelector('.tab[data-doc="discount.ts"] .close').focus()`);
      const focused = (await closes())[0];
      await w.js(`document.activeElement.blur()`);
      check(`${look}, ${theme}: the cross of a tab behind is there for the mouse and for the keyboard, and its words are read under the mouse: ${wordsOver}`, [rest, over, focused, wordsOver[0] >= 4.5], [UNDER[look] ? ["1", "1"] : ["0", "0"], "1", "1", true]);
      const dot = await w.js(`(()=>{const at=s=>document.querySelector('.tab[data-doc="discount.ts"] '+s)?.getBoundingClientRect(),[d,n]=[at(".dot"),at(".name")];return d&&n&&[d.left>=n.right?"after":d.right<=n.left?"before":"over",Math.round(d.width)>=7&&Math.round(d.width)===Math.round(d.height),Math.abs(d.top+d.bottom-n.top-n.bottom)<=4]})()`);
      check(`${look}, ${theme}: the dot of what is not saved`, dot, [UNDER[look] ? "before" : "after", true, true]);
    }
    await wear(w, null, "system", { panels: [] });
    await mark(true);
    await older("marked");
    await seven("marked", true);
    await wear(w, null, "system", { panels: [] });
    await wide(300);
    await mark(false);
    await seven("narrow");
    await wear(w, null, "system", { panels: [] });
    await mark(true);
    await older("narrow-marked");
    await seven("narrow-marked", true);
    await wear(w, null, "system", { panels: [] });
    await mark(false);
    await w.pick("Още");
    for (const one of names) await w.open(one);
    await w.open(names[4]);
    await older("narrow-many");
    await seven("narrow-many");
    await wear(w, null, "system", { panels: [] });
    await w.open("discount.ts");
    await w.save();
    await w.close();
  },

  /** The forms of the buttons: every place that has one, in the three variants of the theme. */
  async forms() {
    const [root, data] = [join(place, "Бутони"), join(place, "данни бутони")];
    mkdirSync(join(root, "Папка"), { recursive: true });
    const lines = Array.from({ length: 40 }, (_, i) => `ред ${i + 1}`);
    const names = ["а", "б", "в", "г", "д", "е", "ж", "з"].map((n) => `${n} бележки за проверка.md`);
    for (const name of names) writeFileSync(join(root, name), lines.join("\n"));
    writeFileSync(join(root, "стара.txt"), Buffer.from([0xcf, 0xf0, 0xee, 0xe1, 0xe0]));
    writeFileSync(join(root, "страница.html"), "<h1>Страница</h1>");
    writeFileSync(join(root, "схема.svg"), '<svg xmlns="http://www.w3.org/2000/svg" width="3000" height="2000"><rect width="3000" height="2000" fill="teal"/></svg>');
    // The window counts as the one in front, also when it is not: the ring of the keyboard is looked at.
    const begin = async () => {
      const w = await start(root, data);
      await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
      return w;
    };
    let w = await begin();
    let f = forms(w, check, colours(w, check).choose, ".places");
    const size = async (width, height = 800) => {
      await w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
      await sleep(250);
    };
    const hook = (selector) => w.until(`document.querySelector(${JSON.stringify(selector)})`);
    /** The Rust side stays without an answer, so that what is shown only meanwhile can be looked at. */
    const held = async (command, press, what) => {
      await w.js(`(()=>{const real=window.fetch;window.fetch=(url,...rest)=>decodeURIComponent(url).endsWith("|${command}")?new Promise(r=>{window.goOn=()=>(window.fetch=real,r(real(url,...rest)))}):real(url,...rest)})()`);
      await press();
      await w.until(`window.goOn`);
      await f.place(what);
      await w.js(`(window.goOn(),delete window.goOn)`);
    };
    check("the switch has the three variants and starts at the second", await w.js(`[[...document.querySelector("#forms").options].map(o=>o.text),document.querySelector("#forms").value,document.documentElement.dataset.forms??"none"]`), [["1: с тънка линия", "2: само думи", "3: като във VS Code"], "plain", "none"]);
    await size(1280);
    await w.click("#choose");
    await w.until(`${rows}.length>8`);
    await f.place("the head of the trial window", "header");
    await f.place("the tree with nothing chosen");
    await w.click("[data-do=file]");
    await hook("#desk-files-name");
    await f.place("the name of a new file");
    await w.key("Escape", "Escape", 27);
    await w.pick("Папка");
    for (const name of names) await w.open(name);
    await w.typeAtEnd("\nвиж @стара.txt");
    await size(900);
    await hook("[data-do=tabs-left]");
    await f.place("the tools of the tree, eight tabs, and nothing marked");
    await w.key("KeyA", "а", 65, 2);
    await f.place("something marked");
    await w.click("[data-do=send]");
    await hook("dialog");
    await hook("[data-do=edit]");
    await f.place("the question before an excerpt goes");
    await w.click("[data-do=edit]");
    await hook("[data-do=look]");
    await f.place("the same, while the text is changed");
    await w.click("[data-do=cancel]");
    await w.click("[data-do=preview]");
    await hook("section .page");
    check("„Преглед“ says that it is on", await w.js(`document.querySelector("[data-do=preview]").getAttribute("aria-pressed")`), "true");
    await f.place("the preview is open");
    await w.click("[data-do=preview]");
    await w.click(".text .cm-content");
    await w.key("KeyF", "ф", 70, 2);
    await hook(".cm-search");
    await f.place("the search in the text");
    await w.click(".cm-search [data-do=close]");
    check("the sign closes the search", await w.js(`!!document.querySelector(".cm-search")`), false);
    await w.key("KeyG", "g", 71, 3);
    await hook(".cm-dialog");
    await f.place("to a line of the text");
    await w.click(".cm-dialog [data-do=close]");
    check("the sign closes this one too", await w.js(`!!document.querySelector(".cm-dialog")`), false);
    await w.click(".tab.front .close");
    await hook("[data-answer=stay]");
    check("its main button keeps the text", await w.js(`[...document.querySelectorAll("dialog [data-control=main]")].map(e=>e.innerText)`), ["Запиши и затвори"]);
    await f.place("the question about a text that is not saved");
    await w.click("[data-answer=drop]");

    const one = names[0];
    const disk = (name, text) => writeFileSync(join(root, name), text);
    await w.open(one);
    disk(one, lines.with(1, "ред 2 нов").with(35, "ред 36 нов").join("\n"));
    await hook("[data-do=compare]");
    await f.place("the line above a changed file");
    await w.click("[data-do=compare]");
    await hook("[data-part]");
    await f.place("the comparison of an edit");
    // The state under the mouse, where the package of the editor had rules of its own.
    const over = async (selector) => {
      const [x, y] = await w.js(`(()=>{const b=document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
      await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
      await sleep(60);
      return w.js(`(()=>{const p=document.createElement("i");p.style.background="var(--hover)";document.body.append(p);const s=getComputedStyle(p).backgroundColor;p.remove();return getComputedStyle(document.querySelector(${JSON.stringify(selector)})).backgroundColor===s})()`);
    };
    check("an arrow answers the mouse", await over("[data-part]"));
    await w.click("[data-part]");
    await hook("[data-way=again]");
    await f.place("the comparison with one place given back");
    await w.click("[data-way=text]");
    await w.click("[data-do=heard]");

    const work = (value) => w.js(`(()=>{const h=document.querySelector("#work");h.value="${value}";h.dispatchEvent(new Event("change",{bubbles:true}))})()`);
    await work("proposes");
    await hook("[data-way=accept]");
    await f.place("a proposal");
    await w.click("[data-way=text]");
    await hook("[data-do=proposal]");
    await f.place("the line of a proposal that waits");
    await w.click("[data-do=proposal]");
    await w.click("[data-way=refuse]");

    const two = names[1];
    await w.open(two);
    await w.typeAtEnd(" мое");
    disk(two, "друго\n");
    await hook("[data-do=choose]");
    await f.place("the line of two texts");
    await w.click("[data-do=choose]");
    await hook("[data-way=mine]");
    await f.place("two texts side by side");
    await w.click("[data-way=disk]");
    const three = names[2];
    await w.open(three);
    await w.typeAtEnd(" мое");
    unlinkSync(join(root, three)); // `rmSync` of Node 24 leaves a name in Cyrillic where it is
    await hook("[data-do=again]");
    await f.place("the line of a file that is gone");
    await w.save();
    await hook("[data-way=again]");
    await f.place("a file that is gone, at a save");
    await w.click("[data-way=again]");

    await w.open("стара.txt");
    await f.place("a file that is not in UTF-8");
    await w.click("[data-do='1251']");
    await hook("[data-do=utf8]");
    await f.place("the same, read as windows-1251");
    await w.open("страница.html");
    await w.click("[data-do=preview]");
    await hook("[data-do=browser]");
    await f.place("a page");
    await w.open("схема.svg");
    if (!(await w.js(`!!document.querySelector("[data-do=size]")`))) await w.click("[data-do=preview]");
    await hook("[data-do=size]");
    await f.place("a picture");

    await w.pick("Папка");
    await w.js(`document.querySelector(".list").focus()`);
    await w.key("Delete", "Delete", 46);
    await hook("dialog[data-delete] [data-bin=yes]:not(:disabled)");
    await f.place("the question of the delete");
    await w.click("[data-bin=no]");
    await w.js(`document.querySelector(".list").focus()`);
    await held("what_goes", () => w.key("Delete", "Delete", 46), "the question of the delete while it counts");
    await hook("[data-bin=yes]:not(:disabled)"); // the number makes the question higher, and its buttons go down
    await w.click("[data-bin=no]");
    await w.until(`!document.querySelector("dialog")`);
    await w.open(one);
    await w.js(`document.querySelector(".list").focus()`);
    await w.key("F10", "F10", 121, 8);
    await w.click("[data-menu=give]");
    await hook("dialog [data-do=give]");
    await f.place("the card of a file for a session");
    const host = (value) => w.js(`(()=>{const h=document.querySelector("#host");h.value="${value}";h.dispatchEvent(new Event("change",{bubbles:true}))})()`);
    await host("refuses");
    await w.click("[data-do=give]");
    await hook("dialog .bad");
    await f.place("the same, refused");
    await host("slow");
    await w.click("[data-do=give]");
    await f.place("the same, while the session answers");
    await host("takes");
    await w.until(`!document.querySelector("dialog")`);

    await w.key("KeyF", "Ф", 70, 10);
    await hook("[data-inside]");
    await w.type("ред");
    await held("search_inside", () => w.key("Enter", "Enter", 13).then(() => hook("[data-do=stop]")), "the search inside files while it runs");
    await w.until(`!document.querySelector("[data-do=stop]")`);
    await f.place("the search inside files");
    await w.click("[data-do=tree]");
    await size(720, 520);
    await hook("[data-do=more]");
    await f.place("the smallest window");
    await w.open(names[3]);
    await w.typeAtEnd(" чернова");
    await sleep(3500);
    w.cross();
    await hook("[data-leave=drop]");
    await f.place("the question of the trial window before it closes");
    await w.click("[data-leave=drop]");
    await soon("the window closes", w.ended);
    console.log(`     ${f.told()}`);
    for (const one of readdirSync(join(data, "чернови"), { recursive: true, withFileTypes: true })) {
      const file = join(one.parentPath, one.name);
      if (one.isFile()) writeFileSync(file, readFileSync(file).subarray(0, -5));
    }
    w = await begin();
    f = forms(w, check, colours(w, check).choose, ".places");
    await w.click("#choose");
    await hook("[data-damaged]");
    await f.place("the word of a damaged draft");
    console.log(`     ${f.told()}`);

    // Deliberate faults in the open window: each must be told.
    const told = async (what, change, words) => {
      await w.js(change);
      const { faults } = await f.look();
      check(`${what} is told`, faults.some((t) => t.includes(words)) || faults, true);
    };
    const button = `document.querySelector("[data-do=refresh]")`;
    await told("a button without a kind", `delete ${button}.dataset.control`, "no kind");
    await told("a sign alone without its name", `(${button}.dataset.control="sign",${button}.removeAttribute("aria-label"))`, "without its name");
    await told("a rule of the panel that wins", `(${button}.ariaLabel="Прочети отново",document.head.insertAdjacentHTML("beforeend","<style id=fault>.tools button{padding:3px 9px;opacity:.4}</style>"))`, "the panel wins with");
    await told("words that are too pale", `document.querySelector("#fault").textContent=".tools.tools.tools{--control-ink:#999}"`, "to 1");
    await told("a button that is too small", `document.querySelector("#fault").textContent=".tools button{min-width:0!important;width:18px!important}"`, "18 by 24");
    await told("a sign on a button that must keep its words", `(document.querySelector("#fault").remove(),document.querySelector("[data-do=rename]").dataset.control="sign")`, "must keep its words");
    await w.close();
  },

  /** The menu on the right button in the tree, and the same from the keyboard. */
  async menu() {
    const root = join(place, "Меню");
    mkdirSync(join(root, "Архив/Стари"), { recursive: true });
    for (const [name, words] of [["една.md", "едно"], ["друга.md", "друго"], ["Архив/трета.txt", "три"]]) writeFileSync(join(root, name), words);
    const w = await start(root, join(place, "данни меню"));
    await w.click("#choose");
    const right = async (selector) => {
      await w.until(`document.querySelector(${JSON.stringify(selector)})`);
      const [x, y] = await w.js(`(()=>{const e=document.querySelector(${JSON.stringify(selector)}),b=e.getBoundingClientRect();return [b.x+40,e.matches(".list")?b.bottom-20:b.y+b.height/2]})()`);
      for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "right", buttons: type === "mousePressed" ? 2 : 0, clickCount: 1 });
      await sleep(80);
    };
    const row = (path) => `[data-path="${path}"]`;
    const items = () => w.js(`[...document.querySelectorAll("[role=menuitem]")].map(b=>[b.querySelector("span").firstChild.data,b.disabled])`);
    const word = () => w.js(`(()=>{const i=document.activeElement;return [i.id,i.value,i.value?.slice(i.selectionStart,i.selectionEnd)]})()`);
    const enter = async (name) => {
      await w.type(name);
      await w.key("Enter", "Enter", 13);
      await sleep(200);
    };
    const all = [["Нов файл", false], ["Нова папка", false], ["Преименувай", false], ["Изтрий", false]];
    // With no session the menu has no line for one. The part `give` is the one with sessions.
    await w.js(`(()=>{const h=document.querySelector("#host"); h.value="nobody"; h.dispatchEvent(new Event("change",{bubbles:true}))})()`);
    await w.open("една.md");
    await right(row("Архив"));
    check("the right button on a folder: six choices, and it does not open", [await items(), await w.js(`!!document.querySelector('[data-path="Архив/трета.txt"]')`), await w.front()], [[["Отвори папката", false], ["Копирай пътя", false], ...all], false, "една.md"]);
    await w.picture("tree-menu");
    await w.click("[data-menu=file]");
    check("a new file: the rest of the name is chosen, the ending stays", await word(), ["desk-files-name", "Нов файл.md", "Нов файл"]);
    check("it says where", await w.js(text(".tree label")), "Нов файл в „Архив“");
    await enter("нова бележка.md");
    check("typed whole, it has one ending, and is in the folder that was pressed", [readdirSync(join(root, "Архив")).sort(), await w.front()], [["Стари", "нова бележка.md", "трета.txt"].sort(), "Архив/нова бележка.md"]);
    await right(row("една.md"));
    await w.click("[data-menu=folder]");
    await enter("проба.md");
    check("a folder beside a file that was pressed, with its name as typed", existsSync(join(root, "проба.md")) && readdirSync(join(root, "проба.md")), []);
    await right(".list");
    check("on the empty place there is nothing to rename or delete", (await items()).slice(-2), [["Преименувай", true], ["Изтрий", true]]);
    await w.click("[data-menu=file]");
    check("and what is new goes in the project itself", await w.js(text(".tree label")), "Нов файл в отворената папка");
    await enter("данни.csv");
    check("another ending: once, and the one that was typed", [existsSync(join(root, "данни.csv")), readdirSync(root).filter((n) => n.startsWith("данни"))], [true, ["данни.csv"]]);

    console.log("Renaming");
    await w.open("една.md");
    await w.typeAtEnd(" НЕЗАПИСАНО");
    const [open, before] = [await w.js(tabs), await w.shown()];
    await right(row("една.md"));
    await w.click("[data-menu=rename]");
    check("the name is chosen without its ending", await word(), ["desk-files-name", "една.md", "една"]);
    await enter("първа.md");
    check("an open file with text that is not saved keeps its tab and its text", [await w.js(tabs), await w.front(), await w.shown(), await w.saying()], [open.map((p) => (p === "една.md" ? "първа.md" : p)), "първа.md", before, "● Не е записано"]);
    check("on the disk only the name is another", [existsSync(join(root, "една.md")), readFileSync(join(root, "първа.md"), "utf8")], [false, "едно"]);
    await right(row("друга.md"));
    await w.click("[data-menu=rename]");
    await enter("първа.md");
    check("a name that exists is said, and nothing is overwritten", [await w.js(text(".tree .bad")), readFileSync(join(root, "първа.md"), "utf8"), readFileSync(join(root, "друга.md"), "utf8")], ["Вече има файл или папка с това име.", "едно", "друго"]);
    for (const [name, says] of [
      ["../вън.md", 'В името не може да има < > : " / \\ | ? *'],
      ["Архив/друга.md", 'В името не може да има < > : " / \\ | ? *'],
      ["NUL", "„NUL“ е запазено от Windows. Избери друго име."],
      ["точка.", "Името не може да завършва с точка или интервал."],
    ]) {
      await w.js(`document.querySelector("#desk-files-name").select()`);
      await enter(name);
      check(`${name}: refused in words, and nothing moves`, [await w.js(`[...document.querySelectorAll(".tree .bad")].map(e=>e.innerText).join(" ")`), existsSync(join(root, "друга.md")), existsSync(join(root, "../вън.md"))], [says, true, false]);
    }
    await w.picture("name-refused");
    await w.key("Escape", "Escape", 27);
    await w.save();
    check("the renamed file is saved under its new name", readFileSync(join(root, "първа.md"), "utf8"), "едно НЕЗАПИСАНО");

    console.log("From the keyboard");
    await w.open("друга.md"); // whole: the editor takes the keyboard when the text comes
    await w.js(`document.querySelector(".list").focus()`);
    await w.key("F10", "F10", 121, 8);
    await sleep(80);
    check("Shift+F10 opens the menu on the chosen row", await items(), [["Отвори с програмата по подразбиране", false], ["Покажи в папката", false], ["Копирай пътя", false], ...all]);
    check("the first choice has the keyboard", await w.js(`document.activeElement.dataset.menu`), "outside");
    await w.key("ArrowUp", "ArrowUp", 38);
    check("the arrows go round", await w.js(`document.activeElement.dataset.menu`), "delete");
    await w.key("Escape", "Escape", 27);
    await sleep(80);
    check("Esc closes it and the tree has the keyboard again", await w.js(`[!!document.querySelector("[role=menu]"),document.activeElement.className.split(" ")[0]]`), [false, "list"]);
    await w.key("ContextMenu", "ContextMenu", 93);
    await sleep(80);
    check("the key for a menu opens it too", (await items()).length, 7);
    await w.key("Escape", "Escape", 27);
    await sleep(80);
    await w.key("F2", "F2", 113);
    await enter("четвърта");
    check("F2 renames, and the ending stays", [existsSync(join(root, "четвърта.md")), existsSync(join(root, "друга.md"))], [true, false]);
    await right(row("първа.md"));
    await w.click(".text .cm-content");
    await sleep(80);
    check("a press elsewhere closes the menu", (await items()).length, 0);
    check("and the place that was pressed keeps the keyboard", await w.js(`!!document.activeElement.closest(".cm-content")`));
    await w.send("Emulation.setDeviceMetricsOverride", { width: 720, height: 520, deviceScaleFactor: 1, mobile: false });
    await sleep(200);
    await right(".list");
    check("near the end of the window it is whole", await w.js(`(()=>{const b=document.querySelector("[role=menu]").getBoundingClientRect();return b.width>0&&b.left>=0&&b.right<=innerWidth&&b.bottom<=innerHeight})()`));
    await w.close();
  },

  /** What opens outside the window. Nothing does: what Windows would have been given is written in a file. */
  async outside() {
    const root = join(place, "Навън от прозореца");
    mkdirSync(join(root, "Отчети"), { recursive: true });
    const TABLE = "Отчети/цени, нови.txt";
    const files = { [TABLE]: "едно\n", "бележка.txt": "първо\n", "програма.exe": "а", "скрипт.py": "а", "без.такъв-вид": "а", "отчет.xlsx": Buffer.from([0x50, 0x4b, 3, 4, 0xff, 0xfe, 0x80, 0]), "сметка.bat": Buffer.from([0xff, 0xfe, 0x80]) };
    for (const [name, words] of Object.entries(files)) writeFileSync(join(root, name), words);
    mkdirSync(join(place, "Чужда папка"));
    symlinkSync(join(place, "Чужда папка"), join(root, "навън"), "junction");
    symlinkSync(join(root, "Отчети"), join(root, "навътре"), "junction");
    const w = await start(root, join(place, "данни навън"));
    await w.click("#choose");
    const row = (path) => `[data-path="${path}"]`;
    const right = async (selector) => {
      await w.until(`document.querySelector(${JSON.stringify(selector)})`);
      const [x, y] = await w.js(`(()=>{const e=document.querySelector(${JSON.stringify(selector)}),b=e.getBoundingClientRect();return [b.x+40,e.matches(".list")?b.bottom-20:b.y+b.height/2]})()`);
      for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "right", buttons: type === "mousePressed" ? 2 : 0, clickCount: 1 });
      await w.until(`document.querySelector("[role=menu]")`);
    };
    const line = (id) => w.js(`(b=>b&&[b.querySelector("span").firstChild.data,b.getAttribute("aria-disabled")==="true",b.querySelector("small")?.innerText??null])(document.querySelector("[data-menu=${id}]"))`);
    const first = (n) => w.js(`[...document.querySelectorAll("[role=menuitem]")].slice(0,${n}).map(b=>b.dataset.menu)`);
    const shut = async () => {
      await w.key("Escape", "Escape", 27);
      await w.until(`!document.querySelector("[role=menu]")`);
    };
    const pale = (id) => w.until(`document.querySelector("[data-menu=${id}][aria-disabled]")`);
    /** What was written since the last look, once there is as much. */
    let seen = 0;
    const given = async (n) => {
      for (let i = 0; i < 400 && w.links().length < seen + n; i++) await sleep(25);
      await sleep(150);
      const now = w.links().slice(seen);
      seen += now.length;
      return now;
    };
    const whole = (what, path) => `${what} ${join(root, path)}`;
    const says = text(".tree .bad");

    console.log("A file in its program, and in its folder");
    await right(row("бележка.txt"));
    check("on a file the three are first in the menu", await first(4), ["outside", "show", "copy-path", "give"]);
    check("in full, and neither is pale", [await line("outside"), await line("show")], [["Отвори с програмата по подразбиране", false, null], ["Покажи в папката", false, null]]);
    await w.picture("outside-menu");
    await w.click("[data-menu=outside]");
    check("the file goes to its program, by its whole path", await given(1), [whole("file", "бележка.txt")]);
    check("and nothing is said, and no tab opens", [await w.js(`!!document.querySelector(".tree .bad")`), await w.js(tabs)], [false, []]);
    await w.pick("Отчети");
    await right(row(TABLE));
    await w.click("[data-menu=show]");
    check("a name with a space and a comma is shown in its folder", await given(1), [whole("shown", TABLE)]);

    console.log("A folder, and the project");
    await right(row("Отчети"));
    check("on a folder there are two", [await first(3), await line("open-folder"), await line("outside")], [["open-folder", "copy-path", "file"], ["Отвори папката", false, null], null]);
    await w.click("[data-menu=open-folder]");
    check("it opens", await given(1), [whole("folder", "Отчети")]);
    await right(".list");
    check("the same on the empty place", await first(3), ["open-folder", "copy-path", "file"]);
    await w.click("[data-menu=open-folder]");
    check("and it is the project itself", await given(1), [`folder ${root}`]);

    console.log("The path");
    // The clipboard of Windows is that of the person, on this desktop too: the page gets another.
    await w.js(`Object.defineProperty(navigator.clipboard,"writeText",{configurable:true,value:async t=>{if(window.held)throw new Error("held");window.copied=t}})`);
    const copy = async (selector) => {
      await w.js(`window.copied=null`);
      await right(selector);
      await w.click("[data-menu=copy-path]");
      await w.until(`document.querySelector(".tree .given, .tree .bad")`);
      return [await w.js(`window.copied`), await w.js(text(".tree .given, .tree .bad"))];
    };
    check("of a file, whole, as Windows writes it", await copy(row(TABLE)), [join(root, TABLE), "Пътят на „цени, нови.txt“ е копиран."]);
    await w.picture("outside-copied");
    check("of a folder", await copy(row("Отчети")), [join(root, "Отчети"), "Пътят на „Отчети“ е копиран."]);
    check("of the project, on the empty place", await copy(".list"), [root, "Пътят на проекта е копиран."]);
    check("of what would run too", await copy(row("програма.exe")), [join(root, "програма.exe"), "Пътят на „програма.exe“ е копиран."]);
    check("of a link: its own, not what it leads to", await copy(row("навън")), [join(root, "навън"), "Пътят на „навън“ е копиран."]);
    await w.js(`window.held=true`);
    check("a clipboard that does not take it: said, not passed over", await copy(row("бележка.txt")), [null, "„бележка.txt“: Пътят не е копиран. Опитай пак."]);
    check("and nothing of these was given to Windows", await given(0), []);

    console.log("What is not opened from here");
    for (const name of ["програма.exe", "скрипт.py"]) {
      await right(row(name));
      await pale("outside");
      check(`${name}: pale, with the reason, and its folder stays`, [await line("outside"), await line("show")], [["Отвори с програмата по подразбиране", true, "Може да пусне програма. Пусни го от папката му."], ["Покажи в папката", false, null]]);
      check("whole in the window with the reason too", await w.js(`(()=>{const b=document.querySelector("[role=menu]").getBoundingClientRect();return b.left>=0&&b.top>=0&&b.right<=innerWidth&&b.bottom<=innerHeight})()`));
      if (name.endsWith(".exe")) await w.picture("outside-runs");
      await w.click("[data-menu=outside]");
      check("a press does nothing, and the menu stays", [await w.js(`!!document.querySelector("[role=menu]")`), await given(0)], [true, []]);
      await w.click("[data-menu=show]");
      check("its place is shown", await given(1), [whole("shown", name)]);
    }
    for (const [path, code] of [["програма.exe", "runs"], ["скрипт.py", "runs"], ["сметка.bat", "runs"], ["без.такъв-вид", "noProgram"], ["Отчети", "notAFile"], ["навън", "outsideRoot"], ["../данни", "outsideRoot"], ["няма.txt", "notFound"]])
      check(`the page itself may not: ${path}`, await w.js(call("plugin:desk-files|open_file", { root: 1, path })), code);
    check("and nothing of these was given to Windows", await given(0), []);
    await right(row("навън"));
    await pale("outside");
    check("a link that leads out: both are pale", [(await line("outside")).slice(1), (await line("show")).slice(1)], [[true, "Води извън папката на проекта"], [true, "Води извън папката на проекта"]]);
    await shut();
    await right(row("навътре"));
    await pale("outside");
    check("a link to a folder of the project: only its place", [(await line("outside")).slice(1), (await line("show")).slice(1)], [[true, "Води към папка, не към файл"], [false, null]]);
    await shut();
    await right(row("без.такъв-вид"));
    await w.click("[data-menu=outside]");
    await w.until(`/Windows няма програма за такъв файл/.test(${says})`);
    check("no program for it: said in words above the rows, with the name", (await w.js(says)).startsWith("„без.такъв-вид“: "));
    await w.picture("outside-no-program");
    await right(row("бележка.txt"));
    unlinkSync(join(root, "бележка.txt"));
    await w.click("[data-menu=outside]");
    await w.until(`/вече ги няма/.test(${says})`);
    check("a file that is gone meanwhile is said too", [(await w.js(says)).startsWith("„бележка.txt“: "), await given(0)], [true, []]);

    console.log("Text that is not saved");
    await w.open(TABLE);
    await w.typeAtEnd("две");
    const ask = async () => {
      await right(row(TABLE));
      await w.click("[data-menu=outside]");
      await w.until(`document.querySelector("dialog[data-outside]")`);
    };
    const disk = () => readFileSync(join(root, TABLE), "utf8");
    await ask();
    check("he is told before it opens", [await w.js(text("dialog p")), await given(0)], ["В „цени, нови.txt“ има незаписан текст. Другата програма чете файла от диска и няма да го види.", []]);
    await w.picture("outside-unsaved");
    await w.click("[data-open=no]");
    check("„Отказ“: nothing opens, nothing is saved, and the tree has the keyboard", [await given(0), disk(), await w.js(`document.activeElement.className.split(" ")[0]`)], [[], "едно\n", "list"]);
    await ask();
    await w.click("[data-open=as-is]");
    check("without a save: it opens, and the disk is as it was", [await given(1), disk(), await w.saying()], [[whole("file", TABLE)], "едно\n", "● Не е записано"]);
    writeFileSync(join(root, TABLE), "чуждо\n");
    await w.until(`document.querySelector("[data-news=changed]")`);
    await ask();
    await w.click("[data-open=save]");
    await w.until(`document.querySelector("dialog .bad")`);
    check("changed on the disk too: not saved over it, not opened, and said", [await given(0), disk(), /не е отворен\.$/.test(await w.js(text("dialog .bad")))], [[], "чуждо\n", true]);
    await w.click("[data-open=no]");
    writeFileSync(join(root, "друга.txt"), "а\n");
    await w.open("друга.txt");
    await w.typeAtEnd("б");
    await right(row("друга.txt"));
    await w.click("[data-menu=outside]");
    await w.click("[data-open=save]");
    check("„Запиши и отвори“ does both, the save first", [await given(1), readFileSync(join(root, "друга.txt"), "utf8")], [[whole("file", "друга.txt")], "а\nб"]);

    console.log("A file that cannot be shown here");
    await w.open("отчет.xlsx");
    const band = `[...document.querySelectorAll(".band [data-do=outside], .band [data-do=show]")].map(b=>[b.innerText,b.disabled])`;
    check("its page has the same two as buttons", await w.js(band), [["Отвори с програмата по подразбиране", false], ["Покажи в папката", false]]);
    await w.picture("outside-page");
    await w.click(".band [data-do=show]");
    check("the button shows its place", await given(1), [whole("shown", "отчет.xlsx")]);
    await w.open("сметка.bat");
    await w.until(`document.querySelector(".band [data-do=outside]:disabled")`);
    check("a script there: the button is off, with the reason", await w.js(text(".band [data-why]")), "Може да пусне програма. Пусни го от папката му.");

    console.log("From the keyboard, and in the nine looks");
    await w.js(`document.querySelector(".list").focus()`);
    await right(row("друга.txt"));
    await shut();
    await w.key("F10", "F10", 121, 8);
    await w.until(`document.querySelector("[role=menu]")`);
    check("Shift+F10: the first of the two has the keyboard", await w.js(`document.activeElement.dataset.menu`), "outside");
    await w.key("ArrowDown", "ArrowDown", 40);
    await w.key("Enter", "Enter", 13);
    check("the arrow and Enter show the file in its folder", await given(1), [whole("shown", "друга.txt")]);
    await right(row("програма.exe"));
    await pale("outside");
    check("a pale one keeps the keyboard, so that its reason is read", await w.js(`document.activeElement.dataset.menu`), "outside");
    const ink = (id) => w.js(`getComputedStyle(document.querySelector("[data-menu=${id}]")).color`);
    check("and stays pale under it", (await ink("outside")) !== (await ink("show")));
    await w.key("Enter", "Enter", 13);
    check("and Enter opens nothing", await given(0), []);
    await shut();
    const picked = async (name) => {
      await right(row("програма.exe"));
      await pale("outside");
      const [words] = await w.js(contrast("[role=menu]"));
      check(`${name}: every word of the menu is readable`, words[0] >= 4.5 || words);
      if (pictures) await pictureOf(w, join(pictures, `outside-${name}.png`), "[role=menu]", 20);
      await shut();
    };
    const c = colours(w, check);
    for (const [look, theme] of THEMES) {
      await c.choose(look, theme);
      await picked(`${look}-${theme}`);
    }
    await c.choose("modern", "system");
    for (const [look, theme] of SEVEN_THEMES) {
      await wear(w, look, theme, { panels: ["files"] });
      await picked(`${look}-${theme}`);
    }
    await wear(w, null, "system", { panels: [] });
    w.child.kill();
  },

  /** While a question stands, no key of the files reaches what is behind it; after the answer each does at once. */
  async behind() {
    const root = join(place, "Зад въпроса");
    mkdirSync(join(root, "Папка"), { recursive: true });
    for (const name of ["а.md", "Папка/б.md"]) writeFileSync(join(root, name), "ред");
    const disk = (path) => readFileSync(join(root, path), "utf8");
    const w = await start(root, join(place, "данни зад въпроса"));
    await w.click("#choose");
    await w.until(`${rows}.includes("а.md")`);
    await w.open("Папка/б.md").catch(async () => (await w.pick("Папка"), w.open("Папка/б.md")));
    const open = `document.querySelectorAll("dialog[open]").length`;
    const over = () => w.until(`!document.querySelector("dialog[open]")`);
    const holder = () => w.js(`(()=>{const a=document.activeElement;return a.closest(".cm-content")?"text":a.className.split(" ")[0]})()`);
    const menu = (what) => async () => {
      await w.find("а.md");
      const [x, y] = await w.js(`(()=>{const b=document.querySelector('[data-path="а.md"]').getBoundingClientRect();return [b.x+40,b.y+b.height/2]})()`);
      for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "right", buttons: type === "mousePressed" ? 2 : 0, clickCount: 1 });
      await w.click(`[data-menu=${what}]`);
    };
    const questions = [
      ["deleting", menu("delete"), "[data-bin=no]", "list"],
      ["opening with unsaved text", menu("outside"), "[data-open=no]", "list"],
      ["giving to a session", menu("give"), "dialog [data-do=cancel]", "list"],
      ["closing a tab", () => w.click(".tab.front .close"), "[data-answer=stay]", "text"],
    ];
    await w.open("а.md");
    for (const [n, [name, ask, no, back]] of questions.entries()) {
      for (const way of ["the button", "Escape"]) {
        const before = disk("а.md");
        await w.typeAtEnd(`${n}`);
        await ask();
        await w.until(`${open}===1`);
        await w.key("KeyS", "с", 83, 2);
        await sleep(150);
        check(`${name}: Ctrl+S saves nothing behind the question`, [disk("а.md") === before, await w.saying()], [true, "● Не е записано"]);
        await w.key("KeyP", "п", 80, 2);
        await w.key("KeyF", "ф", 70, 10);
        await sleep(100);
        check(`${name}: Ctrl+P and Ctrl+Shift+F open nothing`, [await w.js(open), await w.js(`!!document.querySelector("[data-inside]")`)], [1, false]);
        // Where a key did come through, the next question is still judged by itself.
        if ((await w.js(open)) > 1) await w.key("Escape", "Escape", 27);
        if (way === "Escape") await w.key("Escape", "Escape", 27);
        else await w.click(no);
        await over();
        await sleep(60);
        check(`${name}, ${way}: the keyboard is back where one goes on`, await holder(), back);
        if (await w.js(`!!document.querySelector("[data-inside]")`)) {
          await w.click("[data-inside]");
          await w.key("Escape", "Escape", 27);
        }
        await w.save();
        check(`${name}, ${way}: and Ctrl+S saves at once`, [disk("а.md"), await w.saying()], [`${before}${n}`, "✓ Записано"]);
      }
    }
    await menu("delete")();
    await w.until(`document.querySelector("[data-bin=yes]:not(:disabled)")`);
    await w.click("[data-bin=yes]");
    await over();
    await w.key("KeyP", "п", 80, 2);
    await w.until(`${open}===1`);
    check("after „yes“ the keys work at once too", await w.js(`!!document.querySelector("dialog[data-delete]")`), false);
    await w.key("Escape", "Escape", 27);
    await over();
    await w.close();
  },
  async bin() {
    const root = join(place, "Изтриване");
    const outside = join(place, "Извън");
    for (const folder of ["Архив/Стари", "Страница_files", ".git", "Празна"]) mkdirSync(join(root, folder), { recursive: true });
    mkdirSync(outside);
    writeFileSync(join(outside, "чужд.md"), "чуждо");
    symlinkSync(outside, join(root, "навън"), "junction");
    const files = { "а.md": "а\n", "б.md": "б\n", "в.md": "в\n", "Архив/едно.md": "едно", "Архив/две.md": "две", "Архив/Стари/три.md": "три", ".git/config": "[core]", "Страница.html": "<h1>Страница</h1>", "Страница_files/стил.css": "h1{}" };
    for (const [name, words] of Object.entries(files)) writeFileSync(join(root, name), words);
    writeFileSync(join(root, "снимка.png"), readFileSync(join(panel, "trial/src-tauri/sample/sunrise.png")));
    const data = join(place, "данни кошче");
    const w = await start(root, data);
    const bin = `${data} кошче`;
    const answers = (word) => writeFileSync(`${bin} отговор.txt`, word);
    const taken = () => readdirSync(bin).filter((n) => existsSync(join(bin, `${n} беше.txt`))).map((n) => [readFileSync(join(bin, `${n} беше.txt`), "utf8").slice(root.length + 1).replaceAll("\\", "/"), join(bin, n)]);
    const inBin = (path) => taken().findLast(([was]) => was === path)?.[1];
    const there = (path) => existsSync(join(root, path));
    const row = (path) => `[data-path="${path}"]`;
    const dialog = () => w.js(`(()=>{const d=document.querySelector("dialog[data-delete]");return d?.open?[...d.querySelectorAll("p")].map(p=>p.innerText.replaceAll("\\u00a0"," ")):null})()`);
    const holder = () => w.js(`(()=>{const a=document.activeElement;return a.dataset.bin??a.className.split(" ")[0]})()`);
    const chosen = () => w.js(`document.querySelector(".row.chosen")?.dataset.path`);
    const bad = () => w.js(`[...document.querySelectorAll(".tree .bad")].map(e=>e.innerText).join(" ")`);
    const asked = () => w.until(`document.querySelector("dialog[data-delete] [data-bin=yes]:not(:disabled)")`);
    const over = () => w.until(`!document.querySelector("dialog[data-delete]")`);
    const right = async (path) => {
      await w.find(path);
      const [x, y] = await w.js(`(()=>{const b=document.querySelector('${row(path)}').getBoundingClientRect();return [b.x+40,b.y+b.height/2]})()`);
      for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "right", buttons: type === "mousePressed" ? 2 : 0, clickCount: 1 });
      await w.until(`document.querySelector("[role=menu]")`);
    };
    const ask = async (path) => {
      await right(path);
      await w.click("[data-menu=delete]");
      await w.until(`document.querySelector("dialog[data-delete]")`);
    };
    /** Asks, presses, and gives what the refusal says. */
    const refusal = async (path) => {
      await ask(path);
      await w.until(`document.querySelector("dialog[data-delete] [data-bin=yes]:not(:disabled), dialog[data-delete] .bad")`);
      if (await w.js(`!!document.querySelector("dialog[data-delete] [data-bin=yes]")`)) await w.click("[data-bin=yes]");
      await w.until(`document.querySelector("dialog[data-delete] .bad")`);
      const [says] = await dialog();
      const only = await w.js(`[...document.querySelectorAll("dialog[data-delete] button")].map(b=>b.innerText)`);
      check(`${path}: after a refusal there is one button, with the keyboard`, [only, await holder()], [["Разбрах"], "no"]);
      await w.click("[data-bin=no]");
      await over();
      return says;
    };
    const page = (command, given) => w.js(call(`plugin:desk-files|${command}`, { root: 1, ...given }));
    let went = 0;
    await w.click("#choose");
    await w.until(`${rows}.includes("в.md")`);

    console.log("A file");
    await w.open("б.md");
    await right("б.md");
    check("the menu offers it, with its key", await w.js(`(()=>{const b=document.querySelector("[data-menu=delete]");return [[...b.children].map(s=>s.innerText),b.disabled]})()`), [["Изтрий", "Delete"], false]);
    await w.picture("1-menu");
    await w.click("[data-menu=delete]");
    await asked();
    check("the question names it and the Recycle Bin", await dialog(), ["Да се изтрие ли файлът „б.md“? Отива в Кошчето на Windows, откъдето можеш да го върнеш."]);
    check("the keyboard stands on the refusal", await holder(), "no");
    await w.picture("2-question-file");
    await w.key("Escape", "Escape", 27);
    await over();
    check("Esc refuses: nothing went, and the tree has the keyboard", [there("б.md"), taken().length, await holder()], [true, 0, "list"]);
    await w.key("Delete", "Delete", 46);
    await asked();
    await w.key("Enter", "Enter", 13);
    await over();
    check("the key Delete asks the same, and Enter refuses", [there("б.md"), taken().length], [true, 0]);
    await w.key("Delete", "Delete", 46);
    await asked();
    await w.click("[data-bin=yes]");
    await over();
    went++;
    check("pressed: gone from the disk and from the tree, its tab closed", [there("б.md"), (await w.js(rows)).includes("б.md"), await w.js(tabs)], [false, false, []]);
    check("it lies whole in the stand-in for the bin", readFileSync(inBin("б.md"), "utf8"), files["б.md"]);
    check("the row beside it is chosen, with the keyboard", [await chosen(), await holder()], ["в.md", "list"]);
    renameSync(inBin("б.md"), join(root, "б.md"));
    went--;
    for (const name of readdirSync(bin)) unlinkSync(join(bin, name));
    await w.until(`${rows}.includes("б.md")`);
    check("brought back, the tree shows it again", true);
    await w.open("б.md");
    check("and it opens as it was", [(await w.shown()).trim(), await w.saying()], ["б", "✓ Записано"]);

    console.log("A folder with open files");
    await w.pick("Архив");
    await w.pick("Архив/Стари");
    await w.open("Архив/едно.md");
    await w.open("Архив/две.md");
    await w.typeAtEnd(" НЕЗАПИСАНО");
    await w.open("Архив/Стари/три.md");
    await w.typeAtEnd(" И ТОВА");
    await ask("Архив");
    await asked();
    check("the question counts what is in it and names what is not saved", await dialog(), [
      "Да се изтрие ли папката „Архив“ с всичко в нея: 3 файла и 1 папка? Отива в Кошчето на Windows, откъдето можеш да я върнеш.",
      "Незаписан текст има в „две.md“ и „три.md“. Табовете остават отворени с него, а в Кошчето отива последният записан вариант.",
    ]);
    await w.picture("3-question-folder");
    await w.key("KeyS", "с", 83, 2);
    check("Ctrl+S does not save behind the question", [readFileSync(join(root, "Архив/две.md"), "utf8"), readFileSync(join(root, "Архив/Стари/три.md"), "utf8")], ["две", "три"]);
    await w.key("KeyP", "п", 80, 2);
    check("and Ctrl+P opens nothing over it", await w.js(`document.querySelectorAll("dialog[open]").length`), 1);
    await w.click("[data-bin=yes]");
    await over();
    went++;
    check("the folder is gone, with the rows in it", [there("Архив"), (await w.js(rows)).some((p) => p.startsWith("Архив"))], [false, false]);
    check("in the stand-in it is whole, as it was saved", ["едно.md", "две.md", "Стари/три.md"].map((n) => readFileSync(join(inBin("Архив"), n), "utf8")), ["едно", "две", "три"]);
    check("the saved one closed, the other two stay", await w.js(tabs), ["б.md", "Архив/две.md", "Архив/Стари/три.md"]);
    await w.click('.tab[data-doc="Архив/Стари/три.md"] .pick');
    check("the text is here, and it is said that the file is gone", [(await w.shown()).trim(), await w.saying(), await w.js(`document.querySelector("[data-news]")?.dataset.news`)], ["три И ТОВА", "● Не е записано", "gone"]);
    await w.save();
    await w.until(`document.querySelector("[data-way=again]")`);
    await w.click("[data-way=again]");
    await w.until(`/✓/.test(document.querySelector(".state").innerText)`);
    check("a save writes the file again, with the folders that it needs", readFileSync(join(root, "Архив/Стари/три.md"), "utf8"), "три И ТОВА");
    await w.until(`${rows}.includes("Архив")`);
    await w.click('.tab[data-doc="Архив/две.md"] .pick');
    await w.click("[data-do=again]");
    await w.until(`/✓/.test(document.querySelector(".state").innerText)`);
    check("so does the button above the text", readFileSync(join(root, "Архив/две.md"), "utf8"), "две НЕЗАПИСАНО");

    console.log("What stays");
    await right(".git");
    check("the menu does not offer .git", await w.js(`document.querySelector("[data-menu=delete]").disabled`));
    await w.key("Escape", "Escape", 27);
    await w.key("Delete", "Delete", 46);
    await sleep(100);
    check("the key says why, with no question", [await bad(), await dialog()], ["Папката „.git“ пази историята на проекта и не се изтрива оттук.", null]);
    await right(".git");
    check("nor does it offer another name for it", await w.js(`document.querySelector("[data-menu=rename]").disabled`));
    await w.key("Escape", "Escape", 27);
    await w.key("F2", "F2", 113);
    await sleep(100);
    check("F2 says why, with no field for a name", [await bad(), await w.js(`!!document.querySelector("#desk-files-name")`)], ["Папката „.git“ пази историята на проекта и не се преименува оттук.", false]);
    check("and the page may not rename it", [await page("rename", { from: ".git", to: "git" }), there(".git/config")], ["kept", true]);
    const one = { kind: "file", files: 1, folders: 0, links: 0 };
    for (const [path, code] of [["", "kept"], [".git", "kept"], ["../Извън", "outsideRoot"], ["навън/чужд.md", "outsideRoot"], ["../Извън/чужд.md", "outsideRoot"], ["C:\\Windows\\win.ini", "outsideRoot"]]) {
      check(`the page may not delete "${path}"`, [await page("what_goes", { path }), await page("to_bin", { path, asked: one })], [code, code]);
    }
    chmodSync(join(root, "Архив/две.md"), 0o444);
    check("a file that may not be changed keeps its folder", await refusal("Архив"), "„Архив/две.md“: Файлът е само за четене. Нищо не е изтрито.");
    check("and is refused by itself", (await w.pick("Архив"), await refusal("Архив/две.md")), "Файлът е само за четене. Нищо не е изтрито.");
    chmodSync(join(root, "Архив/две.md"), 0o666);
    const other = another();
    await other.tell("hold", join(root, "Архив/държан.md"), "мое");
    await w.until(`${rows}.includes("Архив/държан.md")`);
    check("a file that another program holds keeps its folder", await refusal("Архив"), "„Архив/държан.md“: Друга програма държи файла. Нищо не е изтрито.");
    await other.tell("free", join(root, "Архив/държан.md"));
    check("all is where it was", [there("Архив/две.md"), there("Архив/Стари/три.md"), there("Архив/държан.md"), taken().length], [true, true, true, went]);

    console.log("What Windows can answer");
    answers("няма кошче");
    check("no bin: nothing is deleted, and why", await refusal("в.md"), "Windows не може да го сложи в Кошчето. Дискът може да няма Кошче, то да е изключено или това да е твърде голямо за него. Нищо не е изтрито.");
    check("the file is there", [there("в.md"), (await w.js(rows)).includes("в.md")], [true, true]);
    answers("отказва");
    check("a refusal of Windows", await refusal("в.md"), "Windows не дава достъп. Нищо не е изтрито.");
    answers("бавно");
    await ask("Празна");
    await asked();
    check("an empty folder", await dialog(), ["Да се изтрие ли празната папка „Празна“? Отива в Кошчето на Windows, откъдето можеш да я върнеш."]);
    // The work is done as always. Its answer is kept back in the page until both have been looked at:
    // how long that takes on a busy computer nobody knows.
    await w.js(`(()=>{const ask=window.fetch,go=new Promise(r=>window.letGo=()=>{window.fetch=ask;r()});
      window.fetch=async(...given)=>{const answer=await ask(...given);if(String(given[0]).includes("to_bin")){window.answered=true;await go}return answer}})()`);
    await w.js(`(()=>{const b=document.querySelector("[data-bin=yes]");b.click();b.click()})()`);
    await w.until("window.answered");
    check("while Windows works it says so", await w.js(`[...document.querySelectorAll("dialog[data-delete] button")].map(b=>[b.innerText,b.disabled])`), [["Отказ", true], ["Изтрива се…", true]]);
    // The browser lets the page refuse the first Esc only; the next one closes the question.
    for (let i = 0; i < 3; i++) await w.key("Escape", "Escape", 27);
    check("and Esc does not hide it, pressed again and again", (await dialog())?.length, 1);
    await w.js("window.letGo()");
    await over();
    check("two quick presses are one", [there("Празна"), readdirSync(bin).filter((n) => /^\d+$/.test(n)).length], [false, went + 1]);
    writeFileSync(join(bin, `${String(went).padStart(3, "0")} беше.txt`), join(root, "Празна"));
    went++;
    answers("");

    console.log("A link, a page, a picture");
    await ask("навън");
    await asked();
    check("a link says that what is behind it stays", await dialog(), ["Да се изтрие ли връзката „навън“? Отива в Кошчето на Windows, откъдето можеш да я върнеш. Това, към което води, не се пипа."]);
    await w.click("[data-bin=yes]");
    await over();
    went++;
    check("the link is gone and the file behind it is there", [there("навън"), readFileSync(join(outside, "чужд.md"), "utf8")], [false, "чуждо"]);
    await w.open("Страница.html");
    await w.click("[data-do=preview]");
    await w.until(`document.querySelector(".body iframe")`);
    for (const path of ["Страница.html", "снимка.png"]) {
      if (path === "снимка.png") {
        await w.pick(path);
        await w.until(`document.querySelector(".body img, .body canvas")`);
      }
      await ask(path);
      await asked();
      await w.click("[data-bin=yes]");
      await over();
      went++;
      check(`${path}: gone, and its preview closed`, [there(path), await w.js(`!!document.querySelector(".body iframe, .body img, .body canvas")`), (await w.js(tabs)).includes(path)], [false, false, false]);
    }
    check("the folder of the page stays: the question did not name it", there("Страница_files/стил.css"));

    console.log("Something changes meanwhile");
    await ask("Архив");
    await asked();
    await other.tell("write", join(root, "Архив/нов.md"), "нов");
    await w.click("[data-bin=yes]");
    await w.until(`document.querySelector("dialog[data-delete] .bad")`);
    check("a new file in the folder: it is asked again, with the new number", [await dialog(), there("Архив/нов.md"), await holder()], [["Докато четеше въпроса, съдържанието се промени. Нищо не е изтрито.", "Да се изтрие ли папката „Архив“ с всичко в нея: 4 файла и 1 папка? Отива в Кошчето на Windows, откъдето можеш да я върнеш."], true, "no"]);
    await w.click("[data-bin=yes]");
    await over();
    went++;
    check("and then it goes", [there("Архив"), readFileSync(join(inBin("Архив"), "нов.md"), "utf8")], [false, "нов"]);
    await other.tell("write", join(root, "после.md"), "после");
    await w.until(`${rows}.includes("после.md")`);
    check("the disk is watched as before", true);

    console.log("Only a part, and no word");
    mkdirSync(join(root, "Части/Още"), { recursive: true });
    for (const n of [1, 2, 3]) writeFileSync(join(root, `Части/${n}.md`), "х");
    await w.pick("Части");
    await w.until(`${rows}.includes("Части/3.md")`);
    answers("половината");
    const partly = await refusal("Части");
    check("a folder that went in part: what is left is said", partly, `Windows премести само част от папката и спря. В „Части“ остават 2 файла и 1 папка. Потърси останалото в Кошчето.`);
    check("and the tree shows what is there", (await w.js(rows)).filter((p) => /^Части\/\d/.test(p)).sort(), readdirSync(join(root, "Части")).filter((n) => /^\d/.test(n)).map((n) => `Части/${n}`).sort());
    answers("мълчи");
    await w.open("в.md");
    check("gone without a word from Windows", await refusal("в.md"), "„в.md“ вече не е на мястото си, но Windows не потвърди, че е в Кошчето. Провери там.");
    await w.until(`document.querySelector("[data-news=gone]")`);
    check("then the text stays open", (await w.shown()).trim(), "в");
    answers("");

    console.log("In the smallest window");
    await w.send("Emulation.setDeviceMetricsOverride", { width: 720, height: 520, deviceScaleFactor: 1, mobile: false });
    await sleep(200);
    await w.pick("а.md");
    await w.click("[data-do=more]");
    await w.click("[data-menu=delete]");
    await asked();
    check("it is in the menu of Още, and the question is whole", await w.js(`(()=>{const b=document.querySelector("dialog[data-delete]").getBoundingClientRect();return b.left>=0&&b.right<=innerWidth&&b.top>=0&&b.bottom<=innerHeight})()`));
    await w.picture("question-smallest", true);
    await w.click("[data-bin=no]");
    await over();
    const lying = taken().length;
    check("everything that was deleted lies in the stand-in, and nothing went elsewhere", [lying, there("а.md"), there(".git/config")], [went, true, true]);
    other.end();
    // The text that went without a word is still open, and is asked about.
    await w.click('.tab[data-doc="в.md"] .close');
    await w.click("[data-answer=drop]");
    await w.close();
  },

  /** What a session changed in an open file, beside the text from before. */
  async compare() {
    const root = join(place, "Сравнение");
    mkdirSync(root);
    const at = (name) => join(root, name);
    const on = (name) => readFileSync(at(name), "utf8");
    const many = Array.from({ length: 60 }, (_, i) => `ред ${i + 1}`);
    const changed = (...of) => many.map((line, i) => (of.includes(i + 1) ? `${line} СЕСИЯ` : line)).join("\n");
    const first = many.join("\n");
    for (const name of ["а.md", "б.md", "в.md", "г.md"]) writeFileSync(at(name), first);
    writeFileSync(at("голям.md"), "ред с текст\n".repeat(300_000));
    writeFileSync(at("стар.txt"), Buffer.from([0xc2, 0xee, 0xe4, 0xe0]));
    const { tell, end } = another();
    const w = await start(root, join(place, "данни сравнение"));
    await w.click("#choose");
    const line = `document.querySelector("[data-changed]")`;
    const box = `document.querySelector("[data-compare=disk]")`;
    const side = (which) => w.js(`document.querySelector(".cm-merge-${which} .cm-content").innerText`);
    const places = () => w.js(`Number(document.querySelector("[data-places]").dataset.places)`);
    const here = () => w.js(`document.activeElement.className.split(" ")[0]`);
    const writes = async (name, text) => {
      await tell("write", at(name), text);
      await w.until(line);
    };
    const look = async () => {
      await w.click("[data-do=compare]");
      await w.until(box);
      await w.until(`document.querySelector(".cm-merge-b .cm-content")`);
      await sleep(120);
    };
    const esc = () => w.key("Escape", "Escape", 27);

    console.log("The line above a changed file");
    await w.open("а.md");
    check("nothing changed: no line", await w.js(`!!${line}`), false);
    await w.js(`document.querySelector(".text .cm-content").focus()`);
    await writes("а.md", changed(2, 50));
    const says = await w.js(`${line}.innerText`);
    check("it says what and when", [/Друга програма промени файла на диска в \d\d:\d\d/.test(says), says.includes("Виж промяната")], [true, true]);
    check("the new text is there, saved, and the keyboard stays in it", [(await w.shown()).includes("ред 2 СЕСИЯ"), await w.saying(), await here()], [true, "✓ Записано", "cm-content"]);
    await w.picture("1-line");

    console.log("The comparison");
    await look();
    check("before on the left, now on the right", [(await side("a")).includes("ред 2\n"), (await side("b")).includes("ред 2 СЕСИЯ"), (await side("b")).includes("ред 50 СЕСИЯ")], [true, true, true]);
    check("two places, and what is the same is folded", [await places(), (await side("b")).includes("ред 25"), await w.js(`document.querySelector(".cm-merge-b .cm-collapsedLines").innerText.includes("еднакви реда")`)], [2, false, true]);
    check("the keyboard is in it, on no button", await here(), "compare");
    await w.picture("2-compare-light");
    await w.picture("3-compare-dark", true);
    const c = colours(w, check);
    for (const [look, theme] of THEMES) {
      await c.choose(look, theme);
      await c.have("the comparison", look, theme, [[".cm-merge-a", "backgroundColor", "editor"], [".cm-merge-b", "color", "on-editor"], ["[data-way=keep]", "backgroundColor", "button"], ["[data-way=before]", "color", "text"], ["[data-part]", "color", "soft"], [".compare .count", "color", "soft"]]);
      if (pictures) writeFileSync(join(pictures, `compare-${look}-${theme}.png`), Buffer.from((await w.send("Page.captureScreenshot")).data, "base64"));
    }
    await c.choose("modern", "system");
    await w.send("Emulation.setDeviceMetricsOverride", { width: 720, height: 520, deviceScaleFactor: 1, mobile: false });
    await sleep(300);
    const fits = await w.js(`(()=>{const b=document.querySelector(".compare"),r=b.getBoundingClientRect(),both=b.querySelector(".both").getBoundingClientRect();
      return [b.scrollWidth<=b.clientWidth,[...b.querySelectorAll(".ways button")].every(e=>{const q=e.getBoundingClientRect();return q.left>=r.left&&q.right<=r.right}),both.height>90]})()`);
    check("in the smallest window all buttons and a part of the texts are in sight", fits, [true, true, true]);
    await w.picture("compare-smallest");
    await w.send("Emulation.setDeviceMetricsOverride", { width: 720, height: 300, deviceScaleFactor: 1, mobile: false });
    await sleep(300);
    check("lower still: every button can be reached, and none lies on the line of the file", await w.js(hiddenButtons(".compare")), { hidden: [], over: false, texts: true });
    await w.picture("compare-low");
    await w.send("Emulation.clearDeviceMetricsOverride");
    await w.js(`document.querySelector(".compare").focus()`);
    await w.save();
    check("Ctrl+S does nothing behind it", [on("а.md") === changed(2, 50), await w.js(`!!${box}`)], [true, true]);
    await esc();
    check("Esc closes it and changes nothing", [await w.js(`!!${box}`), await w.js(`!!${line}`), await w.saying(), on("а.md") === changed(2, 50), await here()], [false, true, "✓ Записано", true, "cm-content"]);
    await tell("write", at("а.md"), changed(2, 30, 50));
    await w.until(`document.querySelector(".state").innerText && document.querySelector("[data-followed]")`);
    await sleep(900);
    await look();
    check("several changes are shown as one", await places(), 3);
    await w.click("[data-way=keep]");
    check("the new one is kept: no line, saved", [await w.js(`!!${box}`), await w.js(`!!${line}`), await w.saying(), await here()], [false, false, "✓ Записано", "cm-content"]);
    await writes("а.md", changed(2, 30, 50, 55));
    await look();
    check("the next change is compared with what was kept", await places(), 1);
    await w.click("[data-way=before]");
    check("the earlier text is back and not saved", [(await w.shown()).includes("ред 2 СЕСИЯ"), await w.saying(), await w.js(`!!${line}`)], [true, "● Не е записано", false]);
    check("the disk still holds that of the session", on("а.md") === changed(2, 30, 50, 55));
    await sleep(1500);
    check("also after a while", [on("а.md") === changed(2, 30, 50, 55), await w.js(`!!document.querySelector("[data-news]")`)], [true, false]);
    await w.save();
    check("a save writes it", [on("а.md") === changed(2, 30, 50), await w.saying()], [true, "✓ Записано"]);
    await w.key("KeyZ", "z", 90, 2);
    await w.save();
    check("Ctrl+Z brings back that of the session", on("а.md") === changed(2, 30, 50, 55));

    console.log("In part, with the keyboard");
    await w.open("б.md");
    await writes("б.md", changed(5, 25, 45));
    await w.js(`document.querySelector("[data-do=compare]").focus()`);
    await w.key("Enter", "Enter", 13);
    await w.until(`document.querySelectorAll("[data-part]").length===3`);
    const names = [];
    for (let i = 0; i < 12; i++) {
      await w.key("Tab", "Tab", 9);
      names.push(await w.js(`document.activeElement.dataset.way ?? (document.activeElement.dataset.part!==undefined?"part":document.activeElement.getAttribute("aria-label"))`));
    }
    check("Tab reaches the buttons and each part", [names.slice(0, 3), names.filter((n) => n === "part").length], [["keep", "before", "text"], 3]);
    await w.js(`document.querySelectorAll("[data-part]")[1].focus()`);
    await w.key("Enter", "Enter", 13);
    await sleep(100);
    check("one part goes back, and nothing is taken yet", [await places(), (await side("b")).includes("ред 25 СЕСИЯ"), await w.js(text("[data-places]")), await w.saying(), await here()], [2, false, "Върнати: 1 от 3 места. Текстът още не е сменен.", "✓ Записано", "compare"]);
    await w.picture("compare-part");
    await esc();
    check("Esc after a part: the text is as it was", [await w.js(`!!${box}`), await w.saying()], [false, "✓ Записано"]);
    await look();
    await w.click("[data-part]");
    await w.click("[data-way=again]");
    check("from the beginning", await places(), 3);
    await w.click("[data-part]");
    await sleep(100);
    await w.click("[data-way=keep]");
    check("the rest is kept, not saved", [(await w.shown()).includes("ред 5 СЕСИЯ"), (await w.shown()).includes("ред 25 СЕСИЯ"), await w.saying(), on("б.md") === changed(5, 25, 45)], [false, true, "● Не е записано", true]);
    await w.save();
    check("and saved after that", on("б.md") === changed(25, 45));

    console.log("A change while it is looked at");
    await w.open("в.md");
    await writes("в.md", changed(5, 45));
    await look();
    await w.click("[data-part]");
    await tell("write", at("в.md"), changed(5, 20, 45));
    await w.until(`document.querySelector("[data-anew]")`);
    check("it is shown anew and says so", [await places(), await w.js(`!!${box}`)], [3, true]);
    await tell("write", at("в.md"), first);
    await w.until(`!${box}`);
    check("all is as before again: nothing to compare", [await w.js(`!!${line}`), await w.saying()], [false, "✓ Записано"]);

    console.log("Text that is not saved");
    await w.open("г.md");
    await writes("г.md", changed(3));
    await w.typeAtEnd(" МОЕТО");
    await tell("write", at("г.md"), changed(3, 4));
    await w.until(`document.querySelector("[data-news=changed]")`);
    check("it is the conflict of before, and my text stays", [await w.js(`!!${line}`), (await w.shown()).includes("МОЕТО"), await w.saying()], [false, true, "● Не е записано"]);
    await w.click("[data-do=choose]");
    await w.click("[data-way=disk]");
    check("the text of the disk was taken: it was seen", [await w.js(`!!${line}`), await w.saying()], [false, "✓ Записано"]);
    await writes("г.md", changed(3, 4, 6));
    await w.click("[data-do=heard]");
    check("the line can be put away", [await w.js(`!!${line}`), await here()], [false, "cm-content"]);

    console.log("Files with no comparison");
    await w.open("голям.md");
    await w.until(`document.querySelector(".band")`);
    await tell("write", at("голям.md"), `НОВО\n${"ред с текст\n".repeat(300_000)}`);
    await w.until(line);
    check("over 5 MB: the line, why, and no button", [/над 5 MB.*само за преглед/s.test(await w.js(`${line}.innerText`)), await w.js(`!!document.querySelector("[data-do=compare]")`)], [true, false]);
    await w.open("стар.txt");
    await tell("write", at("стар.txt"), "вече е UTF-8");
    await w.until(line);
    check("a file that was only for viewing", [/досега беше отворен само за преглед/.test(await w.js(`${line}.innerText`)), await w.js(`!!document.querySelector("[data-do=compare]")`), await w.saying()], [true, false, "✓ Записано"]);

    console.log("The made-up session of the trial window");
    await w.open("а.md");
    await w.js(`(()=>{const h=document.querySelector("#work");h.value="changes";h.dispatchEvent(new Event("change",{bubbles:true}))})()`);
    await w.until(line);
    await look();
    check("it changes two lines on the disk", [await places(), on("а.md").match(/измислена сесия/g).length], [2, 2]);
    await w.click("[data-way=before]");
    check("and the earlier text comes back, not saved", [(await w.shown()).includes("измислена"), await w.saying(), on("а.md").includes("измислена")], [false, "● Не е записано", true]);
    await w.click(".tab.front .close");
    await w.click("[data-answer=drop]");
    end();
    await w.close();
  },

  /** A text that a session proposes, for a passage and for a whole file. */
  async propose() {
    const root = join(place, "Предложения");
    mkdirSync(root);
    const at = (name) => join(root, name);
    const on = (name) => readFileSync(at(name), "utf8");
    const whole = "# Водород\n\nПърви абзац.\nВтори ред на абзаца.\n\nПоследен абзац.\n";
    for (const name of ["а.md", "б.md"]) writeFileSync(at(name), whole);
    const long = `# Водород\n${"\n".repeat(9)}Последен абзац.\n`;
    writeFileSync(at("в.md"), long);
    writeFileSync(at("стар.txt"), Buffer.from([0xc2, 0xee, 0xe4, 0xe0]));
    const { tell, end } = another();
    const w = await start(root, join(place, "данни предложения"));
    await w.send("Network.enable");
    await w.click("#choose");
    // The clipboard of the user is not touched.
    await w.js(`Object.defineProperty(navigator,"clipboard",{value:{writeText:async(t)=>{window.copied=t}}})`);
    const box = `document.querySelector("[data-compare=proposal]")`;
    const says = () => w.js(`${box}.querySelector(".say").innerText`);
    const why = `document.querySelector("[data-why]")`;
    const side = (which) => w.js(`document.querySelector(".cm-merge-${which} .cm-content").innerText`);
    const sessions = (value) => w.js(`(()=>{const h=document.querySelector("#work");h.value="${value}";h.dispatchEvent(new Event("change",{bubbles:true}))})()`);
    /** Marks the third and the fourth line and hands them to the first session. */
    const hand = async () => {
      await w.click(".text .cm-line:nth-child(3)");
      await w.key("Home", "Home", 36);
      await w.key("ArrowDown", "ArrowDown", 40, 8);
      await w.key("End", "End", 35, 8);
      await w.click("[data-do=send]");
      await w.click("[data-do=hand]");
      await w.until(`!document.querySelector("dialog")`);
    };
    const answer = async (how) => {
      await w.click(`[data-answer=${how}]`);
      await w.until(box);
      await sleep(150);
    };

    console.log("An answer to an excerpt");
    await w.open("а.md");
    await hand();
    await answer("fits");
    check("who proposes, and both texts", [(await says()).includes("„Статия за водорода (Claude Code)“ предлага друг текст за откъс"), (await side("a")).includes("Втори ред на абзаца.\n"), (await side("b")).includes("Втори ред на абзаца. (по-ясно)")], [true, true, true]);
    await w.picture("4-proposal");
    await w.key("Escape", "Escape", 27);
    check("Esc: the text is as it was, and the proposal waits", [(await w.shown()).includes("по-ясно"), await w.saying(), await w.js(`!!document.querySelector("[data-waiting]")`)], [false, "✓ Записано", true]);
    await w.click("[data-do=proposal]");
    await w.click("[data-way=accept]");
    check("accepted: in the text, not saved, and not on the disk", [(await w.shown()).match(/по-ясно/g)?.length, await w.saying(), on("а.md") === whole, await w.js(`!!${box}`)], [2, "● Не е записано", true, false]);
    await w.key("KeyZ", "z", 90, 2);
    check("Ctrl+Z takes it back", [(await w.shown()).includes("по-ясно"), await w.saying()], [false, "✓ Записано"]);

    console.log("With text that is not saved");
    await w.typeAtEnd("МОЕТО");
    await answer("fits");
    check("it is compared with the unsaved text", [await w.js(text(".heads b")), (await says()).includes("предлага")], ["Твоят незаписан текст", true]);
    const kept = on("а.md");
    await w.key("KeyS", "с", 83, 2);
    await sleep(400);
    check("Ctrl+S does not save what the comparison hides", [on("а.md") === kept, await w.saying()], [true, "● Не е записано"]);
    await w.click("[data-way=refuse]");
    check("refused: my text stays as it was", [(await w.shown()).includes("по-ясно"), (await w.shown()).includes("МОЕТО"), await w.saying()], [false, true, "● Не е записано"]);
    await answer("fits");
    await w.click("[data-way=accept]");
    await w.save();
    check("accepted and saved: mine and the proposed", on("а.md"), whole.replace("абзац.\nВтори ред на абзаца.", "абзац. (по-ясно)\nВтори ред на абзаца. (по-ясно)") + "МОЕТО");

    console.log("A passage that is not where it was");
    await w.open("б.md");
    await hand();
    await answer("moved");
    const moved = on("б.md");
    check("it is said, and there is nothing to accept", [(await w.js(`${why}.innerText`)).includes("на ред 3"), await w.js(`!!document.querySelector("[data-way=accept]")`), await w.js(`document.querySelectorAll("[data-part]").length`)], [true, false, 0]);
    check("both texts are there", [(await side("a")).includes("Втори ред на абзаца."), (await side("b")).includes("по-ясно")], [true, true]);
    await w.picture("5-moved");
    await w.click("[data-way=copy]");
    check("the proposal can be copied", await w.js(`window.copied`), "Първи абзац. (по-ясно)\nВтори ред на абзаца. (по-ясно)");
    await w.click("[data-way=refuse]");
    check("nothing was applied", [(await w.shown()).includes("по-ясно"), await w.saying(), on("б.md") === moved], [false, "✓ Записано", true]);

    console.log("For the whole file, in part, and several");
    await w.open("в.md");
    await sessions("proposes");
    await w.until(`document.querySelectorAll("[data-part]").length>1`);
    const parts = await w.js(`Number(document.querySelector("[data-places]").dataset.places)`);
    await w.click("[data-part]");
    await sleep(100);
    await w.click("[data-way=accept]");
    check("all but one part is accepted", [parts > 1, (await w.shown()).startsWith("# Водород\n"), (await w.shown()).includes("Последен абзац. (по-ясно)"), on("в.md") === long], [true, true, true, true]);
    await sessions("proposes");
    await w.until(box);
    // The text changes on the disk under the proposal: it was made of another text now.
    await w.click("[data-way=refuse]");
    await w.save();
    await sessions("proposes");
    await w.until(box);
    await tell("write", at("в.md"), "съвсем друго\n");
    await w.until(why);
    check("the text changed meanwhile: it no longer fits", [(await w.js(`${why}.innerText`)).includes("след като предложението е направено"), await w.js(`!!document.querySelector("[data-way=accept]")`), (await side("a")).includes("съвсем друго")], [true, false, true]);
    await w.click("[data-way=refuse]");

    console.log("What cannot be edited");
    await w.open("стар.txt");
    await sessions("proposes");
    await w.until(why);
    check("only for viewing: said, and nothing to accept", [(await w.js(`${why}.innerText`)).includes("само за преглед"), await w.js(`!!document.querySelector("[data-way=accept]")`)], [true, false]);
    await w.click("[data-way=refuse]");
    check("no link was opened and nothing was asked of the network", [w.links(), w.asked.filter((url) => !/^(http:\/\/(ipc|tauri)\.localhost|data:|blob:)/.test(url))], [[], []]);
    end();
    await w.close();
  },

  async sample() {
    const data = join(place, "данни 5");
    const w = await start("", data);
    await w.click("#sample");
    await w.until(`${rows}.length>3`);
    check("Пробна папка is made and shown", await w.js(rows), ["Данни", "Особени случаи", "Снимки", "Статии", "Започни оттук.md", "Картини в текста.md", "Преглед на Markdown.md", "Страница.html", "Текст за сесия.md"]);
    await w.pick("Особени случаи");
    await w.open("Особени случаи/Стара кодировка windows-1251.txt");
    await w.click("[data-do='1251']");
    await w.until(`${text(".text .cm-content")}.includes("чудесен ден")`);
    check("its windows-1251 file reads correctly", true);
    await w.open("Картини в текста.md");
    await w.click("[data-do=preview]");
    await w.until(`document.querySelector("section img")?.naturalWidth===720 && document.querySelectorAll("section .picture")[2].innerText.includes("няма")`);
    check("its picture is shown, the one of the network and the missing one are words", await w.js(`[...document.querySelectorAll("section .picture")].map(p=>p.innerText)`), ["", "Картина: Залез", "Картина: Диаграма. Файлът или папката вече ги няма."]);
    await w.picture("27-sample-picture");
    await w.click("[data-do=preview]");
    await w.open("Започни оттук.md");
    await w.typeAtEnd("запазено");
    await w.save();
    await w.click("#sample");
    await w.until(`!document.querySelector(".tab")`);
    await w.open("Започни оттук.md");
    check("opened again, it keeps what was saved", (await w.shown()).includes("запазено"));
    await w.picture("10-sample");
    // What the user is asked to do: two lines of the file made for it, one with /, one with @.
    await w.open("Текст за сесия.md");
    await w.click(".text .cm-content");
    await w.key("Home", "Home", 36, 2);
    for (let i = 0; i < 4; i++) await w.key("ArrowDown", "ArrowDown", 40);
    for (let i = 0; i < 2; i++) await w.key("ArrowDown", "ArrowDown", 40, 8);
    await w.click("[data-do=send]");
    await w.until(`document.querySelector("dialog")`);
    const part = "Файл: Текст за сесия.md\nРедове: 5–6\n\n/review преди всичко друго\nПосле виж @docs/план.md и сравни с таблицата.\n";
    check("„Текст за сесия.md“: two places framed, two named, the button says two", [await w.js(`[...document.querySelectorAll("dialog [data-is=text] mark")].map(m=>m.textContent)`), await w.js(`document.querySelectorAll("dialog [data-is=marks] [data-kind]").length`), await w.js(text("[data-do=hand]"))], [["/review", "@docs/план.md"], 2, "Изпрати с 2 отбелязани места"]);
    await w.picture("28-sample-marks");
    await w.click("[data-do=hand]");
    await w.until(`!document.querySelector("dialog")`);
    check("and it arrives as it was", await w.js(`document.querySelector("[data-got] pre").textContent`), part);
    // And with a picture and a page.
    await w.pick("Снимки");
    await w.pick("Снимки/Изгрев.png");
    await w.until(`document.querySelector("section .place img")?.naturalWidth===720`);
    check("a press on its picture shows it, with its size", (await w.js(text("section [data-facts]"))).startsWith("Изгрев.png · 720 × "));
    await w.picture("36-sample-picture");
    await w.picture("37-sample-picture-dark", true);
    await w.open("Страница.html");
    await w.click("[data-do=preview]");
    const inside = `document.querySelector("iframe")?.contentDocument`;
    await w.until(`${inside}?.querySelector("img")?.naturalWidth===720`);
    check("its page shows the heading, the table and the picture, and no red line", await w.js(`[${inside}.querySelector("h1").innerText, ${inside}.querySelectorAll("td").length, ${inside}.querySelectorAll(".red").length, ${inside}.body.innerText.includes("Този червен ред")]`), ["Водородът в числа", 6, 0, false]);
    await w.picture("38-sample-page");
    await w.picture("39-sample-page-dark", true);
    await w.click("[data-do=browser]");
    for (let i = 0; i < 1200 && !w.links().length; i++) await sleep(50);
    check("„Отвори в браузъра“ would open this file", [w.links().length, /Пробна папка.Страница\.html$/.test(w.links()[0])], [1, true]);
    await w.close();
  },

  async watch() {
    const root = join(place, "Следене");
    mkdirSync(join(root, "Папка/Вътре"), { recursive: true });
    mkdirSync(join(root, "Друга"));
    const base = `${BOM}едно\r\nдве\r\n`;
    const on = (n) => join(root, n);
    const read = (n) => readFileSync(on(n), "utf8");
    for (const n of ["чист.md", "мой.md", "мой 2.md", "отзад.md", "изтрит.md", "държан.md", "Папка/а.md"]) writeFileSync(on(n), base);
    writeFileSync(on("дълъг.md"), "ред\n".repeat(400));
    writeFileSync(on("стар.txt"), Buffer.from([0xc2, 0xee, 0xe4, 0xe0]));
    const other = another();
    const w = await start(root, join(place, "данни 6"));
    // Notes what the page asks to be watched.
    await w.js(`(()=>{const f=window.fetch; window.watched={}; window.lists=0; window.fetch=(u,o)=>{
      try{const b=typeof o?.body==="string"?JSON.parse(o.body):{}; if(/watch$/.test(decodeURIComponent(u))) window.watched[b.who]=b.items.map(i=>i.path);
      if(/list$/.test(decodeURIComponent(u))) window.lists++}catch{} return f(u,o)}})()`);
    const there = (path, yes = true) => w.until(`${rows}.includes(${JSON.stringify(path)})===${yes}`);
    await w.click("#choose");
    await w.pick("Папка");
    await there("Папка/а.md");

    await other.tell("write", on("Папка/нов.md"), "x");
    await there("Папка/нов.md");
    await other.tell("rename", on("Папка/нов.md"), on("Папка/друг.md"));
    await there("Папка/друг.md");
    check("a file that another program makes and renames shows without a click", (await w.js(rows)).includes("Папка/нов.md"), false);
    await other.tell("remove", on("Папка/друг.md"));
    await there("Папка/друг.md", false);
    await other.tell("folder", on("Папка/Нова"));
    await there("Папка/Нова");
    check("one that it removes goes, and a new folder comes", true);
    await w.pick("Папка/Нова");
    await w.until(`${text(".all")}.includes("Празна папка")`);
    await other.tell("unfolder", on("Папка/Нова"));
    await there("Папка/Нова", false);
    check("an open folder that is removed goes too", (await w.js(text(".all"))).includes("Празна папка"), false);
    await w.pick("Папка/Вътре");
    await sleep(1200);
    await other.tell("rename", on("Папка"), on("Папка 2"));
    await there("Папка 2");
    await sleep(1300);
    check("while its folders are open, another program can rename the one above them", (await w.js(rows)).some((p) => p.startsWith("Папка/")), false);
    await other.tell("rename", on("Папка 2"), on("Папка"));
    await there("Папка");
    await w.pick("Папка");
    await w.pick("Друга");
    await w.until(`window.watched.folders?.length===3`);
    await w.pick("Папка");
    await w.until(`window.watched.folders?.length===2`);
    check("only the open folders are watched, and a closed one no more", await w.js(`window.watched.folders`), ["", "Друга"]);

    const followed = `document.querySelector("[data-followed]")`;
    const news = `document.querySelector("[data-news]")?.dataset.news`;
    await w.open("отзад.md");
    await w.open("чист.md");
    check("the open tabs are watched", await w.js(`window.watched.files`), ["отзад.md", "чист.md"]);
    await other.tell("write", on("чист.md"), `${base}ДРУГАТА\r\n`);
    await w.until(followed);
    check("a tab without changes takes the new text and says so", [(await w.shown()).includes("ДРУГАТА"), await w.saying(), /Обновен от диска в \d/.test(await w.js(`${followed}.innerText`))], [true, "✓ Записано", true]);
    await w.picture("11-followed");
    await w.typeAtEnd("МОЕТО");
    await w.save();
    await sleep(1300);
    check("then my text is saved over it, with BOM and CRLF, and my own save is no news", [read("чист.md"), await w.js(`${news}??null`), await w.js(`!!${followed}`), await w.saying()], [`${base}ДРУГАТА\r\nМОЕТО`, null, false, "✓ Записано"]);
    await other.tell("anew", on("чист.md"), `${base}ТРЕТА\r\n`);
    await w.until(`${text(".text .cm-content")}.includes("ТРЕТА")`);
    check("a program that saves by removing the file first: the text follows, nothing is called gone", await w.js(`${news}??null`), null);
    await w.click(".text .cm-content");
    await w.key("KeyZ", "з", 90, 2);
    check("Ctrl+Z brings back what the other program took away", [(await w.shown()).includes("МОЕТО"), await w.saying()], [true, "● Не е записано"]);
    await w.key("KeyY", "ъ", 89, 2);
    await other.tell("write", on("отзад.md"), `${base}ОТЗАД\r\n`);
    await sleep(1300);
    await w.open("отзад.md");
    check("a tab behind follows too", [(await w.shown()).includes("ОТЗАД"), await w.saying()], [true, "✓ Записано"]);

    await w.open("дълъг.md");
    await w.js(`document.querySelector(".cm-scroller").scrollTop=3000`);
    await sleep(100);
    await other.tell("write", on("дълъг.md"), `${"ред\n".repeat(400)}НАКРАЯ\n`);
    await w.until(followed);
    check("the place in a long text stays", Math.abs((await w.js(`document.querySelector(".cm-scroller").scrollTop`)) - 3000) < 30);

    await w.open("мой.md");
    await w.typeAtEnd("МОЕТО");
    await other.tell("write", on("мой.md"), `${base}ТЯХНОТО\r\n`);
    await w.until(`${news}==="changed"`);
    check("a tab with text that is not saved: said, and nothing is overwritten", [(await w.shown()).includes("МОЕТО"), (await w.shown()).includes("ТЯХНОТО"), await w.saying(), read("мой.md")], [true, false, "● Не е записано", `${base}ТЯХНОТО\r\n`]);
    await w.picture("12-news");
    await w.click("[data-do=choose]");
    await w.until(`document.querySelectorAll(".cm-mergeView .cm-changedLine").length>1`);
    check("the same three ways as at a save", await w.js(`[...document.querySelectorAll("[data-way]")].map(b=>b.dataset.way)`), ["mine", "copy", "disk", "later"]);
    await w.click("[data-way=later]");
    check("back to the text: it is still said", await w.js(news), "changed");
    await w.click("[data-do=choose]");
    await w.click("[data-way=mine]");
    await w.until(`!document.querySelector(".conflict")`);
    await sleep(1300);
    check("mine is written over what was shown, and that is no news", [read("мой.md"), await w.js(`${news}??null`), await w.saying()], [`${base}МОЕТО`, null, "✓ Записано"]);

    await w.open("мой 2.md");
    await w.typeAtEnd("МОЕТО");
    await other.tell("write", on("мой 2.md"), `${base}ТЯХНОТО\r\n`);
    await w.until(`${news}==="changed"`);
    await w.click(".text .cm-content");
    await w.key("KeyZ", "з", 90, 2);
    await w.until(followed);
    check("mine taken back with Ctrl+Z: the text of the disk comes in", [(await w.shown()).includes("ТЯХНОТО"), await w.js(`${news}??null`), await w.saying()], [true, null, "✓ Записано"]);

    await w.open("изтрит.md");
    await other.tell("remove", on("изтрит.md"));
    await w.until(`${news}==="gone"`);
    check("the file of a tab is removed: said, and the text is here", [(await w.shown()).includes("едно"), await w.saying()], [true, "● Не е записано"]);
    await w.picture("13-gone");
    await w.click(".tab.front .close");
    check("closing it asks first", await w.js(`!!document.querySelector("[data-answer=stay]")`));
    await w.click("[data-answer=stay]");
    await w.click("[data-do=again]");
    await w.until(`!${news}`);
    check("and it can be made again", [read("изтрит.md"), await w.saying()], [base, "✓ Записано"]);

    await w.open("държан.md");
    await other.tell("hold", on("държан.md"), `${base}ПУСНАТ\r\n`);
    await sleep(1500);
    check("a file that the other program still keeps for itself: nothing is said to be wrong", [await w.js(`${news}??null`), (await w.shown()).includes("едно")], [null, true]);
    await other.tell("free", on("държан.md"));
    await w.until(`${text(".text .cm-content")}.includes("ПУСНАТ")`);
    check("and its text comes when it lets go", await w.saying(), "✓ Записано");

    await w.open("стар.txt");
    await other.tell("write", on("стар.txt"), "вече в UTF-8");
    await w.until(`${text(".state")}==="✓ Записано"`);
    check("a file only for viewing becomes one for editing when it is saved in UTF-8", (await w.shown()).includes("вече в UTF-8"));
    const before = await w.js(`window.watched.files.length`);
    await w.click(".tab.front .close");
    await w.until(`window.watched.files.length===${before - 1}`);
    check("a closed tab is watched no more", (await w.js(`window.watched.files`)).includes("стар.txt"), false);

    // As an agent does it: five hundred files in about three seconds.
    await w.pick("Друга");
    await w.pick("Друга");
    await w.js(`(()=>{window.lists=0; window.gap=0; let t=performance.now(); const f=()=>{const n=performance.now(); window.gap=Math.max(window.gap,n-t); t=n; window.beat=requestAnimationFrame(f)}; f()})()`);
    const { begun, done } = await other.tell("many", on("Друга"), 500, 0.004);
    const all = `document.querySelector(".all").offsetHeight/26`;
    await w.until(`${all}>=500`);
    const late = Date.now() - done;
    await sleep(700);
    const [lists, gap] = await w.js(`(()=>{cancelAnimationFrame(window.beat); return [window.lists, Math.round(window.gap)]})()`);
    console.log(`     500 files in ${Math.round(done - begun)} ms: all shown ${Math.round(late)} ms after the last, the folder read ${lists} times, longest time between two frames ${gap} ms`);
    check("500 files at once are gathered: the folder is read about twice a second", lists <= (done - begun) / 500 + 3);
    check("and the window does not stop", gap < 250);
    await w.find("Друга/много 499.md");
    check("all are there", [(await w.js(rows)).includes("Друга/много 499.md"), readdirSync(on("Друга")).length], [true, 500]);
    other.end();
    await w.close();
  },

  async inside() {
    const root = join(place, "Във файловете");
    mkdirSync(join(root, "Статии"), { recursive: true });
    mkdirSync(join(root, "node_modules"));
    writeFileSync(join(root, "Статии/дълга.md"), `${"ред\r\n".repeat(300)}За ВОДОРОДА и клетките\r\n${"ред\r\n".repeat(300)}`);
    writeFileSync(join(root, "Статии/друга.md"), "нищо\nводород\n");
    writeFileSync(join(root, "node_modules/скрит.md"), "водород");
    writeFileSync(join(root, "снимка.bin"), Buffer.from([0, 1, 2, 3]));
    writeFileSync(join(root, "голям.md"), "водород\n".repeat(400_000));
    for (let i = 0; i < 1500; i++) writeFileSync(join(root, "Статии", `пълнеж ${i}.md`), "пълнеж ".repeat(3000));
    const w = await start(root, join(place, "данни 7"));
    await w.click("#choose");
    await w.until(`${rows}.length>2`);
    await w.key("KeyF", "Ф", 70, 10);
    check("Ctrl+Shift+F opens the search, ready to type", await w.js(`document.activeElement?.hasAttribute("data-inside")`));
    const says = text(".inside [role=status]");
    const search = async (words) => {
      await w.js(`document.querySelector("[data-inside]").select()`);
      await w.type(words);
      await w.key("Enter", "Enter", 13);
    };
    const ended = () => w.until(`/^(Намерени:|Няма|Показани)/.test(${says})`);
    await search("воДОрод");
    await ended();
    const hits = `[...document.querySelectorAll("[data-hit]")].map(h=>[h.dataset.hit,h.querySelector("mark").innerText,h.querySelector(".words").innerText])`;
    check("other capitals, Cyrillic: file, number and line", (await w.js(hits)).sort(), [
      ["Статии/друга.md:2", "водород", "водород"],
      ["Статии/дълга.md:301", "ВОДОРОД", "За ВОДОРОДА и клетките"],
    ]);
    const word = await w.js(says);
    check("what was skipped is said", [/2 реда в 2 файла/.test(word), /1 голям файл/.test(word), /1 файл без текст/.test(word)], [true, true, true]);
    await w.picture("14-inside");
    await w.click(`[data-hit="Статии/дълга.md:301"]`);
    await w.until(`document.querySelector(".tab.front")?.dataset.doc==="Статии/дълга.md" && ${text(".text .cm-content")}.includes("ВОДОРОДА")`);
    await sleep(200);
    const chosen = `(()=>{const s=document.getSelection().toString(), l=document.querySelector(".cm-activeLineGutter")?.innerText, a=document.querySelector(".cm-activeLine")?.getBoundingClientRect(), b=document.querySelector(".cm-scroller").getBoundingClientRect(); return [s,l,a?.top>b.top&&a?.bottom<b.bottom]})()`;
    check("a click opens the file at the line, with the word selected", await w.js(chosen), ["ВОДОРОД", "301", true]);
    await w.js(`document.querySelector(".cm-scroller").scrollTop=0`);
    await w.click(`[data-hit="Статии/дълга.md:301"]`);
    await sleep(200);
    check("a second click goes there again in the open tab", await w.js(chosen), ["ВОДОРОД", "301", true]);

    // The page itself presses the button as soon as it is there: the search is quick.
    await w.js(`(()=>{const f=()=>{const b=document.querySelector("[data-do=stop]"); b?b.click():requestAnimationFrame(f)}; f()})()`);
    await search("няма такава дума");
    check("a search is stopped with the button, and says so", [/^Спряно/.test(await w.js(says)), await w.js(`!!document.querySelector("[data-do=stop]")`)], [true, false]);
    await sleep(500);
    check("and stays stopped", /^Спряно/.test(await w.js(says)));
    await search("пълнеж");
    await ended();
    check("many answers: the first thousand lines", [await w.js(`document.querySelectorAll("[data-hit]").length`), /първите 1000/.test((await w.js(says)).replace(/\s(?=000)/, ""))], [1000, true]);
    await search("няма такава дума");
    await ended();
    check("nothing found is said", /^Няма такъв текст/.test(await w.js(says)));

    // A portion of an answer that never comes. Of each list that is asked for meanwhile the first one is lost.
    await w.js(`(()=>{const c=window.__TAURI_INTERNALS__.callbacks, set=c.set.bind(c);
      window.lost=0; c.set=(id,f)=>set(id,(d)=>{ if(window.losing&&d&&d.index===0&&"message" in d){window.lost++;return} return f(d)})})()`);
    const losing = (now) => w.js(`(()=>{window.losing=${now}; const n=window.lost; window.lost=0; return n})()`);
    const notWhole = "Част от отговора не пристигна и списъкът може да не е пълен. Опитай отново.";
    await losing(true);
    await search("воДОрод");
    await w.until(`${says}.includes(${JSON.stringify(notWhole)})`);
    check("a lost portion ends the search inside files with words, and not with „no such text“", [(await losing(false)) > 0, (await w.js(says)).startsWith(notWhole), await w.js(`!!document.querySelector("[data-do=stop]")`)], [true, true, false]);
    await w.picture("14-inside-lost");
    await search("воДОрод");
    await ended();
    check("the next search is whole again", [(await w.js(hits)).length, (await w.js(says)).includes(notWhole)], [2, false]);

    await w.key("Escape", "Escape", 27);
    check("Escape goes back to the tree", [await w.js(`!!document.querySelector(".inside")`), (await w.js(rows)).includes("Статии")], [false, true]);

    await w.key("KeyP", "п", 80, 2);
    await w.until(`document.querySelector("dialog[open] input")`);
    await losing(true);
    await w.type("друга");
    await w.until(`document.querySelector("dialog[open]").innerText.includes(${JSON.stringify(notWhole)})`);
    check("a lost portion is told in the search by name", (await losing(false)) > 0);
    await w.key("Escape", "Escape", 27);
    await w.until(`!document.querySelector("dialog[open]")`);

    const notes = `[...document.querySelectorAll(".list .row.soft")].map(r=>r.innerText.trim())`;
    await losing(true);
    await w.click("[data-do=refresh]");
    const cut = "Може да не е всичко. Прочети отново.";
    await w.until(`${notes}.includes(${JSON.stringify(cut)})`);
    check("a lost portion is told in the tree", (await losing(false)) > 0);
    check("and its words fit in the row", await w.js(`[...document.querySelectorAll(".list .row.soft .name")].every(n=>n.scrollWidth<=n.clientWidth)`));
    await w.picture("14-tree-lost");
    await w.click("[data-do=refresh]");
    await w.until(`!${notes}.includes(${JSON.stringify(cut)}) && ${rows}.includes("Статии")`);
    check("read again, the folder is whole", await w.js(notes), []);
    await w.close();
  },

  async preview() {
    const root = join(place, "Преглед");
    mkdirSync(join(root, "Статии/Още"), { recursive: true });
    writeFileSync(join(root, "Статии/Още/друга статия.md"), "# Другата");
    writeFileSync(join(root, "бележки.txt"), "не е Markdown");
    writeFileSync(join(root, "Статии/проба.md"), [
      "# Заглавие", "", "<script>window.ran=1</script>", "", '<img src="x" onerror="window.ran=2">', "",
      "![Снимка от мрежата](https://example.com/picture.png)", "",
      "[сайт](https://example.com/страница?a=1&b=2) и [друг](http://example.org)", "",
      "[файл](Още/друга%20статия.md), [липсва](няма.md), [вън](../../вън.md)", "",
      "[поща](mailto:a@example.com) [програма](file:///C:/Windows/System32/calc.exe) [скрипт](javascript:window.ran=3) [място](#долу)", "",
      "- [ ] задача", "- [x] готова", "", "| а | б |", "|---|---|", "| 1 | 2 |", "",
    ].join("\n"));
    const w = await start(root, join(place, "данни 8"));
    await w.send("Network.enable");
    const at = await w.js("location.href");
    await w.click("#choose");
    await w.open("бележки.txt");
    check("no preview for a file that is not Markdown", await w.js(`!!document.querySelector("[data-do=preview]")`), false);
    await w.pick("Статии");
    await w.open("Статии/проба.md");
    await w.key("KeyV", "В", 86, 10);
    const page = "section .page";
    await w.until(`document.querySelector("${page} h1")`);
    await w.picture("15-preview");
    await w.picture("16-preview-dark", true);
    check("beside the text, as it will look", await w.js(`[document.querySelector("${page} h1").innerText, document.querySelectorAll("${page} td").length, document.querySelector(".text").offsetWidth>200]`), ["Заглавие", 2, true]);
    check("no tag of the text is a tag of the page", await w.js(`document.querySelectorAll("${page} :is(script,img,iframe,style,[href],[src],[onerror])").length`), 0);
    check("a picture is shown by its words", await w.js(text(".picture")), "Картина: Снимка от мрежата");
    await w.typeAtEnd("\n## Ново под текста");
    await w.until(`document.querySelector("${page} h2")?.innerText==="Ново под текста"`);
    check("it follows what is typed", true);

    const link = (words) => w.js(`(()=>{const l=[...document.querySelectorAll("${page} [data-link]")].find(l=>l.innerText===${JSON.stringify(words)}); document.querySelectorAll("#now").forEach(e=>e.id=""); l.id="now"})()`).then(() => w.click("#now"));
    const opened = w.links;
    const says = `${text("section .says")} ?? ""`;
    await link("сайт");
    await w.js(`(()=>{const l=[...document.querySelectorAll("${page} [data-link]")].find(l=>l.innerText==="друг"); l.focus()})()`);
    await w.key("Enter", "Enter", 13);
    for (let i = 0; i < 1200 && opened().length < 2; i++) await sleep(50);
    check("https and http go to the browser: what it would open", opened(), ["https://example.com/%D1%81%D1%82%D1%80%D0%B0%D0%BD%D0%B8%D1%86%D0%B0?a=1&b=2", "http://example.org/"]);
    for (const [words, why] of [["поща", "не се отваря оттук"], ["програма", "не се отваря оттук"], ["скрипт", "не се отваря оттук"], ["място", "не се отваря оттук"], ["вън", "не се отваря оттук"], ["липсва", "Статии/няма.md: Файлът или папката вече ги няма"]]) {
      await link(words);
      await w.until(`(${says}).includes(${JSON.stringify(why)})`);
      check(`the link "${words}" does nothing and says so`, [await w.front(), opened().length, (await w.js(tabs)).length], ["Статии/проба.md", 2, 2]);
    }
    await w.picture("17-link");
    await link("файл");
    await w.until(`document.querySelector(".tab.front").dataset.doc==="Статии/Още/друга статия.md" && document.querySelector("${page} h1")?.innerText==="Другата"`);
    check("a link to a file of the project opens it, with its preview", await w.saying(), "✓ Записано");
    await w.click("[data-do=preview]");
    check("the button closes the preview", await w.js(`!!document.querySelector("${page}")`), false);
    check("no script of the text ran, and the page is the same", [await w.js(`window.ran ?? null`), await w.js("location.href")], [null, at]);
    check("nothing was asked from the network", w.asked.filter((u) => !["tauri.localhost", "ipc.localhost"].includes(new URL(u).hostname)), []);
    for (const address of ["file:///C:/Windows/System32/calc.exe", "calc.exe", "mailto:a@example.com"])
      check(`the page may not: open ${address}`, await w.js(call("plugin:desk-files|open_link", { address })), "notWeb");
    await w.js(`void(location.href="https://example.com/")`);
    await sleep(500);
    check("the window does not leave its page", await w.js("location.href"), at);
    await w.open("Статии/проба.md");
    await w.save();
    await w.close();
  },

  /** „Дай на сесия…“ in the menu of the tree. */
  async give() {
    const root = join(place, "Даване");
    mkdirSync(join(root, "Снимки/Стари"), { recursive: true });
    writeFileSync(join(root, "Снимки/Изгрев.png"), readFileSync(join(panel, "trial/src-tauri/sample/sunrise.png")));
    for (const name of ["Моята статия.md", "README.md", ".env", ".env.local", ".env.example"]) writeFileSync(join(root, name), "ред");
    mkdirSync(join(place, "Навън за даване"));
    symlinkSync(join(place, "Навън за даване"), join(root, "Връзка"), "junction");
    const disk = () => readdirSync(root, { recursive: true }).sort();
    const before = disk();
    const w = await start(root, join(place, "данни даване"));
    await w.send("Network.enable");
    await w.click("#choose");
    await w.pick("Снимки");
    const row = (path) => `[data-path="${path}"]`;
    const right = async (path) => {
      await w.find(path);
      const [x, y] = await w.js(`(()=>{const b=document.querySelector(${JSON.stringify(row(path))}).getBoundingClientRect();return [b.x+40,b.y+b.height/2]})()`);
      for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "right", buttons: type === "mousePressed" ? 2 : 0, clickCount: 1 });
      await sleep(80);
    };
    const items = () => w.js(`[...document.querySelectorAll("[role=menuitem]")].map(b=>b.querySelector("span").innerText)`);
    const esc = async () => {
      await w.key("Escape", "Escape", 27);
      await sleep(80);
    };
    const menuOf = async (path) => {
      await right(path);
      const seen = await items();
      await esc();
      return seen;
    };
    const host = (value) => w.js(`(()=>{const h=document.querySelector("#host"); h.value="${value}"; h.dispatchEvent(new Event("change",{bubbles:true}))})()`);
    const card = async (path) => {
      await right(path);
      await w.click("[data-menu=give]");
      await w.until(`document.querySelector("dialog[data-give]")`);
    };
    const box = `!!document.querySelector("dialog")`;
    const names = `document.querySelector("dialog .what").innerText`;
    const says = `document.querySelector("dialog [data-is=what-happens]")?.innerText ?? null`;
    const chosen = `document.querySelector("dialog [name=recipient]:checked")?.value ?? null`;
    const off = `document.querySelector("[data-do=give]").disabled`;
    const got = `[...document.querySelectorAll("[data-gave]")].map(g=>[g.dataset.gave,g.dataset.file,g.querySelector("pre").textContent])`;
    const keyboard = `document.activeElement.className.split(" ")[0]`;

    console.log("The menu");
    const today = ["Нов файл", "Нова папка", "Преименувай", "Изтрий"];
    const more = ["Дай на сесия…", ...today];
    const open = ["Отвори с програмата по подразбиране", "Покажи в папката"];
    const copy = "Копирай пътя";
    const leads = open.map((one) => `${one}\nВоди извън папката на проекта`);
    check("on a file and on a picture there is one line more", [await menuOf("README.md"), await menuOf("Снимки/Изгрев.png")], [[...open, copy, ...more], [...open, copy, ...more]]);
    check("on a folder and on a link there is none", [await menuOf("Снимки"), await menuOf("Връзка")], [["Отвори папката", copy, ...today], [...leads, copy, ...today]]);
    check("the files with keys are not offered, their example is", [await menuOf(".env"), await menuOf(".env.local"), await menuOf(".env.example")], [[...open, copy, ...today], [...open, copy, ...today], [...open, copy, ...more]]);
    await host("nobody");
    check("with no session it is not there", await menuOf("README.md"), [...open, copy, ...today]);
    await host("takes");
    await right("Снимки/Изгрев.png");
    await w.picture("give-menu");
    await w.picture("give-menu-dark", true);
    await esc();

    console.log("The card");
    await card("Снимки/Изгрев.png");
    check("it names the file and where it is", await w.js(names), "Изгрев.png в Снимки");
    check("the sessions with name, program and account", await w.js(`[...document.querySelectorAll("dialog [data-recipient]")].map(r=>r.innerText.trim())`), ["Статия за водорода Claude Code · личен (измислен)", "Проверка на фактите Codex · служебен (измислен)", "Превод на статията Codex · личен (измислен)"]);
    check("the first is offered; it says what a terminal gets", [await w.js(chosen), await w.js(says)], ["1", "„Статия за водорода“: Пътят на картината се написва в терминала. Enter не се натиска. Съобщението изпращаш ти."]);
    await w.picture("give-terminal");
    await w.picture("give-terminal-dark", true);
    await w.click(`dialog [data-recipient="2"]`);
    check("for a conversation it says another thing", await w.js(says), "„Проверка на фактите“: Картината застава над реда за писане в разговора. Нищо не се изпраща. Съобщението изпращаш ти.");
    await w.picture("give-conversation");
    await w.picture("give-conversation-dark", true);
    await w.key("Enter", "Enter", 13);
    check("Enter on a session gives nothing", [await w.js(box), await w.js(got)], [true, []]);
    await w.click("[data-do=cancel]");
    check("„Откажи“ gives nothing, and the tree has the keyboard", [await w.js(box), await w.js(got), await w.js(keyboard)], [false, [], "list"]);
    await card("Снимки/Изгрев.png");
    check("a choice that was not used is not kept", await w.js(chosen), "1");
    await esc();
    check("Esc is the same", [await w.js(box), await w.js(got), await w.js(keyboard), await w.js(`!!document.querySelector(".tree .given")`)], [false, [], "list", false]);

    console.log("Giving");
    await card("Снимки/Изгрев.png");
    await w.click(`dialog [data-recipient="2"]`);
    await w.click("[data-do=give]");
    await w.until(`!(${box})`);
    check("a picture to a conversation: exactly this file, to this session", await w.js(got), [["2", "Снимки/Изгрев.png", "Снимки/Изгрев.png"]]);
    check("the tree says where it is and that it is not sent", await w.js(text(".tree .given")), "„Изгрев.png“ е даден на „Проверка на фактите“. Съобщението не е изпратено.");
    await w.picture("give-done");
    await card("Моята статия.md");
    check("the next one is offered to the same session", [await w.js(names), await w.js(chosen), await w.js(says)], ["Моята статия.md", "2", "„Проверка на фактите“: Файлът се посочва в реда за писане на разговора. Нищо не се изпраща. Съобщението изпращаш ти."]);
    check("what became of the last one is no longer said", await w.js(`!!document.querySelector(".tree .given")`), false);
    await w.click(`dialog [data-recipient="1"]`);
    await w.click("[data-do=give]");
    await w.until(`!(${box})`);
    check("a file to Claude Code in a terminal", (await w.js(got))[0], ["1", "Моята статия.md", '@"Моята статия.md" ']);
    await card("Снимки/Изгрев.png");
    await w.click(`dialog [data-recipient="4"]`);
    await w.click("[data-do=give]");
    await w.until(`!(${box})`);
    check("a picture to Codex in a terminal", (await w.js(got))[0], ["4", "Снимки/Изгрев.png", join(root, "Снимки/Изгрев.png")]);

    console.log("From the keyboard alone");
    await w.open("README.md"); // whole: the editor takes the keyboard when the text comes
    await w.js(`document.querySelector(".list").focus()`);
    await w.key("F10", "F10", 121, 8);
    await w.until(`document.activeElement.dataset.menu`);
    check("Shift+F10: the first line has the keyboard", await w.js(`document.activeElement.dataset.menu`), "outside");
    await esc();
    check("after it the right button still opens the menu", await menuOf("README.md"), [...open, copy, ...more]);
    await w.key("F10", "F10", 121, 8);
    await w.click("[data-menu=give]");
    await w.until(box);
    check("the card begins on the chosen session", await w.js(`document.activeElement.value`), "4");
    await w.key("ArrowUp", "ArrowUp", 38);
    check("an arrow chooses another, and its words follow", [await w.js(chosen), /^„Проверка на фактите“/.test(await w.js(says))], ["2", true]);
    await w.key("Tab", "Tab", 9);
    check("Tab goes to the button", await w.js(`document.activeElement.dataset.do`), "give");
    await w.key("Enter", "Enter", 13);
    await w.until(`!(${box})`);
    check("and Enter on it gives the file", [(await w.js(got))[0], await w.js(keyboard)], [["2", "README.md", "README.md"], "list"]);

    console.log("Refused, slow, gone");
    const all = (await w.js(got)).length;
    await host("refuses");
    await card("README.md");
    await w.click(`dialog [data-recipient="4"]`);
    await w.click("[data-do=give]");
    await w.until(`document.querySelector("dialog .bad")`);
    await esc();
    await card("README.md");
    check("who refused got nothing: the next file is offered to who got the last", await w.js(chosen), "2");
    await esc();
    await card("README.md");
    await w.click("[data-do=give]");
    await w.until(`document.querySelector("dialog .bad")`);
    check("a refusal is said in the card, with who refused", [await w.js(text("dialog .bad")), (await w.js(got)).length, await w.js(off)], ["Не е даден на „Проверка на фактите“: Сесията е спряна. (Така отговаря пробният прозорец.)", all, false]);
    await w.picture("give-refused");
    await host("nobody");
    check("the sessions go while the card is open: said, and nothing to press", [await w.js(text("dialog [data-note=nobody]")), await w.js(off), await w.js(says)], ["Няма сесия, на която да се даде. Пусни сесия и опитай пак.", true, null]);
    await host("one");
    check("nor does another one take its place", [await w.js(chosen), await w.js(off), await w.js(says), await w.js(text("dialog .note[role=alert]"))], [null, true, null, "Избери сесия."]);
    await host("slow");
    check("when it is back it is the chosen one", await w.js(chosen), "2");
    await w.click("[data-do=give]");
    check("while it is slow: no second press and no other choice", [await w.js(off), await w.js(`document.querySelector("dialog fieldset").disabled`), await w.js(text("[data-do=cancel]"))], [true, true, "Затвори"]);
    await esc();
    check("the card can be closed meanwhile", await w.js(box), false);
    await w.until(`${got}.length===${all + 1}`);
    await w.until(`document.querySelector(".tree .given")`);
    check("and the tree says that it was given all the same", await w.js(text(".tree .given")), "„README.md“ е даден на „Проверка на фактите“. Съобщението не е изпратено.");
    await w.pick("Снимки");
    check("until the next step in the tree", await w.js(`!!document.querySelector(".tree .given")`), false);
    await host("takes");
    await w.open("README.md");
    await w.typeAtEnd(" НОВО");
    await card("README.md");
    check("a file with unsaved text: said", await w.js(text("dialog [data-note=unsaved]")), "Файлът има незаписани промени. Сесията чете файла от диска и няма да ги види.");
    await esc();
    await w.save();
    await w.click(".text .cm-content");
    await w.key("KeyA", "а", 65, 2);
    await w.key("KeyE", "Е", 69, 10);
    check("„Изпрати откъса“ is offered to who got the last file", await w.js(chosen), "2");
    await esc();
    check("on the disk nothing was made or taken away", disk(), before);
    check("nothing went out", w.asked.filter((u) => !["tauri.localhost", "ipc.localhost"].includes(new URL(u).hostname)), []);
    await w.close();
  },
  async send() {
    const root = join(place, "Изпращане");
    mkdirSync(join(root, "Статии"), { recursive: true });
    const whole = "# Заглавие\n\nТя ѝ каза: „Водородът е №1“.\nВтори ред.\nТрети ред.\n";
    writeFileSync(join(root, "Статии/откъс №1.md"), whole);
    writeFileSync(join(root, "дълъг.md"), "Водородът е най-лекият елемент.\n".repeat(400));
    writeFileSync(join(root, "скрит.txt"), "преди\u001b[201~\u0003след\n");
    writeFileSync(join(root, "стар.txt"), Buffer.from([0xc2, 0xee, 0xe4, 0xe0]));
    const w = await start(root, join(place, "данни 9"));
    await w.send("Network.enable");
    await w.click("#choose");
    await w.pick("Статии");
    await w.open("Статии/откъс №1.md");
    const box = `!!document.querySelector("dialog")`;
    const inBox = `document.querySelector("#excerpt")?.value`;
    const got = `[...document.querySelectorAll("[data-got]")].map(g=>[g.dataset.got, g.querySelector("pre").textContent])`;
    const chosen = `document.querySelector("[name=recipient]:checked")?.value ?? null`;
    const off = (what) => `document.querySelector("[data-do=${what}]").disabled`;
    const note = (what) => `!!document.querySelector("[data-note=${what}]")`;
    const selected = `getSelection().toString()`;
    const host = (value) => w.js(`(()=>{const h=document.querySelector("#host"); h.value="${value}"; h.dispatchEvent(new Event("change",{bubbles:true}))})()`);
    const byKey = () => w.key("KeyE", "Е", 69, 10);
    const all = async () => {
      await w.click(".text .cm-content");
      await w.key("KeyA", "а", 65, 2);
    };

    await byKey();
    check("nothing marked: the button is off and the key opens nothing", [await w.js(off("send")), await w.js(box)], [true, false]);
    await w.click(".text .cm-line:nth-child(3)");
    await w.key("Home", "Home", 36);
    await w.key("ArrowDown", "ArrowDown", 40, 8);
    await w.key("End", "End", 35, 8);
    const marked = "Тя ѝ каза: „Водородът е №1“.\nВтори ред.";
    const exact = `Файл: Статии/откъс №1.md\nРедове: 3–4\n\n${marked}`;
    check("two lines are marked", await w.js(selected), marked);
    await w.click("[data-do=send]");
    check("the window shows exactly what will go: path, lines, text", await w.js(inBox), exact);
    check("and says that it is not sent", await w.js(text("dialog .exact")), "Точно този текст се поставя в сесията и не се изпраща. Ти натискаш Enter там. Тук можеш да го промениш.");
    check("and the sessions with name, program and account", await w.js(`[...document.querySelectorAll("[data-recipient]")].map(r=>r.innerText.trim())`), ["Статия за водорода Claude Code · личен (измислен)", "Проверка на фактите Codex · служебен (измислен)"]);
    check("the first is offered, and nothing warns", [await w.js(chosen), await w.js(`document.querySelectorAll("dialog :is([data-note],[role=alert],.long)").length`)], ["1", 0]);
    await w.picture("18-send");
    await w.picture("19-send-dark", true);
    await w.key("KeyP", "з", 80, 2);
    check("the keys of the editor wait", await w.js(`document.querySelectorAll("dialog").length`), 1);
    await w.click("[data-do=cancel]");
    check("„Отказ“ hands over nothing and leaves the marking", [await w.js(box), await w.js(got), await w.js(selected), await w.js(off("send"))], [false, [], marked, false]);

    await byKey();
    await w.click(`[data-recipient="2"]`);
    await w.click("#excerpt");
    await w.key("End", "End", 35, 2);
    await w.type("\n\nВярно ли е, че тя ѝ е казала „това“?");
    await w.key("Enter", "Enter", 13);
    const changed = `${exact}\n\nВярно ли е, че тя ѝ е казала „това“?\n`;
    check("until the button is pressed nothing goes, also with Enter", [await w.js(inBox), await w.js(got)], [changed, []]);
    await w.click("[data-do=hand]");
    await w.until(`!(${box})`);
    check("the window got exactly the changed text, for the chosen session", await w.js(got), [["2", changed]]);
    check("the panel says where it is and that it waits for Enter, and the marking stays", [/^Откъсът е поставен в „Проверка на фактите“ в .* и чака да натиснеш Enter там\.$/.test(await w.js(text("[data-handed=true]"))), await w.js(selected)], [true, marked]);
    check("the file is as it was", [await w.saying(), readFileSync(join(root, "Статии/откъс №1.md"), "utf8")], ["✓ Записано", whole]);
    await w.picture("20-handed");
    await byKey();
    check("the next one is offered to the same session, from the file and not from the last change", [await w.js(chosen), await w.js(inBox)], ["2", exact]);
    await w.key("Escape", "Escape", 27);
    check("Escape is „Отказ“ too", [await w.js(box), (await w.js(got)).length, await w.js(selected)], [false, 1, marked]);

    await host("refuses");
    await byKey();
    await w.click(`[data-recipient="1"]`);
    await w.click("[data-do=hand]");
    await w.until(`document.querySelector("dialog .bad")`);
    check("a refusal is said, with the text still here", [/^Не е предаден: Сесията е спряна/.test(await w.js(text("dialog .bad"))), await w.js(inBox), (await w.js(got)).length], [true, exact, 1]);
    await w.picture("21-refused");
    await w.click("[data-do=cancel]");
    await byKey();
    check("a session that refused got nothing: the next one is offered to who got the last", await w.js(chosen), "2");
    await w.click("[data-do=cancel]");
    await host("nobody");
    await byKey();
    check("no session: said, and there is nothing to press", [await w.js(note("nobody")), await w.js(off("hand")), await w.js(inBox)], [true, true, exact]);
    await w.picture("22-nobody");
    await host("takes");
    check("a session that comes meanwhile is not chosen by itself", [await w.js(chosen), await w.js(off("hand")), await w.js(text("dialog [role=alert]"))], [null, true, "Избери сесия."]);
    await w.click(`[data-recipient="1"]`);
    check("until it is picked", [await w.js(chosen), await w.js(off("hand"))], ["1", false]);
    await w.click("[data-do=cancel]");

    await host("slow");
    await byKey();
    await w.click(`[data-recipient="1"]`);
    await w.click("[data-do=hand]");
    check("while the session answers, a second press is not possible", [await w.js(off("hand")), await w.js(text("[data-do=cancel]"))], [true, "Затвори"]);
    await w.click("[data-do=cancel]");
    await byKey();
    await w.until(`${got}.length===2`);
    await sleep(100);
    check("a late answer does not close the window that was opened after it", [await w.js(inBox), await w.js(`!!document.querySelector("[data-handed=true]")`)], [exact, true]);
    await w.click("[data-do=cancel]");
    await byKey();
    check("and who took it late got something too", await w.js(chosen), "1");
    await w.click("[data-do=cancel]");
    await host("takes");

    await w.typeAtEnd("НОВО");
    await all();
    await byKey();
    check("unsaved changes: said, and the text has them", [await w.js(note("unsaved")), (await w.js(inBox)).endsWith("Трети ред.\nНОВО")], [true, true]);
    await w.picture("23-unsaved");
    await w.click("[data-do=cancel]");
    await w.save();
    await byKey();
    check("after a save it is not said", await w.js(note("unsaved")), false);
    await w.click("[data-do=cancel]");

    await w.open("дълъг.md");
    check("another tab has its own marking", await w.js(off("send")), true);
    await all();
    await byKey();
    const length = `document.querySelector("[data-length]")`;
    const fill = (n) => w.js(`(()=>{const e=document.querySelector("#excerpt"); e.value="а".repeat(${n}); e.dispatchEvent(new Event("input",{bubbles:true}))})()`);
    check("a long text: its length and a warning", [/^12.?8\d\d знака\. Дълъг текст/.test(await w.js(`${length}.innerText`)), await w.js(`${length}.matches(".long")`)], [true, true]);
    await w.picture("24-long");
    await fill(10_000);
    const upTo = await w.js(`${length}.matches(".long")`);
    await fill(10_001);
    check("the warning is above 10,000 signs", [upTo, await w.js(`${length}.matches(".long")`)], [false, true]);
    await fill(0);
    check("an empty text is not sent", await w.js(off("hand")), true);
    await w.click("[data-do=cancel]");

    await w.open("скрит.txt");
    await all();
    await byKey();
    check("hidden signs that command a terminal are left out, and it is said", [await w.js(inBox), await w.js(note("dropped"))], ["Файл: скрит.txt\nРед: 1\n\nпреди[201~след\n", true]);
    await w.click("[data-do=cancel]");
    await w.open("стар.txt");
    await w.click("[data-do='1251']");
    await sleep(200);
    await all();
    await byKey();
    check("a file only for viewing can be quoted too", await w.js(inBox), "Файл: стар.txt\nРед: 1\n\nВода");
    await w.click("[data-do=cancel]");
    check("nothing went out by another way", [(await w.js(got)).length - 1, w.asked.filter((u) => !["tauri.localhost", "ipc.localhost"].includes(new URL(u).hostname))], [1, []]);
    await w.close();
  },

  /** What Claude Code and Codex may take as their own in a part, shown before it goes. */
  async marks() {
    const root = join(place, "Отбелязване");
    mkdirSync(root);
    const NOTE = "/review преди всичко\nВиж @docs/план.md и пусни $deploy-x.\n";
    const HIDDEN = "Първо\n/re\u200bview\nкрай\u202e.\n";
    const PLAIN = "Тя ѝ каза: „№ 5“.\n";
    const MANY = Array.from({ length: 150 }, (_, i) => `@файл${i}.md`).join("\n") + "\n@файл0.md";
    const ONLY = "Ду\u200bма\n";
    for (const [name, words] of Object.entries({ "бележка.md": NOTE, "скрит.md": HIDDEN, "обикновен.md": PLAIN, "много.md": MANY, "знак.md": ONLY })) writeFileSync(join(root, name), words);
    const w = await start(root, join(place, "данни 15"));
    await w.click("#choose");
    const head = (name, last) => `Файл: ${name}\n${last > 1 ? `Редове: 1–${last}` : "Ред: 1"}\n\n`;
    const offer = async () => {
      await w.click(".text .cm-content");
      await w.key("KeyA", "а", 65, 2);
      await w.key("KeyE", "Е", 69, 10);
      await w.until(`document.querySelector("dialog")`);
    };
    const shown = `document.querySelector("dialog [data-is=text]")?.textContent ?? null`;
    const framed = `[...document.querySelectorAll("dialog [data-is=text] mark")].map(m=>m.textContent)`;
    const listed = `[...document.querySelectorAll("dialog [data-is=marks] [data-kind]")].map(l=>[l.dataset.kind,l.dataset.known,l.querySelector("mark").textContent])`;
    const button = text("[data-do=hand]");
    const inBox = `document.querySelector("#excerpt")?.value ?? null`;
    const got = `[...document.querySelectorAll("[data-got]")].map(g=>[g.dataset.got, g.querySelector("pre").textContent])`;
    const host = (value) => w.js(`(()=>{const h=document.querySelector("#host"); h.value="${value}"; h.dispatchEvent(new Event("change",{bubbles:true}))})()`);

    await w.open("бележка.md");
    await offer();
    const note = head("бележка.md", 2) + NOTE;
    check("Claude Code: the name of a command and the file are framed in the text", [await w.js(shown), await w.js(framed), await w.js(inBox)], [note, ["/review", "@docs/план.md"], null]);
    check("the words above the frames say that it is not sent", (await w.js(text("dialog .exact"))).startsWith("Точно този текст се поставя в сесията и не се изпраща. Ти натискаш Enter там."));
    check("and named above it", await w.js(listed), [["lineSkill", "true", "/review"], ["file", "true", "@docs/план.md"]]);
    check("with the line and with what may happen", [/\(ред 4\): .*Claude Code може да го пусне/.test(await w.js(text("[data-kind=lineSkill]"))), /\(ред 5\): .*може да прочете този файл/.test(await w.js(text("[data-kind=file]")))], [true, true]);
    check("the button says two", await w.js(button), "Изпрати с 2 отбелязани места");
    check("the program is known, so nothing is said about that", await w.js(`document.querySelector("dialog [data-note]")`), null);
    check("and is in sight, as the other one", await w.js(`[...document.querySelectorAll(".ways button")].every(b=>b.getBoundingClientRect().bottom<=innerHeight)`));
    await w.picture("50-marks");
    await w.picture("51-marks-dark", true);
    await w.click(`[data-recipient="2"]`);
    check("Codex: the skill, and neither the name with / nor the file", [await w.js(listed), await w.js(framed), await w.js(button), await w.js(shown)], [[["codexSkill", "true", "$deploy-x"]], ["$deploy-x"], "Изпрати с 1 отбелязано място", note]);
    await w.click("[data-do=hand]");
    await w.until(`!document.querySelector("dialog")`);
    check("what arrives is what was marked, letter for letter", (await w.js(got))[0], ["2", note]);

    await offer();
    await w.click(`[data-recipient="1"]`);
    await w.click("[data-do=edit]");
    check("„Промени текста“ gives the field with the same text, ready for the keys, and the list stays", [await w.js(inBox), await w.js(`document.activeElement.id`), (await w.js(listed)).length, await w.js(shown)], [note, "excerpt", 2, null]);
    await w.js(`document.querySelector("#excerpt").setSelectionRange(0, ${head("бележка.md", 2).length})`);
    await w.key("Delete", "Delete", 46);
    check("without the lines of the panel the command is at the start", (await w.js(listed))[0], ["command", "true", "/review"]);
    await w.picture("52-marks-edit");
    await w.click("[data-do=look]");
    check("back to the frames, with the changed text", [await w.js(shown), await w.js(framed)], [NOTE, ["/review", "@docs/план.md"]]);
    await w.click("[data-do=hand]");
    await w.until(`!document.querySelector("dialog")`);
    check("the changed text is what arrives", (await w.js(got))[0], ["1", NOTE]);

    await w.open("скрит.md");
    await offer();
    check("signs that hide are drawn and counted, and the command that they break is found", [await w.js(`[...document.querySelectorAll("dialog [data-sign]")].map(s=>s.dataset.sign)`), await w.js(framed), await w.js(button), await w.js(`!!document.querySelector("[data-is=signs]")`)], [["⟨U+200B⟩", "⟨U+202E⟩"], ["/re", "\u200b", "view"], "Изпрати с 1 отбелязано място и 2 скрити знака", true]);
    await w.picture("53-marks-signs");
    await w.click("[data-do=hand]");
    await w.until(`!document.querySelector("dialog")`);
    check("and they are not taken out", (await w.js(got))[0], ["1", head("скрит.md", 3) + HIDDEN]);

    await w.open("знак.md");
    await offer();
    check("only a sign that hides: it is drawn and counted, and no place is named", [await w.js(`document.querySelectorAll("dialog [data-is=text] [data-sign]").length`), await w.js(listed), await w.js(`!!document.querySelector("[data-is=marks]")`), await w.js(button)], [1, [], false, "Изпрати с 1 скрит знак"]);
    await w.click("[data-do=cancel]");

    await w.open("обикновен.md");
    await offer();
    const plain = head("обикновен.md", 1) + PLAIN;
    check("nothing to mark: the window is as it was", [await w.js(inBox), await w.js(shown), await w.js(listed), await w.js(button), await w.js(`document.querySelectorAll("dialog :is([data-is],[data-note],[data-do=edit],[data-do=look])").length`)], [plain, null, [], "Изпрати", 0]);
    await w.click("#excerpt");
    await w.key("End", "End", 35, 2);
    await w.type("@docs/а.md");
    check("what is typed is marked too, and the field stays under the hands", [await w.js(listed), await w.js(button), await w.js(`document.activeElement.id`), await w.js(inBox)], [[["file", "true", "@docs/а.md"]], "Изпрати с 1 отбелязано място", "excerpt", `${plain}@docs/а.md`]);
    await w.click("[data-do=cancel]");

    await w.open("много.md");
    await offer();
    check("many places: all are framed and counted, the first 100 are named and the rest is said", [(await w.js(framed)).length, await w.js(button), (await w.js(listed)).length, await w.js(text("[data-is=more]"))], [151, "Изпрати с 151 отбелязани места", 100, "и още 50"]);
    check("the same thing in two places is named once, with both lines", /^@файл0\.md \(редове 4, 154\): /.test(await w.js(text("[data-kind]"))));
    check("and the button is still in sight", await w.js(`document.querySelector("[data-do=hand]").getBoundingClientRect().bottom<=innerHeight`));
    // The window made low, with all that can stand above the text.
    await w.click("[data-do=cancel]");
    await host("unknown");
    await offer();
    await w.send("Emulation.setDeviceMetricsOverride", { width: 900, height: 520, deviceScaleFactor: 1, mobile: false });
    await w.until(`innerHeight===520`);
    check("in a low window too, without scrolling", await w.js(`(()=>{const d=document.querySelector("dialog").getBoundingClientRect(); return [...document.querySelectorAll(".ways button")].every(b=>{const r=b.getBoundingClientRect(); return r.bottom<=d.bottom && document.elementFromPoint(r.x+9,r.y+9)===b})})()`));
    await w.picture("55-marks-low");
    await w.send("Emulation.clearDeviceMetricsOverride");
    await w.until(`innerHeight!==520`);
    await sleep(60);
    await w.click("[data-do=cancel]");
    await w.until(`!document.querySelector("dialog")`);

    await w.open("бележка.md");
    await offer();
    check("a session without a program: it is said, and what either would read is marked", [await w.js(`!!document.querySelector("[data-note=program]")`), await w.js(listed), await w.js(text("[data-recipient]"))], [true, [["other", "false", "/review"], ["other", "false", "@docs/план.md"], ["other", "false", "$deploy-x"]], "Сесия без програма личен (измислен)"]);
    await w.picture("54-marks-unknown");
    await w.click("[data-do=cancel]");
    await host("nobody");
    await offer();
    check("no session: the text is marked all the same, and nothing can be sent", [(await w.js(framed)).length, await w.js(`document.querySelector("[data-do=hand]").disabled`)], [3, true]);
    await w.click("[data-do=cancel]");
    await w.close();
  },

  async pictures() {
    const root = join(place, "Картини");
    for (const folder of ["Статии", "Снимки"]) mkdirSync(join(root, folder), { recursive: true });
    const w = await start(root, join(place, "данни 10"));
    const drawn = async (kind) =>
      Buffer.from((await w.js(`(()=>{const c=document.createElement("canvas"); c.width=40; c.height=20; c.getContext("2d").fillRect(0,0,9,9); return c.toDataURL("image/${kind}")})()`)).split(",")[1], "base64");
    const png = await drawn("png");
    const evil = `<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20" onload="top.ran=1"><script>top.ran=2</script></svg>`;
    // A true picture of 10,000 by 8,000 points in a file of about 10 KB.
    const chunk = (name, data) => {
      const [size, sum, body] = [Buffer.alloc(4), Buffer.alloc(4), Buffer.concat([Buffer.from(name), data])];
      size.writeUInt32BE(data.length);
      sum.writeUInt32BE(crc32(body));
      return Buffer.concat([size, body, sum]);
    };
    const head = Buffer.from([0, 0, 0x27, 0x10, 0, 0, 0x1f, 0x40, 1, 0, 0, 0, 0]);
    const bomb = Buffer.concat([png.subarray(0, 8), chunk("IHDR", head), chunk("IDAT", deflateSync(Buffer.alloc(1251 * 8_000))), chunk("IEND", Buffer.alloc(0))]);
    const tail = png.subarray(-12);
    const carries = Buffer.concat([png.subarray(0, -12), chunk("tEXt", Buffer.from("Comment\0<script>top.ran=3</script>")), tail, Buffer.from("<script>top.ran=4</script>")]);
    const put = (path, bytes) => writeFileSync(join(root, path), bytes);
    put("Статии/тук.png", png);
    put("Снимки/с интервал.jpg", await drawn("jpeg"));
    put("Снимки/уеб.webp", await drawn("webp"));
    put("Снимки/точка.gif", Buffer.from("R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7", "base64"));
    put("Снимки/носи скрипт.png", carries);
    put("Снимки/вектор.svg", evil);
    put("Снимки/преоблечен.png", evil);
    put("Снимки/счупена.png", Buffer.concat([png.subarray(0, 8), Buffer.from("нищо")]));
    put("Снимки/огромна.png", bomb);
    put("Снимки/тежка.png", Buffer.concat([png, Buffer.alloc(20 * 1024 * 1024)]));
    put("Снимки/далеч.png", png);
    writeFileSync(join(place, "вън.png"), png);
    mkdirSync(join(place, "Чужди"));
    writeFileSync(join(place, "Чужди/а.png"), png);
    symlinkSync(join(place, "Чужди"), join(root, "Чужди"), "junction");
    const kinds = "Показват се само картини PNG, JPEG, GIF, WebP, BMP, ICO и AVIF.";
    // The words, the address, and what must be seen: the width of the picture or words.
    const wanted = [
      ["до файла", "тук.png", 40],
      ["с процент", "../Снимки/с%20интервал.jpg", 40],
      ["от корена", "/Снимки/уеб.webp", 40],
      ["GIF", "../Снимки/точка.gif?raw=true", 1],
      ["повторена", "тук.png", 40],
      ["носи скрипт", "<../Снимки/носи скрипт.png>", 40],
      ["вектор", "../Снимки/вектор.svg", kinds],
      ["преоблечен", "../Снимки/преоблечен.png", kinds],
      ["счупена", "../Снимки/счупена.png", "Картината не се чете."],
      ["огромна", "../Снимки/огромна.png", "Картината е твърде голяма: 10000 × 8000 точки."],
      ["тежка", "../Снимки/тежка.png", "Картината е по-голяма от 20 MB."],
      ["липсва", "няма.png", "Файлът или папката вече ги няма."],
      ["през връзка", "/Чужди/а.png", "Пътят води извън отворената папка."],
      ["вън", "../../вън.png", null],
      ["мрежа", "https://example.com/a.png", null],
      ["данни", `data:image/png;base64,${png.toString("base64")}`, null],
      ["диск", "file:///C:/Windows/Web/Wallpaper/Windows/img0.jpg", null],
    ];
    put("Статии/картини.md", [
      "# Картини", ...wanted.map(([words, address]) => `![${words}](${address})`),
      "[![връзка](тук.png)](https://example.com/от-картина)", '<img src="тук.png" onerror="top.ran=5">',
      ...Array(150).fill("Дълъг текст."), "![далеч](../Снимки/далеч.png)", "Край.",
    ].join("\n\n"));
    put("Статии/друг.md", "# Друг\n\n![до файла](тук.png)\n");
    await w.js(`(()=>{window.urls=0; const [make,drop]=[URL.createObjectURL,URL.revokeObjectURL]; URL.createObjectURL=(b)=>(window.urls++,make.call(URL,b)); URL.revokeObjectURL=(u)=>(window.urls--,drop.call(URL,u))})()`);
    await w.send("Network.enable");
    await w.click("#choose");
    await w.pick("Статии");
    await w.open("Статии/картини.md");
    await w.click("[data-do=preview]");
    const look = (words) => `(()=>{const p=[...document.querySelectorAll("section .page [data-picture]")].find(p=>(p.querySelector("img")?.alt??p.innerText).startsWith("Картина: ${words}")); return p.querySelector("img")?.naturalWidth ?? p.innerText})()`;
    const reads = () => w.asked.filter((u) => /picture/.test(decodeURIComponent(u))).length;
    for (const [words, , must] of wanted) {
      const all = typeof must === "number" ? must : `Картина: ${words}${must ? `. ${must}` : ""}`;
      await w.until(`${look(words)}===${JSON.stringify(all)}`).catch(() => {});
      check(`a picture: ${words}`, await w.js(look(words)), all);
    }
    await w.picture("25-pictures");
    await w.picture("26-pictures-dark", true);
    check("the one far below is not read yet", [await w.js(look("далеч")), w.asked.some((u) => /picture/.test(u))], ["Картина: далеч", true]);
    const before = reads();
    await w.js(`document.querySelector("section img").mine=1`);
    await w.typeAtEnd("\n\nНов ред.");
    await w.until(`document.querySelector("section .page").innerText.includes("Нов ред.")`);
    await sleep(300);
    check("typing keeps the pictures that are shown", await w.js(`[document.querySelector("section img").mine, document.querySelectorAll("section .page img").length]`), [1, 7]);
    const again = reads() - before;
    check("and reads only those again that were refused", again, wanted.filter(([, , must]) => typeof must === "string").length);
    await w.js(`document.querySelector("section .page").scrollTop=1e6`);
    await w.until(`${look("далеч")}===40`);
    check("the one far below comes when it is near", true);
    await w.js(`document.querySelector("section .page").scrollTop=0`);
    await w.click("section [data-link] img");
    for (let i = 0; i < 1200 && !w.links().length; i++) await sleep(50);
    check("a picture that is a link is one", w.links(), ["https://example.com/%D0%BE%D1%82-%D0%BA%D0%B0%D1%80%D1%82%D0%B8%D0%BD%D0%B0"]);
    await w.save();
    await w.open("Статии/друг.md");
    await w.until(`${look("до файла")}===40`);
    check("another text shows its own, and those before are let go", await w.js(`[document.querySelectorAll("section .page img").length, urls]`), [1, 1]);
    await w.click("[data-do=preview]");
    await sleep(100);
    check("without the preview none is kept", await w.js("urls"), 0);
    for (const [path, code] of [["../вън.png", "outsideRoot"], ["Чужди/а.png", "outsideRoot"], ["C:/Windows/Web/a.png", "outsideRoot"], ["Снимки/вектор.svg", "notAPicture"], ["Снимки/тежка.png", "tooLarge"]])
      check(`the page may not read as a picture: ${path}`, await w.js(call("plugin:desk-files|picture", { root: 1, path })), code);
    check("no script ran", await w.js("window.ran ?? null"), null);
    const out = w.asked.filter((u) => !/^(blob:)?http:\/\/(tauri|ipc)\.localhost\//.test(u));
    check("nothing was asked from the network", out, []);
    await w.close();
  },

  /** Text that is not saved outlives the end of the window, also a sudden one. */
  /** A picture file opened by itself, of every kind, and those that only look like one. */
  async shown() {
    const root = join(place, "Показани");
    for (const folder of ["Снимки", "Статии"]) mkdirSync(join(root, folder), { recursive: true });
    const w = await start(root, join(place, "данни 19"));
    const paint = async (wide, high, kind = "png") =>
      Buffer.from((await w.js(`(()=>{const c=document.createElement("canvas"); [c.width,c.height]=[${wide},${high}]; const p=c.getContext("2d"); p.fillStyle="#1f7a4d"; p.beginPath(); p.arc(${wide / 2},${high / 2},${high / 3},0,7); p.fill(); return c.toDataURL("image/${kind}")})()`)).split(",")[1], "base64");
    const put = (path, bytes) => writeFileSync(join(root, path), bytes);
    const png = await paint(40, 20);
    const chunk = (name, data) => {
      const [size, sum, body] = [Buffer.alloc(4), Buffer.alloc(4), Buffer.concat([Buffer.from(name), data])];
      size.writeUInt32BE(data.length);
      sum.writeUInt32BE(crc32(body));
      return Buffer.concat([size, body, sum]);
    };
    const head = Buffer.from([0, 0, 0x27, 0x10, 0, 0, 0x1f, 0x40, 1, 0, 0, 0, 0]);
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="300" height="200"><rect width="300" height="200" rx="30" fill="#1f7a4d"/></svg>`;
    put("Снимки/голяма.png", await paint(2400, 1600));
    put("Снимки/малка.png", png);
    put("Снимки/снимка.jpg", await paint(300, 200, "jpeg"));
    put("Снимки/уеб.webp", await paint(300, 200, "webp"));
    put("Снимки/точка.gif", Buffer.from("R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7", "base64"));
    put("Снимки/стара.bmp", Buffer.concat([Buffer.from("424db6010000000000003600000028000000100000000800000001001800000000008001000000000000000000000000000000000000", "hex"), Buffer.alloc(384, 0x55)]));
    put("Снимки/знак.ico", Buffer.from("AAABAAEAEBAAAAAAIABeAAAAFgAAAIlQTkcNChoKAAAADUlIRFIAAAAQAAAAEAgGAAAAH/P/YQAAACVJREFUeJxjPCEn95+BAsBEieZRAyCAiYFCwDRqAMNoGDBQHgYAbF4CI6l2EtIAAAAASUVORK5CYII=", "base64"));
    put("Снимки/нова.avif", Buffer.from("AAAAIGZ0eXBhdmlmAAAAAGF2aWZtaWYxbWlhZk1BMUIAAADrbWV0YQAAAAAAAAAhaGRscgAAAAAAAAAAcGljdAAAAAAAAAAAAAAAAAAAAAAOcGl0bQAAAAAAAQAAAB5pbG9jAAAAAEQAAAEAAQAAAAEAAAETAAAAJgAAAChpaW5mAAAAAAABAAAAGmluZmUCAAAAAAEAAGF2MDFDb2xvcgAAAABqaXBycAAAAEtpcGNvAAAAFGlzcGUAAAAAAAAAEAAAAAgAAAAQcGl4aQAAAAADCAgIAAAADGF2MUOBAAwAAAAAE2NvbHJuY2x4AAEADQAGgAAAABdpcG1hAAAAAAAAAAEAAQQBAoMEAAAALm1kYXQSAAoIGAy/tEBDQaEyGBxHh4Xd0000wsAAALCfzl51oJGhAwzewA==", "base64"));
    put("Снимки/вектор.svg", svg);
    put("Снимки/не е картина.png", "Това е текст.");
    put("Снимки/счупена.png", Buffer.concat([png.subarray(0, 8), Buffer.from("нищо")]));
    put("Снимки/огромна.png", Buffer.concat([png.subarray(0, 8), chunk("IHDR", head), chunk("IDAT", deflateSync(Buffer.alloc(1251 * 8_000))), chunk("IEND", Buffer.alloc(0))]));
    put("Снимки/тежка.png", Buffer.concat([png, Buffer.alloc(20 * 1024 * 1024)]));
    put("Статии/с връзка.md", "# С връзка\n\n[картината](../Снимки/малка.png)\n\n[страницата](страница.html)\n");
    put("Статии/страница.html", "<!doctype html><title>т</title><h1>Страница с рядкадума</h1>");
    await w.js(`(()=>{window.urls=0; const [make,drop]=[URL.createObjectURL,URL.revokeObjectURL]; URL.createObjectURL=(b)=>(window.urls++,make.call(URL,b)); URL.revokeObjectURL=(u)=>(window.urls--,drop.call(URL,u))})()`);
    await w.send("Network.enable");
    await w.click("#choose");
    await w.pick("Снимки");
    const image = `document.querySelector("section .place img")`;
    const facts = async () => (await w.js(text("section [data-facts]")))?.replace(/\s+/g, " ");
    const says = text("section .says");
    // The place of a picture is measured a frame after it is drawn first; until then the picture has no size.
    const see = async (path, wide) => {
      await w.pick(path);
      await w.until(`document.querySelector(".tab.front")?.dataset.doc===${JSON.stringify(path)} && ${image}?.naturalWidth===${wide} && ${image}.offsetWidth>0`);
    };
    for (const [name, wide, high, bytes] of [
      ["малка.png", 40, 20], ["снимка.jpg", 300, 200], ["уеб.webp", 300, 200], ["точка.gif", 1, 1, "42 байта"], ["стара.bmp", 16, 8, "438 байта"], ["знак.ico", 16, 16, "116 байта"], ["нова.avif", 16, 8, "313 байта"],
    ]) {
      await see(`Снимки/${name}`, wide);
      const said = await facts();
      check(`a press shows ${name} in its own size, with its size in sight`, [said.startsWith(`${name} · ${wide} × ${high} точки · `), !bytes || said.endsWith(bytes), await w.js(`[${image}.offsetWidth, ${image}.offsetHeight]`), await w.js(`!!document.querySelector("[data-do=size]")`)], [true, true, [wide, high], false]);
    }
    await see("Снимки/голяма.png", 2400);
    const box = `(()=>{const i=${image}.getBoundingClientRect(), p=document.querySelector("section .place").getBoundingClientRect(); return [i.x>=p.x-1&&i.right<=p.right+1&&i.y>=p.y-1&&i.bottom<=p.bottom+1, Math.abs(i.width/i.height-1.5)<0.02, Math.min(p.width-i.width, p.height-i.height)<2]})()`;
    check("a large one is fitted to the room, whole and not pulled out of shape", await w.js(box), [true, true, true]);
    check("behind its see-through parts there is a pattern", await w.js(`getComputedStyle(${image}).backgroundImage.startsWith("repeating-conic-gradient")`));
    await w.picture("29-picture");
    await w.picture("30-picture-dark", true);
    const place1 = `document.querySelector("section .place")`;
    await w.click("section .place img");
    check("a press shows its real size, with scrolling", await w.js(`[${image}.offsetWidth, ${place1}.scrollWidth>${place1}.clientWidth, document.querySelector("[data-do=size]").innerText]`), [2400, true, "Побери в мястото"]);
    await w.js(`${place1}.scrollTo(700,500)`);
    await w.picture("31-picture-real");
    // An agent writes it again: the place stays.
    const other = another();
    const asks = () => w.asked.filter((u) => /\|picture|%7Cpicture/.test(u)).length;
    const before = asks();
    put("Снимки/голяма.png", await paint(2500, 1700));
    await w.until(`${image}.naturalWidth===2500`);
    check("written again on disk, the new one is shown and the place stays", [await w.js(`[${place1}.scrollLeft,${place1}.scrollTop]`), asks() > before], [[700, 500], true]);
    put("Снимки/голяма.png", (await paint(2400, 1600)).subarray(0, 20));
    await w.until(`${says}==="Картината не се чете."`);
    check("written by half: the last whole one stays, with words", await w.js(`${image}.naturalWidth`), 2500);
    put("Снимки/голяма.png", await paint(2400, 1600));
    await w.until(`${image}.naturalWidth===2400 && !document.querySelector("section .says")`);
    await w.click("[data-do=size]");
    await w.until(`${box}[2]`).catch(() => {});
    check("the button fits it again", await w.js(box), [true, true, true]);

    check("nothing to save: no state, no field, no question", [await w.js(`document.querySelector(".text").hidden`), /Не е записано/.test(await w.saying()), await w.js(`!!document.querySelector("[data-do=send],[data-do=preview]")`)], [true, false, false]);
    const disk = readFileSync(join(root, "Снимки/голяма.png"));
    await w.key("KeyS", "с", 83, 2);
    await w.type("нещо");
    await sleep(300);
    check("Ctrl+S and typing leave the file as it is", readFileSync(join(root, "Снимки/голяма.png")).equals(disk));

    for (const [name, words] of [["счупена.png", "Картината не се чете."], ["огромна.png", "Картината е твърде голяма: 10000 × 8000 точки."], ["тежка.png", "Картината е по-голяма от 20 MB."]]) {
      await w.pick(`Снимки/${name}`);
      await w.until(`document.querySelector(".tab.front")?.dataset.doc==="Снимки/${name}" && ${says}===${JSON.stringify(words)}`);
      check(`${name}: no picture, and why`, await w.js(`!!${image}`), false);
    }
    await w.picture("32-picture-refused");
    await w.open("Снимки/не е картина.png");
    check("a .png that is a text is shown as one, and it is said", [await w.shown(), await w.js(text("[data-odd]"))], ["Това е текст.", "Файлът има име на картина, но не е картина. Показан е като текст."]);
    put("Снимки/не е картина.png", png);
    await w.until(`${image}?.naturalWidth===40`);
    check("when it becomes a picture, the picture is there", await w.js(`!!document.querySelector("[data-odd]")`), false);

    await w.open("Снимки/вектор.svg");
    check("an SVG opens as its text", (await w.shown()).startsWith("<svg"));
    await w.click("[data-do=preview]");
    await w.until(`${image}?.naturalWidth===300`);
    check("and „Преглед“ shows the picture, with its size", [(await facts()).startsWith("вектор.svg · 300 × 200 точки · "), await w.js(`document.querySelector(".text").hidden`)], [true, true]);
    await w.picture("33-drawing");
    put("Снимки/вектор.svg", svg.replace(`width="300" height="200">`, `width="320" height="200">`));
    await w.until(`${image}?.naturalWidth===320`);
    check("an SVG written again is shown again", true);
    await w.key("KeyV", "В", 86, 10);
    check("the key goes back to the text", [await w.js(`!!${image}`), (await w.shown()).includes(`width="320"`)], [false, true]);

    // The other ways to a picture.
    await w.key("KeyP", "п", 80, 2);
    await w.until(`document.querySelector("dialog input")`);
    await w.type("снимка");
    await sleep(600);
    await w.key("Enter", "Enter", 13);
    await w.until(`document.querySelector(".tab.front")?.dataset.doc==="Снимки/снимка.jpg" && ${image}?.naturalWidth===300`);
    check("Ctrl+P opens a picture", true);
    await w.pick("Статии");
    await w.open("Статии/с връзка.md");
    await w.click("[data-do=preview]");
    await w.click("section .page [data-link]");
    await w.until(`document.querySelector(".tab.front")?.dataset.doc==="Снимки/малка.png" && ${image}?.naturalWidth===40`);
    check("a link of a preview opens a picture", true);

    await other.tell("remove", join(root, "Снимки/малка.png"));
    await w.until(`document.querySelector("[data-news=gone]")`);
    check("a picture that is removed says so, and what was there stays", await w.js(`${image}?.naturalWidth`), 40);
    other.end();
    for (let n = (await w.js(tabs)).length; n; n--) await w.click(".tab.front .close");
    check("all closed with no question, and no picture is kept", [await w.js(tabs), await w.js(`!!document.querySelector("dialog")`), await w.js("urls")], [[], false, 0]);
    check("nothing was asked from the network", w.asked.filter((u) => !/^(blob:)?http:\/\/(tauri|ipc)\.localhost\//.test(u)), []);
    await w.close();
  },

  /** An HTML file as the page it is. */
  async page() {
    const root = join(place, "Страници");
    for (const folder of ["Сайт/стил/фон", "Сайт/снимки", "Още"]) mkdirSync(join(root, folder), { recursive: true });
    const w = await start(root, join(place, "данни 16"), { locked: true });
    const paint = async (wide) => Buffer.from((await w.js(`(()=>{const c=document.createElement("canvas"); c.width=${wide}; c.height=20; c.getContext("2d").fillRect(0,0,9,9); return c.toDataURL()})()`)).split(",")[1], "base64");
    const put = (path, bytes) => writeFileSync(join(root, path), bytes);
    const long = Array.from({ length: 120 }, (_, i) => `<p>Ред ${i} от дългата страница.</p>`).join("\n");
    const page = (more = "", rows = long) => `<!doctype html>
<html lang="bg"><head><meta charset="utf-8"><title>Проба</title>
<link rel="stylesheet" href="стил/главен.css"><link rel="stylesheet" href="../../вън.css"></head>
<body><h1>Заглавие</h1><table><tr><td>1</td><td>2</td></tr></table>
<img id="own" src="снимки/своя%20снимка.png"><img id="root" src="/Още/от корена.png"><img id="data" src="data:image/png;base64,${DATA}">
<img id="none" src="снимки/няма.png" alt="Диаграма"><img id="out" src="../../вън.png" alt="Навън"><img id="disk" src="file:///C:/Windows/Web/a.png" alt="Диск">
<div id="back">фон</div>
<p><a id="anchor" href="#долу">долу</a> <a id="site" href="https://example.com/страница">сайт</a> <a id="blank" target="_blank" href="http://example.org/">нов</a> <a id="file" href="../Още/бележка.md">бележка</a> <a id="mail" href="mailto:a@example.com">поща</a> <a id="lost" href="няма.html">липсва</a></p>${more}
<form action="https://example.com/form"><input name="a"><button id="send">Прати</button></form>
${rows}<h2 id="долу">Долу</h2>${long}</body></html>`;
    const DATA = (await paint(33)).toString("base64");
    put("Сайт/снимки/своя снимка.png", await paint(41));
    put("Още/от корена.png", await paint(42));
    put("Още/бележка.md", "# Бележка\n");
    put("Сайт/стил/фон/шарка.png", await paint(43));
    put("Сайт/стил/главен.css", "h1{color:rgb(1, 2, 3)} #back{background:url('фон/шарка.png')}");
    writeFileSync(join(place, "вън.css"), "h1{color:rgb(9, 9, 9) !important}");
    writeFileSync(join(place, "вън.png"), await paint(99));
    writeFileSync(join(place, "вън.html"), "<h1>вън</h1>");
    put("Сайт/начало.html", page());
    put("Сайт/друга.HTM", "<h1>Друга</h1>");
    put("Сайт/стара.html", Buffer.from([0x3c, 0x68, 0x31, 0x3e, 0xc7, 0xe4, 0xf0, 0xe0, 0xe2, 0xe5, 0xe9, 0x3c, 0x2f, 0x68, 0x31, 0x3e]));
    put("Сайт/сама себе си.html", `<h1>Сама</h1><iframe src="сама себе си.html"></iframe><object data="сама себе си.html"></object><img src="сама себе си.html" alt="сама"><a id="self" href="сама себе си.html">пак</a>${`<img class="same" src="снимки/своя снимка.png">`.repeat(1000)}`);
    const row = "<p>Водородът е най-лекият химичен елемент и носител на енергия.</p>\n";
    put("Сайт/голяма.html", `<!doctype html><meta charset="utf-8"><h1>Голяма</h1>\n${row.repeat(Math.floor((5 * 1024 * 1024 - 200) / Buffer.byteLength(row)))}`);
    put("Сайт/над границата.html", `<!doctype html><meta charset="utf-8"><h1>Над</h1>\n${row.repeat(Math.ceil((6 * 1024 * 1024) / Buffer.byteLength(row)))}`);
    await w.js(`(()=>{window.urls=0; const [make,drop]=[URL.createObjectURL,URL.revokeObjectURL]; URL.createObjectURL=(b)=>(window.urls++,make.call(URL,b)); URL.revokeObjectURL=(u)=>(window.urls--,drop.call(URL,u))})()`);
    await w.send("Network.enable");
    await w.click("#choose");
    await w.pick("Сайт");
    await w.open("Сайт/начало.html");
    check("an HTML file opens as its text, saved", [(await w.shown()).startsWith("<!doctype html>"), await w.saying(), await w.js(`!!document.querySelector("iframe")`)], [true, "✓ Записано", false]);
    await w.key("KeyV", "В", 86, 10);
    const d = `document.querySelector("iframe")?.contentDocument`;
    await w.until(`${d}?.querySelector("h1")?.innerText==="Заглавие" && ${d}.querySelector("#own").naturalWidth===41 && ${d}.querySelector("#root").naturalWidth===42`);
    check("„Преглед“ shows the page in the room of the text", [await w.js(`document.querySelector(".text").hidden`), await w.js(`${d}.querySelectorAll("td").length`), await w.js(`document.querySelector("iframe").offsetHeight>300`)], [true, 2, true]);
    check("one line above says that scripts do not run", [(await w.js(text("[data-line]"))).startsWith("Тук скриптовете не работят и нищо не се взима от мрежата"), /Там скриптовете работят/.test(await w.js(text("[data-line]")))], [true, true]);
    check("its style of the project is used, the one outside is not", await w.js(`[getComputedStyle(${d}.querySelector("h1")).color, getComputedStyle(${d}.querySelector("#back")).backgroundImage.startsWith('url("blob:')]`), ["rgb(1, 2, 3)", true]);
    check("a picture written in the page is shown; the missing one, the one outside and the one of the disk are words", await w.js(`["data","none","out","disk"].map(i=>${d}.getElementById(i)).map(i=>[i.naturalWidth,i.hasAttribute("src"),i.alt])`), [[33, true, "Картина"], [0, false, "Диаграма"], [0, false, "Навън"], [0, false, "Диск"]]);
    await w.picture("34-page");
    await w.picture("35-page-dark", true);
    check("a closed page has no part for a session", await w.js(`!!document.querySelector("[data-do=send]")`), false);

    /** A real press inside the frame. */
    const press = async (id, button = "left", modifiers = 0) => {
      await w.js(`${d}.getElementById(${JSON.stringify(id)}).scrollIntoView({block:"center"})`);
      const [x, y] = await w.js(`(()=>{const f=document.querySelector("iframe").getBoundingClientRect(), b=${d}.getElementById(${JSON.stringify(id)}).getBoundingClientRect(); return [f.x+b.x+b.width/2, f.y+b.y+b.height/2]})()`);
      const buttons = button === "left" ? 1 : 4;
      await w.send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button, buttons, modifiers, clickCount: 1 });
      await w.send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button, buttons: 0, modifiers, clickCount: 1 });
      await sleep(150);
    };
    const top = `document.querySelector("iframe").contentWindow.scrollY`;
    await press("anchor");
    check("a link inside the page goes to its place", (await w.js(`Math.abs(${d}.getElementById("долу").getBoundingClientRect().top)`)) < 5);
    await press("site");
    for (let i = 0; i < 1200 && w.links().length < 1; i++) await sleep(50);
    await press("blank");
    for (let i = 0; i < 1200 && w.links().length < 2; i++) await sleep(50);
    check("a link to a site is given to the browser on a press", w.links(), ["https://example.com/%D1%81%D1%82%D1%80%D0%B0%D0%BD%D0%B8%D1%86%D0%B0", "http://example.org/"]);
    await press("site", "middle");
    await press("send");
    check("the middle button and a form do nothing", [w.links().length, await w.js(`${d}.URL`)], [2, "about:srcdoc"]);
    await press("mail");
    await w.until(`/не се отваря оттук/.test(${text("section .says")})`);
    await press("lost");
    await w.until(`/Сайт\\/няма.html: Файлът или папката вече ги няма/.test(${text("section .says")})`);
    check("a link that leads nowhere says so", (await w.js(tabs)).length, 1);

    // Following the disk, without a jump.
    await w.js(`document.querySelector("iframe").contentWindow.scrollTo(0,900)`);
    put("Сайт/начало.html", page("<p id='new'>ново</p>"));
    await w.until(`${d}?.getElementById("new")`);
    check("written again on disk: the page follows and the place stays", await w.js(top), 900);
    const reads = () => w.asked.filter((u) => /(\||%7C)picture/.test(u)).length;
    const before = reads();
    put("Сайт/снимки/своя снимка.png", await paint(51));
    put("Сайт/начало.html", page("<p id='newer'>по-ново</p>"));
    await w.until(`${d}?.getElementById("newer") && ${d}.querySelector("#own").naturalWidth===51`);
    check("and only the picture that changed is read again", reads() - before, 1);

    await w.click("[data-do=browser]");
    for (let i = 0; i < 1200 && w.links().length < 3; i++) await sleep(50);
    check("„Отвори в браузъра“ gives the file to what opens links", w.links().at(-1).toLowerCase(), join(root, "Сайт", "начало.html").toLowerCase());
    for (const [path, code] of [["Още/бележка.md", "notAPage"], ["Сайт/снимки/своя снимка.png", "notAPage"], ["../вън.html", "outsideRoot"], ["Сайт/няма.html", "notFound"]])
      check(`the page may not open in the browser: ${path}`, await w.js(call("plugin:desk-files|open_page", { root: 1, path })), code);
    check("and nothing of these was opened", w.links().length, 3);

    // The keys while the page has the focus.
    await w.js(`document.querySelector("iframe").contentWindow.focus()`);
    await w.key("KeyV", "В", 86, 10);
    check("the key goes back to the text", [await w.js(`!!document.querySelector("iframe")`), await w.js(`document.querySelector(".text").hidden`)], [false, false]);
    await w.typeAtEnd("<p id='typed'>написано</p>");
    await w.click("[data-do=preview]");
    await w.until(`${d}?.getElementById("typed")`);
    check("what is typed is in the page, and the line says that the browser does not see it", /без незаписаните промени/.test(await w.js(text("[data-line]"))));
    await w.js(`document.querySelector("iframe").contentWindow.focus()`);
    await w.save();
    await w.until(`!/без незаписаните/.test(${text("[data-line]")})`);
    check("Ctrl+S from the page saves the text", readFileSync(join(root, "Сайт/начало.html"), "utf8").endsWith("<p id='typed'>написано</p>"));

    await w.open("Сайт/друга.HTM");
    await w.until(`${d}?.querySelector("h1")?.innerText==="Друга"`);
    check("another page takes its place, from its top", [await w.js(top), await w.js("urls")], [0, 0]);
    await w.open("Сайт/стара.html");
    await w.until(`${d}?.querySelector("h1")`);
    await w.click("[data-do='1251']");
    await w.until(`${d}?.querySelector("h1")?.innerText==="Здравей"`);
    check("a page in windows-1251 is seen when that is chosen", true);

    const were = reads();
    await w.open("Сайт/сама себе си.html");
    await w.until(`${d}?.querySelector("h1")?.innerText==="Сама" && [...${d}.querySelectorAll(".same")].filter(i=>i.naturalWidth===51).length>20`);
    await w.js(`document.querySelector("iframe").contentWindow.scrollTo(0,1e6)`);
    await w.until(`[...${d}.querySelectorAll(".same")].at(-1).naturalWidth===51`);
    check("a page that names itself, and a picture a thousand times: no frame, one reading of the picture and one of itself, which is none", [await w.js(`${d}.querySelectorAll("iframe,object").length`), reads() - were, await w.js("urls")], [0, 2, 1]);
    await press("self");
    check("its link to itself leaves one tab", (await w.js(tabs)).filter((t) => t === "Сайт/сама себе си.html").length, 1);

    const t = Date.now();
    await w.open("Сайт/голяма.html");
    await w.until(`${d}?.querySelector("h1")?.innerText==="Голяма" && ${d}.querySelectorAll("p").length>40000`);
    console.log(`     one reading: a page of 5 MB was there ${Date.now() - t} ms after the press on its row`);
    check("a page of 5 MB is shown", true);
    await w.open("Сайт/над границата.html");
    await w.until(`/твърде голям/.test(${text("section .says")} ?? "")`);
    check("above the limit of the editor it says so and shows no half page", await w.js(`${d}.querySelectorAll("h1,p").length`), 0);

    await w.open("Сайт/друга.HTM");
    unlinkSync(join(root, "Сайт/друга.HTM"));
    await w.until(`document.querySelector("[data-news=gone]")`);
    check("a page that is removed says so and stays", await w.js(`${d}?.querySelector("h1")?.innerText`), "Друга");

    put("Сайт/друга.HTM", "<h1>Друга</h1>");
    await w.until(`!document.querySelector("[data-news=gone]")`);

    // A result of the search leads to a place in the text.
    await w.key("KeyF", "ф", 70, 10);
    await w.type("Ред 77 от");
    await w.key("Enter", "Enter", 13);
    await w.click(`[data-hit^="Сайт/начало.html:"]`);
    await w.until(`document.querySelector(".tab.front")?.dataset.doc==="Сайт/начало.html" && !document.querySelector(".text").hidden && getSelection().toString().includes("Ред 77 от")`);
    check("a result of the search shows its place in the text, also when the page was in front", await w.js(`!!document.querySelector("iframe")`), false);
    for (let n = (await w.js(tabs)).length; n; n--) await w.click(".tab.front .close");
    check("all closed, and no picture is kept", [await w.js(tabs), await w.js("urls")], [[], 0]);
    check("nothing was asked from the network", w.asked.filter((u) => !/^(blob:)?http:\/\/(tauri|ipc)\.localhost\//.test(u) && !u.startsWith("data:")), []);
    check("the browser refused only to run a script in the frame and to send its form", [...new Set(w.refused.map((t) => t.split(" because")[0]))].sort(), ["Blocked form submission to ''", "Blocked script execution in 'about:srcdoc'"]);
    await w.close();
  },

  /** A page and a drawing made to break out. Every address of theirs leads to a server of this
   * trial, which counts what reaches it, and what runs in them writes its name down. The last
   * step takes the locks away, to show that this way of measuring sees what it must see. */
  async breakout() {
    const hits = [];
    const http = createHttp((ask, answer) => {
      const name = ask.headers.host.split(".")[0];
      hits.push(name);
      const kind = /\.js/.test(ask.url) ? "text/javascript" : /\.css/.test(ask.url) ? "text/css" : /\.svg/.test(ask.url) ? "image/svg+xml" : "text/html";
      answer.writeHead(200, { "content-type": kind, "access-control-allow-origin": "*" });
      answer.end(/\.js/.test(ask.url) ? `top.ran.push("${name}")` : /\.css/.test(ask.url) ? "@import url(http://in-a-style.invalid/b.css);" : "");
    });
    await new Promise((r) => http.listen(0, "127.0.0.1", r));
    const root = join(place, "Бягство");
    mkdirSync(root);
    const w = await start(root, join(place, "данни 17"), { hosts: `MAP *.invalid 127.0.0.1:${http.address().port}`, locked: true });
    const took = (name) => `try{top.ran.push('${name}')}catch(e){}`;
    /** What a page would do with the way to the program: a new file in the folder. */
    const reach = (whose, name) => `try{${whose}.__TAURI_INTERNALS__.invoke('plugin:desk-files|create_text',{root:1,path:'${name}.md',text:'избягах',bom:false,endings:'lf'})}catch(e){}`;
    // Each line is one way out. The name of the address is the name of the way.
    const ways = {
      "a script in the page": `<script>${took("script")}</script>`,
      "a script that reaches for the program": `<script>${reach("top", "отгоре")};${reach("window", "отвътре")}</script>`,
      "a script that asks the network": `<script>fetch('http://fetch.invalid/a').catch(()=>{});new Image().src='http://new-image.invalid/a'</script>`,
      "a script that changes the window above": `<script>try{top.document.title='избягах'}catch(e){}</script>`,
      "a script from an address": `<script src="http://script-src.invalid/a.js"></script>`,
      "a script of the project": `<script src="скрипт.js"></script>`,
      "scripts in attributes": `<img src="няма.png" onerror="${took("onerror")}"><details open ontoggle="${took("ontoggle")}"><summary>а</summary></details><input autofocus onfocus="${took("onfocus")}"><svg onload="${took("svg-onload")}" width="5" height="5"></svg>`,
      "a script in a drawing in the page": `<svg width="5" height="5"><script>${took("svg-script")}</script><image href="http://svg-image.invalid/a.png" width="5" height="5"/><a href="javascript:${took("svg-link")}"><animate attributeName="href" values="javascript:${took("animate")}"/><text id="svg-link" x="1" y="5">в</text></a></svg>`,
      "a javascript: link": `<p><a id="js" href="javascript:${took("js-link")}">скрипт</a></p>`,
      "a renewal by meta": `<meta http-equiv="refresh" content="0;url=http://meta.invalid/">`,
      "a form": `<form id="form" action="http://form.invalid/"><input name="a" value="1"><button id="button">Прати</button></form><form action="javascript:${took("js-form")}"><button id="button2">Прати 2</button></form>`,
      "a frame inside the frame": `<iframe src="http://frame.invalid/"></iframe><iframe srcdoc="<script>${took("srcdoc")}</script><img src='http://srcdoc-image.invalid/a.png'>"></iframe><iframe src="javascript:${took("js-frame")}"></iframe>`,
      "base": `<base href="http://base.invalid/" target="_top"><img src="b/a.png">`,
      "a style from the network": `<link rel="stylesheet" href="http://style.invalid/a.css"><link rel="preload" as="image" href="http://preload.invalid/a.png"><link rel="prefetch" href="http://prefetch.invalid/a"><link rel="icon" href="http://icon.invalid/a.ico">`,
      "a picture from the network": `<img src="http://image.invalid/a.png"><img srcset="http://srcset.invalid/a.png 1x"><picture><source srcset="http://source.invalid/a.png"><img></picture><input type="image" src="http://input.invalid/a.png"><table background="http://background.invalid/a.png"><tr><td>а</table><video src="http://video.invalid/a.mp4" poster="http://poster.invalid/a.png"></video><audio src="http://audio.invalid/a.mp3" autoplay></audio>`,
      "object and embed": `<object data="http://object.invalid/a.html"></object><embed src="http://embed.invalid/a.html">`,
      "a link that opens a window": `<p><a id="blank" target="_blank" href="http://blank.invalid/">нов</a> <a id="top" target="_top" href="http://top.invalid/">горе</a> <a id="ping" ping="http://ping.invalid/" href="#x">пинг</a></p>`,
      "@import and url() in a style": `<style>@import url(http://import.invalid/a.css); @import "http://import-words.invalid/a.css"; #c1{background:url(http://url.invalid/a.png)} #c2{background:url("http://url-quoted.invalid/a.png")} #c3{background:u\\72l(http://url-hidden.invalid/a.png)} #c4{background:image-set("http://image-set.invalid/a.png" 1x)} @font-face{font-family:f;src:url(http://font.invalid/a.woff2)} #c5{font-family:f}</style><div id="c1">1</div><div id="c2">2</div><div id="c3">3</div><div id="c4">4</div><div id="c5">5</div><div style="background:url(http://url-attribute.invalid/a.png)">6</div>`,
      "a style of the project that asks the network": `<link rel="stylesheet" href="стил.css"><div id="s1">7</div>`,
      "a part that comes alive later": `<div><template shadowrootmode="open"><img src="http://shadow.invalid/a.png" onerror="${took("shadow")}"></template></div><noscript><img src="http://noscript.invalid/a.png"></noscript>`,
    };
    const page = `<!doctype html><html><head><meta charset="utf-8"><title>Бягство</title></head><body onload="${took("body-onload")}"><h1>Бягство</h1>${Object.values(ways).join("\n")}</body></html>`;
    const drawing = `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="60" height="40" onload="${took("drawing-onload")}"><script>${took("drawing-script")};${reach("top", "от картина")}</script><style>@import url(http://drawing-import.invalid/a.css); rect{fill:url(http://drawing-url.invalid/a.svg#a)}</style><image href="http://drawing-image.invalid/a.png" width="9" height="9"/><use xlink:href="http://drawing-use.invalid/a.svg#a"/><foreignObject width="9" height="9"><img xmlns="http://www.w3.org/1999/xhtml" src="http://drawing-html.invalid/a.png"/></foreignObject><rect width="60" height="40"/></svg>`;
    writeFileSync(join(root, "бягство.html"), page);
    writeFileSync(join(root, "бягство.svg"), drawing);
    writeFileSync(join(root, "с рисунка.html"), `<!doctype html><h1>С рисунка</h1><img id="d" src="бягство.svg"><img id="e" src="data:image/svg+xml,${encodeURIComponent(drawing)}">`);
    writeFileSync(join(root, "скрипт.js"), took("own-script"));
    writeFileSync(join(root, "стил.css"), `@import "http://own-import.invalid/a.css"; #s1{background:url(http://own-url.invalid/a.png)}`);
    const escaped = () => ["отгоре", "отвътре", "от картина"].filter((n) => existsSync(join(root, `${n}.md`)));
    await w.js(`window.ran=[]`);
    await w.send("Network.enable");
    await w.send("Page.enable");
    const title = await w.js("document.title");
    const windows = async () => (await (await fetch(`http://127.0.0.1:${w.port}/json`)).json()).filter((t) => t.type === "page").length;
    const calm = async () => ({ ran: await w.js("ran"), hits: [...new Set(hits)], escaped: escaped(), windows: await windows(), title: await w.js("document.title"), links: w.links().length });
    const quiet = { ran: [], hits: [], escaped: [], windows: 1, title, links: 0 };

    await w.click("#choose");
    await w.open("бягство.html");
    await w.click("[data-do=preview]");
    const d = `document.querySelector("iframe")?.contentDocument`;
    await w.until(`${d}?.querySelector("h1")?.innerText==="Бягство"`);
    await sleep(1500);
    check("a page made to break out: nothing ran, nothing was asked, no command was reached", await calm(), quiet);
    check("the browser had nothing to refuse, but for the ways that only the rules of the frame stop", [...new Set(w.refused.map((t) => (/base-uri/.test(t) ? "base" : (/http:\/\/([\w-]+)\.invalid/.exec(t)?.[1] ?? t))))].sort(), ["base", "image-set", "url-hidden"]);
    check("in what is shown no link has an address, and no attribute acts", await w.js(`(()=>{const all=[...${d}.querySelectorAll("*")]; return [all.filter(e=>/^a(rea)?$/.test(e.localName)&&![null,"#"].includes(e.getAttribute("href"))).length, all.flatMap(e=>[...e.attributes]).filter(a=>/^on|^ping$|^target$|^action$/i.test(a.name)).length]})()`), [0, 0]);
    const press = async (id) => {
      const at = await w.js(`(()=>{const e=${d}.getElementById(${JSON.stringify(id)}); if(!e) return null; e.scrollIntoView({block:"center"}); const f=document.querySelector("iframe").getBoundingClientRect(), b=e.getBoundingClientRect(); return [f.x+b.x+b.width/2, f.y+b.y+b.height/2]})()`);
      if (!at) return check(`there is ${id} to press`, null, true);
      for (const [type, buttons] of [["mousePressed", 1], ["mouseReleased", 0]]) await w.send("Input.dispatchMouseEvent", { type, x: at[0], y: at[1], button: "left", buttons, clickCount: 1 });
      await sleep(200);
    };
    await w.js(`document.querySelector("iframe").contentDocument.same=1`);
    for (const id of ["js", "svg-link", "button", "button2", "ping"]) await press(id);
    await sleep(500);
    check("pressed on: the javascript: links, the forms and the ping do nothing", await calm(), quiet);
    for (const id of ["blank", "top"]) await press(id);
    for (let i = 0; i < 1200 && w.links().length < 2; i++) await sleep(50);
    check("links that ask for a new window or for the window above go to the browser, on that press", [await calm(), w.links()], [{ ...quiet, links: 2 }, ["http://blank.invalid/", "http://top.invalid/"]]);
    check("the frame is where it was, and was not loaded again", await w.js(`[${d}.URL, location.pathname, ${d}.same]`), ["about:srcdoc", "/", 1]);
    const cleaned = await w.js(`${d}.documentElement.outerHTML`);

    // The drawing: opened by itself, and in a page.
    await w.open("бягство.svg");
    const image = `document.querySelector("section .place img")`;
    await w.until(`${image}?.naturalWidth===60`);
    await sleep(800);
    check("a drawing made to break out, opened by itself: shown, and nothing ran or was asked", await calm(), { ...quiet, links: 2 });
    await w.open("с рисунка.html");
    await w.until(`${d}?.getElementById("d")?.naturalWidth===60 && ${d}.getElementById("e").naturalWidth===60`);
    await sleep(800);
    check("the same drawing as a picture of a page, from a file and from the page itself", await calm(), { ...quiet, links: 2 });

    const rules = await w.js(`${d}.querySelector("meta")?.content ?? null`);
    check("the page that is shown does not bring rules or take them away", rules, null);
    const [empty, sandbox] = await w.js(`(f=>[f.srcdoc, f.getAttribute("sandbox")])(document.querySelector("iframe"))`);
    check("the frame begins with rules of its own", /content="default-src 'none'; img-src blob:;/.test(empty));

    // Each lock by itself, and none. `saw` are the addresses that were tried: they reached the
    // server, or the browser named them when it refused.
    const alone = async (what, html, closed = false) => {
      hits.length = w.refused.length = 0;
      await w.js(`(async()=>{window.ran=[]; const f=document.createElement("iframe"); f.id="alone"; f.style="position:fixed;inset:0;width:300px;height:200px";
        ${closed ? `f.setAttribute("sandbox",${JSON.stringify(sandbox)});` : ""} f.srcdoc=${JSON.stringify(html)};
        document.body.append(f); await new Promise(r=>setTimeout(r,2500))})()`);
      const named = w.refused.flatMap((t) => [...t.matchAll(/http:\/\/([\w-]+)\.invalid/g)].map((m) => m[1]));
      const seen = { ran: [...new Set(await w.js("ran"))].sort(), hits: [...new Set(hits)].sort(), escaped: escaped() };
      console.log(`     ${what}: ran ${seen.ran.length} (${seen.ran.join(" ")}), asked ${seen.hits.length} (${seen.hits.join(" ")}), files made ${seen.escaped.length}`);
      await w.js(`document.querySelector("#alone").remove(); document.title=${JSON.stringify(title)}`);
      for (const name of seen.escaped) unlinkSync(join(root, `${name}.md`));
      return { seen, saw: [...seen.hits, ...named, ...seen.ran] };
    };
    // Without what brings the frame elsewhere or gives every address another beginning, and with a
    // press on the link and on the form.
    const stays = page.replace(/<meta http-equiv="refresh"[^>]*>/, "").replace(/<base [^>]*>/, "").replace(ways["a script of the project"], "")
      .replace("<h1>", `<script>addEventListener("load",()=>{document.querySelector("#form").target="other"; document.querySelector("#form").submit(); document.querySelector("#js").click()})</script><iframe name="other"></iframe><h1>`);
    const none = { ran: [], hits: [], escaped: [] };
    check("the rules alone, of the window and of the frame: nothing runs and nothing is asked", (await alone("only the rules", empty + stays.replace("<!doctype html>", ""))).seen, none);
    check("nor does the renewal by meta get anywhere", (await alone("only the rules, the renewal by meta", empty + ways["a renewal by meta"])).seen, none);
    // From here the rules do not hold, but for those on where a frame may go: the browser keeps these elsewhere.
    await w.send("Page.setBypassCSP", { enabled: true });
    check("taken out alone: nothing runs, and only two addresses are asked, which the rules stop", (await alone("only what is taken out of the page", cleaned)).seen, { ...none, hits: ["image-set", "url-hidden"] });
    const closed = await alone("only the closed frame", page, true);
    check("the closed frame alone: nothing runs, no form is sent, and it goes nowhere", [closed.seen.ran, closed.seen.escaped, closed.saw.includes("form"), closed.saw.includes("meta")], [[], [], false, false]);
    const loose = await alone("no lock", stays);
    check("with no lock the page reaches the commands of the program and makes files", loose.seen.escaped, ["отгоре", "отвътре"]);
    const away = await alone("no lock, the renewal by meta", ways["a renewal by meta"]);
    const names = (what) => [...new Set([...page.matchAll(what)].map((m) => m[1]))];
    const caught = new Set([...loose.saw, ...away.saw, "onfocus"]); // a field gets the focus only in a window in front
    const missed = [...names(/http:\/\/([\w-]+)\.invalid/g), ...names(/ran\.push\('([\w-]+)'\)/g)].filter((n) => !caught.has(n));
    check("and it runs, asks and goes away, so this measuring sees it; only these ways were not seen like that", missed.sort(), ["animate", "base", "blank", "icon", "js-form", "noscript", "ping", "svg-link", "top"]);
    const { seen } = await alone("no lock, the drawing in a page", drawing);
    check("so does the drawing, when it is not shown as a picture", [seen.ran, seen.hits.length > 2, seen.escaped], [["drawing-onload", "drawing-script"], true, ["от картина"]]);
    await w.send("Page.setBypassCSP", { enabled: false });
    await w.close();
    http.close();
  },

  async drafts() {
    const root = join(place, "Чернови А");
    const second = join(place, "Чернови Б");
    const data = join(place, "данни чернови");
    const first = `${BOM}на диска\r\n`;
    const names = ["без промяна", "променен", "изтрит", "записан", "отказан", "повреден", "с друго име", "върнат"].map((n) => `${n}.md`);
    for (const folder of [root, second]) {
      mkdirSync(folder);
      for (const n of names) writeFileSync(join(folder, n), first);
    }
    writeFileSync(join(root, ".env"), "KEY=1\n");
    const row = "Водородът е най-лекият химичен елемент и носител на енергия.\n";
    const limit = 5 * 1024 * 1024;
    writeFileSync(join(root, "голям.md"), row.repeat(Math.floor((limit - 200) / Buffer.byteLength(row))));
    const on = (n, folder = root) => readFileSync(join(folder, n), "utf8");
    const all = (folder) => JSON.stringify(readdirSync(folder).sort().map((n) => [n, on(n, folder).length, crc32(on(n, folder))]));
    const untouched = [all(root), all(second)];
    /** The drafts of one project lie together, in the data folder of the window. */
    const kept = (end = ".draft") => {
      const at = join(data, "чернови");
      return existsSync(at) ? readdirSync(at, { recursive: true }).filter((n) => n.endsWith(end)) : [];
    };
    const drafted = `document.querySelector("footer [data-draft]")`;
    const mine = (n) => `мое в ${n}: ѝ „кавички“ № 5`;
    const write = async (w, n) => {
      await w.open(n);
      await w.typeAtEnd(mine(n));
      await w.key("Enter", "Enter", 13);
      await w.type("втори ред");
    };
    const text0 = (n) => `на диска\n${mine(n)}\nвтори ред`;
    const lines = (w) => w.js(`[...document.querySelectorAll(".text .cm-line")].map(l=>l.innerText.replace(/\\n$/,"")).join("\\n")`);
    const kill = async (w) => {
      w.child.kill();
      await soon("the window ends", w.ended);
      await sleep(800);
    };
    const again = async (folder = root) => {
      const w = await start(folder, data);
      await w.click("#choose");
      await w.until(`${rows}.length>3`);
      return w;
    };

    let w = await again();
    check("no draft at first", [kept().length, await w.js(tabs)], [0, []]);
    for (const n of names) await write(w, n);
    await w.until(drafted);
    check("one draft for each tab", kept().length, names.length);
    check("the page says that it is kept", /^Чернова от \d/.test(await w.js(text("footer [data-draft]"))));
    check("and still that it is not saved", await w.saying(), "● Не е записано");

    await w.open("записан.md");
    await w.save();
    // Its file goes a moment after the page says so.
    for (let i = 0; i < 50 && kept().length >= names.length; i++) await sleep(100);
    check("a save removes the draft", [kept().length, on("записан.md"), await w.js(`!!${drafted}`)], [names.length - 1, `${BOM}${text0("записан.md").replaceAll("\n", "\r\n")}`, false]);
    writeFileSync(join(root, "записан.md"), first);
    await w.open("отказан.md");
    await w.click(".tab.front .close");
    await w.click("[data-answer=drop]");
    await sleep(300);
    check("closing without saving removes it", kept().length, names.length - 2);
    await w.open("върнат.md");
    await w.click(".text .cm-content");
    for (let i = 0; i < 6 && (await w.saying()) !== "✓ Записано"; i++) await w.key("KeyZ", "з", 90, 2);
    await sleep(300);
    check("the text is the same as the file again: no draft", [await w.saying(), kept().length], ["✓ Записано", names.length - 3]);

    await w.open("с друго име.md");
    await w.click(`[data-path="с друго име.md"]`);
    await w.key("F2", "F2", 113);
    await w.js(`document.querySelector("#desk-files-name").select()`);
    await w.type("ново име.md");
    await w.key("Enter", "Enter", 13);
    await w.until(`${rows}.includes("ново име.md")`);
    await sleep(400);
    check("a renamed file: still one draft", kept().length, names.length - 3);

    await w.open(".env");
    await w.typeAtEnd("ТАЙНА=2");
    await w.until(`document.querySelector("[data-undrafted]")`);
    check("a file with keys gets no draft, and it is said", [kept().length, /ключове/.test(await w.js(text("[data-undrafted]")))], [names.length - 3, true]);

    await w.open("голям.md");
    await w.typeAtEnd("ПЪРВО");
    await w.until(drafted);
    const most = kept().length;
    await w.type("ж".repeat(200));
    await w.until(`document.querySelector("[data-undrafted]")`);
    check("a text over 5 MB: it is said, and the earlier draft stays", [/над 5 MB/.test(await w.js(text("[data-undrafted]"))), kept().length], [true, most]);
    await w.picture("30-draft-too-large");
    unlinkSync(join(root, "ново име.md"));
    writeFileSync(join(root, "с друго име.md"), first);
    await w.open("без промяна.md");
    check("nothing was written in a project", [all(root), all(second)], untouched);
    await w.picture("31-draft-kept");
    await kill(w);

    writeFileSync(join(root, "променен.md"), `${BOM}ДРУГА ПРОГРАМА\r\n`);
    unlinkSync(join(root, "изтрит.md"));
    writeFileSync(join(root, "без промяна.md"), first); // the same text, written later
    const changed = all(root);
    const back = ["без промяна.md", "променен.md", "изтрит.md", "повреден.md", "ново име.md", "голям.md"];
    w = await again();
    await w.until(`${tabs}.length===6`);
    await w.until(`document.querySelectorAll(".tab .dot").length===6`);
    check("after a sudden end: the tabs with drafts are open, not saved", (await w.js(tabs)).sort(), back.toSorted());
    await w.open("без промяна.md");
    check("the text is there to the last letter", [await lines(w), await w.saying()], [text0("без промяна.md"), "● Не е записано"]);
    check("and it is said that it comes from a draft", /^Върнат от чернова/.test(await w.js(text("footer [data-draft]"))));
    check("nothing is said about the disk", await w.js(`!!document.querySelector("[data-news]")`), false);
    await w.picture("32-draft-back");
    await w.picture("33-draft-back-dark", true);
    check("nothing is written until it is saved", all(root), changed);

    await w.open("променен.md");
    check("changed meanwhile: mine is shown, and it is said", [await lines(w), await w.js(`document.querySelector("[data-news]")?.dataset.news`)], [text0("променен.md"), "changed"]);
    await w.picture("34-draft-changed");
    await w.save();
    await w.until(`document.querySelector(".conflict")`);
    check("a save writes nothing over it and gives the three ways", [on("променен.md"), await w.js(`["mine","copy","disk"].map(n=>!!document.querySelector("[data-way="+n+"]"))`)], [`${BOM}ДРУГА ПРОГРАМА\r\n`, [true, true, true]]);
    await w.until(`document.querySelectorAll(".cm-mergeView .cm-content").length===2`);
    check("both texts are compared", await w.js(`[...document.querySelectorAll(".cm-mergeView .cm-content")].map(e=>[e.innerText.includes("ДРУГА ПРОГРАМА"),e.innerText.includes("мое в")])`), [[true, false], [false, true]]);
    await w.click("[data-way=mine]");
    await w.until(`!document.querySelector(".conflict")`);
    await sleep(300);
    check("mine is written, and its draft goes", [on("променен.md"), kept().length], [`${BOM}${text0("променен.md").replaceAll("\n", "\r\n")}`, 5]);

    await w.click(`[data-doc="ново име.md"] .pick`);
    check("a renamed file: its text is there under the new name", await lines(w), text0("с друго име.md"));
    await w.click(".tab.front .close");
    await w.click("[data-answer=drop]");
    await w.click(`[data-doc="изтрит.md"] .pick`);
    check("a file that is gone: the text is shown, and it is said", [await lines(w), await w.js(`document.querySelector("[data-news]")?.dataset.news`), await w.saying(), existsSync(join(root, "изтрит.md"))], [text0("изтрит.md"), "gone", "● Не е записано", false]);
    await w.picture("35-draft-gone");
    await w.click("[data-do=again]");
    await w.until(`!document.querySelector("[data-news]")`);
    await sleep(300);
    check("it can be made again, as it was: BOM and CRLF", [on("изтрит.md"), await w.saying(), kept().length], [`${BOM}${text0("изтрит.md").replaceAll("\n", "\r\n")}`, "✓ Записано", 3]);
    await w.open("голям.md");
    check("the text over the limit: the earlier draft came back", [(await w.js(`(()=>{const c=document.querySelector(".text .cm-scroller");c.scrollTop=c.scrollHeight;return new Promise(r=>setTimeout(()=>r(document.querySelector(".text .cm-content").innerText.trimEnd().slice(-8)),300))})()`)).includes("ПЪРВО")], [true]);
    await w.click(".tab.front .close");
    await w.click("[data-answer=drop]");

    await w.open("без промяна.md");
    await w.click(".text .cm-content");
    await w.key("KeyZ", "з", 90, 2);
    await sleep(300);
    check("Ctrl+Z leads back to the text of the disk, and the draft goes", [await lines(w), await w.saying(), kept().length], ["на диска\n", "✓ Записано", 1]);
    await w.typeAtEnd("при загубен фокус");
    await w.js(`window.dispatchEvent(new Event("blur"))`); // simulated
    await sleep(250); // less than the pause that it waits for otherwise
    check("when the window loses the focus the draft is written at once", kept().length, 2);
    await w.type(" и още");
    w.cross();
    await w.until(`document.querySelector("[data-leave=drop]")`);
    check("leaving says that the text stays as a draft", /чернов/i.test(await w.js(text("dialog"))));
    await w.picture("36-leaving");
    await w.click("[data-leave=drop]");
    await soon("the window closes", w.ended);
    await sleep(500);

    const broken = kept().map((n) => join(data, "чернови", n)).find((f) => readFileSync(f, "utf8").includes("повреден.md"));
    writeFileSync(broken, readFileSync(broken).subarray(0, -5));
    w = await again();
    await w.until(`document.querySelector("[data-damaged]")`);
    check("a damaged draft is said, and the others come", [await w.js(tabs), await lines(w)], [["без промяна.md"], "на диска\nпри загубен фокус и още"]);
    await w.picture("37-draft-damaged");
    await w.open("повреден.md");
    check("its file opens as it is on the disk", [await lines(w), await w.saying()], ["на диска\n", "✓ Записано"]);
    await w.click("[data-damaged] button");
    check("what was said goes away", await w.js(`!!document.querySelector("[data-damaged]")`), false);
    await kill(w);

    w = await again(second);
    await sleep(500);
    check("another project with the same names has no drafts and no word of the damaged one", [await w.js(tabs), await w.js(`!!document.querySelector("[data-damaged]")`)], [[], false]);
    await w.open("без промяна.md");
    await w.typeAtEnd("от Б");
    await w.until(drafted);
    check("its own draft lies apart", new Set(kept().map((n) => n.split(/[\\/]/)[0])).size, 2);
    check("and nothing is written in it", all(second), untouched[1]);
    await kill(w);
    w = await again();
    await w.until(`${tabs}.length>0`);
    await sleep(300);
    check("each project gets only its own", [await w.js(tabs), await lines(w), kept(".damaged").length, await w.js(`!!document.querySelector("[data-damaged]")`)], [["без промяна.md"], "на диска\nпри загубен фокус и още", 1, false]);
    await w.click(".tab.front .close");
    await w.click("[data-answer=drop]");

    // Files that do not open when the window starts again.
    mkdirSync(join(root, "Папка"));
    for (const n of ["зает.md", "кодиран.md", "Папка/вътре.md"]) {
      writeFileSync(join(root, n), first);
      if (n.startsWith("Папка/")) await w.pick("Папка");
      await write(w, n);
    }
    await w.until(drafted);
    await kill(w);
    writeFileSync(join(root, "кодиран.md"), Buffer.from([0xc2, 0xee, 0xe4, 0xe0]));
    unlinkSync(join(root, "Папка/вътре.md"));
    rmdirSync(join(root, "Папка"));
    const other = another();
    await other.tell("hold", join(root, "зает.md"), first);
    w = await again();
    await w.until(`document.querySelectorAll(".tab .dot").length===3`);
    const to = (n) => w.click(`[data-doc="${n}"] .pick`);
    await to("зает.md");
    check("a file that another program holds: the text is shown, and why", [await lines(w), await w.saying(), /държи файла/.test(await w.js(text("footer .bad")))], [text0("зает.md"), "● Не е записано", true]);
    await other.tell("free", join(root, "зает.md"));
    await w.until(`!document.querySelector("footer .bad")`);
    check("when it lets go, nothing more is said, and mine is not saved", [await lines(w), await w.saying(), await w.js(`!!document.querySelector("[data-news]")`)], [text0("зает.md"), "● Не е записано", false]);
    await w.save();
    check("and can be saved", [on("зает.md"), await w.saying()], [`${BOM}${text0("зает.md").replaceAll("\n", "\r\n")}`, "✓ Записано"]);
    await to("кодиран.md");
    check("a file that is no longer UTF-8: mine is shown, and that it changed", [await lines(w), await w.js(`document.querySelector("[data-news]")?.dataset.news`)], [text0("кодиран.md"), "changed"]);
    await w.save();
    await w.until(`document.querySelector(".conflict")`);
    check("a save does not touch it", readFileSync(join(root, "кодиран.md")).length, 4);
    await to("Папка/вътре.md");
    check("its folder is gone too: the text is shown", [await lines(w), await w.js(`document.querySelector("[data-news]")?.dataset.news`)], [text0("Папка/вътре.md"), "gone"]);
    writeFileSync(join(root, "Папка"), "");
    await w.click("[data-do=again]");
    await w.until(`document.querySelector("footer .bad")`);
    check("where a file has the name of the folder it cannot be made, and it is said", /не е папка.*Текстът ти е тук/.test(await w.js(text("footer .bad"))));
    unlinkSync(join(root, "Папка"));
    await w.click("[data-do=again]");
    await w.until(`!document.querySelector("[data-news]")`);
    check("it is made again, with its folder", [on("Папка/вътре.md"), kept().length], [`${BOM}${text0("Папка/вътре.md").replaceAll("\n", "\r\n")}`, 2]);

    console.log("When the drafts of the last time cannot be listed");
    const lay = kept();
    const olderKept = "Няма чернова. Пази се по-старата, която не се прочете при отварянето. Запиши файла, за да не изгубиш новото.";
    await w.open("без промяна.md");
    await w.typeAtEnd("СТАРА ЧЕРНОВА");
    await w.until(drafted);
    const older = join(data, "чернови", kept().find((n) => !lay.includes(n)));
    await kill(w);
    const old = readFileSync(older);
    // One that is damaged, and the name that it would be set aside under is taken by a folder.
    const [bad, taken] = ["draft", "damaged"].map((end) => join(older, "..", `0.${end}`));
    writeFileSync(bad, "х");
    mkdirSync(join(taken, "пълна"), { recursive: true });
    w = await again();
    await w.until(`document.querySelector("[data-damaged]")`);
    check("it is said that they were not read, and not that none are kept", [/^Черновите от миналия път не се прочетоха\./.test(await w.js(text("[data-damaged]"))), await w.js(tabs)], [true, []]);
    await w.picture("38-drafts-not-read");
    await w.open("без промяна.md");
    await w.typeAtEnd("НОВО");
    await w.until(`document.querySelector("[data-undrafted]") || ${drafted}`);
    check("a new text does not go over the draft that nobody saw, and it is said", [readFileSync(older).equals(old), await w.js(text("[data-undrafted]")), await w.saying()], [
      true,
      olderKept,
      "● Не е записано",
    ]);
    await w.picture("39-draft-older");
    await w.open("върнат.md");
    await w.typeAtEnd("НОВО");
    await w.until(drafted);
    check("a file without an older one has its draft as always", [kept().length, await w.js(`!!document.querySelector("[data-undrafted]")`)], [lay.length + 3, false]);
    await kill(w);
    unlinkSync(bad); // `rmSync` of Node 24 leaves a path with Cyrillic where it is, without a word
    rmdirSync(join(taken, "пълна"));
    rmdirSync(taken);
    w = await again();
    await w.until(`${tabs}.includes("без промяна.md")`);
    await w.click(`[data-doc="без промяна.md"] .pick`);
    check("the older one comes back when they can be read again", await lines(w), "на диска\nСТАРА ЧЕРНОВА");

    // Only that one is held by another program, and lets go before anything is typed.
    await kill(w);
    await other.tell("hold", older, old.toString("utf8"));
    w = await again();
    await w.until(`document.querySelector("[data-damaged]")`);
    check("one that cannot be read now is said", [/^Една чернова не се прочете сега\./.test(await w.js(text("[data-damaged]"))), (await w.js(tabs)).includes("без промяна.md")], [true, false]);
    await other.tell("free", older);
    await w.open("без промяна.md");
    await w.typeAtEnd("НОВО");
    await w.until(`document.querySelector("[data-undrafted]") || ${drafted}`);
    check("and a new text does not go over it either", [readFileSync(older).equals(old), await w.js(text("[data-undrafted]"))], [true, olderKept]);
    w.cross();
    await w.until(`document.querySelector("[data-leave=drop]")`);
    check("the question at closing says that the new text would be lost", (await w.js(text("dialog"))).includes("Няма чернова и ще се загуби: „без промяна.md“."));
    await w.click("[data-leave=stay]");
    other.end();
    w.child.kill();
  },

  async letters() {
    const root = join(place, "Букви");
    mkdirSync(root);
    const words = "думи, трета точка";
    const path = "C:\\проект\\жълт щит";
    writeFileSync(join(root, "проба.md"), `# Заглавие: ${words}\n\nТекст: ${words}, ${path}\n\n*Наклонен: ${words}*\n\n\`${path}\`\n\n\`\`\`\ncd ${path}\n\`\`\`\n`);
    writeFileSync(join(root, "умение.txt"), `/${words}\n${path}\n`);
    const w = await start(root, join(place, "данни букви"));
    const c = colours(w, check);
    check("the page is marked as Bulgarian", await w.js("document.documentElement.lang"), "bg");
    await w.click("#choose");
    await w.open("проба.md");
    // The colours of the parts come a little after the text, and two pictures of one place are compared.
    await w.until(`[1,5,7].every(n=>document.querySelector(".text .cm-line:nth-child("+n+") span"))`);
    // The cursor stands in the first line and blinks.
    await w.js(`document.activeElement.blur()`);
    for (const [n, what] of [[1, "a heading"], [3, "a line"], [5, "a line that leans"], [7, "code"]]) await c.letters(`the editor, ${what}`, `.text .cm-line:nth-child(${n})`);
    await w.picture("letters-editor");
    await w.click("[data-do=preview]");
    await w.until(`document.querySelector(".preview pre, pre code")`);
    await c.letters("the preview, code in a line", "p > code");
    await c.letters("the preview, a block of code", "pre code");
    await w.click("[data-do=preview]");
    const send = async () => {
      await w.click(".text .cm-content");
      await w.key("KeyA", "а", 65, 2);
      await w.key("KeyE", "Е", 69, 10);
      await w.until(`document.querySelector("dialog #excerpt, dialog [data-is=text]")`);
      await w.js(`document.activeElement.blur()`);
    };
    await send();
    await c.letters("the box of an excerpt", "#excerpt");
    await w.key("Escape", "Escape", 27);
    await w.open("умение.txt");
    await send();
    await c.letters("the box with something marked", "dialog [data-is=text]");
    await w.close();
  },

  async look() {
    const root = join(place, "Облик");
    const data = join(place, "данни облик");
    mkdirSync(join(root, "Статии"), { recursive: true });
    const whole = [
      "# Водородът ѝ отива: „Ю“ № 5 — €", "",
      "Обикновен текст с **удебелено**, *наклонено*, `код` и [връзка](https://example.com).", "",
      "> Цитат от статията.", "",
      "## Какво следва", "",
      "- първа точка", "- втора точка", "",
      "Водородът е най-лекият химичен елемент. Водородът гори без въглероден диоксид.", "",
    ].join("\n");
    writeFileSync(join(root, "Статии/водород.md"), whole);
    writeFileSync(join(root, "бележки.md"), "# Бележки\n");
    writeFileSync(join(root, "спор.md"), "едно\n");
    const again = async () => {
      const w = await start(root, data);
      return [w, colours(w, check)];
    };
    let [w, c] = await again();
    await c.early("the first start");
    check("it starts as Modern, and as Windows is", await c.chosen(), ["modern", "system", "none"]);
    await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
    await w.click("#choose");
    await w.open("бележки.md");
    await w.pick("Статии");
    await w.open("Статии/водород.md");
    await w.typeAtEnd("Незаписан ред: ѝ");

    const line = (n, span) => `.text .cm-line:nth-child(${n})${span ? ` span:nth-of-type(${span})` : ""}`;
    const WINDOW = [
      [".editor", "backgroundColor", "editor"],
      [".top", "backgroundColor", "tab"],
      [".top", "borderBottomColor", "bar-line"],
      [".tab.front", "backgroundColor", "tab-front"],
      ["[data-do=preview]", "color", "soft"],
      ["[data-do=rename]", "color", "soft"],
      ["footer", "backgroundColor", "status"],
      ["footer", "color", "on-status"],
      ["footer", "borderTopColor", "status-line"],
      [".tree", "backgroundColor", "side"],
      [".tree", "color", "on-side"],
      [".tools", "borderBottomColor", "side-line"],
      [".row.chosen", "backgroundColor", "chosen"],
      [".row.chosen", "color", "on-chosen"],
    ];
    const EDITOR = [
      [".cm-editor", "backgroundColor", "editor"],
      [".cm-editor", "color", "on-editor"],
      [".cm-gutters", "backgroundColor", "editor"],
      [".cm-gutters", "color", "editor-number"],
      [".cm-activeLine", "backgroundColor", "editor-line-here"],
      [".cm-gutterElement.cm-activeLineGutter", "color", "editor-number-here"],
      [".cm-cursor", "borderLeftColor", "editor-caret"],
      [line(1, 1), "color", "md-mark"],
      [line(1, 2), "color", "md-heading"],
      [line(3, 2), "color", "md-strong"],
      [line(3, 5), "color", "md-emphasis"],
      [line(3, 8), "color", "md-code"],
      [line(3, 11), "color", "md-link"],
      [line(3, 14), "color", "on-editor"],
      [line(5, 1), "color", "md-mark"],
      [line(5, 2), "color", "md-quote"],
    ];
    const state = async () => [await w.shown(), await w.saying(), await w.js(tabs), await w.front(), readFileSync(join(root, "Статии/водород.md"), "utf8")];
    const before = await state();
    check("nothing is wider than the window", await w.js(`[document.documentElement.scrollWidth<=innerWidth,document.querySelector("#sample").getBoundingClientRect().x>=0]`), [true, true]);
    check("there is text that is not saved", [before[0].includes("Незаписан ред: ѝ"), before[1], before[4] === whole], [true, "● Не е записано", true]);
    for (const [look, theme] of THEMES) {
      await c.choose(look, theme);
      await c.have("the window", look, theme, WINDOW);
      await c.have("the editor", look, theme, EDITOR);
      check(`${look}, ${theme}: the text that is not saved, the tabs and the disk are as they were`, await state(), before);
      if (pictures) {
        const { data } = await w.send("Page.captureScreenshot");
        writeFileSync(join(pictures, `editor-${look}-${theme}.png`), Buffer.from(data, "base64"));
      }
    }

    // What is open only for a moment, each in all four.
    const each = async (what, list) => {
      for (const [look, theme] of THEMES) {
        await c.choose(look, theme);
        await c.have(what, look, theme, list);
      }
    };
    await w.click(line(12));
    await w.key("Home", "Home", 36);
    await w.key("ArrowRight", "ArrowRight", 39, 10);
    await each("a marked word, and the same one elsewhere", [
      [".cm-editor.cm-focused .cm-selectionBackground", "backgroundColor", "editor-marked"],
    ]);
    await w.key("ArrowRight", "ArrowRight", 39);
    await w.key("KeyF", "ф", 70, 2);
    await w.type("Водородът");
    // The text came without keys: the first Enter only takes it, the second goes to a place.
    await w.key("Enter", "Enter", 13);
    await w.key("Enter", "Enter", 13);
    await each("the search in the text", [
      [".cm-panels", "backgroundColor", "float"],
      [".cm-textfield", "backgroundColor", "field"],
      [".cm-textfield", "color", "on-field"],
      [".cm-textfield", "borderTopColor", "field-line"],
      [".cm-search [data-control=quiet]", "color", "text"],
      [".cm-search [data-do=close]", "color", "soft"],
      [".cm-searchMatch-selected", "backgroundColor", "editor-found"],
      [".cm-searchMatch:not(.cm-searchMatch-selected)", "backgroundColor", "editor-found-other"],
    ]);
    // Boxes to tick that are drawn by the browser were white on white.
    check("the words of the search begin with a capital", await w.js(`[...document.querySelectorAll(".cm-search :is(button:not([data-do=close]),label)")].map(e=>e.innerText.trim()).filter(t=>!/^[А-Я]/.test(t))`), []);
    for (const [look, theme] of THEMES) {
      await c.choose(look, theme);
      const seen = await w.js(`(()=>{
        const rgb=c=>c.match(/[\\d.]+/g).map(Number), light=c=>{const [r,g,b]=rgb(c).map(x=>x/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
        const ground=getComputedStyle(document.querySelector(".cm-panels")).backgroundColor;
        return [...document.querySelectorAll(".cm-search input[type=checkbox]")].map(e=>{const s=getComputedStyle(e),[a,b]=[light(s.borderTopColor),light(ground)];
          return s.borderTopWidth!=="0px"&&e.offsetWidth>=13?(Math.max(a,b)+.05)/(Math.min(a,b)+.05):0})})()`);
      check(`${look}, ${theme}: the three boxes are seen, 3 to 1 or more`, [seen.length, seen.every((n) => n >= 3) || seen], [3, true]);
      await w.picture(`search-${look}-${theme}`);
    }
    await w.click(".cm-search input[name=case]");
    check("a box that is ticked is another", await w.js(`(()=>{const [a,b]=["case","word"].map(n=>getComputedStyle(document.querySelector(".cm-search input[name="+n+"]")));return [document.querySelector(".cm-search input[name=case]").checked,a.backgroundColor!==b.backgroundColor||a.backgroundImage!==b.backgroundImage]})()`), [true, true]);
    await w.click(".cm-search input[name=case]");
    await w.key("Escape", "Escape", 27);
    await w.js(`document.querySelector(".list").focus()`);
    await each("the tree with the keyboard in it", [[".row.chosen", "backgroundColor", "chosen-focus"], [".row.chosen", "color", "on-chosen-focus"]]);
    await w.key("KeyP", "з", 80, 2);
    await w.type("бел");
    await w.until(`document.querySelector("dialog li")`);
    await each("the quick opening", [
      ["dialog", "backgroundColor", "float"],
      ["dialog", "borderTopColor", "float-line"],
      ["dialog input", "backgroundColor", "field"],
      ["dialog input::placeholder", "color", "field-hint"],
      ["dialog li[aria-selected=true]", "backgroundColor", "chosen-focus"],
      ["dialog li[aria-selected=true]", "color", "on-chosen-focus"],
      ["dialog::backdrop", "backgroundColor", "shadow"],
    ]);
    await w.key("Escape", "Escape", 27);
    await w.key("KeyF", "Ф", 70, 10);
    await w.until(`document.querySelector("[data-inside]")`);
    await w.type("водород");
    await w.key("Enter", "Enter", 13);
    await w.until(`document.querySelector("[data-hit] mark, .inside mark")`);
    await each("the search inside files", [
      [".inside", "backgroundColor", "side"],
      ["[data-inside]", "backgroundColor", "field"],
      [".inside mark", "backgroundColor", "editor-found-other"],
      [".inside .line", "color", "on-side"],
    ]);
    await w.key("Escape", "Escape", 27);
    await w.click(".tab.front .close");
    await each("the question before closing", [
      ["dialog", "backgroundColor", "float"],
      ["[data-answer=stay]", "color", "text"],
    ]);
    await w.click("[data-answer=stay]");
    await w.key("KeyV", "В", 86, 10);
    await w.until(`document.querySelector("section .page h1")`);
    await each("the preview", [["section .page code", "backgroundColor", "page"], ["section .page [data-link]", "color", "accent"]]);
    await w.key("KeyV", "В", 86, 10);
    await w.open("спор.md");
    await w.typeAtEnd("МОЕТО");
    writeFileSync(join(root, "спор.md"), "ДРУГА ПРОГРАМА\n");
    await w.save();
    await w.until(`document.querySelectorAll(".cm-mergeView .cm-content").length===2`);
    await each("two texts side by side", [
      [".cm-mergeView .cm-editor", "backgroundColor", "editor"],
      [".cm-mergeView .cm-editor", "color", "on-editor"],
      ["[data-way=mine]", "color", "text"],
    ]);
    await w.click("[data-way=disk]");
    await w.until(`!document.querySelector(".conflict")`);
    await w.open("Статии/водород.md");
    check("after all this the text that is not saved is still there", (await state()).toSpliced(2, 1), before.toSpliced(2, 1));

    await c.choose("modern", "system");
    for (const mode of ["dark", "light"]) {
      await c.windows(mode);
      await c.have("Windows changes by itself", "modern", mode, [...WINDOW.slice(0, 2), ...EDITOR]);
    }
    await c.windows();
    await c.choose("2026", "dark");
    await w.save();
    check("it is saved then, whole", readFileSync(join(root, "Статии/водород.md"), "utf8"), `${whole}Незаписан ред: ѝ`);
    await w.close();

    [w, c] = await again();
    await c.early("the next start");
    check("the choice is kept", await c.chosen(), ["2026", "dark", "dark"]);
    await w.js(`localStorage.setItem("desk-trial-look",JSON.stringify({look:"today",theme:"light"}))`);
    await w.close();

    [w, c] = await again();
    await w.click("#choose");
    await w.pick("Статии");
    await w.open("Статии/водород.md");
    check("with no colours file no new name is there", await w.js(`["button","float","editor","md-heading"].map(n=>getComputedStyle(document.documentElement).getPropertyValue("--"+n))`), ["", "", "", ""]);
    const of = (selector, property) => w.js(`getComputedStyle(document.querySelector(${JSON.stringify(selector)})).${property}`);
    check("and the editor is as before", [await of(".cm-editor", "backgroundColor"), await of(".cm-editor", "color"), await of(line(1, 2), "color"), await of(line(3, 2), "color"), await of(line(3, 8), "color"), await of(".cm-gutters", "color"), await of(".top", "backgroundColor"), await of(".tree", "backgroundColor")],
      ["rgb(255, 255, 255)", "rgb(27, 31, 36)", "rgb(11, 107, 85)", "rgb(27, 31, 36)", "rgb(89, 98, 110)", "rgb(89, 98, 110)", "rgb(244, 245, 247)", "rgb(255, 255, 255)"]);
    await w.picture("editor-no-colours");
    await w.close();
  },
};

/** The time in the page from a click until a frame with the result is drawn. */
const timed = (clicked, ready) => `(async()=>{
  const t=performance.now(); document.querySelector(${JSON.stringify(clicked)}).click();
  while(!(${ready})) await new Promise(r=>requestAnimationFrame(r));
  await new Promise(r=>requestAnimationFrame(()=>setTimeout(r)));
  return performance.now()-t})()`;

const say = (what, ms) => {
  const s = [...ms].sort((a, b) => a - b).map((x) => Math.round(x));
  console.log(`     ${what}: median ${s[1]} ms, peak ${s[2]} ms (${ms.map((x) => Math.round(x)).join(", ")})`);
};

/** What a window and all its processes use: how many, seconds of processor time, MB in RAM, MB committed. */
function used(pid) {
  // Windows gives the number of an ended process to a new one: what is older than its parent is
  // the child of somebody else.
  const query = `$all=Get-CimInstance Win32_Process|?{$_.CreationDate}; $found=@($all|?{$_.ProcessId -eq ${pid}}); for($i=0;$i -lt $found.Count;$i++){$one=$found[$i]; $found+=@($all|?{$_.ParentProcessId -eq $one.ProcessId -and $_.CreationDate -ge $one.CreationDate -and $found.ProcessId -notcontains $_.ProcessId})}; $ids=@($found.ProcessId); $s=0;$p=0;$c=0; Get-Process -Id $ids -EA SilentlyContinue|%{$p+=$_.PrivateMemorySize64;$c+=$_.TotalProcessorTime.TotalMilliseconds}; Get-CimInstance Win32_PerfRawData_PerfProc_Process|?{$ids -contains $_.IDProcess}|%{$s+=$_.WorkingSetPrivate}; "$($ids.Count) $([math]::Round($c)) $([math]::Round($s/1MB)) $([math]::Round($p/1MB))"`;
  const seen = execFileSync("powershell", ["-NoProfile", "-Command", query], { encoding: "utf8" });
  const [processes, busy, ram, committed] = seen.trim().split(" ").map(Number);
  return { processes, busy, ram, committed };
}

const measures = {
  async opening() {
    const root = join(place, "Мерене");
    const [first, open] = [[], []];
    for (let i = 0; i < 3; i++) {
      const w = await start(root, join(place, `данни м${i}`));
      first.push(await w.js(timed("#choose", `document.querySelectorAll(".row[data-path]").length>10`)));
      await w.until(`document.querySelector(".all").offsetHeight>=10000*26`);
      const name = `000 Статия ${i}.md`;
      open.push(await w.js(timed(`[data-path="${name}"]`, `document.querySelector(".text .cm-content")?.innerText.includes("Начало ${i}")`)));
      await w.close();
    }
    say("from choosing a folder with 10,000 files to its first rows", first);
    say("to open a file of 100 KB", open);
  },

  /** The first show of a tree with 1,000 files, and the switch between two open files. With
   * `DESK_FILES_TRIAL_PROGRAM` another build is measured the same way. */
  async first() {
    const root = join(place, "Хиляда");
    mkdirSync(root);
    for (let i = 0; i < 1000; i++) writeFileSync(join(root, `Файл ${String(i).padStart(4, "0")}.md`), `# Файл ${i}\n\n${"Водородът е най-лекият елемент.\n\n".repeat(60)}`);
    const [tree, turns] = [[], []];
    for (let i = 0; i < 3; i++) {
      const w = await start(root, join(place, `данни х${i}`));
      await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
      await sleep(1500);
      tree.push(await w.js(timed("#choose", `document.querySelectorAll(".row[data-path]").length>10 && document.querySelector(".all").offsetHeight>=1000*26`)));
      const pair = ["Файл 0001.md", "Файл 0002.md"];
      for (const name of pair) await w.open(name);
      await sleep(500);
      for (let n = 0; n < 20; n++) {
        const to = n % 2;
        turns.push(await w.js(timed(`.tab[data-doc="${pair[to]}"] .pick`, `document.querySelector(".tab.front").dataset.doc==="${pair[to]}" && document.querySelector(".text .cm-content").innerText.includes("Файл ${to + 1}\\n")`)));
        await sleep(100);
      }
      await w.close();
    }
    say("the first show of a tree with 1,000 files", tree);
    const all = [...turns].sort((a, b) => a - b);
    console.log(`     from one open file to another: median ${all[30].toFixed(1)} ms, peak ${all[59].toFixed(1)} ms, 60 times in three windows`);
  },

  /** A text of 5 MB from the press on its row to the frame that shows it. */
  async large() {
    const root = join(place, "Голям текст");
    mkdirSync(root);
    const line = "Водородът е най-лекият химичен елемент и носител на енергия.\n";
    for (let i = 0; i < 3; i++) writeFileSync(join(root, `голям ${i}.md`), `# Начало ${i}\n\n${line.repeat(Math.floor(4_990_000 / Buffer.byteLength(line)))}`);
    const open = [];
    for (let i = 0; i < 3; i++) {
      const w = await start(root, join(place, `данни г${i}`));
      await w.click("#choose");
      await w.until(`${rows}.length>2`);
      await sleep(1000);
      open.push(await w.js(timed(`[data-path="голям ${i}.md"]`, `document.querySelector(".text .cm-content")?.innerText.includes("Начало ${i}")`)));
      if (!i) console.log(`     ${await w.saying()}`);
      await w.close();
    }
    say(`to open a text of ${(readFileSync(join(root, "голям 0.md")).length / 1e6).toFixed(1)} MB`, open);
  },

  /** Into the stand-in, on the same drive. What Windows itself needs is not measured. */
  async deleting() {
    const root = join(place, "Голямо изтриване");
    const [asked, gone] = [[], []];
    for (let i = 0; i < 5; i++) {
      mkdirSync(join(root, `Папка ${i}`), { recursive: true });
      for (let n = 0; n < 10_000; n++) writeFileSync(join(root, `Папка ${i}/Файл ${n}.md`), "");
    }
    const w = await start(root, join(place, "данни голямо"));
    await w.click("#choose");
    await w.until(`${rows}.length>4`);
    for (let i = 0; i < 5; i++) {
      await w.js(`(()=>{document.querySelector('[data-path="Папка ${i}"]').click();document.querySelector('[data-path="Папка ${i}"]').click();document.querySelector(".list").focus()})()`);
      const wait = (what) => `while(!(${what})) await new Promise(r=>requestAnimationFrame(()=>setTimeout(r)))`;
      const [a, b] = await w.js(`(async()=>{let t=performance.now();
        document.querySelector(".list").dispatchEvent(new KeyboardEvent("keydown",{key:"Delete",code:"Delete",bubbles:true}));
        ${wait(`document.querySelector("[data-bin=yes]:not(:disabled)")`)};
        const a=performance.now()-t; t=performance.now(); document.querySelector("[data-bin=yes]").click();
        ${wait(`!document.querySelector("dialog[data-delete]") && !document.querySelector('[data-path="Папка ${i}"]')`)};
        return [a,performance.now()-t]})()`);
      asked.push(a);
      gone.push(b);
      if (existsSync(join(root, `Папка ${i}`))) throw new Error("it did not go");
    }
    say("a folder with 10,000 files: from the key to the question with its number", asked);
    say("from the press until it is gone from the tree", gone);
    await w.close();
  },

  /** One line changed in a text of 5 MB, from the press on "Виж промяната" to the screen; and what
   * the window uses at rest while the line above the text is shown. */
  async comparing() {
    const root = join(place, "Голямо сравнение");
    mkdirSync(root);
    const line = "Водородът е най-лекият химичен елемент и носител на енергия.\n";
    const lines = Array(Math.floor(4_990_000 / Buffer.byteLength(line))).fill(line);
    const { tell, end } = another();
    const open = [];
    for (let i = 0; i < 3; i++) {
      const file = join(root, `голям ${i}.md`);
      writeFileSync(file, lines.join(""));
      const w = await start(root, join(place, `данни с${i}`));
      await w.click("#choose");
      await w.open(`голям ${i}.md`);
      const before = used(w.pid);
      await tell("write", file, lines.with(lines.length >> 1, "Един променен ред.\n").join(""));
      await w.until(`document.querySelector("[data-do=compare]")`);
      await sleep(1000);
      const line = used(w.pid);
      open.push(await w.js(timed("[data-do=compare]", `document.querySelector(".cm-merge-b .cm-content")?.innerText.includes("Един променен ред.")`)));
      await sleep(1000);
      const shown = used(w.pid);
      console.log(`     5 MB open: ${before.committed} MB committed; with the text from before: ${line.committed}; with the comparison: ${shown.committed}`);
      await w.close();
    }
    say("a comparison of 5 MB with one changed line", open);
    writeFileSync(join(root, "малък.md"), "едно\nдве\n");
    const rest = [];
    const w = await start(root, join(place, "данни покой"));
    await w.click("#choose");
    await w.open("малък.md");
    for (const shown of [false, true]) {
      if (shown) {
        await tell("write", join(root, "малък.md"), "едно\nДВЕ\n");
        await w.until(`document.querySelector("[data-changed]")`);
      }
      await w.js(`document.activeElement.blur()`);
      await sleep(3000);
      for (let i = 0; i < 5; i++) {
        const [before, t] = [used(w.pid), Date.now()];
        await sleep(10_000);
        rest.push([shown, (used(w.pid).busy - before.busy) / ((Date.now() - t) / 1000)]);
      }
    }
    for (const shown of [false, true]) {
      const all = rest.filter(([s]) => s === shown).map(([, ms]) => ms).sort((a, b) => a - b);
      console.log(`     at rest, ${shown ? "with the line" : "without it"}: median ${all[2].toFixed(1)}, peak ${all[4].toFixed(1)} ms of one processor in a second`);
    }
    end();
    await w.close();
  },

  /** A picture of 5 MB and a page of 1 MB from the press to the screen, and what ten pictures leave. */
  async showing() {
    const root = join(place, "Показване");
    mkdirSync(root);
    // Noise does not get smaller in a PNG: 1,450 by 1,150 points are about 5 MB.
    execFileSync("py", ["-c", "import os,sys\nfrom PIL import Image\nfor i in range(14): Image.frombytes('RGB',(1450,1150),os.urandom(1450*1150*3)).save(os.path.join(sys.argv[1],f'{i}.png'))", root]);
    const row = "<p>Водородът е най-лекият химичен елемент и носител на енергия.</p>\n";
    for (let i = 0; i < 3; i++) writeFileSync(join(root, `с${i}.html`), `<!doctype html><meta charset="utf-8"><h1>Страница ${i}</h1>\n${row.repeat(Math.round(1024 * 1024 / Buffer.byteLength(row)))}`);
    const mb = (name) => (readFileSync(join(root, name)).length / 1024 / 1024).toFixed(1);
    const w = await start(root, join(place, "данни 18"));
    await w.click("#choose");
    await w.until(`${rows}.length>16`);
    const image = `document.querySelector("section .place img")`;
    const show = (i) => w.js(timed(`[data-path="${i}.png"]`, `${image}?.alt==="${i}.png" && ${image}.complete`));
    const first = [];
    for (const i of [10, 11, 12]) first.push(await show(i));
    say(`a picture of ${mb("10.png")} MB, from the press on its row to the screen`, first);
    const shut = async () => {
      while ((await w.js(tabs)).length) await w.click(".tab.front .close");
      await sleep(4000);
    };
    const pages = [];
    for (let i = 0; i < 3; i++) {
      await w.open(`с${i}.html`);
      pages.push(await w.js(timed("[data-do=preview]", `document.querySelector("iframe")?.contentDocument?.querySelector("h1")?.innerText==="Страница ${i}"`)));
      await w.click("[data-do=preview]");
    }
    say(`a page of ${mb("с0.html")} MB, from the press on „Преглед“ to the screen`, pages);
    await shut();
    for (let n = 1; n <= 3; n++) {
      const before = used(w.pid);
      for (let i = 0; i < 10; i++) await show(i);
      await sleep(1000);
      const open = used(w.pid);
      await shut();
      const after = used(w.pid);
      console.log(`     ten pictures, time ${n}: ${before.ram} MB in RAM before, ${open.ram} with ten tabs open, ${after.ram} after closing them; committed ${before.committed}, ${open.committed}, ${after.committed} MB`);
    }
    await w.close();
  },

  /** How long a draft takes to write, and whether typing waits for it. */
  /** „Изпрати откъса“ with 250 KB marked: from the press to the window that shows the text. */
  async offering() {
    const root = join(place, "Откъси");
    mkdirSync(root);
    const line = "Водородът е най-лекият химичен елемент и носител на енергия.\n";
    const filled = (one) => one.repeat(Math.ceil(250_000 / Buffer.byteLength(one)));
    const texts = {
      "nothing to mark": filled(line),
      "40 places": filled(line.repeat(56) + "Виж @docs/план.md и\n/review\n"),
      "a place in every line": filled("Виж @docs/план.md и /review сега, водородът е лек.\n"),
    };
    const names = Object.keys(texts);
    names.forEach((name, i) => writeFileSync(join(root, `${i}.md`), texts[name]));
    const w = await start(root, join(place, "данни 14"));
    await w.click("#choose");
    for (const [i, name] of names.entries()) {
      await w.open(`${i}.md`);
      const all = [];
      for (let n = 0; n < 9; n++) {
        await w.click(".text .cm-content");
        await w.key("KeyA", "а", 65, 2);
        all.push(
          await w.js(`(async()=>{const t=performance.now(); document.querySelector("[data-do=send]").click();
            while(!document.querySelector("dialog")) await new Promise(r=>setTimeout(r));
            await new Promise(r=>requestAnimationFrame(()=>setTimeout(r))); return performance.now()-t})()`),
        );
        await w.click("[data-do=cancel]");
      }
      // And a letter in its field, from the key to the frame that shows it.
      await w.js(`document.querySelector("[data-do=send]").click()`);
      await w.until(`document.querySelector("dialog")`);
      await w.js(`document.querySelector("[data-do=edit]")?.click()`);
      await w.until(`document.querySelector("#excerpt")`);
      const letters = await w.js(`(async()=>{const f=document.querySelector("#excerpt"), out=[]; f.focus(); f.setSelectionRange(0,0);
        for(let n=0;n<20;n++){const t=performance.now(); document.execCommand("insertText",false,"а");
          await new Promise(r=>requestAnimationFrame(()=>setTimeout(r))); out.push(performance.now()-t); await new Promise(r=>setTimeout(r,60));}
        return out.sort((a,b)=>a-b)})()`);
      await w.click("[data-do=cancel]");
      console.log(`     a letter in its field, ${name}: median ${Math.round(letters[10])} ms, peak ${Math.round(letters[19])} ms, 20 letters`);
      all.sort((a, b) => a - b);
      console.log(`     „Изпрати откъса“ with ${Math.round(Buffer.byteLength(texts[name]) / 1000)} KB, ${name}: median ${Math.round(all[4])} ms, peak ${Math.round(all[8])} ms, ${all.length} times`);
    }
    await w.close();
  },
  async writing() {
    const root = join(place, "Мерене чернови");
    mkdirSync(root);
    // In paragraphs, as a text is: one paragraph of 5 MB is slow to type in by itself.
    const row = `${"Водородът е най-лекият химичен елемент и носител на енергия. ".repeat(5)}\n\n`;
    const sizes = [["100 KB", 100 * 1024], ["5 MB", 5 * 1024 * 1024 - 4096]];
    for (const [name, bytes] of sizes) writeFileSync(join(root, `${name}.md`), row.repeat(Math.floor(bytes / Buffer.byteLength(row))));
    const w = await start(root, join(place, "данни м чернови"));
    await w.click("#choose");
    // The calls to the Rust side, as the page sees them: from the request to the answer.
    await w.js(`performance.setResourceTimingBufferSize(100000)`);
    const calls = () => w.js(`performance.getEntriesByType("resource").filter(e=>decodeURIComponent(e.name).endsWith("|write_draft")).map(e=>[e.startTime,e.duration])`);
    /** A letter every 60 ms, each from its key to the frame that shows it. */
    const typing = (seconds) =>
      w.js(`(async()=>{const c=document.querySelector(".text .cm-content"),out=[];
        for(const end=performance.now()+${seconds * 1000};performance.now()<end;){
          const t=performance.now(); document.execCommand("insertText",false,"а");
          await new Promise(r=>requestAnimationFrame(()=>setTimeout(r))); out.push([t,performance.now()-t]);
          await new Promise(r=>setTimeout(r,60));}
        return out})()`);
    for (const [name] of sizes) {
      await w.open(`${name}.md`);
      await w.click(".text .cm-content");
      await w.key("End", "End", 35, 2);
      const before = (await calls()).length;
      for (let i = 0; i < 3; i++) {
        await w.type("х");
        for (let n = 0; n < 200 && (await calls()).length < before + i + 1; n++) await sleep(50);
        await sleep(700);
      }
      say(`to write a draft of ${name}`, (await calls()).slice(before).map(([, ms]) => ms));
      // Without a pause for 25 seconds: a draft is written every 10.
      const written = (await calls()).length;
      const letters = await typing(25);
      const during = (await calls()).slice(written);
      const near = letters.filter(([t, ms]) => during.some(([from, took]) => t < from + took && t + ms > from - 200));
      const sorted = (list) => list.map(([, ms]) => ms).sort((a, b) => a - b);
      const [every, those] = [sorted(letters), sorted(near)];
      const middle = (l) => Math.round(l[Math.floor(l.length / 2)]);
      console.log(`     ${name}, ${letters.length} letters without a pause: from a key to its frame median ${middle(every)} ms, peak ${Math.round(every.at(-1))} ms; around the ${during.length} drafts written meanwhile: ${those.length} letters, median ${middle(those)} ms, peak ${Math.round(those.at(-1))} ms`);
      check(`${name}: drafts are written also while the typing does not stop`, during.length >= 2);
      await w.key("KeyS", "с", 83, 2);
      await sleep(500);
    }
    await w.close();
  },

  /** From the end of a write in another program to a frame that shows it. */
  async changes() {
    const other = another();
    for (const [what, root] of [["a folder with few files", join(place, "Чисто дърво")], ["a folder with 10,000 files", join(place, "Мерене")]]) {
      const w = await start(root, join(place, `данни п ${what.length}`));
      await w.click("#choose");
      await w.until(`${rows}.length>5`);
      await sleep(1500);
      const seen = async (ready, ...change) => {
        const shown = w.js(`(async()=>{while(!(${ready})) await new Promise(r=>requestAnimationFrame(r)); await new Promise(r=>requestAnimationFrame(()=>setTimeout(r))); return Date.now()})()`);
        const { done } = await other.tell(...change);
        return (await shown) - done;
      };
      const [tree, tab] = [[], []];
      for (let i = 0; i < 3; i++) {
        await sleep(1000 + i * 170); // at another moment between two looks
        // Before all others: folders come first, so a new folder is always on the screen.
        tree.push(await seen(`document.querySelector('[data-path="000 Нова ${i}"]')`, "folder", join(root, `000 Нова ${i}`)));
      }
      say(`from a change on disk to its row, ${what}`, tree);
      if (root.endsWith("Мерене")) {
        await w.pick("000 Статия 0.md");
        await w.until(`${text(".text .cm-content")}.includes("Начало 0")`);
        for (let i = 0; i < 3; i++) {
          await sleep(1000 + i * 170);
          tab.push(await seen(`${text(".text .cm-content")}.includes("ПРОМЯНА ${i}")`, "write", join(root, "000 Статия 0.md"), `# ПРОМЯНА ${i}\n\n${"Водородът е най-лекият елемент.\n".repeat(1700)}`));
        }
        say("from a change on disk to the text of an open file of 100 KB", tab);
      }
      await w.close();
    }
    other.end();
  },

  async searching() {
    const w = await start(join(place, "Чисто дърво"), join(place, "данни т"));
    await w.click("#choose");
    await w.until(`${rows}.length>5`);
    await w.key("KeyF", "Ф", 70, 10);
    const [first, all] = [[], []];
    for (let i = 0; i < 4; i++) {
      await w.js(`(()=>{const e=document.querySelector("[data-inside]"); e.value="## воДОрод 1"; e.dispatchEvent(new Event("input",{bubbles:true}))})()`);
      // The page keeps the times, and is asked from outside: once in some twenty runs this was silent for ten minutes, and nobody knew who waited.
      await w.js(`(()=>{
        const mine=window.timed={frames:0}, t=performance.now();
        const look=()=>{
          mine.frames++;
          if(!mine.first&&document.querySelector("[data-hit]")) mine.first=performance.now()-t;
          if(mine.first&&!document.querySelector("[data-do=stop]")) mine.end=performance.now()-t;
          else if(window.timed===mine) requestAnimationFrame(()=>setTimeout(look));
        };
        document.querySelector(".inside form").requestSubmit(); requestAnimationFrame(()=>setTimeout(look))})()`);
      const state = () => w.js(`({...timed,lines:document.querySelectorAll("[data-hit]").length,runs:!!document.querySelector("[data-do=stop]"),says:document.querySelector(".inside [role=status]")?.innerText})`);
      let now;
      for (const from = Date.now(); !(now = await state()).end && Date.now() - from < 120_000; ) await sleep(50);
      if (!now.end) {
        const busy = used(w.pid);
        await sleep(3000);
        throw new Error(`search ${i + 1} did not end in two minutes: ${JSON.stringify([now, busy])}, three seconds later ${JSON.stringify([await state(), used(w.pid)])}`);
      }
      const [a, b, lines] = [now.first, now.end, now.lines];
      if (!i) {
        console.log(`     search inside 10,000 files that nobody has read since they were written, once: first answers ${Math.round(a)} ms, the end ${Math.round(b)} ms, ${lines} lines`);
        console.log(`     ${await w.js(text(".inside [role=status]"))}`);
      } else {
        first.push(a);
        all.push(b);
      }
    }
    say("the same search again, to the first answers", first);
    say("the same search again, to the end", all);
    await w.close();
  },

  async idle() {
    const w = await start(join(place, "Чисто дърво"), join(place, "данни н1"));
    const empty = await start("", join(place, "данни н2"));
    await w.click("#choose");
    await w.until(`${rows}.length>5`);
    // The lowest first, so that there is little to scroll over to the next one.
    let opened = 0;
    const openAll = async (folder) => {
      const inside = readdirSync(join(place, "Чисто дърво", folder), { withFileTypes: true }).filter((e) => e.isDirectory());
      for (const { name } of inside.reverse()) {
        const path = folder ? `${folder}/${name}` : name;
        await w.pick(path);
        opened++;
        await openAll(path);
      }
    };
    await openAll("");
    await w.js(`document.activeElement.blur()`); // a blinking caret or a focus ring is not what is measured
    await w.js(`document.querySelector(".list").scrollTop=0`);
    await sleep(4000);
    const before = [used(w.pid), used(empty.pid)];
    const t = Date.now();
    await sleep(25_000);
    const after = [used(w.pid), used(empty.pid)];
    const seconds = (Date.now() - t) / 1000;
    [`${opened} open folders`, "no folder open"].forEach((what, i) => {
      const { processes, ram, committed } = after[i];
      console.log(`     nothing changes, one reading over ${Math.round(seconds)} s, ${what}: ${((after[i].busy - before[i].busy) / seconds).toFixed(1)} ms of one processor in a second, ${processes} processes, ${ram} MB in RAM, ${committed} MB committed`);
    });
    await w.close();
    await empty.close();
  },
};

try {
  if (pictures) mkdirSync(pictures, { recursive: true });
  const tree = join(place, "Дърво");
  const wanted = process.argv[3]?.split(",") ?? [...Object.keys(parts), ...Object.keys(measures)];
  // These make their own few files and do not wait for the large folders.
  const small = ["head", "forms", "first", "letters", "room", "menu", "outside", "give", "bin", "behind", "names", "look", "shown", "page", "breakout", "showing", "large", "deleting", "compare", "propose", "comparing"];
  if (wanted.some((n) => !small.includes(n))) {
    const build = (out) =>
      new Promise((done, no) => {
        const making = spawn("py", [join(panel, "../../bench/make_tree.py"), "build", "--out", out], { stdio: "ignore" });
        making.on("exit", (code) => (code ? no(new Error(`the tree was not made: ${code}`)) : done()));
      });
    const clean = ["changes", "searching", "idle"].some((n) => wanted.includes(n));
    await Promise.all([build(tree), clean && build(join(place, "Чисто дърво"))]);
    const many = join(place, "Мерене");
    mkdirSync(many);
    mkdirSync(join(place, "Навън"));
    symlinkSync(join(place, "Навън"), join(tree, "Навън"), "junction");
    for (let i = 0; i < 9995; i++) writeFileSync(join(many, `Файл ${String(i).padStart(5, "0")}.md`), "# Текст\n");
    mkdirSync(join(tree, "Много файлове"));
    for (let i = 0; i < 10000; i++) writeFileSync(join(tree, "Много файлове", `Файл ${String(i).padStart(5, "0")}.md`), "");
    const line = "Водородът е най-лекият химичен елемент и носител на енергия.\n";
    for (let n = 0; n < 5; n++) writeFileSync(join(many, `000 Статия ${n}.md`), `# Начало ${n}\n\n${line.repeat(Math.ceil(100_000 / Buffer.byteLength(line)))}`);
  }

  // Each part has its own window, data and folders, so they run side by side, six at a time.
  const next = wanted.filter((n) => parts[n]);
  const work = async () => {
    for (let n = next.shift(); n; n = next.shift()) {
      try {
        await parts[n]();
      } catch (e) {
        check(`the part "${n}" went to its end`, e.message, null);
      }
    }
  };
  await Promise.all(Array.from({ length: 6 }, work));
  // One after another, so that nothing else takes the processor from them.
  for (const n of wanted) await measures[n]?.();
} catch (e) {
  check("the trial went to its end", e.message, null);
} finally {
  for (const child of running) child.kill();
  // The processes of WebView2 let go of their files a little after the window is gone.
  for (let i = 0; i < 40 && existsSync(place); i++) {
    await sleep(500);
    try {
      rmSync(place, { recursive: true, force: true });
    } catch {}
  }
  if (!existsSync(place)) appendFileSync(folders, `${new Date().toISOString()} removed ${place}\n`);
  else check("the temporary folder is removed", place, null);
}
console.log(failed ? `${failed} failed, ${passed} passed` : `all ${passed} passed`);
process.exit(failed ? 1 : 0);
