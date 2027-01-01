// The keys of the terminal with a Bulgarian and with an English keyboard, in the built trial
// window: `npm run trial:keys`. The page gets each key as it comes with that layout. PowerShell
// starts with the layout that is on in Windows, which is only read: switch it to Bulgarian
// before the script, else its last part shows nothing about Bulgarian and says so. The
// clipboard is not touched. One step, the paste that the browser starts by itself, would make the
// browser read it; it is tried only with DESK_QUIET_SHOW=1.
import { join, resolve } from "node:path";
import { pasted } from "./pasted.mjs";
import { checks, tail, until } from "./wait.mjs";
import { leftOver, onScreen, open, shown } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const all = checks();
const { check, after } = all;
let unseen = "";

const [BULGARIAN, ENGLISH] = [1026, 1033];
/** What each key writes with the phonetic layout. */
const LETTERS = Object.fromEntries([..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"].map((latin, i) => [latin, "абцдефгхийклмнопярстужвьъз"[i]]));
let w;
const ctrl = (letter, layout, modifiers = 2) =>
  w.key(`Key${letter}`, layout === BULGARIAN ? LETTERS[letter] : letter.toLowerCase(), letter.charCodeAt(0), modifiers);
/** A letter or a digit with Alt: 1 is Alt, 8 is Shift. */
const alt = async (sign, layout, modifiers = 1) => {
  const digit = /\d/.test(sign);
  const own = digit || layout === ENGLISH ? sign.toLowerCase() : LETTERS[sign];
  const key = modifiers & 8 ? own.toUpperCase() : own;
  const k = { code: `${digit ? "Digit" : "Key"}${sign}`, key, windowsVirtualKeyCode: sign.charCodeAt(0), modifiers };
  await w.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...k });
  await w.send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
};
const enter = () => w.key("Enter", "Enter", 13);
const choose = (program) =>
  w.js(`(()=>{const s=document.querySelector("#program");s.value=${JSON.stringify(program)};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
const add = async (n, program) => {
  await choose(program);
  await w.click("#add");
  await w.line(n, "<ready>");
};
const focus = (n) => w.js(`${w.at(n, "textarea")}.focus()`);

/** The keys at the prompt of a PowerShell with the Bulgarian layout. */
async function shell() {
  w = await open(pictures);
  console.log(`     the folder of this run: ${w.place}`);
  await w.idle(1);
  // The name of the folder is another one each time.
  const screen = async () =>
    (await w.rows(1)).filter(Boolean).map((r) => r.replace(/^PS .*?work>/, "PS>").trimEnd());
  const same = (one, other) => JSON.stringify(one) === JSON.stringify(other);
  /** The screen becomes this, and a letter that is typed then stands where it should: what comes too
   * much comes before it. `last` is the last line with the letter. */
  const shows = async (what, expected, last = `${expected.at(-1)}${expected.at(-1) === "PS>" ? " " : ""}.`, letter = ".") => {
    const never = await until(what, screen, (now) => same(now, expected)).then(() => "", (why) => why.message);
    if (never) return check(what, never, expected);
    await w.type(letter);
    await check(what, screen, [...expected.slice(0, -1), last]);
  };
  const press = (letter) => ctrl(letter, BULGARIAN);
  /** Ctrl+C, and PowerShell has its prompt again: what is typed before it can lose its first letters. */
  const cancel = async () => {
    const lines = (await screen()).length;
    await press("C");
    await until("a new prompt after Ctrl+C", screen, (now) => now.length > lines && now.at(-1) === "PS>");
  };
  const clear = async () => {
    await cancel();
    await press("L");
    await until("an empty screen after Ctrl+L", screen, (now) => same(now, ["PS>"]));
  };
  await focus(1);
  // The prompt holds the path of TEMP: with a long one a line that is typed would go on two rows.
  await w.type("function prompt{'PS work> '}");
  await enter();
  await until("the short prompt", () => w.idle(1), (line) => line === "PS work>");
  await w.type(
    `$k=Add-Type -PassThru -Name K -Namespace T -MemberDefinition '[DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint t);'; 'layout {0:X4}' -f ($k::GetKeyboardLayout(0).ToInt64() -band 0xffff)`,
  );
  await enter();
  const layout = (await w.line(1, /^layout [0-9A-F]{4}$/)).slice(7);
  if (layout !== "0402") {
    unseen = `PowerShell started with the layout ${layout}, not with Bulgarian (0402): its part shows nothing about Bulgarian`;
    console.log(unseen);
  }
  await w.idle(1);
  await press("L");
  await shows("Ctrl+L clears the screen", ["PS>"]);
  const bulgarian = "Щъркел ѝ каза: „Ю“ № 5 €";
  await clear();
  await w.type(`'${bulgarian}'`);
  await enter();
  await w.line(1, bulgarian);
  await check("Bulgarian text comes whole", async () => (await screen()).includes(bulgarian));
  await w.idle(1);
  await clear();
  await w.type("'half a line");
  await press("C");
  await shows("Ctrl+C cancels half a line and writes no letter", ["PS> 'half a line^C", "PS>"]);
  await w.picture("8-ctrl-c-bulgarian");
  await clear();
  await w.type("ab");
  await press("Z");
  await shows("Ctrl+Z takes back the last letter", ["PS> a"]);
  await clear();
  await w.type("one");
  await press("A");
  await w.type("two");
  await shows("Ctrl+A marks the line, and what is typed takes its place", ["PS> two"]);
  await clear();
  await w.type("one two");
  await w.key("Home", "Home", 36);
  await alt("D", BULGARIAN);
  await shows("Alt+D takes away the next word", ["PS>  two"], "PS> . two");
  await clear();
  for (const letter of "DE") {
    await press(letter);
    await shows(`Ctrl+${letter}, which PowerShell has no use for, writes ^${letter} and no Bulgarian letter`, [`PS> ^${letter}`]);
    await clear();
  }
  await press("R");
  await w.type("Щър");
  await shows("Ctrl+R searches in what was typed before", [`PS> '${bulgarian}'`, "bck-i-search: Щър_"], "bck-i-search: Щърк_", "к");
  await w.key("Escape", "Escape", 27);
  await until("the end of the search", screen, (now) => !now.some((r) => r.startsWith("bck-")));
  await clear();
  await w.type("'it ' + 'runs'; Start-Sleep 600");
  await enter();
  await w.line(1, "it runs");
  await cancel();
  await w.type("'after'");
  await enter();
  await w.line(1, "after");
  await check("Ctrl+C interrupts a command that runs", async () => (await screen()).includes("after"));
  await w.idle(1);
  await clear();
  await w.type("half");
  // The button does not wait for keys that are still on their way.
  await until("the half line", screen, (now) => same(now, ["PS> half"]));
  await w.click(`[data-place="1"] [data-do=interrupt]`);
  await shows("Стоп cancels half a line and writes no letter", ["PS> half^C", "PS>"]);
  check("no error on the page", w.problems, []);
}

try {
  console.log("What a program gets");
  w = await open(pictures);
  console.log(`     the folder of this run: ${w.place}`);
  await add(2, "keys-helper");
  await focus(2);
  const written = tail(join(w.place, "work", "keys.txt"));
  const keys = (text) => text.trim().split("\n");
  /** Exactly these come. One too many that comes later is seen by the next check. */
  const arrive = async (what, expected, read = keys) => {
    let text;
    const ok = await check(what, () => read((text = written.now())), expected);
    ok ? written.took(text) : written.skip();
  };
  for (const layout of [ENGLISH, BULGARIAN]) {
    for (const letter of "ACDELRZ") await ctrl(letter, layout);
    const expected = [..."ACDELRZ"].map((l) => `${l.charCodeAt(0)} ${l.charCodeAt(0) - 64} ctrl`);
    await arrive(`Ctrl with A, C, D, E, L, R, Z, layout ${layout}`, expected);
  }
  const typed = "Щъркел ѝ „Ю“ № 5";
  await w.type(typed);
  const letters = (text) => String.fromCharCode(...keys(text).map((k) => Number(k.split(" ")[1])));
  await arrive("Bulgarian text arrives letter by letter", typed, letters);
  // AltGr comes as Ctrl and Alt together (3).
  await w.send("Input.dispatchKeyEvent", { type: "keyDown", key: "€", text: "€", code: "KeyE", windowsVirtualKeyCode: 69, modifiers: 3 });
  await w.send("Input.dispatchKeyEvent", { type: "keyUp", key: "€", code: "KeyE", windowsVirtualKeyCode: 69, modifiers: 3 });
  // With a layout that has "€" on a key with Shift the console tells Shift too.
  const signs = (text) => keys(text).map((k) => k.split(" ").slice(1).filter((held) => held !== "shift"));
  await arrive("a sign with AltGr is that sign, and no Ctrl key", [["8364"]], signs);

  console.log("Esc after a key with Alt, and what else begins with ESC");
  const V = { code: "KeyV", key: LETTERS.V, windowsVirtualKeyCode: 86, modifiers: 1 };
  const altV = async () => {
    await w.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...V });
    await w.send("Input.dispatchKeyEvent", { type: "keyUp", ...V });
  };
  const pressed = async (what, press, expected) => {
    await press();
    await arrive(what, expected);
  };
  const tab = () => w.key("Tab", "Tab", 9);
  const escape = () => w.key("Escape", "Escape", 27);
  // After its first key in the form of Alt+V the console holds back an ESC that comes alone.
  await pressed("Esc before the first key with Alt", async () => (await escape(), await tab()), ["27 27", "9 9"]);
  await pressed("Esc after Alt+V arrives, by itself, and the next key has no Alt", async () => (await altV(), await escape(), await tab()), ["86 118 alt", "27 27", "9 9"]);
  await pressed("Ctrl+[ too, which is Esc in a terminal", async () => (await w.key("BracketLeft", "[", 219, 2), await tab()), ["27 27", "9 9"]);
  await pressed("Alt+Backspace too", async () => (await w.key("Backspace", "Backspace", 8, 1), await tab()), ["8 8 alt", "9 9"]);
  const MOVES = [["ArrowLeft", 37], ["ArrowUp", 38], ["ArrowRight", 39], ["ArrowDown", 40], ["Home", 36], ["Delete", 46], ["F1", 112], ["F3", 114], ["F5", 116], ["F12", 123]];
  for (const [held, modifiers, name] of [["", 0, "The arrows, Home, Delete and the keys with F"], [" shift", 8, "the same with Shift"]])
    await pressed(`${name} arrive as before`, async () => { for (const [code, number] of MOVES) await w.key(code, code, number, modifiers); }, MOVES.map(([, number]) => `${number} 0${held}`));

  console.log("Alt with a key");
  const every = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
  const SHIFTED = ")!@#$%^&*(";
  // The whole list is compared: a letter beside the key, or a key twice, is seen too.
  for (const [layout, shift] of [[ENGLISH, false], [BULGARIAN, false], [BULGARIAN, true]]) {
    for (const sign of every) await alt(sign, layout, shift ? 9 : 1);
    const writes = (sign) => (!shift ? sign.toLowerCase() : /\d/.test(sign) ? SHIFTED[sign] : sign);
    const expected = [...every].map((sign) => `${sign.charCodeAt(0)} ${writes(sign).charCodeAt(0)} alt${shift ? " shift" : ""}`);
    await arrive(`Alt${shift ? "+Shift" : ""} with each letter and digit is that key and nothing more, layout ${layout}`, expected);
  }
  const SIGNS = { Semicolon: [186, ";", ":"], Equal: [187, "=", "+"], Comma: [188, ",", "<"], Minus: [189, "-", "_"], Period: [190, ".", ">"], Slash: [191, "/", "?"], Backquote: [192, "`", "~"], BracketLeft: [219, "[", "{"], Backslash: [220, "\\", "|"], BracketRight: [221, "]", "}"], Quote: [222, "'", '"'] };
  for (const at of [1, 2]) {
    const expected = [];
    for (const [code, key] of Object.entries(SIGNS)) {
      await w.key(code, key[at], key[0], at === 2 ? 9 : 1);
      expected.push(`${key[0]} ${key[at].charCodeAt(0)} alt${at === 2 ? " shift" : ""}`);
    }
    await arrive(`Alt${at === 2 ? "+Shift" : ""} with each sign is that key and nothing more`, expected);
  }
  await pressed("Esc arrives after each of these keys", async () => {
    for (const sign of every) (await alt(sign, BULGARIAN), await escape());
    for (const [code, key] of Object.entries(SIGNS)) (await w.key(code, key[1], key[0], 1), await escape());
  }, [...[...every].map((sign) => `${sign.charCodeAt(0)} ${sign.toLowerCase().charCodeAt(0)} alt`), ...Object.values(SIGNS).map(([number, sign]) => `${number} ${sign.charCodeAt(0)} alt`)].flatMap((key) => [key, "27 27"]));
  for (const [code, number] of [["ArrowLeft", 37], ["ArrowUp", 38], ["ArrowRight", 39], ["ArrowDown", 40], ["Enter", 13]])
    await w.key(code, code, number, 1);
  const others = ["37 0 alt", "38 0 alt", "39 0 alt", "40 0 alt", "13 13 alt"];
  await arrive("the arrows and Enter with Alt are as before", others);
  // Alt+0171 on the number pad: Windows makes the sign when Alt is let go, and the keys are nothing.
  for (const digit of "0171") await w.key(`Numpad${digit}`, digit, 96 + Number(digit), 1);
  await w.send("Input.dispatchKeyEvent", { type: "char", text: "«", key: "«" });
  await arrive("the digits of the number pad with Alt are left to Windows, and its sign arrives", [["171"]], signs);
  await w.js(`addEventListener("keydown",e=>{ if(e.key==="F4") window.f4=e.defaultPrevented })`);
  await w.key("F4", "F4", 115, 1);
  await w.key("Tab", "Tab", 9);
  await arrive("Alt+F4 is left to the window: the program does not get it", [["9 9"], false], async (text) => [keys(text), await w.js("window.f4")]);
  await w.picture("9-alt-keys");
  await w.type(".");
  await arrive("and nothing came after the last of them", ".", letters);
  await w.type("Q");

  console.log("Copy, with the Bulgarian layout");
  await w.js(`navigator.clipboard.writeText=async t=>{window.copied=t}`);
  await add(3, "helper");
  await focus(3);
  await w.type("echo word");
  await enter();
  await w.line(3, "<word>");
  const [x, y] = await w.js(
    `(()=>{const r=[...${w.at(3, ".xterm-rows")}.children].find(r=>r.innerText.trimEnd()==="<word>").getBoundingClientRect();return [r.x+20,r.y+r.height/2]})()`,
  );
  for (const count of [1, 2]) {
    await w.mouse("mousePressed", x, y, "left", count);
    await w.mouse("mouseReleased", x, y, "left", count);
  }
  await ctrl("C", BULGARIAN);
  await check("Ctrl+C with something marked copies it", async () => /word/.test(await w.js(`window.copied`)));
  await check("and nothing is marked any more", () => w.js(`${w.at(3, ".xterm-selection")}.children.length`), 0);
  const echo = async () => {
    await w.type("echo още");
    await enter();
    await w.line(3, "<още>");
  };
  await after("and does not interrupt", echo, () => w.stage(3), "alive");
  await ctrl("C", BULGARIAN);
  await w.until(`!!${w.at(3, "[data-stage=ended]")}`);
  check("with nothing marked it interrupts", true);

  console.log("The end mark of a paste in what is pasted");
  await w.click(`[data-panel="3"] [data-do=close]`);
  await add(4, "paste-helper");
  await focus(4);
  const program = pasted(() => w, all, join(w.place, "work", "pasted.txt"), 4);
  const [BEGIN, END] = ["\x1b[200~", "\x1b[201~"];
  const bad = `ред\r\nпреди${END}\r\nзло\x9b201~\r\n`;
  const clean = `${BEGIN}ред\rпреди[201~\rзло201~\r${END}`;
  // This program reads bytes and not keys. What is pasted into it below comes after a key with Alt too.
  await altV();
  await escape();
  await tab();
  await w.key("Backspace", "Backspace", 8, 1);
  await w.key("ArrowLeft", "ArrowLeft", 37);
  await w.key("F3", "F3", 114);
  await w.key("F5", "F5", 116);
  const begun = "\x1bv\x1b\t\x1b\x7f\x1b[D\x1bOR\x1b[15~";
  await program.gets("Esc after Alt+V, and what else begins with ESC, for a program that reads bytes", begun);
  await program.obeys("m", "<mouse on>");
  const [col, row] = await w.js(`(()=>{const b=${w.at(4, ".xterm-screen")}.getBoundingClientRect();return [b.x+30,b.y+30]})()`);
  await w.mouse("mousePressed", col, row);
  await w.mouse("mouseReleased", col, row);
  await escape();
  await program.gets("a press of the mouse, and Esc after it", /^\x1b\[<0;\d+;\d+M\x1b\[<0;\d+;\d+m\x1b$/);
  await program.obeys("n", "<mouse off>");
  for (const sign of "BFPV7") await alt(sign, BULGARIAN);
  await alt("B", BULGARIAN, 9);
  const bytes = "\x1bb\x1bf\x1bp\x1bv\x1b7\x1bB";
  await program.gets("Alt with a key, for a program that reads bytes: as before", bytes);
  // The browser starts the paste by itself. Its text, from the real clipboard, is thrown away
  // before anybody reads it, and ours goes on in its place.
  await w.js(`(()=>{window.pastes=0;const text=${JSON.stringify(bad)};
    addEventListener("paste",e=>{ if(!e.isTrusted) return; e.preventDefault(); e.stopImmediatePropagation(); window.pastes++;
      const d=new DataTransfer(); d.setData("text/plain",text);
      e.target.dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}));},true);
    navigator.clipboard.readText=async()=>text})()`);
  const paste = onScreen("Ctrl+V and Ctrl+Shift+V as the browser itself pastes, which reads the clipboard of Windows");
  for (const [what, modifiers] of paste ? [["Ctrl+V", 2], ["Ctrl+Shift+V", 10]] : [])
    for (const layout of [ENGLISH, BULGARIAN]) {
      const count = await w.js(`window.pastes`);
      // The command is what the browser of Windows ties to the key; a key from the port has none.
      const key = { code: "KeyV", key: layout === BULGARIAN ? "ж" : "v", windowsVirtualKeyCode: 86, modifiers };
      await w.send("Input.dispatchKeyEvent", { type: "rawKeyDown", commands: ["paste"], ...key });
      await w.send("Input.dispatchKeyEvent", { type: "keyUp", ...key });
      await program.gets(`${what}, layout ${layout}: pasted once, and the mark does not end it`, clean, async () => [(await w.js(`window.pastes`)) - count], [1]);
    }
  const middle = await w.js(`(()=>{const b=${w.at(4, ".xterm-screen")}.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
  await w.mouse("mousePressed", ...middle, "right");
  await w.mouse("mouseReleased", ...middle, "right");
  await program.gets("the right button: the mark does not end it", clean);
  await w.js(`navigator.clipboard.readText=async()=>${JSON.stringify(`преди${END}зло`)}`);
  await w.mouse("mousePressed", ...middle, "right");
  await w.mouse("mouseReleased", ...middle, "right");
  const one = `${BEGIN}преди[201~зло${END}`;
  await program.gets("nor in a text of one line", one);
  await w.js(`navigator.clipboard.readText=async()=>${JSON.stringify(bad)}`);
  await program.obeys("-", "<paste off>");
  await w.mouse("mousePressed", ...middle, "right");
  await w.mouse("mouseReleased", ...middle, "right");
  await w.click(`[data-place="4"] [data-do=yes]`);
  const bare = "ред\rпреди[201~\rзло201~\r";
  await program.gets("a program that does not understand a paste gets the same text without those characters", bare);
  await program.nothing("and no more than this");
  check("no error on the page", w.problems, []);
  await w.close();

  console.log("PowerShell");
  await shell();
  await w.close();
} catch (e) {
  all.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
await check("nothing is left of the window", leftOver, []);
if (unseen) console.log(unseen);
process.exit(all.finish(shown ? undefined : 45));
