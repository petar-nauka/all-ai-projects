// Opens the built trial window with its debugging port, works in it with keys and the mouse,
// and asks Windows about its programs. For the scripts beside this one; `wait.mjs` of the terminal panel
// says how they wait.
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { family, left, named } from "../../terminal/scripts/programs.mjs";
import { until as asks } from "../../terminal/scripts/wait.mjs";

const PORT = 9373;
/** Another build of the same window, to look at one beside the other. */
const program = process.env.DESK_SECRET_USE_TRIAL_PROGRAM ?? resolve(import.meta.dirname, "../target/release/desk-secret-use-trial.exe");

const HOLDS = {
  Ctrl: { code: "ControlLeft", key: "Control", windowsVirtualKeyCode: 17 },
  Shift: { code: "ShiftLeft", key: "Shift", windowsVirtualKeyCode: 16 },
  Alt: { code: "AltLeft", key: "Alt", windowsVirtualKeyCode: 18 },
  Win: { code: "MetaLeft", key: "Meta", windowsVirtualKeyCode: 91 },
};
const NUMBERS = { Escape: 27, Enter: 13, Tab: 9, Space: 32, Backspace: 8, Delete: 46, Insert: 45, Home: 36, End: 35, PageUp: 33, PageDown: 34, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Period: 190 };

/** All that the windows of this script have started, as far as it was seen. */
const started = [];
/** The pages of its earlier windows: after a sudden end the old one can still answer for a while. */
const pages = new Set();

/** What is left of them after time to end. A trial ends with this check. */
export const leftOver = async () => named(await left(started));

/** `place`: the data folder of an earlier window, for a second start. The window is on a desktop of
 * Windows that is not shown. */
export async function open(pictures, place = mkdtempSync(join(tmpdir(), "desk-secret-use-trial-"))) {
  const env = {
    ...process.env,
    // Gets the number of the program itself.
    DESK_QUIET_PID_FILE: join(place, "program-number.txt"),
    DESK_SECRET_USE_TRIAL_DIR: place,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}`,
  };
  rmSync(env.DESK_QUIET_PID_FILE, { force: true });
  // On a desktop of Windows that is not shown: `child` is the launcher, project-desk/quiet/README.md.
  const child = spawn(resolve(import.meta.dirname, "../../../quiet/target/release/desk-quiet.exe"), [program], { env, stdio: "ignore" });
  const ended = new Promise((r) => child.on("exit", r));
  const page = async () => {
    const list = await fetch(`http://127.0.0.1:${PORT}/json`, { signal: AbortSignal.timeout(10_000) }).then((r) => r.json());
    return list.find((t) => t.type === "page" && !pages.has(t.id));
  };
  const target = await asks("the page of the window", page).catch((why) => {
    child.kill();
    throw why;
  });
  pages.add(target.id);
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  let id = 0;
  const waiting = new Map();
  const problems = [];
  ws.onmessage = (m) => {
    const d = JSON.parse(m.data);
    waiting.get(d.id)?.(d.result ?? d);
    waiting.delete(d.id);
    if (d.method === "Runtime.exceptionThrown") problems.push(d.params.exceptionDetails.exception?.description);
    if (d.method === "Log.entryAdded" && d.params.entry.level === "error") problems.push(`${d.params.entry.text} ${d.params.entry.url ?? ""}`.trim());
  };
  // A program that ended answers nothing more: who waits for an answer hears it at once.
  let gone;
  ws.onclose = () => {
    gone = new Error("the window is gone");
    for (const answer of [...waiting.values()]) answer(gone);
  };
  const send = (method, params = {}) =>
    new Promise((r, no) => {
      if (gone) return no(gone);
      const mine = ++id;
      // A window that hangs is said and closed, and does not keep the screen.
      const late = setTimeout(() => waiting.delete(mine) && no(new Error(`the window does not answer to ${method} for 120 s`)), 120_000); // fixed: a limit
      waiting.set(mine, (answer) => (clearTimeout(late), answer === gone ? no(gone) : r(answer)));
      ws.send(JSON.stringify({ id: mine, method, params }));
    });
  await send("Runtime.enable");
  await send("Log.enable");
  // The page behaves as in a window with the keyboard, also when another one is in front.
  await send("Emulation.setFocusEmulationEnabled", { enabled: true });

  const js = async (expression) => {
    const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(`${expression}: ${r.exceptionDetails.exception?.description}`);
    return r.result.value;
  };
  const until = (expression, patience) =>
    asks(expression, () => js(expression), Boolean, { patience }).catch(async (why) => {
      throw new Error(`${why.message}\nthe page:\n${await js(`document.querySelector("main")?.innerText`)}`);
    });
  /** The page has drawn what it has now. The answer to a key or a press comes only after the page has
   * heard it, so what it changed at once is there after this. */
  const drawn = () => js("new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())))");
  await until(`!!document.querySelector("main")`).catch((why) => {
    ws.close();
    child.kill();
    throw new Error(`${why.message}\n${problems.join("\n")}`);
  });
  const pid = Number(readFileSync(env.DESK_QUIET_PID_FILE, "utf8"));
  const own = family(child.pid, pid);
  let over = false;
  started.push(...own);
  return {
    pid,
    place,
    problems,
    send,
    js,
    until,
    drawn,
    /** `times`: 2 is a double press. */
    async click(selector, button = "left", times = 1) {
      const [x, y] = await js(
        `(()=>{const e=document.querySelector(${JSON.stringify(selector)});e.scrollIntoView({block:"nearest"});const b=e.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`,
      );
      await send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
      const held = button === "right" ? 2 : 1;
      for (let clickCount = 1; clickCount <= times; clickCount++)
        for (const [type, buttons] of [["mousePressed", held], ["mouseReleased", 0]])
          await send("Input.dispatchMouseEvent", { type, x, y, button, buttons, clickCount });
      await drawn();
    },
    /** The left button goes down on this, `during` runs, and it is let go at the corner of the window. */
    async hold(selector, during, button = "left") {
      const [x, y] = await js(
        `(()=>{const e=document.querySelector(${JSON.stringify(selector)});e.scrollIntoView({block:"nearest"});const b=e.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`,
      );
      const held = button === "right" ? 2 : 1;
      await send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
      await send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button, buttons: held, clickCount: 1 });
      await during?.();
      await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1, button, buttons: held });
      await send("Input.dispatchMouseEvent", { type: "mouseReleased", x: 1, y: 1, button, buttons: 0, clickCount: 1 });
      await drawn();
    },
    /** A key by its place, with what is held: „Ctrl+Shift+KeyT“. `letter`: what the layout that is
     * on writes with it. `times`: more than one is a key held down. `during` runs before it is let go. */
    async key(which, letter, times = 1, during) {
      const held = which.split("+");
      const code = held.pop();
      const modifiers = held.reduce((all, h) => all + { Alt: 1, Ctrl: 2, Win: 4, Shift: 8 }[h], 0);
      const key = letter ?? (code.startsWith("Key") ? (held.includes("Shift") ? code[3] : code[3].toLowerCase()) : code.startsWith("Digit") ? code[5] : code === "Space" ? " " : code);
      const number = /^(Key|Digit).$/.test(code) ? code.at(-1).charCodeAt(0) : (NUMBERS[code] ?? (/^F\d+$/.test(code) ? 111 + Number(code.slice(1)) : 0));
      const k = { code, key, windowsVirtualKeyCode: number, modifiers };
      const writes = !held.some((h) => h !== "Shift") && (key.length === 1 || key === "Enter");
      const text = writes ? (key === "Enter" ? "\r" : key) : undefined;
      let sum = 0;
      for (const h of held) {
        sum += { Alt: 1, Ctrl: 2, Win: 4, Shift: 8 }[h];
        await send("Input.dispatchKeyEvent", { type: "rawKeyDown", modifiers: sum, ...HOLDS[h] });
      }
      for (let i = 0; i < times; i++) await send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", text, autoRepeat: i > 0, ...k });
      await during?.();
      await send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
      for (const h of held.reverse()) {
        sum -= { Alt: 1, Ctrl: 2, Win: 4, Shift: 8 }[h];
        await send("Input.dispatchKeyEvent", { type: "keyUp", modifiers: sum, ...HOLDS[h] });
      }
      await drawn();
    },
    /** Writes this in place of what the field holds, as a person who marks all and types. */
    async type(selector, text) {
      await js(`(()=>{const e=document.querySelector(${JSON.stringify(selector)});e.scrollIntoView({block:"nearest"});e.focus();e.select()})()`);
      if (text) await send("Input.insertText", { text });
      else await this.key("Delete");
      await drawn();
    },
    async picture(name) {
      if (!pictures) return;
      const { data } = await send("Page.captureScreenshot");
      writeFileSync(join(pictures, `${name}.png`), Buffer.from(data, "base64"));
    },
    /** The program ended by itself: waits for it, and leaves the data for another start. */
    async ended() {
      over = true;
      let gone = false;
      void ended.then(() => (gone = true));
      await asks("the program to end by itself", () => gone);
      ws.close();
      started.push(...family(...own));
    },
    /** As the cross of the window. `keep` leaves the data for another start. Called again it only removes
     * them, so that a trial that stops after the end of its window leaves no folder. */
    async close({ keep = false } = {}) {
      if (!over) {
        over = true;
        ws.close();
        execFileSync("taskkill", ["/PID", `${child.pid}`], { stdio: "ignore" });
        let gone = false;
        void ended.then(() => (gone = true));
        const closed = await asks("the window to close", () => gone).catch((why) => why);
        if (closed !== true) child.kill();
        started.push(...family(...own));
        if (closed !== true) throw closed;
      }
      if (keep) return;
      // On a busy computer WebView2 holds its folder for a while after the window is gone.
      await asks("the folder of this run to be removed", () => (rmSync(place, { recursive: true, force: true }), true), Boolean, { patience: 120_000 });
    },
  };
}
