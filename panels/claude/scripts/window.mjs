// Opens the built trial window with its debugging port, works in it with keys and the mouse,
// and asks Windows about its processes. For the scripts beside this one. The window is on a desktop
// of Windows that is never shown: see `project-desk/quiet/README.md`.
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const PORT = 9361;
const program = resolve(import.meta.dirname, "../target/release/desk-claude-trial.exe");
const quiet = resolve(import.meta.dirname, "../../../quiet/target/release/desk-quiet.exe");
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const powershell = (text) =>
  execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", text], { encoding: "utf8" });

/** The process with this number and all that it started: number, name, memory in MB. */
export function family(pid) {
  const all = JSON.parse(
    powershell(
      "Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,Name,PrivatePageCount,WorkingSetSize,@{n='At';e={$_.CreationDate.Ticks}} | ConvertTo-Json -Compress",
    ),
  );
  const found = all.filter((p) => p.ProcessId === pid);
  // Windows gives a number again: a child is younger than its parent.
  for (const one of found)
    found.push(...all.filter((p) => p.ParentProcessId === one.ProcessId && p.At >= one.At && !found.includes(p)));
  const mb = (n) => Math.round(n / 1024 / 1024);
  return found.map((p) => ({ id: p.ProcessId, name: p.Name, at: p.At, own: mb(p.PrivatePageCount), set: mb(p.WorkingSetSize) }));
}

/** Asked of Windows by the number, and not looked for in the list of all: on a busy computer that
 * took minutes. */
function runs(id) {
  try {
    return process.kill(id, 0);
  } catch (e) {
    // The number is that of a program that may not be asked.
    return e.code === "EPERM";
  }
}

/** Without those whose number Windows has given to another program meanwhile. One of which it says no
 * time stays among them. */
function same(processes) {
  const ids = processes.map((p) => p.id).join(",");
  // One that ends while it is asked gives an error, and no line.
  const said = powershell(`foreach ($p in Get-Process -Id ${ids} -ErrorAction SilentlyContinue) { try { "$($p.Id) $($p.StartTime.Ticks)" } catch {} }; exit 0`);
  const began = new Map(said.split(/\r?\n/).map((line) => line.split(" ").map(Number)));
  // The two ways to ask differ by parts of a millisecond. A tick is a ten-millionth of a second.
  return processes.filter((p) => !(Math.abs(began.get(p.id) - p.at) > 100_000));
}

/** Those of these processes that still run: of `family`, or with the same `id` and `at`. WebView2 goes
 * by itself 1 to 2 seconds after its window, and some minutes later on a computer that builds
 * something meanwhile. */
export async function left(processes, patience = 120_000) {
  let still = processes;
  const end = Date.now() + patience;
  for (let look = Date.now() + 20_000; ; await sleep(200)) {
    still = still.filter((p) => runs(p.id));
    const over = Date.now() > end;
    if (still.length && (over || Date.now() > look)) {
      still = same(still);
      look = Date.now() + 20_000;
    }
    if (!still.length || over) return still;
  }
}

/** A new folder in the temporary folder of Windows. Its name is said before it is used, and only by
 * that name is it removed. */
export function folder(name) {
  const place = mkdtempSync(join(tmpdir(), name));
  console.log(`folder: ${place}`);
  return place;
}

/** `kept` is the folder of an earlier start, for a second one on the same data. `more` are
 * further variables for this start. */
export async function open(pictures, kept, more = {}) {
  const place = kept ?? folder("desk-claude-trial-");
  const number = join(place, "program.pid");
  rmSync(number, { force: true });
  const env = {
    ...process.env,
    // The tabs of the last time come back only for a script that wants them.
    DESK_CLAUDE_TRIAL_FRESH: "1",
    ...more,
    DESK_CLAUDE_TRIAL_DIR: place,
    DESK_QUIET_PID_FILE: number,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}`,
  };
  // This is the launcher: it passes the cross and the hard end on to the program.
  const child = spawn(quiet, [program], { env, stdio: "ignore" });
  const ended = new Promise((r) => child.on("exit", r));
  let target;
  for (let i = 0; i < 400 && !target; i++) {
    await sleep(50);
    const list = await fetch(`http://127.0.0.1:${PORT}/json`).then((r) => r.json(), () => []);
    target = list.find((t) => t.type === "page");
  }
  if (!target) throw new Error("the window did not open");
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  let id = 0;
  const waiting = new Map();
  const problems = [];
  const events = [];
  ws.onmessage = (m) => {
    const d = JSON.parse(m.data);
    waiting.get(d.id)?.(d.result ?? d);
    if (d.method) events.push(d);
    if (d.method === "Runtime.exceptionThrown") problems.push(d.params.exceptionDetails.exception?.description);
    if (d.method === "Log.entryAdded" && d.params.entry.level === "error") problems.push(d.params.entry.text);
  };
  const send = (method, params = {}) =>
    new Promise((r) => {
      waiting.set(++id, r);
      ws.send(JSON.stringify({ id, method, params }));
    });
  await send("Runtime.enable");
  await send("Log.enable");

  const js = async (expression) => {
    const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(`${expression}: ${r.exceptionDetails.exception?.description}`);
    return r.result.value;
  };
  const until = async (expression, patience = 15_000) => {
    for (const end = Date.now() + patience; Date.now() < end; await sleep(30)) if (await js(expression)) return;
    throw new Error(`waited too long for ${expression}\nthe page:\n${await js(`document.querySelector("main")?.innerText`)}`);
  };
  await until(`document.querySelector("main")`);
  return {
    /** The number of the program itself, not of its launcher. */
    pid: Number(readFileSync(number, "utf8")),
    place,
    problems,
    /** All that the browser said by itself, for what was switched on with `send`. */
    events,
    send,
    js,
    until,
    /** What lies over it, such as the buttons that stay in sight, is scrolled away as a person does. */
    async click(selector) {
      const [x, y] = await js(
        `(()=>{const e=document.querySelector(${JSON.stringify(selector)});const at=()=>{const b=e.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]};e.scrollIntoView({block:"nearest"});if(!e.contains(document.elementFromPoint(...at()))) e.scrollIntoView({block:"center"});return at()})()`,
      );
      for (const [type, buttons] of [["mousePressed", 1], ["mouseReleased", 0]])
        await send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
      await sleep(50);
    },
    /** Letter by letter, as from the keyboard. */
    async type(text) {
      for (const key of text) {
        await send("Input.dispatchKeyEvent", { type: "keyDown", key, text: key, code: "KeyZ", windowsVirtualKeyCode: 90 });
        await send("Input.dispatchKeyEvent", { type: "keyUp", key, code: "KeyZ", windowsVirtualKeyCode: 90 });
      }
    },
    /** As a paste: the text whole and at once. */
    insert: (text) => send("Input.insertText", { text }),
    /** modifiers: 2 is Ctrl, 8 is Shift */
    async key(code, key, number, modifiers = 0) {
      const k = { code, key, windowsVirtualKeyCode: number, modifiers };
      const text = key === "Enter" ? "\r" : key === " " ? " " : undefined;
      await send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", text, ...k });
      await send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
      await sleep(50);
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
      await Promise.race([ended, sleep(10_000).then(() => child.kill())]);
      // WebView2 still writes for a moment, and up to two minutes on a computer that is busy.
      for (let i = 0; ; i++) {
        await sleep(700);
        if (keep) return;
        try {
          return rmSync(place, { recursive: true, force: true });
        } catch (e) {
          if (i === 200) throw e;
        }
      }
    },
  };
}
