// Opens the built program and works in its window through the debugging port of WebView2, which is
// open only for these starts. Windows gives the port, and WebView2 writes it into the data folder of
// that window: so several trials can run at the same time, and none works in the window of another.
// The program is started by `../../quiet`, so its window is on a desktop that nobody sees; with
// DESK_QUIET_SHOW=1 it is on the screen. Used by the trials beside this file. Everything is made in
// a temporary folder and removed at the end; with a folder as an argument the pictures of the window
// are kept there.
import { execFileSync, spawn } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { colours } from "../../panels/terminal/scripts/colours.mjs";
import { keepMeasured, measureFour } from "./contrast.mjs";
import { keepForms, measureForms } from "./forms.mjs";

export const app = resolve(import.meta.dirname, "..");
// Another build only when a test of the trials themselves needs one.
const program = process.env.TRIAL_PROGRAM ?? join(app, "src-tauri/target/release/project-desk.exe");
/** Where the stand-in for the agent programs is, beside the program. */
export const built = dirname(program);
/** Starts what it is given out of sight; its number is not that of the program. */
export const QUIET = resolve(app, "../quiet/target/release/desk-quiet.exe");
if (!existsSync(QUIET)) throw new Error(`build it first, see quiet/README.md: ${QUIET}`);
const pictures = process.argv[2] && resolve(process.argv[2]);
/** The contrast of what is on each picture goes into this folder. */
const contrasts = process.env.TRIAL_CONTRAST;
/** And what the forms of its buttons are, in the three variants, into this one. */
const forms = process.env.TRIAL_FORMS;
export const place = mkdtempSync(join(tmpdir(), "project-desk-trial-"));
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** Fills the data folder with a project for each folder in `folders`. With `programs` the
 * stand-ins for Claude Code and Codex are put there, and somebody who does not exist is logged
 * in with each account and is confirmed, unless `confirmed` is false: then nobody is. The look
 * is as the user chose it when TRIAL_LOOK says so: {"colours":"modern","theme":"light","terminals":"follow"}. */
export function prepare(data, folders, programs, confirmed = true) {
  const client = join(built, "desk-test-client.exe");
  if (programs) {
    mkdirSync(programs, { recursive: true });
    for (const name of ["claude", "codex"]) copyFileSync(client, join(programs, `${name}.exe`));
    copyFileSync(join(built, "desk-codex-stand-in.exe"), join(programs, "desk-codex-stand-in.exe"));
  }
  const seed = ["run", "-q", "--manifest-path", join(app, "src-tauri/Cargo.toml"), "-p", "desk-core", "--example", "seed", "--"];
  prepared = true;
  execFileSync("cargo", [...seed, data, folders, ...(programs && confirmed ? [client] : [])]);
}

let failed = 0;
let prepared = false;
let told = false;
export function check(what, seen, expected = true) {
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

/** Whether the windows of the trial are on the screen of the person. */
export const seenHere = !["", "0", undefined].includes(process.env.DESK_QUIET_SHOW);
/** A step that needs the desktop which is seen: the icon in the corner, the front, a window that is
 * put away. It is tried only when DESK_QUIET_SHOW says so, and named when it is not. */
export function onScreen(what) {
  if (!seenHere) console.log(`skip ${what}: needs DESK_QUIET_SHOW=1`);
  return seenHere;
}

/** All processes of Windows. On a busy computer the answer can stay away: then it is given up and
 * asked for again, three times in all. */
function processes() {
  const ask = "Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,Name,PrivatePageCount,WorkingSetSize,@{n='At';e={$_.CreationDate.Ticks}},@{n='Kind';e={if ($_.Name -eq 'msedgewebview2.exe' -and $_.CommandLine -match '--type=([a-z-]+)') {$Matches[1]}}} | ConvertTo-Json -Compress";
  for (let left = 2; ; left--)
    try {
      return JSON.parse(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", ask], { encoding: "utf8", timeout: 60_000, maxBuffer: 1e8 }));
    } catch (e) {
      if (!left) throw new Error(`Windows does not say which processes run: ${e.message}`);
    }
}

/** The process with this number and all that it started: number, name, memory in MB, its start, and
 * for one of WebView2 its kind, as its own command line says it. */
export function family(pid) {
  const all = processes();
  const found = all.filter((p) => p.ProcessId === pid);
  // Windows gives a number again: a child is younger than its parent.
  for (const one of found)
    found.push(...all.filter((p) => p.ParentProcessId === one.ProcessId && p.At >= one.At && !found.includes(p)));
  const mb = (n) => Math.round(n / 1024 / 1024);
  return found.map((p) => ({ id: p.ProcessId, name: p.Name, own: mb(p.PrivatePageCount), set: mb(p.WorkingSetSize), at: p.At, kind: p.Kind ?? undefined }));
}

const runs = ({ id }) => {
  try {
    return process.kill(id, 0);
  } catch (e) {
    return e.code === "EPERM";
  }
};

/** Those of these processes that still run after `patience`. The reporter of crashes, which WebView2
 * keeps for itself, is counted apart: it ends last and by itself, at times more than a minute after
 * the page and all the rest, and why is not known. It is only named; with a time for it in
 * `reporter` it is waited for and counted too, so that one that never ends is seen. */
export async function left(processesOfIt, patience = 10_000, reporter = 0) {
  const reports = (p) => p.kind === "crashpad-handler";
  const still = await stillRun(processesOfIt.filter((p) => !reports(p)), patience);
  const last = processesOfIt.filter(reports).filter(runs);
  if (!last.length) return still;
  console.log("     the reporter of crashes of WebView2 still runs");
  if (!reporter) return still;
  const at = Date.now();
  still.push(...(await stillRun(last, reporter)));
  console.log(`     it was waited for ${Math.round((Date.now() - at) / 1000)} s`);
  return still;
}

/** Each is asked for by its number, which takes no time on a busy computer either; the list of all
 * processes is not needed for it. */
async function stillRun(processesOfIt, patience) {
  let still = processesOfIt;
  for (const end = Date.now() + patience; ; await sleep(100)) {
    still = still.filter(runs);
    if (!still.length) return still;
    if (Date.now() > end) break;
  }
  // Windows gives a number again: only one that began at the same moment is the same process.
  const now = new Map(processes().map((p) => [p.ProcessId, p.At]));
  return still.filter((p) => now.get(p.id) === p.at);
}

/** The Cyrillic letters in this place of the page have their usual forms: theme/letters.css. */
export const lettersOf = (w) => colours(w, check).letters;

// What a page cannot see: its window on the desktop. The messages go only to the windows of
// the process that is given, as Windows itself would send them.
const NATIVE = `
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text;
public static class D {
  delegate bool Each(IntPtr h, IntPtr p);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each e, IntPtr p);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
  [StructLayout(LayoutKind.Sequential)] struct Point { public int X; public int Y; }
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, int[] rect);
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p);
  [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h, uint which);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int how);
  [DllImport("user32.dll")] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint t, out IntPtr r);
  [StructLayout(LayoutKind.Sequential)] struct Id { public uint Size; public IntPtr Window; public uint Number; public Guid Guid; }
  [DllImport("shell32.dll")] static extern int Shell_NotifyIconGetRect(ref Id id, int[] rect);
  static IntPtr Find(uint pid, string name) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((h, p) => { uint of; GetWindowThreadProcessId(h, out of); var s = new StringBuilder(200); GetClassName(h, s, 200);
      if (of == pid && s.ToString() == name) { found = h; return false; } return true; }, IntPtr.Zero);
    return found;
  }
  static long Send(IntPtr h, uint m, long w, long l) { IntPtr r; SendMessageTimeout(h, m, (IntPtr)w, (IntPtr)l, 2, 10000, out r); return (long)r; }
  public static string Look(uint pid) {
    IntPtr h = Find(pid, "Tauri Window"), t = Find(pid, "tray_icon_app"); var r = new int[4]; GetWindowRect(h, r);
    bool front = GetAncestor(WindowFromPoint(new Point { X = (r[0] + r[2]) / 2, Y = (r[1] + r[3]) / 2 }), 2) == h;
    bool icon = false;
    for (uint n = 0; n < 9 && t != IntPtr.Zero; n++) { var id = new Id { Window = t, Number = n }; id.Size = (uint)Marshal.SizeOf(id); icon |= Shell_NotifyIconGetRect(ref id, new int[4]) == 0; }
    return "{\\"visible\\":" + (IsWindowVisible(h) && !IsIconic(h)).ToString().ToLower() + ",\\"icon\\":" + icon.ToString().ToLower() + ",\\"front\\":" + front.ToString().ToLower() + ",\\"focus\\":" + (GetForegroundWindow() == h).ToString().ToLower() + "}";
  }
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint how);
  // Windows writes its answer in another code page than the one who reads it.
  public static string Title(uint pid) { var s = new StringBuilder(500); GetWindowText(Find(pid, "Tauri Window"), s, 500); return Convert.ToBase64String(Encoding.UTF8.GetBytes(s.ToString())); }
  // The bar of the window with what stands under it, as Windows draws them.
  public static void Bar(uint pid, string file, int height) {
    IntPtr h = Find(pid, "Tauri Window"); var r = new int[4]; GetWindowRect(h, r);
    using (var all = new System.Drawing.Bitmap(r[2] - r[0], r[3] - r[1])) {
      using (var g = System.Drawing.Graphics.FromImage(all)) { IntPtr dc = g.GetHdc(); PrintWindow(h, dc, 2); g.ReleaseHdc(dc); }
      using (var bar = all.Clone(new System.Drawing.Rectangle(0, 0, all.Width, Math.Min(height, all.Height)), all.PixelFormat)) bar.Save(file);
    }
  }
  public static void Minimize(uint pid) { ShowWindow(Find(pid, "Tauri Window"), 6); }
  public static void ClickIcon(uint pid) { var t = Find(pid, "tray_icon_app"); Send(t, 6002, 0, 0x201); Send(t, 6002, 0, 0x202); }
  public static void Menu(uint pid, int item) { Send(Find(pid, "tray_icon_app"), 0x111, item, 0); }
  // To the window that hears of it, and to no other: nothing is locked and nothing sleeps.
  public static void LockSession(uint pid) { Send(Find(pid, "ProjectDeskLeaving"), 0x2B1, 7, 0); }
  public static void Suspend(uint pid) { Send(Find(pid, "ProjectDeskLeaving"), 0x218, 4, 0); }
  // Every window is asked, then every window is told.
  public static bool EndSession(uint pid) {
    var all = new List<IntPtr>(); bool yes = true;
    EnumWindows((h, p) => { uint of; GetWindowThreadProcessId(h, out of); if (of == pid) all.Add(h); return true; }, IntPtr.Zero);
    foreach (var h in all) yes &= Send(h, 0x11, 0, 0) != 0;
    if (yes) foreach (var h in all) Send(h, 0x16, 1, 0);
    return yes && all.Count > 0;
  }
}`;

/** One of the functions above. */
export function desktop(pid, what, more = "") {
  const text = `$ProgressPreference='SilentlyContinue'\nAdd-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'\n${NATIVE}\n'@\n[D]::${what}(${pid}${more && `, ${more}`})`;
  const encoded = Buffer.from(text, "utf16le").toString("base64");
  // Only from the same desktop can a window be found.
  return execFileSync(QUIET, ["powershell.exe", "-NoProfile", "-NonInteractive", "-EncodedCommand", encoded], { encoding: "utf8" }).trim();
}

/** The title of the window, which the taskbar shows too. */
export const titleOf = (pid) => Buffer.from(desktop(pid, "Title"), "base64").toString("utf8");
/** A picture of its bar, among the others of the trial. */
export function pictureOfBar(pid, name, height = 90) {
  if (pictures) desktop(pid, "Bar", `'${join(pictures, `${name}.png`)}', ${height}`);
}

/** A start on data that a window already has: the exit code, and how long it took. */
export function startAgain(data, file = program) {
  const at = Date.now();
  const child = spawn(QUIET, [file], { env: { ...process.env, PROJECT_DESK_DATA_DIR: data }, stdio: "ignore" });
  return Promise.race([
    new Promise((r) => child.on("exit", (code) => r({ code, ms: Date.now() - at }))),
    sleep(10_000).then(() => (child.kill(), { code: "it did not end by itself" })),
  ]);
}

/** The pages of the window on this data. The file holds the port and the name that the browser gave
 * itself. After a closing it stays, and its port can be another's then: who answers must have that name. */
const pages = async (data) => {
  try {
    const [port, name] = readFileSync(join(data, "webview/EBWebView/DevToolsActivePort"), "utf8").trim().split(/\r?\n/);
    const ask = async (what) => (await fetch(`http://127.0.0.1:${port}/json${what}`, { signal: AbortSignal.timeout(10_000) })).json();
    if (!(await ask("/version")).webSocketDebuggerUrl.endsWith(name)) return [];
    return (await ask("")).filter((t) => t.type === "page");
  } catch {
    return [];
  }
};

/** With TRIAL_LATE=400 every answer of the program to the page comes later, as on a busy computer,
 * each by a time of its own between nothing and 400 ms. TRIAL_SEED is printed and makes the same
 * times again: each comes from the seed, the number of the window, the command and how often it
 * was asked. What the program tells by itself is not held, and keeps its order.
 * A press of the trial does not wait for them: it can come before the answer to the one before it.
 * A look does (`js`), as a person looks until the thing is there. So what a trial then finds wrong
 * stays wrong, however long somebody waits. */
const LATE = Number(process.env.TRIAL_LATE ?? 0);
const SEED = Number(process.env.TRIAL_SEED ?? Date.now() % 1_000_000);
const holdBack = (nth) => `(() => {
  const now = window.fetch, asked = {}, open = new Set();
  const wait = (what) => {
    let h = 2166136261;
    for (const c of what) h = Math.imul(h ^ c.charCodeAt(0), 16777619);
    for (const by of [15, 13, 16]) h = Math.imul(h ^ (h >>> by), 2246822507);
    return (h >>> 0) % ${LATE + 1};
  };
  window.fetch = async (to, ...more) => {
    const { host, pathname } = new URL(to?.url ?? to, location.href);
    const name = decodeURIComponent(pathname.slice(1));
    // The second is how the page fetches a long piece of what the program tells by itself.
    if (host !== "ipc.localhost" || name.startsWith("plugin:__TAURI_CHANNEL__")) return now(to, ...more);
    asked[name] = (asked[name] ?? 0) + 1;
    const held = wait(["${SEED}", "${nth}", name, asked[name]].join(" "));
    const one = { name, at: performance.now() };
    open.add(one);
    try {
      const answer = await now(to, ...more);
      await new Promise((r) => setTimeout(r, held));
      return answer;
    } finally {
      // The page first does what it does with the answer, and asks what it asks next.
      setTimeout(() => open.delete(one), 20);
    }
  };
  // A question that is open for longer waits for something else than this: for the end of a session.
  // And a terminal that is being written in tells all the time that it has read.
  const waits = () => [...open].some((one) => performance.now() - one.at < ${LATE + 1000} && !one.name.endsWith("|processed"));
  window.answersLate = async () => {
    const end = performance.now() + ${3 * LATE + 1000};
    for (let calm = 0; calm < 3 && performance.now() < end; ) {
      calm = waits() ? 0 : calm + 1;
      await new Promise((r) => setTimeout(r, 20));
    }
  };
  window.answersLate.open = () => [...open].map((one) => one.name);
})()`;

const CLOSED_BY_ITSELF = "the window closed by itself";
/** For a press that closes the window: it may be gone before it answers. Any other error stays one. */
export const mayBeGone = (e) => {
  if (e.message !== CLOSED_BY_ITSELF) throw e;
};

let starts = 0;
async function start(data, more, file, begun) {
  const nth = ++starts;
  const number = join(place, `program-${nth}`);
  const env = {
    ...process.env,
    ...more,
    PROJECT_DESK_DATA_DIR: data,
    DESK_QUIET_PID_FILE: number,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=0`,
  };
  // Two windows on the same data share one port.
  const others = (await pages(data)).map((t) => t.id);
  const at = Date.now();
  const child = spawn(QUIET, [file], { env, stdio: "ignore" });
  const ended = new Promise((r) => child.on("exit", r));
  let pid = 0;
  for (let i = 0; i < 400 && !(pid = existsSync(number) && Number(readFileSync(number, "utf8"))); i++) await sleep(5);
  if (!pid) throw new Error("the program did not start");
  begun?.(pid);
  let target;
  for (let i = 0; i < 1200 && !target; i++) {
    target = (await pages(data)).find((t) => !others.includes(t.id));
    if (!target) await sleep(50);
  }
  if (!target) throw new Error("the window did not open");
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  let id = 0;
  const waiting = new Map();
  ws.onmessage = (m) => {
    const d = JSON.parse(m.data);
    waiting.get(d.id)?.[0](d.result ?? d);
    waiting.delete(d.id);
    if (d.method === "Runtime.exceptionThrown") check("no error on the page", d.params.exceptionDetails, null);
  };
  // Without this a trial whose window goes away would wait for an answer, and end unsaid.
  const noWindow = () => new Error(CLOSED_BY_ITSELF);
  ws.onclose = () => waiting.forEach(([, no]) => no(noWindow()));
  const send = (method, params = {}) =>
    new Promise((yes, no) => {
      if (ws.readyState !== WebSocket.OPEN) return no(noWindow());
      waiting.set(++id, [yes, no]);
      ws.send(JSON.stringify({ id, method, params }));
    });
  const js = async (expression) => {
    const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(`${expression}: ${r.exceptionDetails.exception?.description}`);
    return r.result.value;
  };
  const until = async (expression) => {
    for (let i = 0; i < 400; i++) {
      // Only yes or no: an element of the editor cannot be sent over.
      if (await js(`!!(${expression})`)) return;
      await sleep(50);
    }
    throw new Error(`waited too long for ${expression}`);
  };
  const mouse = (type, x, y, buttons = 0) =>
    send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
  /** Where it is, as soon as it is there. */
  const middle = async (selector) => {
    await until(`document.querySelector(${JSON.stringify(selector)})`);
    return js(`(()=>{const e=document.querySelector(${JSON.stringify(selector)});e.scrollIntoView({block:"nearest",inline:"nearest"});const b=e.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
  };
  const click = async (selector) => {
    const [x, y] = await middle(selector);
    await mouse("mousePressed", x, y, 1);
    await mouse("mouseReleased", x, y);
    await sleep(60);
  };
  const drag = async (selector, dx) => {
    const [x, y] = await middle(selector);
    await mouse("mousePressed", x, y, 1);
    for (let i = 1; i <= 10; i++) await mouse("mouseMoved", x + (dx * i) / 10, y, 1);
    await mouse("mouseReleased", x + dx, y);
    await sleep(60);
  };
  // modifiers: 2 is Ctrl, 8 is Shift
  const key = async (code, name, number, modifiers = 0) => {
    const k = { code, key: name, windowsVirtualKeyCode: number, modifiers };
    // Without its letter Enter would press no button.
    const down = name === "Enter" ? { type: "keyDown", text: "\r" } : { type: "rawKeyDown" };
    await send("Input.dispatchKeyEvent", { ...down, ...k });
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
    await sleep(60);
  };
  const type = async (text) => {
    await send("Input.insertText", { text });
    await sleep(60);
  };
  const picture = async (name, dark = false) => {
    if (contrasts && !dark) {
      const weak = await measureFour({ js });
      check(`${name}: every text of the window has a contrast of 4.5 or more, in the four looks`, weak.window, []);
      if (weak.panels.length) console.log(`     of a panel: ${weak.panels.join("; ")}`);
    }
    if (forms && !dark) check(`${name}: every button of the window has its form, in the three variants and the four looks`, await measureForms({ js }), []);
    if (!pictures) return;
    const features = [{ name: "prefers-color-scheme", value: dark ? "dark" : "light" }];
    await send("Emulation.setEmulatedMedia", { features });
    await sleep(80);
    const { data } = await send("Page.captureScreenshot");
    writeFileSync(join(pictures, `${name}.png`), Buffer.from(data, "base64"));
    await send("Emulation.setEmulatedMedia", { features: [] });
  };
  /** The page as in a window of this size; without a size, as it is. */
  const size = async (width, height) => {
    if (width) await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
    else await send("Emulation.clearDeviceMetricsOverride");
    // A press that follows at once would go where the button was.
    await js("new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))");
  };
  await send("Runtime.enable");
  if (LATE) {
    if (nth === 1) console.log(`the answers come late by up to ${LATE} ms, TRIAL_SEED=${SEED}`);
    // The page has asked already, so it is loaded once more: then its first questions are late too.
    await send("Page.enable");
    await send("Page.addScriptToEvaluateOnNewDocument", { source: holdBack(nth) });
    // Of the empty page that stands before it only the empty page would come again.
    for (let i = 0; i < 400 && (await js("location.href").catch(() => "about:blank")) === "about:blank"; i++) await sleep(50);
    await send("Page.reload");
    for (let i = 0; i < 400 && !(await js("!!window.answersLate").catch(() => false)); i++) await sleep(50);
  }
  /** From the start of the program to a mark that the page makes. */
  const since = async (mark) => {
    await until(`performance.getEntriesByName("${mark}").length`).catch(async (e) => {
      const there = `[location.href, document.readyState, document.body?.innerText.slice(0, 300), window.answersLate?.open()].join("; ")`;
      throw new Error(`${e.message}. On the page: ${await js(there).catch(String)}`);
    });
    return (await js(`performance.timeOrigin + performance.getEntriesByName("${mark}")[0].startTime`)) - at;
  };
  // What a sudden end had cut is told before the projects are shown: then there is no mark yet.
  const toldFirst = `document.querySelector("dialog[data-dialog=resumed]") && !performance.getEntriesByName("usable").length`;
  await until(`performance.getEntriesByName("usable").length || (${toldFirst})`).catch(() => {});
  const usable = (await js(`!!(${toldFirst})`)) ? null : await since("usable");
  // All desktops of a person share one clipboard: a wrong press in a hidden window would write in theirs.
  // What the page copies stands in window.copied.
  await js(`(()=>{const own=navigator.clipboard,command=document.execCommand.bind(document);
    own.writeText=async(t)=>{window.copied=t};own.write=async()=>{window.copied="not a text"};
    document.execCommand=(name,...rest)=>{if(!/^(copy|cut)$/i.test(name))return command(name,...rest);
      const e=new ClipboardEvent("copy",{clipboardData:new DataTransfer(),bubbles:true,cancelable:true});
      (document.activeElement??document.body).dispatchEvent(e);window.copied=e.clipboardData.getData("text/plain");return true}})()`);
  if (process.env.TRIAL_LOOK && prepared && !told) {
    const { colours, theme } = JSON.parse(process.env.TRIAL_LOOK);
    told = true;
    check(`the trial runs in ${colours}, ${theme}`, await js(`[document.querySelector("style[data-colours]").dataset.colours,document.documentElement.dataset.theme]`), [colours, theme]);
  }
  // Without /F this is the same as the cross of the window.
  const cross = () => execFileSync("taskkill", ["/PID", `${child.pid}`], { stdio: "ignore" });
  /** Why a window that was told to close may still be there: what stands in its question, if it
   * answers at all. A window that is gone, with a program that has not ended, says that instead. */
  const stays = () =>
    Promise.race([
      js(`document.querySelector("dialog")?.innerText??"no question on the page"`).catch((e) => `${e}`),
      sleep(5_000).then(() => "the page does not answer"),
    ]);
  const gone = async () => {
    const closed = await Promise.race([ended.then(() => true), sleep(10_000).then(() => false)]);
    if (!closed) {
      check("the window closes", `it is still there after 10 s: ${await stays()}`, "it is gone");
      child.kill();
    }
    ws.close();
    await sleep(700);
  };
  const close = async () => {
    cross();
    await gone();
  };
  /** Letter by letter, as from the keyboard, and Enter: for the terminal in front. */
  const line = async (text) => {
    for (const letter of text) {
      const k = { key: letter, code: "KeyZ", windowsVirtualKeyCode: 90 };
      await send("Input.dispatchKeyEvent", { type: "keyDown", text: letter, ...k });
      await send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
    }
    await key("Enter", "Enter", 13);
  };
  /** The right button of the mouse on a tab, the one in front if no other is named, and an item
   * of the menu. */
  const menu = async (item, at) => {
    const [x, y] = await middle(at ? `[data-at="${at}"]` : ".sessions-row .tab.chosen");
    for (const type of ["mousePressed", "mouseReleased"])
      await send("Input.dispatchMouseEvent", { type, x, y, button: "right", buttons: type === "mousePressed" ? 2 : 0, clickCount: 1 });
    await until(`document.querySelector("[role=menu] button")`);
    if (item) await click(`[role=menu] [data-do=${item}]`);
  };
  const has = (selector) => js(`!!document.querySelector(${JSON.stringify(selector)})`);
  /** To a page by its button, as `#secrets`, from wherever he is. Some stand on a page of their own. */
  const ON = { "#keys": "#settings", "#diagnostics": "#settings", "#all-limits": "#accounts", "#costs": "#accounts", "#ending": "#day" };
  const page = async (id) => {
    if (ON[id] && !(await has(id))) {
      await page(ON[id]);
      return click(id);
    }
    // Where the left column is not seen the menu stands over „Общ преглед“, and in a low window half of it in „Още“.
    if (!(await has(id)) && !(await has("#more"))) await click("#tab-overview");
    await until(`document.querySelector(${JSON.stringify(`${id}, #more`)})`);
    if (await has(id)) return click(id);
    await click("#more");
    await click(`[role=menu]:popover-open [data-menu=${id.slice(1)}]`);
  };
  /** What stands beside the sessions: `tasks`, `table` or `opinions`, each behind „Заедно“. Once more puts it away. */
  const beside = async (what) => {
    await click(".wide [data-do=together]");
    await click(`[role=menu]:popover-open [data-do=${what}]`);
  };
  /** A choice of the look, by its name and value: in „Облик“ of a project, and elsewhere in „Настройки“ and back. */
  const wear = async (choices) => {
    const near = await has("[popovertarget=look-choice]");
    const at = near ? "#look-choice:popover-open" : ".settings";
    if (near) await click("[popovertarget=look-choice]");
    else await page("#settings");
    for (const [name, value] of Object.entries(choices)) {
      const field = `${at} input[name=${name}][value="${value}"]`;
      await until(`document.querySelector(${JSON.stringify(field)})`);
      if (!(await js(`document.querySelector(${JSON.stringify(field)}).checked`))) await click(field);
      await until(`document.querySelector(${JSON.stringify(field)}).checked`);
    }
    if (near) await key("Escape", "Escape", 27);
    else await click(".settings [data-do=back]");
    await until(`!document.querySelector(${JSON.stringify(at)})`);
  };
  /** An act from the menu of a project, by the sign at the end of its row in „Общ преглед“. */
  const ofProject = async (id, act) => {
    await click(`li[data-project="${id}"] [data-do=more]`);
    await click(`[role=menu]:popover-open [data-menu=${act}]`);
  };
  const choose = async (id) => {
    await click(`[data-at="session-${id}"] [role=tab]`);
    await until(`document.querySelector(${JSON.stringify(chosen(id))})`);
  };
  /** A press on the sign of a program, and then in the new tab its account and its way. */
  const make = async (account, way) => {
    const ids = `[...document.querySelectorAll(".sessions-row [data-session]")].map(t=>t.dataset.session)`;
    const before = await js(ids);
    await click(`[data-new=${account.startsWith("codex") ? "codex" : "claude-code"}]`);
    const front = `document.querySelector(".sessions-row [role=tab][aria-selected=true]")?.closest("[data-session]")?.dataset.session`;
    await until(`!${JSON.stringify(before)}.includes(${front}??${JSON.stringify(before[0] ?? null)}) && ${front}`);
    for (const [name, value] of [["account", account], ["way", way]]) {
      const field = `input[name=${name}][value=${value}]`;
      if (!value) continue;
      await until(`document.querySelector("${field}")`);
      if (!(await js(`document.querySelector("${field}").checked`))) await click(field);
      await until(`document.querySelector("${field}")?.checked`);
    }
    await until(`document.querySelector("article [data-do=start]")?.disabled===false`);
    return Number(await js(front));
  };
  /** What the trial looks at. */
  const look = async (expression) => {
    if (LATE) await js("window.answersLate?.()");
    return js(expression);
  };
  const w = { send, js: look, until, click, drag, key, type, line, picture, cross, gone, close, since, size, usable, menu, ofProject, page, beside, wear, choose, make };
  return { ...w, pid, stop: () => child.kill() };
}

/** Takes away what form 12 and those after it of the database have, for data of an earlier one. */
export const BEFORE_12 = "ALTER TABLE projects DROP COLUMN copies; ALTER TABLE sessions DROP COLUMN copy; DROP TABLE mcp_servers; DROP TABLE records; ALTER TABLE projects DROP COLUMN left_at; ALTER TABLE projects DROP COLUMN last_work; DROP TABLE helper_choices; DROP TABLE helper_costs; DROP TABLE windows_logins; DROP TABLE other_models; DROP TABLE profiles; DROP TABLE edge; ALTER TABLE projects DROP COLUMN favourite; ALTER TABLE projects DROP COLUMN last_front;";
/** The row of the sessions as wide as the window: with the left edge fewer tabs are in sight. */
export const withoutEdge = async (w) => {
  await w.key("KeyB", "B", 66, 10);
  await w.until(`!document.querySelector("#edge")`);
};
export const tabs = `[...document.querySelectorAll("[data-tab] .name")].map(t=>t.innerText)`;
/** The words on it; „Общ преглед“ is a sign, with its name for the reader. */
export const front = `(e=>e.innerText||e.ariaLabel)(document.querySelector('[role=tab][aria-selected=true]'))`;
/** The row of the sessions: the names on it; what the process of one does. */
export const named = `[...document.querySelectorAll(".sessions-row [data-session] .name")].map(n=>n.innerText)`;
export const plains = `[...document.querySelectorAll(".sessions-row [data-place] .name")].map(n=>n.innerText)`;
export const standing = (id) => `(document.querySelector('[data-at="session-${id}"]')?.dataset.stands??"")`;
/** The terminal in front shows no text from before the closing: that has the same words in it, and
 * stays until the program has started. */
export const began = `!document.querySelector("article .earlier") && !document.querySelector(".sessions-row [role=tab][aria-selected=true]")?.closest("[data-at]")?.dataset.stands?.startsWith("пуска се")`;
export const chosen = (id) => `[data-at="session-${id}"] [role=tab][aria-selected=true]`;
export const widths = `[...document.querySelectorAll(".places > section")].map(s=>Math.round(s.offsetWidth))`;
export const text = (selector) => `document.querySelector(${JSON.stringify(selector)})?.innerText`;
export const call = (command, given) =>
  `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(given)}).then(()=>"allowed",()=>"refused")`;
export const middleOf = (numbers) => {
  const s = [...numbers].sort((a, b) => a - b);
  const at = (share) => Math.round(s[Math.min(s.length - 1, Math.floor(s.length * share))] * 10) / 10;
  return `median ${at(0.5)} ms, 95% within ${at(0.95)} ms, peak ${at(1)} ms, ${s.length} times`;
};

const running = [];
/** What is on the screen of the terminal in front, line by line. */
export const screen = `[...(document.querySelector(".xterm-rows")?.children??[])].map(r=>r.innerText.replaceAll("\\u00a0"," ").trimEnd()).filter(Boolean)`;

/** `more` holds variables for the program beside those of this process; `file` is another copy
 * of the program; `begun` gets the number of the process as soon as there is one. */
export async function open(data, more = {}, file = program, begun = undefined) {
  const w = await start(data, more, file, begun);
  running.push(w);
  return w;
}

export async function trial(work) {
  try {
    await work();
  } catch (e) {
    failed++;
    console.error("FAIL", e.message);
  } finally {
    for (const w of running) w.stop();
    // It stops at the first file that is still held, as by WebView2 a moment after its window, and
    // leaves the rest: then once more. What counts is what is left.
    for (let i = 0; i < 30 && existsSync(place); i++) {
      await sleep(1000);
      try {
        rmSync(place, { recursive: true, force: true, maxRetries: 3, retryDelay: 300 });
      } catch {
        // Windows can also refuse a folder that it is still deleting.
      }
    }
    await sleep(500);
    if (existsSync(place)) console.log(`left behind: ${place}`);
  }
  if (contrasts) keepMeasured(contrasts, basename(process.argv[1], ".mjs"));
  if (forms) keepForms(forms, basename(process.argv[1], ".mjs"));
  console.log(failed ? `${failed} failed` : "all passed");
  process.exit(failed ? 1 : 0);
}
