// Opens the built page of the made-up program in an Edge without a window, and works in it with
// keys and the mouse. For the tests beside this one.
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { extname, join, resolve, sep } from "node:path";
import { build } from "vite";

const talk = resolve(import.meta.dirname, "..");
const KINDS = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css" };
const EDGE = [process.env["ProgramFiles(x86)"], process.env.ProgramFiles].map((where) => join(where ?? "", "Microsoft/Edge/Application/msedge.exe"));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** `root` is the folder of this part, or a copy of it. With `more` the panel folds, quotes and has a
 * queue; without it nothing of the three is on the page. With `said` there is only the search in
 * what was said. With `looks` it is as with `more`, and the window draws the signs. With `line` the
 * panel comes and goes as the test says, and what is typed is kept. */
export async function open({ root = talk, more = false, said = false, looks = false, line = false } = {}) {
  const place = mkdtempSync(join(tmpdir(), "desk-talk-page-"));
  console.log(`folder: ${place}`);
  const built = join(place, "page");
  let edge, server, ws;
  async function close() {
    server?.close();
    if (edge && edge.exitCode === null) {
      const ended = new Promise((r) => edge.once("exit", r));
      // Asked, it takes with it all that it has started.
      if (ws?.readyState === 1) ws.send(JSON.stringify({ id: 0, method: "Browser.close" }));
      await Promise.race([ended, sleep(5_000)]);
      if (edge.exitCode === null) edge.kill();
      await ended;
    }
    // On a computer that is busy something of it still writes for a while.
    for (let i = 0; ; i++)
      try {
        return rmSync(place, { recursive: true, force: true });
      } catch (e) {
        if (i === 300) throw e;
        await sleep(200);
      }
  }
  try {
    await build({ root: join(root, "trial"), configFile: join(root, "vite.config.ts"), logLevel: "error", build: { outDir: built } });
    server = createServer((asked, answer) => {
      const file = resolve(built, `.${asked.url.split("?")[0] === "/" ? "/index.html" : asked.url}`);
      const there = file.startsWith(built + sep) && existsSync(file);
      answer.writeHead(there ? 200 : 404, { "content-type": KINDS[extname(file)] ?? "application/octet-stream" });
      answer.end(there ? readFileSync(file) : "");
    }).listen(0, "127.0.0.1");
    await new Promise((r) => server.on("listening", r));
    const home = join(place, "edge");
    const program = EDGE.find(existsSync);
    if (!program) throw new Error("no Edge on this computer");
    edge = spawn(program, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${home}`, "--no-first-run", "--disable-extensions", "--disable-sync", "about:blank"], { stdio: "ignore" });
    let port;
    for (let i = 0; i < 400 && !port; i++) {
      await sleep(50);
      if (existsSync(join(home, "DevToolsActivePort"))) port = readFileSync(join(home, "DevToolsActivePort"), "utf8").split("\n")[0];
    }
    if (!port) throw new Error("the browser did not start");
    let target;
    for (let i = 0; i < 100 && !target; i++) {
      target = (await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json(), () => [])).find((t) => t.type === "page");
      if (!target) await sleep(50);
    }
    ws = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise((r) => (ws.onopen = r));
    let id = 0;
    const waiting = new Map();
    const problems = [];
    ws.onmessage = (m) => {
      const d = JSON.parse(m.data);
      waiting.get(d.id)?.(d.result ?? d);
      if (d.method === "Runtime.exceptionThrown") problems.push(d.params.exceptionDetails.exception?.description);
    };
    const send = (method, params = {}) =>
      new Promise((r) => {
        waiting.set(++id, r);
        ws.send(JSON.stringify({ id, method, params }));
      });
    const js = async (expression) => {
      const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
      if (r.exceptionDetails) throw new Error(`${expression}: ${r.exceptionDetails.exception?.description}`);
      return r.result.value;
    };
    const until = async (expression, patience = 10_000) => {
      for (const end = Date.now() + patience; Date.now() < end; await sleep(20)) if (await js(expression)) return;
      throw new Error(`waited too long for ${expression}\n${await js("document.body.innerText")}`);
    };
    await send("Runtime.enable");
    await send("Emulation.setFocusEmulationEnabled", { enabled: true });
    await send("Emulation.setDeviceMetricsOverride", { width: 800, height: 900, deviceScaleFactor: 1, mobile: false });
    await send("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/${line ? "?line" : said ? "?said" : looks ? "?looks" : more ? "?more" : ""}` });
    await until(line ? `!!window.kept` : said ? `!!document.querySelector(".search")` : `window.parrot?.asked.length === 1`);
    return {
      problems,
      js,
      until,
      close,
      sleep,
      send,
      /** What the bridge of the program would say. */
      tell: (update) => js(`parrot.tell(${JSON.stringify(update)})`),
      /** All that the page has asked of the program, without its place. */
      asked: (what) => js(`parrot.asked.filter(([name]) => name === ${JSON.stringify(what)}).map((one) => one.slice(2))`),
      text: (selector) => js(`document.querySelector(${JSON.stringify(selector)})?.innerText.replace(/\\s+/g, " ").trim() ?? null`),
      async click(selector) {
        await until(`document.querySelector(${JSON.stringify(selector)})?.disabled !== undefined || !!document.querySelector(${JSON.stringify(selector)})`);
        const [x, y] = await js(`(()=>{const e=document.querySelector(${JSON.stringify(selector)});e.scrollIntoView({block:"nearest"});const b=e.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
        for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
      },
      /** The mouse goes from one point to another with its button down. */
      async drag([x, y], [toX, toY]) {
        await send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", clickCount: 1 });
        await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: toX, y: toY, button: "left", buttons: 1 });
        await send("Input.dispatchMouseEvent", { type: "mouseReleased", x: toX, y: toY, button: "left", clickCount: 1 });
      },
      insert: (text) => send("Input.insertText", { text }),
      /** A key with what is held beside it, as the keyboard gives it: `key` can be a Bulgarian letter. */
      async key(code, { key = code, ctrl = false, shift = false, number = 0 } = {}) {
        const all = { code, key, windowsVirtualKeyCode: number, modifiers: (ctrl ? 2 : 0) + (shift ? 8 : 0) };
        await send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...all });
        await send("Input.dispatchKeyEvent", { type: "keyUp", ...all });
      },
      /** What a screen reader is given: the role, the name and the state of each thing. */
      async heard() {
        const { nodes } = await send("Accessibility.getFullAXTree");
        return nodes.filter((n) => !n.ignored).map((n) => ({ role: n.role?.value, name: n.name?.value ?? "", ...Object.fromEntries((n.properties ?? []).map((p) => [p.name, p.value.value])) }));
      },
      async enter() {
        const key = { code: "Enter", key: "Enter", windowsVirtualKeyCode: 13 };
        await send("Input.dispatchKeyEvent", { type: "keyDown", text: "\r", ...key });
        await send("Input.dispatchKeyEvent", { type: "keyUp", ...key });
      },
    };
  } catch (e) {
    await close();
    throw e;
  }
}
