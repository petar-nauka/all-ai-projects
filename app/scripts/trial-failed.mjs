// A turn of Codex that failed, and a conversation whose program is not there: `npm run
// trial:failed`. The scenes `codex-failures` and `client-missing` of the resilience tests
// (work/2026-12-28-resilience-tests/checks/sessions.mjs), with what must be seen. Codex is a
// stand-in.
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { check, family, left, open, place, prepare, text, trial } from "./window.mjs";

const q = JSON.stringify;
const READY = `document.querySelector(".panel[data-ready=true]")`;
const NET = "stream disconnected before completion: error sending request";
const LIMIT = "You've hit your usage limit.";

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  const home = join(data, "profiles/codex-work");
  prepare(data, folders, programs);
  writeFileSync(join(home, "stand-in.txt"), "record");
  /** How many messages Codex got. That the window asks for the limits after a turn is no message. */
  const record = () => (existsSync(join(home, "record.jsonl")) ? readFileSync(join(home, "record.jsonl"), "utf8").split("\n").filter((l) => l.startsWith("client ") && l.includes('"turn/start"')).length : 0);

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
  };
  const lists = (what) => w.until(`document.querySelector("article")?.innerText.includes(${q(what)})`);
  /** The mark of the session on its tab, and the tab of its project. */
  const mark = `document.querySelector('[data-session="1"] [data-mark="1"] span')?.innerText`;
  const says = (what) => w.until(`${mark}===${q(what)}`);

  console.log("A turn that failed");
  w = await start();
  await w.click('[data-tab="1"] .name');
  await w.make("codex-work", "conversation");
  await w.click("article [data-do=start]");
  await w.until(READY);
  await say("parts");
  await lists("Щъркелът");
  await w.until(READY);
  const conversation = await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|standing").then(a=>a.find(t=>t.place==="session-1").conversation)`);
  const told = (turn, message, codexErrorInfo, willRetry) => q({ method: "error", emittedAtMs: 1, params: { threadId: conversation, turnId: turn, willRetry, error: { message, codexErrorInfo, additionalDetails: null } } });
  const failed = (turn, message, codexErrorInfo) => q({ method: "turn/completed", emittedAtMs: 1, params: { threadId: conversation, turn: { id: turn, items: [], itemsView: "full", status: "failed", error: { message, codexErrorInfo, additionalDetails: null }, startedAt: 1, completedAt: 1, durationMs: 1 } } });
  const http = { httpConnectionFailed: { httpStatusCode: null } };
  for (const [n, name, lines, cause] of [
    [2, "no-network", [told("turn-2", NET, http, true), told("turn-2", NET, http, false), failed("turn-2", NET, http)], "Грешка: няма връзка с услугата"],
    [3, "limit", [told("turn-3", LIMIT, "usageLimitExceeded", false), failed("turn-3", LIMIT, "usageLimitExceeded")], "Грешка: лимитът е достигнат"],
  ]) {
    writeFileSync(join(home, "say.jsonl"), `${lines.join("\n")}\n`);
    await say("say");
    await says(cause);
    check(`turn ${n}: the tab of the session says it, and its project has the colour of a failure`, [await w.js(mark), await w.js(`document.querySelector('[data-tab="1"]').dataset.colour`)], [cause, "failed"]);
    check("so does the line over the conversation", (await words("article .line")).includes(cause));
    await w.picture(`1-${name}`);
    const sent = record();
    await w.click("#tab-overview");
    await appears("#front [data-row='s1']");
    check("„Общ преглед“ says it, and so does the left edge, shorter", [(await words("#front [data-row='s1'] .state")).startsWith(cause), await words("#edge [data-line='1'] .state")], [true, "✕ Грешка"]);
    await w.picture(`2-${name}-overview`);
    await w.click('[data-tab="1"] .name');
    await w.until(READY);
    check("nothing was sent again by itself", record(), sent);
  }

  console.log("Codex is not on the computer");
  let all = family(w.pid);
  const close = async () => {
    all = family(w.pid);
    await w.cross();
    // Only when something runs there is a question.
    const asked = await Promise.race([appears("dialog [data-do=close-all]").then(() => true, () => false), left(all, 120_000).then(() => false)]);
    if (asked) await w.click("dialog [data-do=close-all]").catch(() => {});
    const at = Date.now();
    await w.gone();
    console.log(`     ${asked ? "asked, and " : ""}closed in ${Date.now() - at} ms`);
    check("nothing of the window is left", await left(all, 120_000), []);
  };
  await close();
  renameSync(join(programs, "codex.exe"), join(programs, "codex.exe.gone"));
  w = await start();
  await appears('[data-tab="1"].front');
  await lists("Щъркелът");
  check("the conversation that was kept is read", (await words("article")).includes("Щъркелът"));
  await appears(".panel [data-do=go-on]");
  await w.click(".panel [data-do=go-on]");
  await lists("не е намерен");
  check("„Продължи“ says why it does not go on, and the text stays", [(await words("article")).includes("Codex не е намерен на този компютър."), (await words("article")).includes("Щъркелът")], [true, true]);
  await w.picture("3-without-codex");
  check("nothing runs", family(w.pid).filter((p) => /^(codex|desk-codex-stand-in)\.exe$/.test(p.name)), []);
  renameSync(join(programs, "codex.exe.gone"), join(programs, "codex.exe"));
  await appears(".panel [data-do=go-on]");
  await w.click(".panel [data-do=go-on]");
  await w.until(READY);
  await say("parts");
  await says("Готово");
  check("Codex is back: the same conversation goes on", await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|standing").then(a=>a.find(t=>t.place==="session-1").conversation)`), conversation);
  check("and no error stands on it", await has("article [role=alert]"), false);
  await close();
});
