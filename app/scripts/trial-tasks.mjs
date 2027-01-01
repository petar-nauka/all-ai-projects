// The tasks of a lead session, in the window: `npm run trial:tasks`. The agent programs are
// stand-ins, from a folder that is the only one in PATH with programs in it. In a terminal they
// take a paste as Claude Code does, and write down every byte that they get.
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { began, check, family, left, open, place, prepare, screen, sleep, standing, text, titleOf, trial } from "./window.mjs";
import { NAME } from "../../words/both.ts";

const q = JSON.stringify;
const START = "article [data-do=start]";
const READY = `document.querySelector(".panel[data-ready=true]")`;
// The text from before the closing has the same words.
const RUNS = `${began} && ${screen}.some(r=>r.includes("[takes a paste]"))`;
const COMPOSER = ".panel .write textarea";
const task = (n) => `[data-task="${n}"]`;
const draft = (n, name) => `[data-draft="${n}"] [data-field="${name}"]`;

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const programs = join(place, "програми");
  for (const n of [1, 2]) {
    mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
    writeFileSync(join(folders, `Проект ${n}`, "бележка.md"), "Ред\n");
  }
  prepare(data, folders, programs);
  const record = (account) => join(data, "profiles", account, "received.txt");
  for (const account of ["claude-work", "claude-personal", "codex-personal"]) writeFileSync(record(account), "");
  const played = join(data, "profiles/codex-work");
  writeFileSync(join(played, "stand-in.txt"), "record started");

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const variables = { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` };
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const raw = (selector) => w.js(`document.querySelector(${q(selector)})?.textContent`);
  const value = (selector) => w.js(`document.querySelector(${q(selector)})?.value`);
  const off = (selector) => w.js(`document.querySelector(${q(selector)})?.disabled`);
  const texts = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.trim())`);
  const becomes = (selector, what) => w.until(`document.querySelector(${q(selector)})?.innerText.includes(${q(what)})`);
  const go = (n) => w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  const enter = () => w.key("Enter", "Enter", 13);
  /** A button that is not on: the trial would press nothing and see nothing wrong. */
  const press = async (what) => {
    const selector = what.startsWith("[") ? what : `[data-do="${what}"]`;
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const add = async (account, way) => {
    await w.make(account, way);
  };
  const choose = async (id) => {
    await w.choose(id);
  };
  const begin = async () => {
    await appears(START);
    await w.click(START);
    await w.until(`${RUNS} || ${READY}`);
  };
  /** A word that the user types in the terminal of a session. */
  const tell = async (id, word) => {
    await choose(id);
    await w.click(".xterm-screen");
    await w.line(word);
  };
  const lead = async (id) => {
    await choose(id);
    await w.menu("lead");
    await appears(`[data-session="${id}"] .lead`);
  };
  /** One of a list: the events of the page as from a hand. */
  const pick = (selector, what) =>
    w.js(`(()=>{const e=document.querySelector(${q(selector)});e.value=[...e.options].find(o=>o.value==${q(`${what}`)}).value;e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  const fill = async (selector, what) => {
    await w.js(`document.querySelector(${q(selector)}).focus()`);
    await w.key("KeyA", "a", 65, 2);
    await w.type(what);
  };
  const markOf = (id) => `document.querySelector('[data-session="${id}"] [data-mark="${id}"] span')?.innerText`;
  const says = (id, what) => w.until(`${markOf(id)}===${q(what)}`);
  const seen = {};
  /** What a session in a terminal got since the last time. A moment is given to what is late. */
  const got = async (account) => {
    await sleep(300);
    const all = readFileSync(record(account), "utf8");
    const now = all.slice(seen[account] ?? 0);
    seen[account] = all.length;
    return now;
  };
  const pasted = (what) => `\x1b[200~${what.replaceAll("\n", "\r")}\x1b[201~`;
  const typed = (word) => `${word}\r`;
  /** From the beginning of one line on the screen of the terminal to the end of another. */
  const mark = async (from, to) => {
    const spot = (which, last) =>
      w.js(`(()=>{const all=[...document.querySelectorAll(".xterm-rows > div")];const at=all.findLast(r=>r.innerText.replaceAll("\\u00a0"," ").includes(${q(which)}));if(!at)return null;const b=at.getBoundingClientRect();return [${last ? "b.right-3" : "b.left+1"},b.y+b.height/2]})()`);
    const [a, b] = [await spot(from, false), await spot(to, true)];
    if (!a || !b) throw new Error(`not on the screen: ${a ? to : from}`);
    const mouse = (type, [x, y], buttons) => w.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
    await mouse("mousePressed", a, 1);
    for (let i = 1; i <= 10; i++) await mouse("mouseMoved", [a[0] + ((b[0] - a[0]) * i) / 10, a[1] + ((b[1] - a[1]) * i) / 10], 1);
    await mouse("mouseReleased", b, 0);
    await sleep(100);
  };
  const part = (n) => w.js(`document.querySelector(${q(task(n))})?.dataset.group`);
  /** The row may be behind the chosen task: this place is narrow. */
  const state = (n, what) => w.until(`document.querySelector(${q(`${task(n)} .words`)})?.textContent.includes(${q(what)})`);
  const select = async (n) => {
    if (await has(`[data-task-open="${n}"]`)) return;
    if (!(await w.js(`document.querySelector(${q(task(n))}).offsetWidth`))) await w.click("[data-do=back]");
    await w.click(task(n));
    await appears(`[data-task-open="${n}"]`);
  };
  /** Its text, as it is shown before it goes. */
  const give = async () => {
    await press("give");
    await goes("[data-is=text]");
  };
  const handOver = async (n) => {
    await select(n);
    await press("hand-over");
    const shown = await raw("[data-is=text]");
    await give();
    // The place of the text goes when the task is taken. The session has the text a little later,
    // and the keyboard with it: an Enter before that would be nobody's.
    await w.until(`document.activeElement?.matches(".terminal textarea, ${COMPOSER}")`);
    return shown;
  };
  /** The place of the tasks is on, whatever is there. */
  const toTasks = async () => {
    if (!(await has("[data-do=tasks][aria-pressed=true]"))) await w.click("[data-do=tasks]");
    await appears(".tasks");
  };

  const agents = () => family(w.pid).filter((p) => /^(codex|claude|desk-codex-stand-in)\.exe$/.test(p.name));
  const example = readFileSync(join(import.meta.dirname, "../../panels/tasks/trial/example.txt"), "utf8").replaceAll("\r", "");

  w = await open(data, variables);
  await w.size(1700, 1250);

  console.log("A project without a lead session");
  await go(1);
  await w.click("[data-do=tasks]");
  const noLead = `document.querySelector(".tasks .list")?.innerText.includes("„Направи водеща“")`;
  await w.until(noLead);
  check("the place says once how to name one, and offers nobody's proposal", [(await w.js(`document.querySelector(".places > section:last-child").innerText`)).split("водеща“").length - 1, await has("[data-view=create]"), await has("[data-do=request]")], [1, false, false]);
  await add("claude-work"); // Сесия 1, водещата
  await add("claude-personal"); // Сесия 2
  await add("codex-work"); // Сесия 3
  await w.picture("1-no-lead");
  await lead(2);
  check("one is named", await texts(".lead"), ["водеща"]);
  await appears("[data-view=create]");
  await lead(1);
  check("another one takes its place", [await has("[data-session='1'] .lead"), await has("[data-session='2'] .lead")], [true, false]);
  await w.menu("lead");
  await w.until(noLead);
  check("and none again", await has(".lead"), false);
  await lead(1);

  console.log("The request for a proposal");
  await choose(1);
  await begin();
  await says(1, "Още не се знае");
  await got("claude-work");
  await press("request");
  await appears("[data-field=request]");
  await w.type("Подготви търсачката „Щъркел“ ѝ за № 40-17.");
  await w.picture("2-request");
  const request = await value("[data-field=request]");
  check("what he writes stands where the work is described", request.split("\n").slice(0, 5), ["Раздели тази работа на задачи за другите сесии в проекта:", "", "Подготви търсачката „Щъркел“ ѝ за № 40-17.", "", "Първо разгледай каквото ти трябва, без да променяш файлове. После напиши задачите точно в този вид, в един блок с код:"]);
  check("with who gets it", (await words("[data-what=request]")).startsWith("Към сесия: Сесия 1 · Claude Code"));
  await press("request-now");
  await goes("[data-field=request]");
  await w.until(`document.activeElement===document.querySelector(".terminal textarea")`);
  check("the lead session got exactly it, and no Enter", await got("claude-work"), pasted(request));
  await enter();
  await says(1, "Работи");
  await press("create-tasks");
  await w.until(`document.querySelector("[data-what=to-tasks] [role=alert]")`);
  check("no proposal yet: it says so, and takes nothing, not even the form of the request", [await words("[data-what=to-tasks] [role=alert]"), await has("[data-draft]")], ["В терминала няма предложение от „=== ЗАДАЧИ ===“ до „=== КРАЙ ===“. Поискай го от сесията или маркирай текста.", false]);
  await w.line("propose");
  await says(1, "Готово");
  await goes("[data-what=to-tasks] [role=alert]").catch(() => {});
  check("the proposal has come: the red line is gone by itself", await has("[data-what=to-tasks] [role=alert]"), false);

  console.log("From the answer to four tasks");
  check("nothing is marked: the button works, and its tip says what it takes", [await off("[data-do=create-tasks]"), await w.js(`document.querySelector("[data-do=create-tasks]").title`)], [false, "Взема последното цяло предложение от терминала, или само частта, която маркираш"]);
  await press("create-tasks");
  await appears('[data-draft="3"]');
  const block = example.slice(example.indexOf("=== ЗАДАЧИ ==="), example.indexOf("=== КРАЙ ===") + "=== КРАЙ ===".length);
  check("with nothing marked: the last whole proposal, from its first line to its last", await value("[data-field=proposal]"), block);
  // "Задачи" has just opened beside the terminal, which takes its new width a little later and
  // forgets then what is marked in it.
  const wide = () => w.js(`document.querySelector(".xterm-rows > div").offsetWidth`);
  for (let was = 0, now = await wide(); was !== now; [was, now] = [now, await wide()]) await sleep(500);
  await mark("Разгледах заданието", "Да започваме ли?");
  await press("create-tasks");
  // The four of before are still there until the new text comes.
  await w.until(`document.querySelector("[data-field=proposal]").value.startsWith("Разгледах")`);
  check("the text is that of the answer, without the margin of the terminal", (await value("[data-field=proposal]")).trim(), example.trim());
  check("four drafts, and nothing is stored", [await w.js(`[0,1,2,3].map(n=>document.querySelector('[data-draft="'+n+'"] [data-field=name]').value)`), await has("[data-is=wrong]"), await off("[data-do=approve]")], [["Каталог", "Класиране", "Проверка", "Решение"], false, true]);
  await w.picture("3-drafts");
  for (const [n, id] of [[0, 2], [1, 3], [2, 2], [3, 1]]) await pick(draft(n, "session"), id);
  await press("approve");
  await appears(task(4));
  check("one press: four tasks, and only the first may start", [await part(1), await part(2), await part(3), await part(4)], ["mayStart", "queued", "queued", "queued"]);
  check("no session got anything", [await got("claude-work"), await got("claude-personal")], [typed("") + typed("propose"), ""]);
  await w.picture("4-queue");
  await w.picture("4-queue-dark", true);
  for (const [name, wide, high] of [["usual", 1280, 820], ["small", 720, 520]]) {
    await w.size(wide, high);
    await sleep(300);
    const cut = await w.js(`[document.documentElement,...document.querySelectorAll(".places > section, .places header, [data-what=to-tasks], .tasks, .tasks *")].filter(e=>e.scrollWidth>e.clientWidth+1&&getComputedStyle(e).display!=="inline"&&!/^(INPUT|TEXTAREA)$/.test(e.tagName)).map(e=>e.tagName+"."+e.className)`);
    check(`${name} window: nothing is wider than its place`, cut, []);
    await w.picture(`4-queue-${name}`);
  }
  await w.size(1700, 1250);

  console.log("The hand-over");
  await select(1);
  await press("hand-over");
  await press("give");
  await appears("[data-task-open='1'] [role=alert]");
  check("to a session that is not started: refused, with the reason, and it may start still", [await words("[data-task-open='1'] [role=alert]"), await part(1)], ["Текстът не стигна до сесията: Сесията не работи. Пусни я и опитай пак. Задачата е върната в опашката.", "mayStart"]);
  await choose(2);
  await begin();
  await w.line("work");
  await says(2, "Работи");
  await got("claude-personal");
  await press("give");
  await becomes("[data-task-open='1'] [role=alert]", "Сесията работи сега");
  check("to one that works: refused, and it is back in the queue", [await part(1), await got("claude-personal")], ["mayStart", ""]);
  await w.picture("5-refused");
  await tell(2, "done");
  await says(2, "Готово");
  await got("claude-personal");
  await appears("[data-do=give]");
  const first = await raw("[data-is=text]");
  // Enter on the button, and held as a slow hand does.
  await w.js(`document.querySelector("[data-do=give]").focus()`);
  const down = { code: "Enter", key: "Enter", windowsVirtualKeyCode: 13, type: "keyDown", text: "\r" };
  await w.send("Input.dispatchKeyEvent", down);
  const LINE_HAS_IT = `document.activeElement===document.querySelector(".terminal textarea")`;
  for (let i = 0; i < 25; i++) {
    // As when another window takes the keyboard meanwhile: the end of the press is seen by nobody.
    if (i === 8) {
      await w.until(`!document.querySelector("[data-do=give]")`);
      await w.js(`window.dispatchEvent(new Event("blur"))`);
      await w.until(LINE_HAS_IT);
    }
    await w.send("Input.dispatchKeyEvent", { ...down, autoRepeat: true });
    await sleep(30);
  }
  await state(1, "Подадена");
  check("while Enter is held nothing is sent, also when the window lost the keyboard meanwhile", await got("claude-personal"), pasted(first));
  await w.send("Input.dispatchKeyEvent", { ...down, type: "keyUp", text: undefined });
  await w.until(LINE_HAS_IT);
  check("the text stands in its terminal, whole, and waits", [await got("claude-personal"), await w.js(`${screen}.some(r=>r.includes("Не е изпратено"))`), await w.js(`document.querySelector("[data-session='2'] [role=tab]").getAttribute("aria-selected")`), await part(1)], ["", true, "true", "handed"]);
  await w.picture("6-handed");
  await enter();
  await state(1, "Работи");
  await w.line("ask");
  await state(1, "Чака те");
  check("its question", await words("[data-task-open='1'] [data-is=question]"), "Въпрос: Отговори в сесията: разрешение за Bash");
  await go(0);
  await appears("[data-row='s2']");
  await w.picture("7-overview");
  check("it waits for him in the overview, with the name of the task", [await words("[data-row='s2'] .state"), await words("[data-row='s2'] .task"), (await words("#tab-overview")) !== null], ["Чака те: разрешение за Bash", "Каталог", true]);
  await w.click("[data-row='s2']");
  await appears("[data-task-open='1']");
  check("its row leads to it and to its session", [await has("[data-tab='1'].front"), await w.js(`document.querySelector("[data-session='2'] [role=tab]").getAttribute("aria-selected")`)], [true, "true"]);
  await w.until(`${screen}.length>2`);
  await w.line("answer");
  await state(1, "Работи");
  await w.line("result");
  await state(1, "Отговори");
  await got("claude-personal");

  console.log("The result, to the lead session");
  await mark("- 40-17, очаквам", "- шал зелен");
  await press("answer-to-lead");
  await appears("[data-field=text]");
  check("only the marked part", await value("[data-field=text]"), "- 40-17, очаквам № 40-17\n- 40 17 без тире, очаквам № 40-17\n- шал зелен, очаквам № 52-03");
  await fill("[data-field=proof]", "Преброих ги: 24");
  await fill("[data-field=files]", "бележка.md");
  await w.picture("8-result");
  await press("save");
  await appears("[data-do=give]");
  const back = await raw("[data-is=text]");
  check("to whom", (await words("[data-is=to]")).startsWith("Сесия 1 · Claude Code"));
  await got("claude-work");
  await give();
  check("the lead session has exactly this text, and no Enter", [await got("claude-work"), await got("claude-personal")], [pasted(back), ""]);
  await w.until(`document.querySelector("[data-session='1'] [aria-selected=true]")`);
  await go(0);
  await appears("[data-row='t1']");
  check("a result waits for him in the overview too", await words("[data-row='t1'] .state"), "Резултат за преглед");
  await w.click("[data-row='t1']");
  await appears("[data-task-open='1']");
  check("a condition has no proof: it cannot be accepted", [await part(1), await off("[data-do=accept]"), await part(2)], ["review", true, "queued"]);
  await press("confirm");
  await goes("[data-do=confirm]");
  await fill("[data-is=conditions] li:nth-child(2) [data-field=more-proof]", "Прочетох го.");
  await w.click("[data-is=conditions] li:nth-child(2) [data-do=prove]");
  await press("accept");
  await appears("[data-part=done]");
  await w.until(`document.querySelector(${q(task(2))})?.dataset.group==="mayStart"`);
  check("accepted: the next one may start", await part(3), "queued");

  console.log("A conversation with Codex");
  const turns = () => {
    const file = join(played, "record.jsonl");
    if (!existsSync(file)) return [];
    const all = readFileSync(file, "utf8").split("\n").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7)));
    return all.filter((m) => m.method === "turn/start").map((m) => m.params.input[0].text);
  };
  await choose(3);
  await begin();
  const second = await handOver(2);
  await w.until(`document.activeElement===document.querySelector("${COMPOSER}")`);
  await sleep(300);
  check("the text stands in its line, and nothing is sent", [await value(COMPOSER), turns(), await part(2)], [second, [], "handed"]);
  await enter();
  await state(2, "Отговори");
  check("he sent it himself, and its answer is seen", turns(), [second]);
  const say = async (line) => {
    await w.click(COMPOSER);
    await w.type(line);
    await enter();
  };
  // The place is narrow: the opened task stands over the list.
  await press("back");
  await w.click("[data-part=done] summary");
  await w.until(`document.querySelector(${q(task(1))})?.offsetHeight`);
  check("the file of the accepted task is as it was", await has(`${task(1)} [data-is=stale-row]`), false);
  writeFileSync(join(folders, "Проект 1", "бележка.md"), "Друг ред\n");
  await say("result");
  await w.until(`[...document.querySelectorAll(".talk .answer")].at(-1)?.textContent.includes("24 заявки")`);
  await appears(`${task(1)} [data-is=stale-row]`);
  check("a turn has ended: the window has looked by itself, and the accepted task says that its file is another", await words(`${task(1)} [data-is=stale-row]`), "◷ 1 файл е сменен след проверката");
  await w.click(task(2));
  await sleep(300);
  check("without a marking the button is on, and says what it takes", [await off("[data-do=answer-to-lead]"), await w.js(`document.querySelector("[data-do=answer-to-lead]").title`)], [false, "Взема последния отговор на Codex, или само частта, която маркираш"]);
  await press("answer-to-lead");
  await appears("[data-field=text]");
  const whole = await value("[data-field=text]");
  check("the whole last answer", [whole.startsWith("Готово. Прочетох тестовия експорт"), whole.endsWith("До всяка заявка стои номер.") || whole.endsWith("до всяка заявка стои номер."), whole.split("\n").length], [true, true, 7]);
  const part24 = `(()=>{const e=[...document.querySelectorAll(".talk .answer")].at(-1);const all=document.createTreeWalker(e,NodeFilter.SHOW_TEXT);let t;while((t=all.nextNode())){const at=t.data.indexOf("40-17, очаквам № 40-17");if(at>=0){const r=document.createRange();r.setStart(t,at);r.setEnd(t,at+22);getSelection().removeAllRanges();getSelection().addRange(r);return true}}return false})()`;
  await w.js(part24);
  await sleep(100);
  await press("answer-to-lead");
  check("while its form is open it is not replaced unseen", [(await words("[data-what=to-tasks] [role=alert]")).includes("вече се попълва"), await value("[data-field=text]")], [true, whole]);
  await press("cancel");
  await w.js(`getSelection().selectAllChildren([...document.querySelectorAll(".talk .answer .page")].at(-1))`);
  await sleep(100);
  await press("answer-to-lead");
  await appears("[data-field=text]");
  check("all of it marked: the same, as Codex wrote it", await value("[data-field=text]"), whole);
  await press("cancel");
  await w.js(part24);
  await sleep(100);
  await press("answer-to-lead");
  await appears("[data-field=text]");
  check("a marked part of it", await value("[data-field=text]"), "40-17, очаквам № 40-17");
  await fill("[data-field=proof]", "Проверено.");
  await press("save");
  await appears("[data-do=give]");
  await press("cancel");
  await press("confirm");
  await press("accept");
  await w.until(`document.querySelector(${q(task(3))})?.dataset.group==="mayStart"`);
  check("the lead session got nothing by itself", await got("claude-work"), "");

  console.log("A turn that fails, a stop, and a closed session");
  await handOver(3);
  await enter();
  await state(3, "Работи");
  await tell(2, "fail");
  await state(3, "Грешка: лимитът е достигнат");
  await go(0);
  check("the failure is in the overview", await texts("[data-row='s2'] .state, [data-row='s2'] .task"), ["Проверка", "Грешка: лимитът е достигнат"]);
  await w.click("[data-row='s2']");
  await appears("[data-task-open='3']");
  await w.picture("9-failed");
  const again = async (to) => {
    await press("again");
    if (to) await pick("[data-field=to]", to);
    // In a low window the button is far below the name of the task.
    await w.size(1700, 480);
    await w.js(`document.querySelector("[data-do=again-now]").scrollIntoView()`);
    const scrolled = await w.js(`document.querySelector(".one").scrollTop`);
    await press("again-now");
    await state(3, "Може да започне");
    check("after the press the name of the task and how it stands are seen", [scrolled > 0, await w.js(`document.querySelector(".one").scrollTop`)], [true, 0]);
    await w.size(1700, 1250);
  };
  await again();
  await handOver(3);
  await enter();
  await state(3, "Работи");
  await got("claude-personal");
  await press("stop");
  await press("stop-now");
  await state(3, "Спряна от теб");
  check("a stop interrupts its session, and the program goes on", [await got("claude-personal"), await w.js(standing(2))], ["\x03", "пусната · започнат разговор"]);
  await says(2, "Спряна от теб");
  await again();
  await handOver(3);
  await enter();
  await state(3, "Работи");
  await w.menu("close");
  await w.click(".ask [data-do=yes]");
  await goes(".sessions-row [data-session='2']");
  await state(3, "Спряна от теб");
  check("its session was closed: the task is stopped, and nobody else gets it", [await part(3), await words("[data-is=who]")], ["failed", "затворена сесия"]);
  await w.picture("10-closed");
  await w.click("[data-do=closed]");
  await w.click("[data-session='2'] [data-do=reopen]");
  await appears(".sessions-row [data-session='2']");
  await choose(2);
  await begin();

  console.log("The second project: Codex leads");
  await go(2);
  await add("codex-work"); // Сесия 4
  await add("claude-personal"); // Сесия 5
  await lead(4);
  await begin();
  await say("faults");
  await w.until(`document.querySelector(".talk .answer")?.textContent.includes("КРАЙ")`);
  await sleep(300);
  await press("create-tasks");
  await appears("[data-is=wrong]");
  check("a proposal with faults: each with its line, and it cannot be approved", [(await texts("[data-is=wrong] li")).length, (await texts("[data-is=wrong] li"))[1], await off("[data-do=approve]")], [6, "Ред 7 · Този ред не е от предложението и не е разбран", true]);
  await w.picture("11-faults");
  await pick(draft(0, "session"), 5);
  await say("propose");
  await w.until(`[...document.querySelectorAll(".talk .answer")].at(-1)?.textContent.includes("Решение")`);
  await sleep(300);
  await press("create-tasks");
  check("what he has worked on is not taken away by one press", [(await words("[data-what=to-tasks] [role=alert]")).includes("Натисни пак"), await has("[data-is=wrong]")], [true, true]);
  await w.type("още ");
  check("the keyboard stays in the line", await value(COMPOSER), "още ");
  await w.key("Backspace", "Backspace", 8);
  await press("create-tasks");
  await appears('[data-draft="3"]');
  check("the whole answer of Codex is the same proposal", [(await value("[data-field=proposal]")).trim() === example.trim(), await has("[data-is=wrong]")], [true, false]);
  for (const n of [0, 1, 2, 3]) await pick(draft(n, "session"), 5);
  await press("approve");
  await appears(task(8));
  await choose(5);
  await begin();
  await handOver(5);
  await enter();
  await state(5, "Работи");
  await w.line("question");
  await state(5, "Чака те");

  console.log("A project with tasks is removed");
  await go(0);
  await w.click("li[data-project='2'] [data-do=ask]");
  await appears("li[data-project='2'] [data-what=tasks]");
  check("the question says how many tasks go with it", (await words("li[data-project='2'] [data-what=tasks]")).startsWith("Задачи в него: 4."));
  await w.click("li[data-project='2'] [data-do=remove]");
  await w.until(`document.body.innerText.includes("Проектът не е махнат")`);
  await w.picture("12-refused");
  check("one waits for him: the project stays, and its programs too", [await has("[data-tab='2']"), agents().length], [true, 7]);

  console.log("What the page hears from Rust alone, and how many processes");
  await go(1);
  await w.js(`window.__TAURI_INTERNALS__.invoke("rename_session",{id:2,name:"Преименувана от Rust"})`);
  await sleep(300);
  check("(the page does not know yet)", await words("[data-session='2'] .name"), "Сесия 2");
  await tell(2, "clear");
  await becomes("[data-session='2'] .name", "Преименувана от Rust");
  check("a change that Rust made itself is heard", true);
  await w.click("footer details summary");
  await appears("[data-load=sum]");
  check("each session that runs has its row, three of Claude Code and two conversations with Codex", [await w.js(`document.querySelectorAll("[data-kind=place]").length`), agents().length], [5, 7]);
  await w.click("footer details summary");
  await w.click("#tab-overview");
  await w.click("#diagnostics");
  await appears("[data-what=tasks]");
  await sleep(2500);
  check("Диагностика: opened, with the count of each state, and the processes", [await words("[data-what=tasks]"), await words("[data-diagnostic]")], ["Отворени. готова: 2, спряна: 1, в опашката: 4, чака те: 1", "Задачи в работа: 0 · подадени: 0 · живи процеси: 7 · в опашката: 4"]);
  await w.picture("13-diagnostics");
  await w.click(".page > header button");

  console.log("A session that tells nothing: Codex in a terminal");
  await go(1);
  await add("codex-personal", "terminal"); // Сесия 6
  await begin();
  await toTasks();
  await select(3);
  await again(6);
  await handOver(3);
  await enter();
  await w.line("result");
  await w.until(`${screen}.some(r=>r.includes("шал зелен"))`);
  await sleep(500);
  check("it has the task, and nobody knows that it works", [await part(3), await words("[data-session='6'] [data-mark] span")], ["handed", "Още не се знае"]);
  await mark("- 40-17, очаквам", "- шал зелен");
  await press("answer-to-lead");
  await appears("[data-field=text]");
  await fill("[data-field=proof]", "Прочетох го.");
  await press("save");
  await appears("[data-do=give]");
  await press("cancel");
  check("with what he marks it goes on all the same", await part(3), "review");

  console.log("Closed with work in it, and a new start");
  await again(2);
  await handOver(3);
  await state(3, "Подадена");
  await got("claude-personal");
  await got("claude-work");
  const before = turns().length;
  let running = agents();
  w.cross();
  await appears("[data-do=close-all]");
  await w.picture("14-closing");
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  check("nothing is left running", await left(running), []);
  check("the picture was told first that the window ends", existsSync(join(data, "told-late")), false);
  console.log(`     in the data folder: ${readdirSync(data).join(", ")}`);
  const inData = readdirSync(data, { recursive: true, withFileTypes: true }).filter((f) => f.isFile() && !f.parentPath.includes("profiles"));
  // The programs of WebView2 end a little after the window, and take their lock files with them.
  const bytes = (f) => {
    try {
      return readFileSync(join(f.parentPath, f.name));
    } catch (e) {
      if (e.code === "ENOENT") return Buffer.alloc(0);
      throw e;
    }
  };
  const holding = (what) => inData.filter((f) => ["utf8", "utf16le"].some((how) => bytes(f).includes(Buffer.from(what, how)))).map((f) => f.name);
  // What a session wrote is in its own kept text too.
  const others = (what) => holding(what).filter((name) => !name.startsWith("tasks") && !/^(terminal|codex)-session-\d+\.kept$/.test(name));
  check("the texts of the tasks are in their database, and else only in what the sessions showed", [holding("тестовия експорт").length > 0, others("тестовия експорт"), others("Преброих ги"), others("Щъркел")], [true, [], [], []]);
  w = await open(data, variables);
  await w.size(1700, 1250);
  await go(1);
  await toTasks();
  check("the lead session and the tasks are there", [await has("[data-session='1'] .lead"), await w.js(`[...document.querySelectorAll("[data-task]")].map(e=>[e.dataset.task,e.dataset.group])`), await words("[data-part=done] summary")], [true, [["3", "failed"], ["4", "queued"]], "Готови 2"]);
  await state(3, "Задачата беше прекъсната при затварянето");
  await w.picture("15-restart");
  check("nothing runs and nothing was handed over", [agents().length, await got("claude-personal"), await got("claude-work"), turns().length], [0, "", "", before]);
  await go(0);
  console.log(`     ${q(await texts("[data-row]"))}`);
  await w.picture("16-restart-overview");
  await w.click("[data-row='t3']");
  await appears("[data-task-open='3']");
  check("what was interrupted is in the overview, and leads to its task", true);
  await go(2);
  await toTasks();
  await state(5, "Задачата беше прекъсната при затварянето, докато чакаше твоя отговор");
  check("its row asks for no answer any more", await has("[data-task='5'] .more"), false);
  await go(0);
  check("what waited for an answer is cut, and nobody waits for the user", [await has("h3[data-part=waits]"), await has("h3[data-part=failed]"), titleOf(w.pid)], [false, true, NAME]);

  console.log("The project is removed, now that nothing of it is in work");
  await w.click("li[data-project='2'] [data-do=ask]");
  await appears("li[data-project='2'] [data-what=tasks]");
  await w.click("li[data-project='2'] [data-do=remove]");
  await goes("li[data-project='2']");
  await w.click("#diagnostics");
  await appears("[data-what=tasks]");
  check("its tasks went with it", await words("[data-what=tasks]"), "Отворени. готова: 2, спряна: 1, в опашката: 1");
  await w.click(".page > header button");

  console.log("A sudden end");
  await go(1);
  await toTasks();
  await choose(2);
  await begin();
  await select(3);
  await again();
  await handOver(3);
  await enter();
  await state(3, "Работи");
  await got("claude-personal");
  running = agents();
  w.stop();
  await w.gone();
  check("nothing is left running", await left(running), []);
  w = await open(data, variables);
  await w.size(1700, 1250);
  await go(1);
  await toTasks();
  await state(3, "Задачата беше прекъсната при затварянето");
  check("the tasks are there, what was in work is interrupted, and nobody got anything", [await w.js(`[...document.querySelectorAll("[data-task]")].map(e=>[e.dataset.task,e.dataset.group])`), await got("claude-personal")], [[["3", "failed"], ["4", "queued"]], ""]);

  console.log("A proposal that is not approved, and a closing");
  await choose(1);
  await begin();
  await w.line("propose");
  // In a terminal the button is never pale: without the whole proposal it only says that there is none.
  await w.until(`${screen}.some(r=>r.includes("=== КРАЙ ==="))`);
  await sleep(500);
  await press("create-tasks");
  await appears('[data-draft="3"]');
  await fill(draft(0, "name"), "Каталог с поправка");
  await sleep(500);
  w.cross();
  await appears("[data-what=proposals]");
  check("the question at closing names it and its project, and says that it stays", await words("[data-what=proposals]"), "1 предложение за задачи не е одобрено: в „Проект 1“. Остава с поправките ти и ще е тук, когато отвориш пак.");
  await w.picture("18-closing-proposal");
  await w.picture("18-closing-proposal-dark", true);
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  w = await open(data, variables);
  await w.size(1700, 1250);
  await go(1);
  await toTasks();
  await appears('[data-draft="3"]');
  check("after the start it is there with the correction, and nothing was approved", [await value(draft(0, "name")), await got("claude-personal")], ["Каталог с поправка", ""]);
  await go(0);
  await w.click("li[data-project='1'] [data-do=ask]");
  await appears("li[data-project='1'] [data-what=proposal]");
  check("the question before the project is removed names the proposal too", await words("li[data-project='1'] [data-what=proposal]"), "Предложение за задачи, което не е одобрено. То ще се изтрие, заедно с поправките ти.");
  await w.close();

  console.log("Tasks that cannot be opened");
  const base = join(data, "tasks.sqlite");
  for (const more of ["-wal", "-shm"]) if (existsSync(base + more)) renameSync(base + more, `${base}${more}.aside`);
  writeFileSync(base, "Това не е база данни. ".repeat(500));
  const damaged = readFileSync(base);
  w = await open(data, variables);
  await w.size(1700, 1250);
  await go(1);
  // The tasks stood there at the closing.
  await appears("[data-what=no-tasks]");
  check("the window opens, and the place says why there are no tasks", await words("[data-what=no-tasks]"), "Записът на задачите не може да се прочете. Нищо не е променено в него.");
  await choose(1);
  await begin();
  await says(1, "Още не се знае");
  await w.line("work");
  await says(1, "Работи");
  check("the sessions work, and offer nothing for the tasks", await has("[data-what=to-tasks]"), false);
  await w.picture("17-damaged");
  await w.line("exit 0");
  await says(1, "Приключила");
  await go(0);
  await w.click("#diagnostics");
  await appears("[data-what=tasks]");
  check("Диагностика says it too", await words("[data-what=tasks]"), "Не са отворени: Записът на задачите не може да се прочете. Нищо не е променено в него.");
  await w.close();
  check("the file is as it was", readFileSync(base).equals(damaged));
});
