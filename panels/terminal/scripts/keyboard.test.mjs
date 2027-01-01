// Who has the keyboard after a start: `npm test`. The start takes a second or more, and the person
// may be writing in a file by then. The panel on a page in an Edge without a window; its Rust side
// and the program are made up (keyboard/main.js).
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join, resolve, sep } from "node:path";
import { after, before, beforeEach, test } from "node:test";
import { build } from "vite";

const panel = resolve(import.meta.dirname, "..");
const KINDS = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css" };
const EDGE = [process.env["ProgramFiles(x86)"], process.env.ProgramFiles].map((where) => join(where ?? "", "Microsoft/Edge/Application/msedge.exe"));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const place = mkdtempSync(join(tmpdir(), "desk-terminal-keyboard-"));
let edge, server, ws, send, js;

async function until(what, read) {
  for (const end = Date.now() + 30_000; Date.now() < end; await sleep(20)) if (await read()) return;
  throw new Error(`waited too long for ${what}`);
}

before(async () => {
  console.log(`folder: ${place}`);
  const built = join(place, "page");
  await build({ root: join(panel, "scripts/keyboard"), configFile: join(panel, "vite.config.ts"), logLevel: "error", build: { outDir: built } });
  server = createServer((asked, answer) => {
    const file = resolve(built, `.${asked.url === "/" ? "/index.html" : asked.url}`);
    const there = file.startsWith(built + sep) && existsSync(file);
    answer.writeHead(there ? 200 : 404, { "content-type": KINDS[extname(file)] ?? "application/octet-stream" });
    answer.end(there ? readFileSync(file) : "");
  }).listen(0, "127.0.0.1");
  await new Promise((r) => server.on("listening", r));
  const program = EDGE.find(existsSync);
  if (!program) throw new Error("no Edge on this computer");
  const home = join(place, "edge");
  edge = spawn(program, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${home}`, "--no-first-run", "--disable-extensions", "--disable-sync", "about:blank"], { stdio: "ignore" });
  const told = join(home, "DevToolsActivePort");
  await until("the browser", () => existsSync(told) && readFileSync(told, "utf8").includes("\n"));
  const port = readFileSync(told, "utf8").split("\n")[0];
  let target;
  await until("its page", async () => (target = (await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json(), () => [])).find((t) => t.type === "page")));
  ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  const waiting = new Map();
  let id = 0;
  ws.onmessage = ({ data }) => {
    const said = JSON.parse(data);
    waiting.get(said.id)?.(said.result ?? said);
  };
  send = (method, params = {}) =>
    new Promise((r) => {
      waiting.set(++id, r);
      ws.send(JSON.stringify({ id, method, params }));
    });
  js = async (expression) => {
    const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(`${expression}: ${r.exceptionDetails.exception?.description}`);
    return r.result?.value;
  };
  await send("Emulation.setFocusEmulationEnabled", { enabled: true });
});

beforeEach(async () => {
  await send("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/` });
  await until("the page", () => js(`document.readyState === "complete" && !!window.page?.screen.waiting`).catch(() => false));
});

after(async () => {
  server?.close();
  if (edge && edge.exitCode === null) {
    const ended = new Promise((r) => edge.once("exit", r));
    // Asked, it takes with it all that it has started.
    if (ws?.readyState === 1) ws.send(JSON.stringify({ id: 0, method: "Browser.close" }));
    await Promise.race([ended, sleep(5_000)]);
    if (edge.exitCode === null) edge.kill();
    await ended;
  }
  for (let i = 0; ; i++)
    try {
      return rmSync(place, { recursive: true, force: true });
    } catch (e) {
      if (i === 300) throw e;
      await sleep(200);
    }
});

async function click(selector) {
  const [x, y] = await js(`(()=>{const b=document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
  for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
}
const type = (text) => send("Input.insertText", { text });
const opening = () => until("the start", () => js("page.waits === 1"));
/** The program is there, or could not be started, and the start is over. */
const over = async (how) => {
  await js(`page.${how}()`);
  await until("the end of the start", () => js(`page.screen.stage === ${JSON.stringify(how === "done" ? "alive" : "failed")}`));
  await js("new Promise((r) => setTimeout(r, 100))");
};
const inTerminal = () => js(`!!document.activeElement.closest("#app")`);
const at = () => js("document.activeElement.id");
const value = (selector) => js(`(({ value, textContent }) => value ?? textContent)(document.querySelector(${JSON.stringify(selector)}))`);

for (const how of ["done", "fails"]) {
  test(`${how}: nobody took the keyboard, so the terminal has it`, async () => {
    await click("#press");
    await opening();
    assert.equal(await at(), "press");
    await over(how);
    assert.equal(await inTerminal(), true);
  });

  test(`${how}: the button that was pressed has gone from the page`, async () => {
    await click("#press");
    await opening();
    await js(`document.querySelector("#press").remove()`);
    await over(how);
    assert.equal(await inTerminal(), true);
  });

  for (const selector of ["#file", "#editor"]) {
    test(`${how}: a press in ${selector} during the start, and every letter stays there`, async () => {
      await click("#press");
      await opening();
      await click(selector);
      await type("едно ");
      await over(how);
      await type("две");
      assert.deepEqual([await value(selector), await js("page.written")], ["едно две", ""]);
    });

    // The window asks who is logged in before it calls `start()`, and that takes its time too.
    test(`${how}: ${selector} had the keyboard before the start began`, async () => {
      await click(selector);
      await type("едно ");
      await js("void page.screen.start()");
      await opening();
      await over(how);
      await type("две");
      assert.deepEqual([await value(selector), await js("page.written")], ["едно две", ""]);
    });
  }

  test(`${how}: a press on another button keeps the keyboard there`, async () => {
    await click("#press");
    await opening();
    await click("#other");
    await over(how);
    assert.equal(await at(), "other");
  });
}

test("the terminal that had the keyboard keeps it", async () => {
  await click(".xterm-screen");
  await js("void page.screen.start()");
  await opening();
  await over("done");
  assert.equal(await inTerminal(), true);
});

test("„Стоп“ follows a press, and the terminal has the keyboard after it", async () => {
  await click("#press");
  await opening();
  await over("done");
  await click("#file");
  await js("page.screen.interrupt()");
  assert.equal(await inTerminal(), true);
});
