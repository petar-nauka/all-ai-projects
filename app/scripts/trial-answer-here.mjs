// A permission answered from „Общ преглед“: `npm run trial:answer-here`. Three sessions of Claude Code, Codex
// and OpenCode wait for a command, and are answered on their rows without one being opened. The three programs
// are stand-ins, the key and the service are made up and on this computer. Nothing leaves it.
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { tellsLists } from "./made-up-cloud.mjs";
import { built, check, open, place, prepare, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const KEY = "example-ollama-key-not-real";
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];
const START = "article [data-do=start]";
const SECOND = 1000;

const service = createServer((request, answer) => {
  request.resume().on("end", () => {
    if (tellsLists(request, answer, KEY, [])) return;
    const said = `data: {"choices":[{"delta":{"content":"да"}}]}\n\ndata: {"choices":[],"usage":{"prompt_tokens":12,"completion_tokens":9}}\n\ndata: [DONE]\n\n`;
    answer.writeHead(200, { "content-length": Buffer.byteLength(said) }).end(said);
  });
});
await new Promise((r) => service.listen(0, "127.0.0.1", r));

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  mkdirSync(join(folders, "Проект 1"), { recursive: true });
  const home = (account) => join(data, "profiles", account);
  mkdirSync(home("codex-work"), { recursive: true });
  writeFileSync(join(home("codex-work"), "account.json"), JSON.stringify({ account: { type: "chatgpt", email: "codex-work@example.com", planType: "plus", workspaceName: "Проба" }, requiresOpenaiAuth: true }));
  writeFileSync(join(home("codex-work"), "stand-in.txt"), "record started ");
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, STAND_IN));
  copyFileSync(join(built, STAND_IN), join(programs, PLAYS));
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "opencode.exe"));
  copyFileSync(join(built, "desk-opencode-play.exe"), join(programs, "desk-opencode-play.exe"));
  writeFileSync(join(home("claude-work"), "stand-in.txt"), "started commands remembers");
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, PROJECT_DESK_MODEL_PORTS: `ollama-cloud=${service.address().port}` });
  await w.size(1500, 900);

  const has = (s) => w.js(`!!document.querySelector(${q(s)})`);
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const goes = (s) => w.until(`!document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const press = async (s) => {
    await w.until(`document.querySelector(${q(s)})?.disabled===false`);
    await w.click(s);
  };
  const row = (id, more = "") => `[data-asked="${id}"]${more}`;
  const ready = (id) => appears(row(id, "[data-ready=true]"));
  /** A row that has just moved takes no press: it was meant for what stood there before. Then the same is pressed
   * again when the row is ready, as he would do it. A press that was taken leaves it not ready until it goes. */
  const answer = async (id, what) => {
    for (let times = 1; times <= 5; times++) {
      await ready(id);
      await w.click(row(id, ` [data-do=${what}]`));
      await w.until(`(e=>!e||e.dataset.ready==="true")(document.querySelector(${q(row(id))}))`);
      if (!(await has(row(id)))) return times;
    }
    throw new Error(`five presses, and session ${id} still asks`);
  };
  const inFront = () => w.js(`[document.querySelector('[role=tab][aria-selected=true]')?.innerText.trim(), !!document.querySelector(".panel .list")]`);
  const toOverview = () => w.click("#tab-overview");
  /** What was written to the stand-in of Claude Code as an answer. */
  const answers = () => {
    const file = join(home("claude-work"), "record.jsonl");
    if (!existsSync(file)) return [];
    const all = readFileSync(file, "utf8");
    return all.slice(0, all.lastIndexOf("\n") + 1).split("\n").filter(Boolean).map((l) => JSON.parse(l)).filter((m) => m.type === "control_response").map((m) => [m.response.request_id, m.response.response.behavior]);
  };
  const asks = (n, command, more = {}) => ({ type: "control_request", request_id: `more-${n}`, request: { subtype: "can_use_tool", tool_name: "Bash", display_name: "Bash", tool_use_id: `t${n}`, input: { command, description: "Записва промените" }, permission_suggestions: [], ...more } });
  /** Claude Code says these lines, whatever is in front. */
  const claudeSays = async (id, ...lines) => {
    writeFileSync(join(home("claude-work"), "say.jsonl"), lines.map((line) => `${JSON.stringify(line)}\n`).join(""));
    await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-claude-talk|say",{place:"session-${id}",text:"say"})`);
  };
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
  };

  console.log("Three sessions ask");
  await w.click('[data-tab="1"] .name');
  const claude = await w.make("claude-work", "conversation");
  await press(START);
  await appears("[data-is=trust]");
  await press("[data-do=trust-yes]");
  await appears(".panel[data-ready=true]");
  const codex = await w.make("codex-work", "conversation");
  await press(START);
  await appears(".panel[data-ready=true]");
  await say("ask-command");
  await appears("[data-request]");
  await w.click("[data-new=opencode]");
  await appears("[data-what=model-choice]");
  await w.click("[data-place=ollama-cloud] [data-field=key]");
  await w.type(KEY);
  await press("[data-place=ollama-cloud] [data-do=connect]");
  await w.until(`document.querySelectorAll('[data-group="ollama-cloud"] [data-model]').length>=5`);
  await w.click(`[data-group="ollama-cloud"] [data-do=all]`);
  await w.click(`[data-group="ollama-cloud"] [data-model="glm-5.3-flash"]`);
  await w.until(`document.querySelector("[data-what=chosen][data-chosen]")?.dataset.chosen==="glm-5.3-flash"`);
  const code = Number(await w.js(`document.querySelector(".sessions-row [role=tab][aria-selected=true]").closest("[data-session]").dataset.session`));
  await press(START);
  await appears(".panel[data-ready=true]");
  await say("команда");
  await appears(".panel [data-do=accept]");
  await claudeSays(claude, asks(1, 'git add .\ngit commit -m "опит"'));

  await toOverview();
  for (const id of [claude, codex, code]) await appears(row(id));
  // The first look at the page is not an answer, however quick the hand.
  const before = Date.now();
  await w.click(row(claude, " [data-do=once]"));
  const quick = Date.now() - before < SECOND / 2;
  await sleep(300);
  if (quick) check("a press in the first second says nothing", [answers(), await has(row(claude))], [[], true]);
  for (const id of [claude, codex, code]) await ready(id);
  check("each command stands whole", await w.js(`[${[claude, codex, code].map((id) => q(row(id, " [data-is=command]"))).join()}].map(s=>document.querySelector(s).textContent)`), ['git add .\ngit commit -m "опит"', "Remove-Item -Recurse .\\стари-снимки", "Get-ChildItem -Force"]);
  check("„Веднъж“ and „Откажи“, and nothing that lasts longer", await w.js(`[...document.querySelectorAll("[data-asked] button")].map(b=>b.dataset.do)`), ["once", "deny", "once", "deny", "once", "deny"]);
  check("what a no does with OpenCode is said", (await words(row(code))).includes("„Откажи“ спира хода на OpenCode"));
  check("the question is not said twice", await w.js(`[...document.querySelectorAll("[data-row] .question")].length`), 0);
  await w.picture("1-three");
  await w.picture("1-three-dark", true);
  await w.size(620, 900);
  check("in a narrow window nothing is wider than it", await w.js(`[...document.querySelectorAll("[data-asked], [data-asked] *")].filter(e=>e.getBoundingClientRect().right>innerWidth+1).length`), 0);
  await w.picture("2-narrow");
  await w.size(1500, 900);

  console.log("The answers");
  await answer(codex, "once");
  await answer(code, "once");
  // The row has moved up: first it has to see that.
  await sleep(500);
  check("a row that has just moved up is pale again before it can be pressed", await w.js(`(e=>e.ariaDisabled)(document.querySelector(${q(row(claude, " [data-do=once]"))}))`), "true");
  await ready(claude);
  await w.click(row(claude, " [data-do=once]"));
  // Two presses are one answer.
  await w.js(`document.querySelector(${q(row(claude, " [data-do=once]"))})?.click()`);
  await goes(row(claude));
  check("each was answered once, and no session was opened", [answers(), (await inFront())[1]], [[["more-1", "allow"]], false]);

  console.log("Another question in the place of the one that was read");
  await claudeSays(claude, asks(2, "dir"));
  await ready(claude);
  const talk = await w.js(`document.querySelector(${q(row(claude, " [data-is=command]"))}).textContent`);
  await claudeSays(claude, { type: "control_cancel_request", request_id: "more-2" }, asks(3, "del *"));
  await w.until(`document.querySelector(${q(row(claude, " [data-is=command]"))})?.textContent==="del *"`);
  await w.js(`document.querySelector(${q(row(claude, " [data-do=once]"))}).click()`);
  await sleep(300);
  check("a press that was meant for the first does not allow the second", [talk, answers().length, await has(row(claude))], ["dir", 1, true]);
  await ready(claude);

  console.log("The keyboard, and the mouse over the row");
  await w.js(`document.querySelector(${q(row(claude, " [data-do=deny]"))}).focus()`);
  const held = { type: "keyDown", text: "\r", code: "Enter", key: "Enter", windowsVirtualKeyCode: 13, autoRepeat: true };
  for (let i = 0; i < 3; i++) await w.send("Input.dispatchKeyEvent", held);
  check("a key that is held down answers nothing", answers().length, 1);
  // From the top: a list that stands at its end goes down a little when a row of it goes, and then no press counts.
  await w.js(`document.querySelectorAll(".list").forEach(e=>{e.scrollTop=0})`);
  const at = () => w.js(`(b=>[Math.round(b.x),Math.round(b.y),b.width/2,b.height/2])(document.querySelector(${q(row(claude, " [data-do=deny]"))}).getBoundingClientRect())`);
  const [x, y, half, high] = await at();
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x + half, y: y + high });
  await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|say",{place:"session-${codex}",text:"ask-command"})`);
  await appears(row(codex));
  check("another question does not move the button under the mouse", (await at()).slice(0, 2), [x, y]);
  await ready(claude);
  await w.js(`document.querySelector(${q(row(claude, " [data-do=deny]"))}).focus()`);
  // The focus can move the list a little, and then no press counts for a second.
  await sleep(500);
  await ready(claude);
  await w.key("Enter", "Enter", 13);
  await goes(row(claude));
  check("Enter on „Откажи“ refuses", answers().at(-1), ["more-3", "deny"]);

  console.log("Answered in the session");
  await w.click(`[data-row="s${codex}"]`);
  await appears("[data-request]");
  await sleep(700);
  await press("[data-request] [data-do=decline]");
  await toOverview();
  await goes(row(codex));
  check("its row asks no more", await has(row(codex)), false);

  console.log("What is answered only in the session");
  await claudeSays(claude, asks(4, "dir", { blocked_path: "C:\\друго" }));
  await ready(claude);
  check("a warning of the card: no „Веднъж“, and why", [await w.js(`[...document.querySelectorAll("${row(claude).replaceAll('"', "'")} button")].map(b=>b.dataset.do)`), (await words(row(claude))).includes("трябва да се прочете в сесията")], [["deny", "open"], true]);
  await w.picture("3-warns");
  await w.click(row(claude, " [data-do=deny]"));
  await goes(row(claude));
  await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-claude-talk|say",{place:"session-${claude}",text:"allow"})`);
  await appears(row(claude));
  check("files: their names, and „Виж промените“", [(await words(row(claude))).includes("trial.txt"), await words(row(claude, " [data-do=open]")), await has(row(claude, " [data-do=once]"))], [true, "Виж промените", false]);
  await w.picture("4-files");
  await w.click(row(claude, " [data-do=open]"));
  await appears("[data-request]");
  check("it opens the session with the comparison", (await words("[data-request]")).includes("ready"));
  // The sessions run, so the window asks before it closes.
  w.cross();
  await appears("[data-do=close-all]");
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
});
service.close();
