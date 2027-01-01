// Opens the built trial window with its debugging port, works in it with keys and the mouse,
// and asks Windows about its programs. For the scripts beside this one; `wait.mjs` says how they wait.
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { family, left, named } from "./programs.mjs";
import { sleep, until as asks } from "./wait.mjs";

const PORT = 9351;
/** Starts what it is given on a desktop of Windows that is not shown: project-desk/quiet/README.md. */
const QUIET = resolve(import.meta.dirname, "../../../quiet/target/release/desk-quiet.exe");
/** Another build of the window can be named, to compare two. */
const program = process.env.DESK_TERMINAL_TRIAL ?? resolve(import.meta.dirname, "../target/release/desk-terminal-trial.exe");
/** All that the windows of this script have started, as far as it was seen. */
const started = [];
/** The pages of its earlier windows: after a sudden end the old one can still answer for a while. */
const pages = new Set();

/** What is left of them after time to end. A trial ends with this check. */
export const leftOver = async () => named(await left(started));

/** The window is on the screen only when this is asked for; else it is on a desktop that nobody sees. */
export const shown = !["", "0", undefined].includes(process.env.DESK_QUIET_SHOW);
/** A step that needs the desktop which is seen, or the clipboard of Windows. It is tried only when
 * DESK_QUIET_SHOW says so, and named when it is not. */
export function onScreen(what) {
  if (!shown) console.log(`skip ${what}: needs DESK_QUIET_SHOW=1`);
  return shown;
}

/** Asks Windows for something about the window of this program, `$h`. Only from the desktop of the
 * window can it be found, so the question goes through the launcher as the window did; and by its
 * class, for `MainWindowHandle` is another window there. */
function window(pid, text) {
  const all = `
    $ProgressPreference = 'SilentlyContinue'; $ErrorActionPreference = 'Stop'
    Add-Type -Name W -Namespace T -MemberDefinition '
      [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr up, IntPtr after, string kind, string title);
      [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
      [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int d, uint f);
      [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, int[] r);
      [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int how);'
    $h = [IntPtr]::Zero; $of = [uint32]0
    do { $h = [T.W]::FindWindowEx([IntPtr]::Zero, $h, 'Tauri Window', [NullString]::Value); [void][T.W]::GetWindowThreadProcessId($h, [ref]$of) } until ($of -eq ${pid} -or $h -eq [IntPtr]::Zero)
    if ($h -eq [IntPtr]::Zero) { throw 'the window is not found' }
    ${text}`;
  execFileSync(QUIET, ["powershell.exe", "-NoProfile", "-NonInteractive", "-EncodedCommand", Buffer.from(all, "utf16le").toString("base64")]);
}

/** Another size of the real window, in steps, as when its corner is dragged. The answer is the room
 * that its page has then. */
function drag(pid, sizes, place) {
  const file = join(place, "room.txt");
  const steps = sizes.map(([w, h]) => `[void][T.W]::SetWindowPos($h, 0, 0, 0, ${w}, ${h}, 0x16); Start-Sleep -Milliseconds 20`);
  window(pid, `${steps.join("\n")}\n$r = [int[]]::new(4); [void][T.W]::GetClientRect($h, $r); [IO.File]::WriteAllText('${file.replaceAll("'", "''")}', "$($r[2]) $($r[3])")`);
  return readFileSync(file, "utf8").split(" ").map(Number);
}

/** 6 puts the window away to the bar of Windows, 9 brings it back. */
export function show(pid, how) {
  window(pid, `[void][T.W]::ShowWindow($h, ${how})`);
}

/** `kept` is the folder of an earlier start, for a second one on the same data. */
export async function open(pictures, kept) {
  const place = kept ?? mkdtempSync(join(tmpdir(), "desk-terminal-trial-"));
  const env = {
    ...process.env,
    // Gets the number of the program itself.
    DESK_QUIET_PID_FILE: join(place, "program-number.txt"),
    DESK_TERMINAL_TRIAL_DIR: place,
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
    if (d.method === "Log.entryAdded" && d.params.entry.level === "error") problems.push(d.params.entry.text);
  };
  const send = (method, params = {}) =>
    new Promise((r, no) => {
      const mine = ++id;
      // A window that hangs is said, and the trial ends.
      const late = setTimeout(() => waiting.delete(mine) && no(new Error(`the window does not answer to ${method} for 120 s`)), 120_000); // fixed: a limit
      waiting.set(mine, (answer) => (clearTimeout(late), r(answer)));
      ws.send(JSON.stringify({ id: mine, method, params }));
    });
  await send("Runtime.enable");
  await send("Log.enable");

  const js = async (expression) => {
    const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(`${expression}: ${r.exceptionDetails.exception?.description}`);
    return r.result.value;
  };
  const until = (expression, signs) =>
    asks(expression, () => js(expression), Boolean, { signs }).catch(async (why) => {
      throw new Error(`${why.message}\nthe screens:\n${await js(`document.querySelector("main")?.innerText`)}`);
    });
  await until(`!!document.querySelector("main")`);
  // Counts what the page has asked the Rust side and has not done with yet: see `calm`. An answer is
  // read after it has come, and what the page does with it is done one turn later.
  const count = `const over=()=>setTimeout(()=>window.asking--)`; // fixed: no time, only its turn
  await js(`(()=>{const f=window.fetch;window.asking=0;${count};
    window.fetch=async function(...a){window.asking++;try{const r=await f.apply(this,a);for(const how of ["json","text","arrayBuffer"]){const read=r[how].bind(r);r[how]=()=>read().finally(over)}return r}catch(e){over();throw e}}})()`);
  // The page remembers only 250 requests by itself, and a script may count them.
  await js("performance.setResourceTimingBufferSize(100000)");
  const at = (n, inside = "") => `document.querySelector('[data-place="${n}"] ${inside}')`;
  const rows = (n) => `[...(${at(n, ".xterm-rows")}?.children??[])].map(r=>r.innerText.replaceAll("\\u00a0"," ").trimEnd())`;

  const pid = Number(readFileSync(env.DESK_QUIET_PID_FILE, "utf8"));
  const own = family(child.pid, pid);
  started.push(...own);
  /** The page has done what it had to do at once after a key or a press: the answer to one comes only
   * after the page has heard it. */
  const turn = () => js("new Promise(r=>setTimeout(r))"); // fixed: no time, only its turn
  /** The page has drawn what it has now. */
  const drawn = () => js("new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())))");

  return {
    pid,
    place,
    problems,
    send,
    js,
    until,
    at,
    /** What is on the screen of a panel, line by line. */
    rows: (n) => js(rows(n)),
    /** Waits for a line with exactly this text, or one that a pattern finds; with `flows` at the end of
     * a long output: for as long as the screen changes. */
    line: (n, wanted, { flows = false } = {}) => {
      const test = wanted instanceof RegExp ? `r=>${wanted}.test(r)` : `r=>r===${JSON.stringify(wanted)}`;
      return until(`${rows(n)}.findLast(${test})`, flows ? () => js(rows(n)) : undefined);
    },
    stage: (n) => js(`${at(n, "[data-stage]")}?.dataset.stage`),
    drawn,
    /** The page has the answers to all it has asked the Rust side, and has drawn them. What does not
     * come by then does not come. */
    calm: async () => {
      await until("!window.asking");
      await drawn();
      await until("!window.asking");
      await drawn();
    },
    /** After a press that starts the program at this place: it runs, and its screen is its own. */
    started: async (n) => {
      await until(`${at(n, "[data-stage]")}?.dataset.stage==="alive"`);
      await drawn();
    },
    /** PowerShell waits for a command: its prompt is the last thing in the terminal. */
    idle: (n) => asks("the prompt of PowerShell, with nothing after it", () => js(`window.lastLines("trial-${n}",4)`).then((l) => l.split("\r\n")), (l) => /^PS .*work> *$/.test(l.at(-1))).then((l) => l.at(-1).trimEnd()),
    /** The terminal fills its place: at most a column, with the room for the bar, and a row are left. */
    fits: (n) =>
      until(`(()=>{const s=${at(n, ".xterm-screen")}?.getBoundingClientRect(),p=${at(n, ".screen")}?.getBoundingClientRect();if(!s)return false;
        const high=s.height/${at(n, ".xterm-rows")}.children.length,[x,y]=[p.width-s.width,p.height-s.height];return x>=0&&x<26&&y>=0&&y<high})()`),
    async click(selector) {
      const box = `document.querySelector(${JSON.stringify(selector)})`;
      // It is there, can be pressed and has stopped moving.
      const [x, y] = await until(`(async()=>{const e=${box};if(!e||e.disabled)return;const at=()=>{const b=e.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]};
        const was=at();await new Promise(r=>requestAnimationFrame(r));return e.isConnected&&was.join()===at().join()&&was})()`);
      for (const [type, buttons] of [["mousePressed", 1], ["mouseReleased", 0]])
        await send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
      await turn();
    },
    /** Another size of the real window, in steps, as when its corner is dragged; the page has the last. */
    async drag(sizes) {
      const [wide, high] = drag(pid, sizes, place);
      const near = (points, size) => `Math.min(Math.abs(${points}-${size}),Math.abs(${points}*devicePixelRatio-${size}))<2`;
      await until(`${near("innerWidth", wide)}&&${near("innerHeight", high)}`);
    },
    async mouse(type, x, y, button = "left", clickCount = 1) {
      await send("Input.dispatchMouseEvent", { type, x, y, button, buttons: type === "mouseReleased" ? 0 : 1, clickCount });
    },
    /** Letter by letter, as from the keyboard. */
    async type(text) {
      for (const key of text) {
        await send("Input.dispatchKeyEvent", { type: "keyDown", key, text: key, code: "KeyZ", windowsVirtualKeyCode: 90 });
        await send("Input.dispatchKeyEvent", { type: "keyUp", key, code: "KeyZ", windowsVirtualKeyCode: 90 });
      }
    },
    /** modifiers: 2 is Ctrl, 8 is Shift */
    async key(code, key, number, modifiers = 0) {
      const k = { code, key, windowsVirtualKeyCode: number, modifiers };
      await send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...k });
      await send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
      await turn();
    },
    async picture(name) {
      if (!pictures) return;
      const { data } = await send("Page.captureScreenshot");
      writeFileSync(join(pictures, `${name}.png`), Buffer.from(data, "base64"));
    },
    /** As the cross of the window; `hard` is a crash. With `keep` its data stays for another start. */
    async close(hard = false, keep = false) {
      ws.close();
      if (hard) child.kill();
      else execFileSync("taskkill", ["/PID", `${child.pid}`], { stdio: "ignore" });
      let gone = false;
      void ended.then(() => (gone = true));
      const closed = await asks("the window to close", () => gone).catch((why) => why);
      if (closed !== true) child.kill();
      started.push(...family(...own));
      if (closed !== true) throw closed;
      if (keep) return;
      // On a busy computer WebView2 holds its folder for a while after the window is gone.
      await asks("the folder of this run to be removed", () => (rmSync(place, { recursive: true, force: true }), true), Boolean, { patience: 120_000 });
    },
  };
}
