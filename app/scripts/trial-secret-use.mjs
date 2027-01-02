// A session asks for a secret in the main window: `npm run trial:secret-use`. The secrets are made up;
// `desk-secret` and the window are the real programs. Before each stand-in for Claude Code and Codex
// stands `desk-secret-stand-in`, under its name: it starts it, and beside it runs in the session what this
// trial orders, as the real one would run a command by itself. The window is on a desktop that nobody
// sees; the notices of Windows go to a file. What the question does by itself, button by button, is tried
// in panels/secret-use/scripts/trial.mjs.
//   node scripts/trial-secret-use.mjs [folder for pictures]
import { spawn } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { measureHere, SEVEN } from "./contrast.mjs";
import { began, built, check, family, left, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const CTRL_SHIFT = 10;
const SHOP = "example-shop-key-not-real";
const NEWS = "example-news-key-not-real";
const FOR_ALL = "example-common-key-not-real";
const COMMON = "Общ ключ";
const VALUES = [SHOP, NEWS, FOR_ALL];
const START = "article [data-do=start]";
const WORD = "PROJECT_DESK_SESSION";
const REFUSED = 125;
/** So long nobody can answer after a question came or a box went away, and a little more. */
const SECOND = 1300;

const filesIn = (at) => readdirSync(at, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? filesIn(join(at, e.name)) : [join(at, e.name)]));
const shapes = (words) => words.flatMap((v) => [Buffer.from(v), Buffer.from(v, "utf16le"), Buffer.from(Buffer.from(v).toString("base64").slice(0, -4))]);

await trial(async () => {
  const [data, folders, programs, commands] = ["данни", "Моите проекти", "програми", "команди"].map((n) => join(place, n));
  for (const name of ["Магазин", "Списание"]) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  const real = join(programs, "real");
  mkdirSync(real);
  mkdirSync(commands);
  for (const name of ["claude.exe", "codex.exe", "desk-codex-stand-in.exe"]) renameSync(join(programs, name), join(real, name));
  copyFileSync(join(built, "desk-test-client.exe"), join(real, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(real, "desk-claude-plays.exe"));
  const plays = join(built, "desk-secret-stand-in.exe");
  for (const name of ["claude.exe", "codex.exe", "desk-claude-stand-in.exe"]) copyFileSync(plays, join(programs, name));
  const shop = join(commands, "shop.exe");
  copyFileSync(plays, shop);
  writeFileSync(join(data, "profiles/claude-work/stand-in.txt"), "started commands remembers");
  // With it the stand-in in a terminal writes down every key that it gets.
  const typed = join(data, "profiles/claude-work/received.txt");
  writeFileSync(typed, "");

  // ---------------------------------------------------------------- the sessions, from inside
  const asks = join(programs, "asks");
  const known = new Set();
  /** The start that was not seen yet: its number, its folder, its account and its PATH. */
  const comes = async () => {
    for (let i = 0; i < 400; i++) {
      const all = existsSync(asks) ? readdirSync(asks).filter((n) => /^\d+\.json$/.test(n) && !known.has(n)) : [];
      if (all.length === 1) {
        await sleep(50);
        known.add(all[0]);
        return { pid: parseInt(all[0]), orders: 0, ...JSON.parse(readFileSync(join(asks, all[0]), "utf8")) };
      }
      if (all.length) throw new Error(`two at once have a word: ${all}`);
      await sleep(50);
    }
    throw new Error("no session with a word came");
  };
  const order = (session, what) => {
    const name = join(asks, `${session.pid}-${++session.orders}`);
    writeFileSync(`${name}.new`, JSON.stringify(what));
    renameSync(`${name}.new`, `${name}.order`);
    return `${name}.done`;
  };
  const done = async (file) => {
    for (let i = 0; i < 600; i++) {
      if (existsSync(file)) return JSON.parse(readFileSync(file, "utf8"));
      await sleep(50);
    }
    throw new Error(`no answer: ${file}`);
  };
  /** What the program told a session at its start, by the arguments with which it was started. */
  const toldAtStart = ({ arguments: all }) => {
    const codex = all.find((one) => one.startsWith("developer_instructions="));
    return codex ? JSON.parse(codex.slice(codex.indexOf("=") + 1)) : all[all.indexOf("--append-system-prompt") + 1];
  };
  /** Which of the keys it names, and whether it holds a value. */
  const knows = (session) => [["Ключ за магазина", "Ключ за новините", COMMON].filter((name) => toldAtStart(session).includes(`\n- "${name}"`)), VALUES.filter((v) => JSON.stringify(session).includes(v))];
  const run = (name, ...command) => ["run", "--as", `KEY=${name}`, "--", ...command];
  const wants = (session, ...command) => order(session, { program: "desk-secret", arguments: run("Ключ за магазина", ...command) });
  const says = [shop, "say", "KEY"];
  let beats = 0;
  /** A command that works until it is ended. Its file grows meanwhile. */
  const works = (session) => {
    const file = join(commands, `beats-${++beats}.txt`);
    return { file, answer: wants(session, shop, "beats", file) };
  };
  const grows = async (file) => {
    const size = () => (existsSync(file) ? statSync(file).size : 0);
    const before = size();
    for (let i = 0; i < 100 && size() === before; i++) await sleep(20);
    return size() > before;
  };

  // ---------------------------------------------------------------- the window, from outside
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const path = `${programs};${process.env.SystemRoot}\\System32`;
  const openIt = () => open(data, { [nameOfPath]: path });
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const every = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
  const press = async (selector) => {
    await w.until(`(e=>e&&!e.disabled&&e.getAttribute("aria-disabled")!=="true")(document.querySelector(${q(selector)}))`);
    await w.click(selector);
  };
  const QUESTION = "[data-question]";
  const title = () => words(`${QUESTION} [data-title]`);
  /** Reads the command to its end, as he must, and answers. */
  const say = async (what) => {
    await w.until(`document.querySelector("${QUESTION}")?.dataset.ready==="true"`);
    await w.js(`document.querySelector("${QUESTION} [data-end-of-command]").scrollIntoView({block:"nearest"})`);
    if (what !== "no") await w.until(`document.querySelector("${QUESTION}").dataset.read==="true"`);
    await press(`${QUESTION} [data-do=${what}]`);
    await goes(QUESTION);
  };
  const byKey = (letter) => w.key(`Key${letter}`, letter, letter.charCodeAt(0), CTRL_SHIFT);
  const active = () => w.js(`(e=>e.closest("${QUESTION}")?"the question":e.closest(".terminal")?"the terminal":e.closest(".talk")?"the conversation":e.dataset.do??e.tagName)(document.activeElement)`);
  const go = (n) => w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  const inTerminal = (id) => w.until(`${standing(id)}.startsWith("пусната") && ${began} && ${screen}.some(r=>r.includes("[takes a paste]"))`);
  const over = (id) => w.until(`!/^(пуска|пуснат)/.test(${standing(id)})`);
  const onPage = `(()=>{const all=document.documentElement.outerHTML+[...document.querySelectorAll("input,textarea")].map(e=>e.value).join("\\n");return ${q(VALUES)}.filter(v=>all.includes(v))})()`;
  const paper = join(data, "notices.txt");
  const notices = (id) => (existsSync(paper) ? readFileSync(paper, "utf8").split("\n").filter((line) => line.split(" ")[1] === `-${id}`) : []);
  const told = async (id, count) => {
    for (let i = 0; i < 200 && notices(id).length < count; i++) await sleep(50);
    return notices(id);
  };

  /** What can be pressed and lies under the corner, by its name. A line between two places is long, and
   * is taken anywhere on it. */
  const covered = () =>
    w.js(`(()=>{const lies=[...document.querySelectorAll(".corner li,.corner .folded,${QUESTION}")].map(e=>e.getBoundingClientRect());
      const under=(e,r)=>r.width&&lies.some(l=>Math.min(l.right,r.right)-Math.max(l.left,r.left)>1&&Math.min(l.bottom,r.bottom)-Math.max(l.top,r.top)>1);
      return [...document.querySelectorAll("button,a[href],input,textarea,select,summary,[role=tab]")].filter(e=>!e.closest(".corner,.terminal")&&e.checkVisibility({visibilityProperty:true})&&under(e,e.getBoundingClientRect())).map(e=>(e.getAttribute("aria-label")||e.innerText||e.dataset.do||e.tagName).trim().slice(0,40))})()`);
  /** The usual window, a narrow one and the smallest. */
  const SIZES = [[1280, 820], [900, 820], [720, 520]];
  const coversNothing = async (where, seen = 1) => {
    for (const [width, height] of SIZES) {
      await w.size(width, height);
      check(`${where}, ${width} wide: it lies over nothing that can be pressed`, [await w.js(`document.querySelectorAll(".corner li").length`), await covered()], [seen, []]);
      await w.picture(`20-${where.replaceAll(" ", "-")}-${width}`);
    }
    await w.size();
  };

  console.log("Without desk-secret.exe beside the program");
  w = await openIt();
  await go(1);
  await w.make("claude-work", "terminal"); // session 1
  await press(START);
  await inTerminal(1);
  check("the session starts, and has no word", existsSync(asks), false);
  await byKey("T");
  await press(".secrets [data-do=uses]");
  check("the page of the uses says why", (await words("[data-why]"))?.includes("tools\\desk-secret.exe"));
  await w.picture("01-without-it");
  await w.js(`document.querySelector(".uses [data-how]").open=true`);
  await appears(".uses [data-told-nothing]");
  check("and the session is told nothing of keys that it cannot use", await has(".uses [data-line]"), false);
  await w.click(".uses [data-do=back]");
  await appears(".secrets");
  check("its way back is „Тайни“, with the keyboard on the button that opened it", await w.js("document.activeElement?.dataset.do"), "uses");
  const project = async (n) => (await words(`[data-tab="${n}"] .name`)) ?? null;
  const [store] = [await project(1)];
  for (const [name, value, number] of [["Ключ за магазина", SHOP, 1], ["Ключ за новините", NEWS, 2]]) {
    await press(".secrets [data-do=add]");
    await w.click("dialog [data-field=name]");
    await w.type(name);
    await w.click("dialog [data-field=value]");
    await w.type(value);
    await w.click("dialog [data-whom=chosen]");
    await w.click(`dialog [data-project="${number}"]`);
    await w.click("dialog [data-do=act]");
    await goes("dialog");
  }
  await press(".secrets [data-do=add]");
  await w.click("dialog [data-field=name]");
  await w.type(COMMON);
  await w.click("dialog [data-field=value]");
  await w.type(FOR_ALL);
  await w.click("dialog [data-whom=all]");
  await w.picture("01-for-all");
  await w.click("dialog [data-do=act]");
  await goes("dialog");
  await w.until(`document.querySelector('[data-secret="3"] [data-for]')`);
  check("a key for all projects says so in the list", await words('[data-secret="3"] [data-for]'), "за всички проекти, и за новите");
  await byKey("T");
  await goes(".secrets");
  await w.click("article [data-do=end]").catch(() => {});
  let all = family(w.pid);
  w.cross();
  await sleep(500);
  if (await has("dialog").catch(() => false)) void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  check("nothing of that window is left", await left(all, 60_000), []);

  // A project that comes after that key. The window takes one only from the dialog of Windows.
  mkdirSync(join(folders, "Нов"));
  const database = new DatabaseSync(join(data, "project-desk.sqlite"));
  const { id, ...like } = database.prepare("SELECT * FROM projects ORDER BY id DESC LIMIT 1").get();
  const fresh = { ...like, name: "Нов проект", folder: join(folders, "Нов") };
  database.prepare(`INSERT INTO projects (${Object.keys(fresh)}) VALUES (${Object.keys(fresh).map(() => "?")})`).run(...Object.values(fresh));
  const NEW = id + 1;
  database.close();

  mkdirSync(join(data, "tools"));
  copyFileSync(join(built, "desk-secret.exe"), join(data, "tools/desk-secret.exe"));

  console.log("A session in a terminal");
  w = await openIt();
  await go(1);
  await press(START);
  await inTerminal(1);
  let first = await comes();
  check("it runs in the folder of its project, and the program that asks is last on its PATH", [first.folder, first.path], [join(folders, "Магазин"), `${path};${join(data, "tools")}`]);
  check("it may use what is for its project, and no other", (await done(order(first, { program: "desk-secret", arguments: ["list"] }))).output.includes("Ключ за новините"), false);
  check("it was told at its start of the same ones, by name alone", knows(first), [["Ключ за магазина", COMMON], []]);
  const names = await words(`[data-session="1"] .name`);
  let answer = wants(first, ...says);
  await appears(QUESTION);
  check("the question names it and the secret", await title(), `Сесия „${names}“ иска да ползва „Ключ за магазина“`);
  check("and its project and its folder", await words("[data-place]"), `Проект „${store}“, папка ${join(folders, "Магазин")}`);
  check("nobody sees the window here, so Windows is told, and nothing of the secret or the command", await told(1, 1), [`show -1 ${store} / ${names}: Иска тайна`]);
  await w.picture("02-over-a-terminal");
  await w.picture("02-over-a-terminal-dark", true);
  writeFileSync(join(data, "press--1"), "");
  for (let i = 0; i < 100 && existsSync(join(data, "press--1")); i++) await sleep(50);
  check("a press on it is heard, and the question is still there", [existsSync(join(data, "press--1")), await has(QUESTION)], [false, true]);
  await say("once");
  let got = await done(answer);
  check("yes: it runs, and the session gets the name where the value was", [got.code, got.output.includes("plain [Ключ за магазина]"), VALUES.some((v) => `${got.output}${got.errors}`.includes(v))], [0, true, false]);
  check("the notice is taken back", (await told(1, 2)).at(-1), "back -1");
  check("no value is on the page or in the terminal", await w.js(onPage), []);
  answer = wants(first, ...says, "again");
  await appears(QUESTION);
  await say("no");
  check("no: it does not run", (await done(answer)).code, REFUSED);

  console.log("He writes while the question comes");
  const received = () => readFileSync(typed, "utf8");
  await w.click(".terminal");
  await w.until(`document.activeElement.matches(".terminal textarea")`);
  const from = received().length;
  const letters = async (all) => {
    for (const letter of all) {
      const k = { key: letter, code: "KeyZ", windowsVirtualKeyCode: 90 };
      await w.send("Input.dispatchKeyEvent", { type: "keyDown", text: letter, ...k });
      await w.send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
    }
  };
  await letters("git sta");
  answer = wants(first, shop, "say", "KEY", "typed");
  for (let i = 0; i < 60 && !(await has(QUESTION)); i++) await letters("x");
  await appears(QUESTION);
  await letters("tus yes");
  await sleep(SECOND);
  await letters(" y ");
  await w.key("Enter", "Enter", 13);
  const line = () => received().slice(from).replaceAll("x", "");
  /** The stand-in writes a key down when it gets it, which on a busy computer takes longer than a moment. */
  const arrives = async (all) => {
    const at = Date.now();
    while (line().length < all.length && Date.now() - at < 10_000) await sleep(20);
    console.log(`     the keys were there after ${Date.now() - at} ms`);
    // What comes after them would be too much.
    await sleep(300);
  };
  await arrives("git status yes y \r");
  check("each letter goes to the terminal, Enter too, and none is an answer", [line(), existsSync(answer), await has(QUESTION), await active()], ["git status yes y \r", false, true, "the terminal"]);
  await byKey("Y");
  await sleep(300);
  check("Ctrl+Shift+Y brings the keyboard to the question, and writes nothing", [await active(), line()], ["the question", "git status yes y \r"]);
  await w.key("Escape", "Escape", 27);
  check("Escape takes it back", [await active(), await has(QUESTION)], ["the terminal", true]);
  await letters("ok");
  await arrives("git status yes y \rok");
  check("and the letters go there again", line(), "git status yes y \rok");

  console.log("The question about the closing");
  const closing = "dialog[aria-labelledby=closing]";
  await w.key("Enter", "Enter", 13);
  w.cross();
  await appears(closing);
  await sleep(SECOND);
  check("over a question that waits: nothing under the box can be answered", await w.js(`[...document.querySelectorAll("${QUESTION} .ways button")].map(e=>e.getAttribute("aria-disabled"))`), ["true", "true", "true"]);
  await w.picture("03-closing");
  await w.click(`${closing} [data-do=stay]`);
  await goes(closing);
  check("„Остани“ is no answer to the other one", [existsSync(answer), await has(QUESTION)], [false, true]);
  await say("no");
  await done(answer);
  w.cross();
  await appears(closing);
  const box = await w.js(`document.querySelector("${closing}").innerText`);
  answer = wants(first, shop, "say", "KEY", "under the box");
  await appears(QUESTION);
  await sleep(SECOND);
  check("one that comes under the box changes nothing in it, and takes no key", [await w.js(`document.querySelector("${closing}").innerText===${q(box)}`), await w.js(`!!document.activeElement.closest("${closing}")`)], [true, true]);
  await w.click(`${closing} [data-do=stay]`);
  await goes(closing);
  check("and is there when the box is gone", [existsSync(answer), await has(QUESTION)], [false, true]);
  await say("no");
  await done(answer);

  console.log("A stranger with the word");
  const word = /plain (.*)/.exec((await done(order(first, { program: shop, arguments: ["say", WORD] }))).output)?.[1].trim();
  check("the session has one", (word ?? "").length > 40);
  const stranger = await new Promise((r) => {
    const child = spawn(join(data, "tools/desk-secret.exe"), run("Ключ за магазина", ...says), { env: { ...process.env, [WORD]: word }, stdio: ["ignore", "pipe", "pipe"] });
    let said = "";
    child.stdout.on("data", (d) => (said += d));
    child.stderr.on("data", (d) => (said += d));
    child.on("exit", (code) => r({ code, said }));
  });
  await sleep(300);
  check("a program outside the session is refused with no question", [stranger.code, await has(QUESTION)], [REFUSED, false]);

  console.log("Three times „Не“");
  const closed = `.corner [data-note="session-1"][data-closed]`;
  await appears(closed);
  check("the session may not ask any more, and it is said", [(await done(wants(first, ...says, "closed"))).code, await has(QUESTION)], [REFUSED, false]);
  await w.picture("03-may-not-ask");
  await press(`${closed} [data-do=again]`);
  await goes(closed);
  answer = wants(first, ...says);
  await appears(QUESTION);
  await say("once");
  check("he lets it, and it asks again", (await done(answer)).code, 0);

  // ---------------------------------------------------------------- the three kinds
  /** How a conversation begins, and how he ends it. */
  const begins = async () => {
    await press(START);
    await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
    if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
    await appears(".panel[data-ready=true]");
  };
  const ends = async () => {
    await press("article [data-do=end]");
    await press(".panel [data-do=end-yes]");
    // The way to go on is there when the program has ended.
    await appears(START);
  };
  for (const [kind, account, way] of [["Claude Code", "claude-work", "conversation"], ["Codex", "codex-work", "conversation"]]) {
    console.log(`A conversation with ${kind}`);
    const id = await w.make(account, way);
    await begins();
    const one = await comes();
    check("it was told at its start which keys it may ask for, by name alone", knows(one), [["Ключ за магазина", COMMON], []]);
    check("it has a word of its own, in its folder", [one.folder, /plain (.*)/.exec((await done(order(one, { program: shop, arguments: ["say", WORD] }))).output)?.[1].trim() !== word], [join(folders, "Магазин"), true]);
    const other = await done(order(one, { program: "desk-secret", arguments: run("Ключ за магазина", ...says), variables: { [WORD]: word } }));
    check("with the word of another session it gets nothing, and nobody is asked", [other.code, await has(QUESTION)], [REFUSED, false]);
    answer = wants(one, ...says);
    await appears(QUESTION);
    const its = await words(`[data-session="${id}"] .name`);
    check("the question names it", await title(), `Сесия „${its}“ иска да ползва „Ключ за магазина“`);
    await w.picture(`04-over-${account}`);
    await say("once");
    got = await done(answer);
    check("yes: it runs and shows no value", [got.code, got.output.includes("plain [Ключ за магазина]")], [0, true]);
    const long = works(one);
    await appears(QUESTION);
    await say("until-the-end");
    await appears(".corner [data-run]:not([data-ended])");
    check("a command that works is told in the corner", [await grows(long.file), (await words(".corner [data-run] [data-title]")).endsWith("ползва „Ключ за магазина“")], [true, true]);
    await ends();
    // Windows ends the session and the `desk-secret` that waits in it at once; which of the two is heard
    // first is not certain, and each has its words.
    await w.until(`/^Спряна, защото сесията (приключи|се отказа от нея)\\.$/.test([...document.querySelectorAll(".corner [data-ended] [data-when]")].at(-1)?.innerText)`);
    check("with the session its command ends", await grows(long.file), false);
    check("and it is said, in the name of the session", (await every(".corner [data-ended] [data-title]")).at(-1), `Сесия „${its}“ ползва „Ключ за магазина“`);
    await begins();
    const again = await comes();
    answer = wants(again, ...says);
    await appears(QUESTION);
    check("started again it can ask, and what was allowed before is not allowed now", await has(`${QUESTION} [data-do=until-the-end]`));
    // The question goes with the session.
    await ends();
    await goes(QUESTION);
    const note = `.corner [data-note="session-${id}"]`;
    await appears(note);
    check("the question goes with its session, unanswered", [`Сесия „${its}“ приключи, преди да отговориш.`, `Сесия „${its}“ спря да чака отговора ти.`].includes(await words(`${note} p`)));
    await press(`${note} [data-do=read]`);
    await goes(note);
  }

  console.log("A session that is started again while its command runs");
  await w.choose(1);
  await w.until(`${screen}.length`);
  let long = works(first);
  await appears(QUESTION);
  await say("until-the-end");
  check("its command works", await grows(long.file));
  await w.click(".terminal");
  await w.line("exit");
  await over(1);
  await press(START);
  await inTerminal(1);
  const later = await comes();
  check("the command of the earlier run has ended", await grows(long.file), false);
  answer = wants(later, ...says);
  await appears(QUESTION);
  await say("once");
  check("the later run asks and gets its answer", (await done(answer)).code, 0);
  first = later;

  console.log("Where the quiet line stands: a command can work for hours");
  long = works(first);
  await appears(QUESTION);
  for (const [width, height] of SIZES) {
    await w.size(width, height);
    check(`the question over a session, ${width} wide: its three answers are seen, and the row of the sessions and the head`, await w.js(`(()=>{const c=document.querySelector(".corner").getBoundingClientRect(),h=document.querySelector("article .line").getBoundingClientRect();return [[...document.querySelectorAll("${QUESTION} .ways button")].filter(e=>{const r=e.getBoundingClientRect();return r.top>=c.top&&r.bottom<=c.bottom&&r.left>=c.left&&r.right<=c.right&&r.bottom<=innerHeight}).length,c.top>=h.bottom]})()`), [3, true]);
    await w.picture(`05-question-${width}`);
  }
  await w.size();
  await say("once");
  await appears(".corner [data-run]:not([data-ended])");
  // What has ended goes by itself, but not from under the mouse.
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 400, y: 700 });
  await w.until(`document.querySelectorAll(".corner li").length===1`);
  await coversNothing("a terminal");
  await w.beside("tasks");
  await w.until(`document.querySelectorAll(".places > section").length===3`);
  await coversNothing("a terminal and the tasks");
  await w.beside("tasks");
  await w.until(`document.querySelectorAll(".places > section").length===2`);
  await w.choose(3);
  await coversNothing("a conversation");
  await w.menu("beside", "session-1");
  await appears(".halves.two");
  await coversNothing("two sessions");
  await w.key("Backslash", "|", 220, CTRL_SHIFT);
  await goes(".halves.two");
  await w.choose(1);
  await go();
  await coversNothing("the overview", 0);
  await byKey("T");
  await appears(".secrets");
  await coversNothing("the page of the secrets", 0);
  await byKey("T");
  await goes(".secrets");
  await go(1);
  await appears(".corner [data-run]");

  console.log("The page of the uses");
  await byKey("T");
  await press(".secrets [data-do=uses]");
  await appears("[data-use]");
  check("opened from „Тайни“, with the keyboard on its way back", await w.js("document.activeElement?.closest('.uses')?.querySelector('[data-do=back]')===document.activeElement"));
  check("what works now is first", (await words("[data-use] [data-end]")).endsWith("Върви сега."));
  for (const width of [1280, 900, 720]) {
    await w.size(width, width === 720 ? 520 : 820);
    check(`${width} wide: the corner lies over no word of the page`, await w.js(`(()=>{const b=document.querySelector(".corner").getBoundingClientRect();return [b.width*b.height,document.querySelector(".uses").scrollWidth>document.querySelector(".uses").clientWidth+1]})()`), [0, false]);
    await w.picture(`06-uses-${width}`);
  }
  await w.size();
  await press("[data-use] [data-do=stop]");
  await w.until(`document.querySelector("[data-use] [data-end]").innerText.endsWith("Спряна от теб.")`);
  check("„Спри“ there ends it", [await grows(long.file), (await done(long.answer)).errors.includes("the user stopped the command")], [false, true]);
  await byKey("T");
  await appears(".secrets");
  check("the key of „Тайни“ goes from here to „Тайни“, and its way back is still the project", await words(".secrets [data-do=back]"), `← ${store}`);
  await byKey("T");
  await goes(".secrets");

  console.log("A new name, and a session that is closed");
  await w.js(`window.__TAURI_INTERNALS__.invoke("rename_session",{id:1,name:"Каталог"}).then(()=>1)`);
  answer = wants(first, shop, "say", "KEY", "named");
  await appears(QUESTION);
  check("the question has the name that the session has now", await title(), "Сесия „Каталог“ иска да ползва „Ключ за магазина“");
  check("and so has the notice", (await told(1, notices(1).length)).filter((l) => l.startsWith("show")).at(-1), `show -1 ${store} / Каталог: Иска тайна`);

  console.log("Where the question stands");
  /** In the smallest window it may lie over the end of a long text there, so that the command has room. */
  const heads = async (where, head) => {
    for (const [width, height] of SIZES) {
      await w.size(width, height);
      const [under, whole, pressed] = await w.js(`(()=>{const f=document.querySelector("#front").getBoundingClientRect(),q=document.querySelector("${QUESTION}").getBoundingClientRect(),all=(s)=>[...document.querySelectorAll(s)];
        return [q.top>=all(${JSON.stringify(head)}).at(-1).getBoundingClientRect().bottom-1,q.top>=f.top&&q.bottom<=f.bottom&&q.left>=f.left&&q.right<=f.right,all(${JSON.stringify(head)}).flatMap(e=>[...e.querySelectorAll("button,input,summary")]).filter(e=>{const r=e.getBoundingClientRect();return r.width&&r.right>q.left&&r.left<q.right&&r.bottom>q.top+1&&r.top<q.bottom}).map(e=>e.innerText||e.tagName)]})()`);
      check(`the question on ${where}, ${width} wide: whole, and no button of the head is under it`, [whole, pressed], [true, []]);
      if (width > 720) check(`the question on ${where}, ${width} wide: under the head`, under);
      await w.picture(`21-${where.replaceAll(" ", "-")}-${width}`);
    }
    await w.size();
  };
  await heads("a session", ".sessions .line, .sessions .news");
  await go();
  await heads("the overview", "#front > * > header");
  await byKey("T");
  await appears(".secrets");
  await heads("the page of the secrets", ".secrets > header");
  await byKey("T");
  await goes(".secrets");

  console.log("Another key for it, from „Клавиши“");
  await go();
  await w.page("#keys");
  const row = `section.keys [data-command="window.question"]`;
  // It lies over the rows of this page, as over any other. „Свий“ leaves one line of it.
  await press(`${QUESTION} [data-do=fold]`);
  await w.click(`${row} [data-do=change]`);
  await appears(`${row} [data-asks=key]`);
  await w.key("F9", "F9", 120, 2);
  await w.until(`document.querySelector(${JSON.stringify(`${row} [data-key]`)})?.innerText.includes("F9")`);
  await press(".corner [data-do=unfold]");
  await appears(QUESTION);
  await go(1);
  await w.choose(1);
  // Not by a press: the question lies over the middle of the terminal.
  await w.js(`document.querySelector(".terminal textarea").focus()`);
  await byKey("Y");
  await sleep(300);
  check("the first key brings the keyboard there no more", await active(), "the terminal");
  await w.key("F9", "F9", 120, 2);
  check("the new one does", await active(), "the question");
  await w.key("Escape", "Escape", 27);
  check("and Escape takes it back", await active(), "the terminal");

  console.log("The looks");
  for (const look of ["modern", "2026", ...SEVEN])
    for (const theme of ["light", "dark"]) {
      // In a project: on the page of the settings the question lies over some of the choices.
      await go(1);
      await w.wear({ theme, colours: look });
      await appears(QUESTION);
      await w.until(`${screen}.length`);
      const { least, window, panels } = await measureHere(w, "the question");
      check(`${look}, ${theme}: all can be read, ${least.toFixed(2)} to 1 at the least`, [...window, ...panels], []);
      check(`${look}, ${theme}: its three answers are seen whole, and the line of the session under it`, await w.js(`(()=>{const f=document.querySelector("#front").getBoundingClientRect(),c=document.querySelector(".corner").getBoundingClientRect();return [[...document.querySelectorAll("${QUESTION} .ways button")].filter(e=>{const r=e.getBoundingClientRect();return r.top>=f.top&&r.bottom<=f.bottom&&r.left>=f.left&&r.right<=f.right}).length,c.bottom<f.bottom-48,c.top>=f.top]})()`), [3, true, true]);
      await w.picture(`10-${look}-${theme}`);
    }
  await go();
  await appears(QUESTION);
  check("over „Общ преглед“ it is there too", await title(), "Сесия „Каталог“ иска да ползва „Ключ за магазина“");
  await w.picture("07-over-the-overview");
  await w.size(720, 520);
  check("in the smallest window its answers are seen", await w.js(`[...document.querySelectorAll("${QUESTION} .ways button")].every(e=>{const r=e.getBoundingClientRect();return r.left>=0&&r.right<=innerWidth&&r.bottom<=innerHeight})`));
  await w.picture("08-smallest");
  await w.size();
  await go(1);
  await w.menu("close", "session-1");
  await w.click(".ask [data-do=yes]");
  await goes(QUESTION);
  const left1 = `.corner [data-note="session-1"]`;
  await appears(left1);
  // Windows ends the asker with its session, so its answer is in no file: he reads why, and nothing has run.
  check("with the tab of the session its question goes, and says why", [`Сесия „Каталог“ приключи, преди да отговориш.`, `Сесия „Каталог“ спря да чака отговора ти.`].includes(await words(`${left1} p`)));
  await press(`${left1} [data-do=read]`);
  await goes(left1);

  console.log("A key for all projects, in a project that came after it");
  /** A new session of the project in front, seen from inside too. */
  const runs = async () => {
    await w.make("claude-work", "terminal");
    await press(START);
    await inTerminal(await w.js(`document.querySelector(".sessions-row [role=tab][aria-selected=true]").closest("[data-session]").dataset.session`));
    return comes();
  };
  const wantsCommon = (session) => order(session, { program: "desk-secret", arguments: run(COMMON, ...says) });
  const toProject = async (n) => ((await has(`[data-tab="${n}"]`)) ? go(n) : (await go(), w.click(`li[data-project="${n}"] .open`)));
  const change = async (whom, tick) => {
    await byKey("T");
    await press('[data-secret="3"] [data-do=change]');
    await w.click(`dialog [data-whom=${whom}]`);
    if (tick) await w.click(`dialog [data-project="${tick}"]`);
    await w.click("dialog [data-do=act]");
    await goes("dialog");
    await byKey("T");
    await goes(".secrets");
  };
  await toProject(NEW);
  const ofNew = await runs();
  answer = wantsCommon(ofNew);
  await appears(QUESTION);
  check("its session may ask, and the question names that project", (await words("[data-place]")).startsWith("Проект „Нов проект“, папка"));
  await w.picture("11-for-all-asked");
  await say("until-the-end");
  check("yes: it runs", (await done(answer)).code, 0);
  check("until the end of the session it is not asked again", [(await done(wantsCommon(ofNew))).code, await has(QUESTION)], [0, false]);
  await toProject(1);
  const ofShop = await runs();
  answer = wantsCommon(ofShop);
  await appears(QUESTION);
  check("a session of another project is asked about anew", (await words("[data-place]")).startsWith(`Проект „${store}“, папка`));
  await say("once");
  check("and gets it too", (await done(answer)).code, 0);
  await change("chosen", 1);
  got = await done(wantsCommon(ofNew));
  check("only for the first project now: the other is refused at once, with its yes until the end", [got.code, got.errors.includes("no secret"), await has(QUESTION)], [REFUSED, true, false]);
  await byKey("T");
  await press(".secrets [data-do=uses]");
  await appears("[data-use]");
  check("and nothing is allowed any more", await has("[data-allowed]"), false);
  await byKey("T");
  await appears(".secrets");
  await byKey("T");
  await goes(".secrets");
  await change("all");
  answer = wantsCommon(ofNew);
  await appears(QUESTION);
  check("for all again: he is asked again", await title(), `Сесия „${(await w.js(`window.__TAURI_INTERNALS__.invoke("arrangement")`)).projects.find((p) => p.id === NEW).sessions[0].name}“ иска да ползва „${COMMON}“`);
  await say("no");
  check("and may say no", (await done(answer)).code, REFUSED);
  await toProject(1);

  console.log("The end of the window, while a command works");
  await w.make("claude-work", "terminal");
  const last = await w.js(`document.querySelector(".sessions-row [role=tab][aria-selected=true]").closest("[data-session]").dataset.session`);
  await press(START);
  await inTerminal(last);
  const end = await comes();
  long = works(end);
  await appears(QUESTION);
  await say("once");
  check("a command works", await grows(long.file));
  answer = wants(end, shop, "say", "KEY", "last");
  await appears(QUESTION);
  await told(last, 3);
  w.cross();
  await appears(closing);
  const its = await words(`[data-session="${last}"] .name`);
  check("the question about the closing names the session", (await words(closing)).includes(its));
  check("and the command that works, with its session and its key", await every(`${closing} [data-what=with-key] li`), [`„${its}“ в „${store}“ ползва „Ключ за магазина“`]);
  await w.picture("12-closing-with-a-key");
  all = family(w.pid);
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  check("nothing of the window is left, the command neither", [await left(all, 60_000), await grows(long.file)], [[], false]);
  check("no notice stays behind", notices(last).at(-1), `back -${last}`);
  const record = readFileSync(join(data, "secret-uses.jsonl"), "utf8").trim().split("\n").map((line) => JSON.parse(line));
  // The session and all in it end together, so any of the three can be heard first.
  const lastOne = record.filter((one) => one.session_name === its && one.what.started).at(-1)?.number;
  const itsEnd = record.find((one) => one.number === lastOne && one.what.ended)?.what.ended.how;
  check("how the command ended is written, for the next start", ["window_closed", "session_over", "asker_gone"].includes(itsEnd) || itsEnd);

  console.log("What is left behind");
  const files = filesIn(data);
  const holding = files.filter((one) => shapes(VALUES).some((form) => readFileSync(one).includes(form))).map((one) => one.slice(data.length + 1));
  check("no value in any file that the window left, what the terminals keep and the browser's own among them", [holding, files.length > 50], [[], true]);
  check("nor in what the sessions got", filesIn(asks).filter((one) => shapes(VALUES).some((form) => readFileSync(one).includes(form))), []);
  check("nor their words", files.filter((one) => readFileSync(one).includes(word)).map((one) => one.slice(data.length + 1)), []);
  console.log(`     ${files.length} files`);
});
