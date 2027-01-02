// The shared table, in the window: `npm run trial:table`. Two sessions of Claude Code and two of
// Codex, each in a terminal and in a conversation. All are stand-ins, from a folder that is the
// only one in PATH with programs in it, and no model is asked. What a session in a terminal would
// write into the file of the table, this trial writes in its place.
import { appendFileSync, copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { measureHere, SEVEN } from "./contrast.mjs";
import { began, built, check, family, left, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const START = "article [data-do=start]";
const COMPOSER = ".panel .write textarea";
/** The text from before the closing has the same words. */
const RUNS = `${began} && ${screen}.some(r=>r.includes("[takes a paste]"))`;
/** Session 1 to 4, in this order. */
const WHO = [["claude-work", "terminal"], ["claude-personal", "conversation"], ["codex-personal", "terminal"], ["codex-work", "conversation"]];
/** By these words each text is known, wherever it lies. The first ones are only for Claude. */
const [ASKED, CLAUDE, LATER, CODEX, UNSENT] = ["глухарче-17", "папратка-23", "кимион-41", "чубрица-97", "мащерка-03"];
const last = "[data-section]:last-of-type";
const seat = (n) => `.table [data-seat="${n}"]`;
const pasted = (what) => `\x1b[200~${what.replaceAll("\n", "\r")}\x1b[201~`;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of [1, 2, 3]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(programs, "desk-claude-plays.exe"));
  const home = (account) => join(data, "profiles", account);
  for (const [account, way] of WHO) if (way === "terminal") writeFileSync(join(home(account), "received.txt"), "");
  writeFileSync(join(home("claude-personal"), "stand-in.txt"), "started commands remembers");
  writeFileSync(join(home("codex-work"), "stand-in.txt"), "record started");

  /** Everything that the program of a session was given, from its first start on, as it came. */
  const given = (id) => {
    const [account, way] = WHO[id - 1];
    const file = join(home(account), way === "terminal" ? "received.txt" : "record.jsonl");
    return existsSync(file) ? readFileSync(file, "utf8") : "";
  };
  /** The turns that a conversation was sent. */
  const sent = (id) => {
    const all = given(id);
    const lines = all.slice(0, all.lastIndexOf("\n") + 1).split("\n").filter(Boolean);
    const said = (content) => [content].flat().map((part) => part.text ?? part).join("");
    if (id === 2) return lines.map((l) => JSON.parse(l)).filter((m) => m.type === "user").map((m) => said(m.message.content));
    return lines.filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7))).filter((m) => m.method === "turn/start").map((m) => said(m.params.input));
  };
  const seen = {};
  /** What a session in a terminal got since the last time. A moment is given to what is late. */
  const got = async (id) => {
    await sleep(300);
    const all = given(id);
    const now = all.slice(seen[id] ?? 0);
    seen[id] = all.length;
    return now;
  };
  const tables = (n = 1) => join(folders, `Проект ${n}`, "shared-tables");
  const files = (n = 1) => (existsSync(tables(n)) ? readdirSync(tables(n)).sort() : []);
  const disk = (file) => readFileSync(join(tables(), file), "utf8");
  const page = (n = 1) => {
    const file = join(data, "tables", `page-${n}.json`);
    return existsSync(file) ? readFileSync(file, "utf8") : "";
  };
  /** A session in a terminal writes its part, with the line for the end. */
  const writes = (file, number, what) => appendFileSync(join(tables(), file), `\n${what}\n\nКрай на ход ${number}.\n`);

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = async () => {
    w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
    await w.size(1700, 1250);
  };
  let w;
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|desk-(codex|claude)-.*)\.exe$/i.test(p.name));
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const count = (selector) => w.js(`document.querySelectorAll(${q(selector)}).length`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const texts = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
  const raw = (selector) => w.js(`document.querySelector(${q(selector)})?.textContent`);
  const value = (selector) => w.js(`document.querySelector(${q(selector)})?.value`);
  const off = (selector) => w.js(`document.querySelector(${q(selector)})?.disabled`);
  const becomes = (selector, what) => w.until(`document.querySelector(${q(selector)})?.innerText.includes(${q(what)})`);
  const go = (n) => w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  const enter = () => w.key("Enter", "Enter", 13);
  /** A button that is not on: the trial would press nothing and see nothing wrong. */
  const press = async (what) => {
    const selector = what.startsWith("[") || what.includes(" ") ? what : `[data-do="${what}"]`;
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const fill = async (selector, what) => {
    await w.js(`document.querySelector(${q(selector)}).focus()`);
    await w.key("KeyA", "a", 65, 2);
    await w.type(what);
  };
  /** „Промени“, and which of the three behind „Заедно“ is on. */
  const pressed = async () => {
    await w.click(".wide [data-do=together]");
    const on = await w.js(`[document.querySelector(".wide [data-do=changes]").ariaPressed,document.querySelector(".wide [data-do=together]").ariaPressed,...[...document.querySelectorAll("[role=menu]:popover-open [data-do][aria-checked=true]")].map(e=>e.dataset.do)]`);
    await w.key("Escape", "Escape", 27);
    return on;
  };
  const agree = async () => {
    await press('dialog [data-do="act"]');
    await goes("dialog");
  };
  const front = `document.querySelector(".sessions-row [role=tab][aria-selected=true]")?.closest("[data-session]")?.dataset.session`;
  const keyboard = `!!document.activeElement?.closest(".terminal, .talk")`;
  const begin = async (id) => {
    await w.choose(id);
    await press(START);
    if (WHO[id - 1][1] === "terminal") return w.until(RUNS);
    await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
    if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
    await appears(".panel[data-ready=true]");
  };
  /** A word that the user types in the terminal of a session. */
  const tell = async (id, word) => {
    await w.choose(id);
    await w.click(".xterm-screen");
    await w.line(word);
  };
  /** A new table with these sessions; a question about two makers is left open. */
  const lay = async (question, sessions) => {
    if (await has(".tables [data-do=back]")) await press(".tables [data-do=back]");
    await press(".tables [data-do=new]");
    await fill("[data-field=question]", question);
    for (const id of sessions) await w.click(`[data-seat="${id}"]`);
    await press(".tables [data-do=begin]");
  };
  /** Opens „Ход“ for a seat and answers with the text that would go. */
  const turn = async (n) => {
    await press(`${seat(n)} [data-do="give"]`);
    await appears("dialog [data-is=text]");
    return raw("dialog [data-is=text]");
  };
  const ended = () => goes(".table [data-is=turn]");
  /** What goes out at the side of the table. */
  const out = () => w.js(`(()=>{const edge=document.querySelector(".tables").getBoundingClientRect().right;return [...document.querySelectorAll(".tables *")].filter(e=>!e.closest(".text")&&e.checkVisibility()&&e.getBoundingClientRect().right>edge+1).map(e=>e.className||e.tagName)})()`);

  /** Whether each of the three buttons, „Табло“, „Промени“ and „Заедно“, is seen whole. */
  const whole = () => w.js(`(()=>{const row=document.querySelector(".wide").parentElement.getBoundingClientRect();return [...document.querySelectorAll(".wide button")].map(b=>{const r=b.getBoundingClientRect();return r.width>0&&r.left>=row.left-1&&r.right<=innerWidth+1&&b.scrollWidth<=b.clientWidth+1})})()`);

  await start();

  console.log("Where „Маса“ is");
  await go(1);
  await appears(".wide [data-do=together]");
  check("„Маса“ is behind „Заедно“, and nothing is on", [await words(".wide [data-do=together]"), await pressed()], ["Заедно ▾", ["false", "false"]]);
  await w.beside("table");
  await becomes(".tables", "Още няма маси");
  check("one press opens it in the place of the editor", [await pressed(), await texts(".places h2")], [["false", "true", "table"], ["Файлове", "Маса"]]);
  await press(".tables [data-do=new]");
  check("without two sessions it says what is missing", (await words(".tables form fieldset")).includes("В този проект няма две сесии"));
  await press(".tables [data-do=cancel]");
  await w.beside("tasks");
  await goes(".tables");
  check("it is one of the three at a time", await pressed(), ["false", "true", "tasks"]);
  await w.beside("table");
  await appears(".tables");
  check("no folder is made before the first table", [existsSync(tables()), files(2)], [false, []]);

  console.log("The seats are the real sessions");
  for (const [account, way] of WHO) await w.make(account, way);
  await begin(1);
  await begin(2);
  await press(".tables [data-do=new]");
  const label = (id) => words(`.tables label:has([data-seat="${id}"])`);
  const starts = [];
  for (const id of [1, 2, 3, 4]) starts.push((await label(id)).split(" · ").slice(0, 3).join(" · "));
  check("each with its program, its account and the maker of its model", starts.map((s) => s.replace(/(Anthropic|OpenAI).*/, "$1")), ["Сесия 1 Claude Code · Служебен · Anthropic", "Сесия 2 Claude Code · Личен · Anthropic", "Сесия 3 Codex · Личен · OpenAI", "Сесия 4 Codex · Служебен · OpenAI"]);
  check("a conversation with Codex that has not said that it may write in the project is taken as one that may not", [(await label(4)).includes("не пише във файлове"), (await label(2)).includes("не пише във файлове")], [true, false]);
  check("no address of a person is anywhere on the page", (await words(".tables")).includes("@"), false);
  await w.picture("1-new-table");
  await press(".tables [data-do=cancel]");

  console.log("A table of one maker, and its first turn, in a terminal");
  await lay(`Откъде да започнем с търсенето в каталога? ${ASKED}`, [1, 2]);
  await appears("[data-top]");
  const [one] = files();
  check("there is no question about makers, and one file, by its date", [await has("[data-dialog=makers]"), files().length, /^\d{4}-\d\d-\d\d-\d{4}\.md$/.test(one)], [false, 1, true]);
  await got(1);
  await w.choose(2);
  let shown = await turn(0);
  check("„Ход“ shows the text first, and nothing goes", [shown.includes(join(tables(), one)), await got(1), sent(2)], [true, "", []]);
  await agree();
  await w.until(`${front}==="1"`);
  check("his press puts exactly this text in the line of the session, without Enter, and the keyboard is there", [await got(1), await w.js(keyboard)], [pasted(shown), true]);
  check("the table says what is left for him", (await words("[data-is=turn] [role=status]")).startsWith("Текстът е поставен в сесията. Натисни Enter там."));
  await w.picture("2-turn-in-terminal");
  await enter();
  await becomes("[data-is=turn] [data-is=stands]", "Работи");
  check("his Enter sends it, and the seat says that it works", await got(1), "\r");
  writes(one, 1, `Предлагам да започнем от номерата. ${CLAUDE}`);
  await ended();
  check("its part comes by itself, and the turn is over", [(await words(last)).includes(CLAUDE), (await words("[data-is=about]")).startsWith("1 ход.")], [true, true]);
  await tell(1, "done");
  await becomes(`${seat(0)} [data-is=stands]`, "Готово");

  console.log("A turn in a conversation with Claude Code");
  shown = await turn(1);
  await agree();
  await w.until(`${front}==="2"`);
  await w.until(`document.activeElement===document.querySelector("${COMPOSER}")`);
  await sleep(300);
  check("the text stands in its line, and nothing is sent", [await value(COMPOSER), sent(2)], [shown, []]);
  await enter();
  await w.until(`document.querySelector('[data-session="2"] [data-mark][data-class="over"]')`);
  check("he sends it", sent(2), [shown]);
  await w.type("result");
  await enter();
  await w.until(`[...document.querySelectorAll(".panel .list")].at(-1)?.innerText.includes("24 заявки")`);
  await w.until(`document.querySelector('[data-session="2"] [data-mark][data-class="over"]')`);
  await w.choose(1);
  await press("[data-is=turn] [data-do=answer]");
  await w.until(`document.querySelector("[data-field=answer]")?.value.includes("24 заявки")`);
  const answer = await value("[data-field=answer]");
  check("its last answer is whole, from another tab too, and is not yet on the table", [answer.startsWith("Готово."), answer.endsWith("стои номер."), disk(one).includes("24 заявки")], [true, true, false]);
  await w.picture("3-answer");
  await agree();
  await ended();
  check("at his press it stands under its heading, with the end", disk(one).trimEnd().endsWith(`${answer}\n\nКрай на ход 2.`));

  console.log("How a session stands, at its seat");
  await tell(1, "ask");
  await becomes(`${seat(0)} [data-is=stands]`, "Чака");
  check("one that waits for his permission gets no turn, and the seat says why", [await words(`${seat(0)} [data-is=not-now]`), await has(`${seat(0)} [data-do=give]`)], ["Сесията чака твой отговор. Първо ѝ отговори: текст, поставен сега, може да мине за него.", false]);
  await w.picture("4-waits");
  await w.choose(2);
  await press(`${seat(0)} [data-do=go]`);
  await w.until(`${front}==="1"`);
  await tell(1, "answer");
  await becomes(`${seat(0)} [data-is=stands]`, "Работи");
  await got(1);
  shown = await turn(0);
  check("one that works can get one, and he is told that it will wait", [await words("dialog [data-is=works-now]"), await off("dialog [data-do=act]")], ["Сесията работи. Текстът ще стои на реда ѝ, докато свърши.", false]);
  await agree();
  check("then it stands in its line, not sent", await got(1), pasted(shown));
  await enter();
  await press("[data-is=turn] [data-do=stop]");
  await ended();
  check("a turn that he ends is told in the file", disk(one).trimEnd().split("\n").at(-1).startsWith("Без отговор."));
  await tell(1, "done");
  await becomes(`${seat(0)} [data-is=stands]`, "Готово");

  console.log("Two makers at one table");
  const before = [given(3), given(4)];
  const TWO = "Какво да променим в каталога първо?";
  await lay(TWO, [1, 3, 4]);
  await appears("[data-dialog=makers]");
  check("the question names both, and no program of Codex has got anything", [(await words("[data-dialog=makers]")).includes("Anthropic и OpenAI"), before], [true, ["", ""]]);
  await w.picture("5-makers");
  await w.picture("5-makers-dark", true);
  await press("dialog [data-do=cancel]");
  await goes("dialog");
  check("without his yes there is no table", files(), [one]);
  await press(".tables [data-do=begin]");
  await agree();
  await appears("[data-top]");
  await w.until(`document.querySelector("[data-top]").innerText.includes(${q(TWO)})`);
  // Two tables of one minute have the same name but for a number.
  const two = files().find((f) => f !== one);
  check("with it there is one, and the page says that he allowed it", [files().length, await has("[data-is=allowed]")], [2, true]);
  check("a session that is not started gets no turn", await words(`${seat(1)} [data-is=not-now]`), "Сесията не е пусната. Пусни я и се върни за хода.");
  await begin(3);
  await begin(4);
  await w.until(`!document.querySelector('${seat(1)} [data-is=not-now]') && !document.querySelector('${seat(2)} [data-is=not-now]')`);
  await turn(0);
  await agree();
  await enter();
  writes(two, 1, `Първо номерата. ${CLAUDE}`);
  await ended();
  await tell(1, "done");
  await got(3);
  shown = await turn(1);
  await agree();
  await w.until(`${front}==="3"`);
  check("Codex in a terminal gets its turn, and he sends it", await got(3), pasted(shown));
  await enter();
  writes(two, 2, `Съгласен съм, но първо снимките. ${CODEX}`);
  await ended();
  shown = await turn(2);
  check("one that may not write is told to answer in the conversation", shown.includes("Не записвай нищо във файла."));
  await agree();
  await w.until(`${front}==="4" && document.activeElement===document.querySelector("${COMPOSER}")`);
  await sleep(300);
  check("in a conversation with Codex too it stands in the line, not sent", [await value(COMPOSER), sent(4)], [shown, []]);
  await enter();
  await w.until(`document.querySelector(".talk .answer")?.innerText.includes("добре")`);
  check("he sends it", sent(4), [shown]);
  await press("[data-is=turn] [data-do=answer]");
  await w.until(`document.querySelector("[data-field=answer]")?.value`);
  check("the answer of Codex by his button", await value("[data-field=answer]"), "добре");
  await agree();
  await ended();
  check("three turns, each under its heading", (disk(two).match(/^## Ход \d · Сесия \d/gm) ?? []), ["## Ход 1 · Сесия 1", "## Ход 2 · Сесия 3", "## Ход 3 · Сесия 4"]);
  await turn(0);
  await w.click("dialog [data-do=news]");
  await w.until(`document.querySelector("dialog [data-is=text]").textContent.includes(${q(CODEX)})`);
  shown = await raw("dialog [data-is=text]");
  await got(1);
  await agree();
  await w.until(`${front}==="1"`);
  check("with his tick the words of the other maker stand as a quotation, and what is shown is what goes", [shown.split("\n").find((l) => l.includes(CODEX))?.startsWith(">"), await got(1)], [true, pasted(shown)]);
  await enter();
  writes(two, 4, "И аз съм съгласен.");
  await ended();
  await tell(1, "done");
  await w.picture("6-two-makers");
  await w.picture("6-two-makers-dark", true);

  console.log("The page in the nine looks, light and dark");
  const was = await w.js("(({colours,theme})=>({colours,theme}))(window.deskAppearance)");
  const wear = async (look) => {
    await w.click("[data-do=look]");
    await appears("#look-choice:popover-open");
    for (const [what, value] of Object.entries(look)) {
      const field = `#look-choice input[name=${what}][value="${value}"]`;
      if (!(await w.js(`document.querySelector(${q(field)}).checked`))) await w.click(field);
      await w.until(`document.querySelector(${q(field)}).checked`);
    }
    await w.key("Escape", "Escape", 27);
    await goes("#look-choice:popover-open");
    await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1249 });
    await sleep(300);
  };
  const measured = [];
  for (const colours of ["modern", "2026", ...SEVEN])
    for (const theme of ["light", "dark"]) {
      await wear({ colours, theme });
      const here = `${colours}, ${theme}`;
      const { least, texts: many, window: weak } = await measureHere(w, here);
      measured.push(`${here}: ${many} texts, ${least}`);
      check(`${here}: every text of the page has a contrast of 4.5 or more, nothing goes out at the side, the three buttons are whole`, [weak, await out(), await whole()], [[], [], [true, true, true]]);
      await w.picture(`look-${colours}-${theme}`);
    }
  console.log(`     ${measured.join("; ")}`);
  await wear(was);

  console.log("„Изключи“, also in the middle of a turn");
  await turn(1);
  await agree();
  await press("[data-do=forbid]");
  await appears("[data-is=barred]");
  const held = [given(3), given(4)];
  await press("[data-is=turn] [data-do=again]");
  await appears("dialog [role=alert]");
  check("the text of the turn is not shown and not given again, nor any quotation", [await has("dialog [data-is=text]"), await has("dialog [data-do=news]"), await off("dialog [data-do=act]")], [false, false, true]);
  await press("dialog [data-do=cancel]");
  await goes("dialog");
  await press("[data-is=turn] [data-do=stop]");
  await ended();
  check("no seat of this table gets a turn", [await count(".table [data-do=give]"), await count(".table [data-do=give]:disabled")], [3, 3]);
  await w.picture("7-barred");
  await press(".tables [data-do=back]");
  await w.click(`[data-table="${one}"]`);
  await fill("[data-field=line]", `Мисли и за снимките. ${LATER}`);
  await press("[data-do=line]");
  await becomes(last, LATER);
  await turn(0);
  await agree();
  await enter();
  writes(one, 4, `Снимките са след номерата. ${LATER}`);
  await ended();
  await tell(1, "done");
  check("the table of one maker goes on, and Codex has got nothing since", [given(3), given(4)], held);
  check("no word of the table of Claude is in anything that Codex ever got", [3, 4].map((id) => [ASKED, LATER, "24 заявки"].filter((word) => given(id).includes(word))), [[], []]);
  await go(2);
  await w.beside("table");
  await appears(".tables");
  await w.make("claude-work", "terminal");
  await w.make("codex-personal", "terminal");
  await lay("Друг проект", [5, 6]);
  await appears("[data-dialog=makers]");
  check("in another project he is asked anew", [await has("[data-is=allowed]"), files(2)], [false, []]);
  await agree();
  await appears("[data-top]");

  console.log("From the keyboard, and in a small window");
  await go(1);
  await w.beside("tasks");
  await w.key("KeyK", "k", 75, 2);
  await w.until(`document.activeElement?.matches("dialog[open] input")`);
  await w.type("маса");
  await sleep(200);
  check("Ctrl+K finds it, of the project in front first", (await texts("#found [data-found]")).map((t) => t.split(" · ")[0]).filter((t) => t.startsWith("Маса")), ["Маса в проекта Проект 1", "Маса в проекта Проект 2", "Маса в проекта Проект 3"]);
  await enter();
  await appears(".tables");
  check("and Enter opens it", await pressed(), ["false", "true", "table"]);
  await w.menu("beside", "session-3");
  await w.until(`document.querySelectorAll("[data-half]").length===2`);
  for (const [width, height] of [[1200, 800], [720, 520]]) {
    await w.size(width, height);
    await sleep(200);
    check(`${width} by ${height}, two sessions side by side: nothing of the table goes out at the side`, await out(), []);
    check("and the three buttons are whole in the row", await whole(), [true, true, true]);
    await w.picture(`8-${width}`);
  }
  await w.size(1700, 1250);

  console.log("A closed session");
  await w.choose(2);
  await w.menu("close");
  if (await has(".ask [data-do=yes]")) await press(".ask [data-do=yes]");
  await goes(".sessions-row [data-session='2']");
  await appears(`${seat(1)} select`);
  check("its seat says so, and waits for another of the same kind", [await words(`${seat(1)} select option`), await has(`${seat(1)} [data-do=give]`)], ["Сесията е затворена", false]);
  await w.picture("9-closed");

  console.log("After a restart");
  await fill("[data-field=line]", `Още не е на масата: ${UNSENT}`);
  const then = [1, 2, 3, 4].map(given);
  let running = agents();
  w.cross();
  await appears("[data-do=close-all]");
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  check("nothing is left running", await left(running), []);
  await start();
  await appears(".tables [data-top]");
  await w.until(`document.querySelector("[data-field=line]")?.value`);
  check("it is open with no press, on the same table, with what he had typed", [await pressed(), (await words("[data-top]")).includes(ASKED), await value("[data-field=line]")], [["false", "true", "table"], true, `Още не е на масата: ${UNSENT}`]);
  check("nothing runs, nothing was given, and its seat says that it is not started", [agents().length, [1, 2, 3, 4].map(given).map((now, i) => now === then[i]), await words(`${seat(0)} [data-is=not-now]`)], [0, [true, true, true, true], "Сесията не е пусната. Пусни я и се върни за хода."]);
  await w.picture("10-restart");
  await w.picture("10-restart-dark", true);

  console.log("A project with a table is removed");
  await go(2);
  await appears("[data-field=line]");
  await fill("[data-field=line]", `Още не е никъде: ${UNSENT}`);
  await w.until(`document.querySelector("[data-field=line]").value.includes(${q(UNSENT)})`);
  // At once: the page writes it a moment later by itself.
  await go(0);
  await w.ofProject(2, "remove");
  await appears("li[data-project='2'] [data-what=table]");
  check("the question says that what he typed goes, and that the tables stay", await words("li[data-project='2'] [data-what=table]"), "Написано в „Маса“, което не е на никоя маса. То ще се изтрие. Самите маси са файлове в папката и остават.");
  await w.picture("11-removed");
  await press("li[data-project='2'] [data-do=remove]");
  await goes("li[data-project='2']");
  await sleep(1000);
  // The page asks for it to go when the sessions have ended, and each of those answers can be late.
  for (let i = 0; i < 200 && page(2); i++) await sleep(50);
  check("its table stays in its folder, and the program keeps nothing of it", [files(2).length, page(2)], [1, ""]);
  await go(1);

  console.log("„Пази текста“ is switched off");
  check("before it, what he had typed was in the folder of the program", page().includes(UNSENT));
  const box = ".settings input[name=keep-texts]";
  await w.page("#settings");
  await w.click(box);
  await w.until(`document.querySelector(".settings [data-do=texts-off]") || !document.querySelector("${box}").checked`);
  if (await has(".settings [data-do=texts-off]")) await press(".settings [data-do=texts-off]");
  await w.until(`document.querySelector("${box}").checked===false`);
  await w.click(".settings [data-do=back]");
  await appears("[data-field=line]");
  await fill("[data-field=line]", `И това не е: ${UNSENT}`);
  await sleep(1200);
  check("then only which table is open is kept", [page().includes(UNSENT), page().includes(one)], [false, true]);

  console.log("Closed with the page off");
  await w.beside("table");
  await goes(".tables");
  await sleep(300);
  await w.close();
  await start();
  await appears(".wide [data-do=together]");
  await sleep(500);
  check("then it stays off", [await pressed(), await has(".tables")], [["false", "false"], false]);

  console.log("His first table, by the words of the page for him in the report");
  /** What a person finds by its words, and presses. */
  const by = async (words, inside = "body", kind = "button") => {
    const it = `[...document.querySelectorAll(${q(`${inside} ${kind}`)})].find(b=>b.checkVisibility()&&b.innerText.replace(/\\s+/g," ").trim().startsWith(${q(words)}))`;
    await w.until(`${it} && !${it}.disabled`);
    await w.js(`document.querySelectorAll("[data-trial]").forEach(e=>delete e.dataset.trial),${it}.dataset.trial="here"`);
    await w.click("[data-trial=here]");
  };
  await go(0);
  await w.click("li[data-project='3'] .open");
  // 1. Two sessions: the sign, the account, „Пусни“.
  const ids = [];
  for (const [account, way] of WHO.slice(0, 2)) {
    ids.push(await w.make(account, way));
    await by("Пусни", "article");
    await w.until(way === "terminal" ? RUNS : `document.querySelector(".panel[data-ready=true]")||document.querySelector("[data-is=trust]")`);
    if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
  }
  await by("Заедно", ".wide"); // 2: „Отвори „Заедно“, после „Маса““
  await by("Маса", "[role=menu]:popover-open", "[data-do]");
  await by("Нова маса", ".tables"); // 3
  await fill("[data-field=question]", "Какво да направим първо?"); // 4
  for (const n of [1, 2]) await by(`Сесия ${n}`, ".tables", "label"); // 5
  await by("Сложи масата", ".tables"); // 6
  await by("Дай ход…", ".tables"); // 7
  await by("Подай хода", "dialog"); // 8
  await w.until(`${front}===${q(String(ids[0]))} && ${keyboard}`);
  await sleep(300);
  await enter(); // 9
  const third = files(3)[0];
  appendFileSync(join(tables(3), third), "\nПърво снимките.\n\nКрай на ход 1.\n");
  await ended();
  await w.until(`document.querySelectorAll('.tables [data-do=give]').length===2`);
  await press(`${seat(1)} [data-do=give]`); // 10: the same for the second
  await by("Подай хода", "dialog");
  await w.until(`${front}===${q(String(ids[1]))} && document.activeElement===document.querySelector("${COMPOSER}")`);
  await sleep(300);
  await enter();
  await w.until(`document.querySelector('[data-session="${ids[1]}"] [data-mark][data-class="over"]')`);
  await by("Сложи отговора…", ".tables");
  await w.until(`document.querySelector("[data-field=answer]")?.value`);
  await by("Запиши на масата", "dialog");
  await ended();
  check("his first table has two parts, by the steps of „Помощ“", (readFileSync(join(tables(3), third), "utf8").match(/^## Ход \d/gm) ?? []), ["## Ход 1", "## Ход 2"]);
  await w.picture("12-first-table");
});
