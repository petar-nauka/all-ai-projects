// Opens the built trial window with its debugging port, works in it with keys and the mouse,
// and asks Windows about its processes. For the script beside this one.
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const PORT = 9358;
/** Only a trial that fails comes to these: for one answer, and for the end of long work. */
const PATIENCE = 60_000;
const LONGEST = 600_000;
const program = process.env.DESK_TASKS_TRIAL_PROGRAM ?? resolve(import.meta.dirname, "../target/release/desk-tasks-trial.exe");
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const powershell = (text) =>
  execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", text], { encoding: "utf8" });

/** The process with this number and all that it started: number, name, memory in MB, and the
 * time of the processor in seconds. */
export function family(pid) {
  const all = JSON.parse(
    powershell(
      "Get-CimInstance Win32_Process | Where-Object CreationDate | Select-Object ProcessId,ParentProcessId,Name,PrivatePageCount,WorkingSetSize,KernelModeTime,UserModeTime,@{n='Born';e={$_.CreationDate.Ticks}} | ConvertTo-Json -Compress",
    ),
  );
  const found = all.filter((p) => p.ProcessId === pid);
  // Windows gives the number of an ended process to a new one: what is older than its parent is
  // the child of somebody else.
  for (const one of found) found.push(...all.filter((p) => p.ParentProcessId === one.ProcessId && p.Born >= one.Born && !found.includes(p)));
  const mb = (n) => Math.round(n / 1024 / 1024);
  return found.map((p) => ({ id: p.ProcessId, name: p.Name, own: mb(p.PrivatePageCount), set: mb(p.WorkingSetSize), busy: (p.KernelModeTime + p.UserModeTime) / 1e7 }));
}

/** Those of these processes that still run. WebView2 goes by itself 1 to 2 seconds after its
 * window, on a busy computer after more than two minutes: seen on 2026-12-29. */
export async function left(processes, patience = LONGEST) {
  let still = processes;
  for (const end = Date.now() + patience; ; await sleep(200)) {
    const list = execFileSync("tasklist", ["/NH", "/FO", "CSV"], { encoding: "latin1" });
    still = still.filter((p) => list.includes(`"${p.name}","${p.id}"`));
    if (!still.length || Date.now() > end) return still;
  }
}

/** The browser of the last window goes after it. While it is there the next window would meet it. */
async function portIsFree() {
  for (const end = Date.now() + LONGEST; Date.now() < end; await sleep(50)) {
    const answers = await fetch(`http://127.0.0.1:${PORT}/json`, { signal: AbortSignal.timeout(2000) }).then(() => true, (why) => why.name === "TimeoutError");
    if (!answers) return;
  }
  throw new Error("the browser of the last window did not end");
}

/** `place`: the data folder of an earlier window, for a second start. */
export async function open(pictures, place = mkdtempSync(join(tmpdir(), "desk-tasks-trial-"))) {
  const env = {
    ...process.env,
    // Gets the number of the program itself.
    DESK_QUIET_PID_FILE: join(place, "program-number.txt"),
    DESK_TASKS_TRIAL_DIR: place,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}`,
  };
  rmSync(env.DESK_QUIET_PID_FILE, { force: true });
  // On a desktop of Windows that is not shown: `child` is the launcher, project-desk/quiet/README.md.
  const child = spawn(resolve(import.meta.dirname, "../../../quiet/target/release/desk-quiet.exe"), [program], { env, stdio: "ignore" });
  const ended = new Promise((r) => child.on("exit", r));
  let target;
  for (const end = Date.now() + 60_000; Date.now() < end && !target; ) {
    await sleep(50);
    const list = await fetch(`http://127.0.0.1:${PORT}/json`, { signal: AbortSignal.timeout(2000) }).then((r) => r.json(), () => []);
    target = list.find((t) => t.type === "page");
  }
  if (!target) {
    child.kill();
    throw new Error("the window did not open");
  }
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
      waiting.set(mine, r);
      ws.send(JSON.stringify({ id: mine, method, params }));
      // A window that hangs is said and closed, and does not keep the screen.
      setTimeout(() => waiting.delete(mine) && no(new Error(`the window does not answer to ${method}`)), 120_000).unref();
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
  const until = async (expression, patience = PATIENCE) => {
    for (const end = Date.now() + patience; Date.now() < end; await sleep(30)) if (await js(expression)) return;
    throw new Error(`waited too long for ${expression}\nthe page:\n${await js(`document.querySelector("main")?.innerText`)}`);
  };
  await until(`document.querySelector("main")`).catch((why) => {
    ws.close();
    child.kill();
    throw new Error(`${why.message}\n${problems.join("\n")}`);
  });
  return {
    pid: Number(readFileSync(env.DESK_QUIET_PID_FILE, "utf8")),
    place,
    problems,
    send,
    js,
    until,
    async click(selector) {
      const [x, y] = await js(
        `(()=>{const e=document.querySelector(${JSON.stringify(selector)});e.scrollIntoView({block:"nearest"});const b=e.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`,
      );
      for (const [type, buttons] of [["mousePressed", 1], ["mouseReleased", 0]])
        await send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
      await sleep(50);
    },
    async mouse(x, y) {
      await send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
      await sleep(50);
    },
    async wheel(x, y, deltaY) {
      await send("Input.dispatchMouseEvent", { type: "mouseWheel", x, y, deltaX: 0, deltaY });
      await sleep(300);
    },
    /** modifiers: 2 is Ctrl, 8 is Shift */
    async key(code, key, number, modifiers = 0) {
      const k = { code, key, windowsVirtualKeyCode: number, modifiers };
      const text = key === "Enter" ? "\r" : key === " " ? " " : undefined;
      await send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", text, ...k });
      await send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
      await sleep(50);
    },
    /** Writes this in place of what the field holds, as a person who marks all and types. */
    async type(selector, text) {
      await js(`(()=>{const e=document.querySelector(${JSON.stringify(selector)});e.scrollIntoView({block:"nearest"});e.focus();e.select()})()`);
      if (text) await send("Input.insertText", { text });
      else await this.key("Delete", "Delete", 46);
      await sleep(50);
    },
    async picture(name) {
      if (!pictures) return;
      const { data } = await send("Page.captureScreenshot");
      writeFileSync(join(pictures, `${name}.png`), Buffer.from(data, "base64"));
    },
    /** As the cross of the window; `hard` is a crash. `keep` leaves the data for another start. */
    async close({ hard = false, keep = false } = {}) {
      ws.close();
      if (hard) child.kill();
      else execFileSync("taskkill", ["/PID", `${child.pid}`], { stdio: "ignore" });
      await Promise.race([ended, sleep(PATIENCE).then(() => child.kill())]);
      if (keep) return portIsFree();
      // WebView2 still writes for a moment.
      for (let i = 0; ; i++) {
        await sleep(700);
        try {
          return rmSync(place, { recursive: true, force: true });
        } catch (e) {
          if (i === 300) throw e;
        }
      }
    },
  };
}
