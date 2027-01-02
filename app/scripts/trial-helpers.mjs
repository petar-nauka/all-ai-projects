// The helpers in the main window: `npm run trial:helpers`. The service is made up and listens on this
// computer, the keys too; `desk-helper` and the window are the real programs. In place of Claude Code
// stands `desk-secret-stand-in`, as in trial-secret-use.mjs. Nothing is sent to Ollama: in a trial the
// program asks only the port given here. The window is on a desktop that nobody sees.
//   node scripts/trial-helpers.mjs [folder for pictures]
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, unlinkSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { HELPER_LINE } from "../../panels/secret-use/src/helperWords.ts";
import { began, built, check, family, left, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const KEY = "example-helper-key-not-real";
const SHOP = "example-shop-key-not-real";
const VALUES = [KEY, SHOP];
const FLASH = "mimo-v2.6-flash";
const START = "article [data-do=start]";
const QUESTION = "[data-question]";
const REFUSED = 125;
const ANSWER = "Готово: добави(a, b) връща сбора.";

const filesIn = (at) => readdirSync(at, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? filesIn(join(at, e.name)) : [join(at, e.name)]));
const shapes = VALUES.flatMap((v) => [Buffer.from(v), Buffer.from(v, "utf16le"), Buffer.from(Buffer.from(v).toString("base64").slice(0, -4))]);

await trial(async () => {
  // ---------------------------------------------------------------- the made-up service
  /** What it was asked, and those that it holds until the other side goes. */
  const heard = [];
  let holds = false;
  let held = 0;
  const service = createServer((asked, answer) => {
    let body = "";
    asked.setEncoding("utf8").on("data", (some) => (body += some));
    asked.on("end", () => {
      heard.push({ path: asked.url, key: asked.headers.authorization, ...(body ? JSON.parse(body) : {}) });
      answer.writeHead(200, { "content-type": "application/x-ndjson" });
      const line = (what) => answer.write(`${JSON.stringify(what)}\n`);
      if (holds) {
        held++;
        answer.on("close", () => held--);
        return line({ message: { content: "Почвам" }, done: false });
      }
      line({ message: { content: ANSWER }, done: false });
      line({ message: { content: "" }, done: true, done_reason: "stop", prompt_eval_count: 40, eval_count: 20 });
      answer.end();
    });
  });
  await new Promise((ready) => service.listen(0, "127.0.0.1", ready));

  // ---------------------------------------------------------------- the data and the programs
  const [data, folders, programs, tasks] = ["данни", "Моите проекти", "програми", "задачи"].map((n) => join(place, n));
  for (const name of ["Магазин", "Списание"]) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  const real = join(programs, "real");
  for (const folder of [real, tasks, join(data, "tools")]) mkdirSync(folder);
  for (const name of ["claude.exe", "codex.exe", "desk-codex-stand-in.exe"]) renameSync(join(programs, name), join(real, name));
  copyFileSync(join(built, "desk-test-client.exe"), join(real, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(real, "desk-claude-plays.exe"));
  for (const name of ["claude.exe", "codex.exe", "desk-claude-stand-in.exe"]) copyFileSync(join(built, "desk-secret-stand-in.exe"), join(programs, name));
  for (const name of ["desk-secret.exe", "desk-helper.exe"]) copyFileSync(join(built, name), join(data, "tools", name));
  writeFileSync(join(data, "profiles/claude-work/stand-in.txt"), "started commands remembers");
  // With it the stand-in in a terminal says that it takes a paste: then it reads.
  writeFileSync(join(data, "profiles/claude-work/received.txt"), "");

  // ---------------------------------------------------------------- the session, from inside
  const asks = join(programs, "asks");
  const known = new Set();
  const comes = async () => {
    for (let i = 0; i < 400; i++) {
      const all = existsSync(asks) ? readdirSync(asks).filter((n) => /^\d+\.json$/.test(n) && !known.has(n)) : [];
      if (all.length) {
        await sleep(50);
        known.add(all[0]);
        return { pid: parseInt(all[0]), orders: 0 };
      }
      await sleep(50);
    }
    throw new Error("no session with a word came");
  };
  const order = (session, ...given) => {
    const name = join(asks, `${session.pid}-${++session.orders}`);
    writeFileSync(`${name}.new`, JSON.stringify({ program: "desk-helper", arguments: given }));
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
  let written = 0;
  const wants = (session, task, ...more) => {
    const file = join(tasks, `${++written}.md`);
    writeFileSync(file, task);
    return order(session, "ask", "--model", FLASH, "--task", file, "--most", "1000", ...more);
  };

  // ---------------------------------------------------------------- the window, from outside
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const openIt = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, PROJECT_DESK_TRIAL_HELPER_PORT: String(service.address().port) });
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const every = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
  const holding = (what) => w.until(what);
  const press = async (selector) => {
    await w.until(`(e=>e&&!e.disabled&&e.getAttribute("aria-disabled")!=="true")(document.querySelector(${q(selector)}))`);
    await w.click(selector);
  };
  /** Reads the task to the end of what is shown, as he must, and answers. */
  const say = async (what) => {
    await w.until(`document.querySelector("${QUESTION}")?.dataset.ready==="true"`);
    await w.js(`document.querySelector("${QUESTION} [data-end-of-command]").scrollIntoView({block:"nearest"})`);
    if (what !== "no") await w.until(`document.querySelector("${QUESTION}").dataset.read==="true"`);
    await press(`${QUESTION} [data-do=${what}]`);
    await goes(QUESTION);
  };
  const go = (n) => w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  const inTerminal = (id) => w.until(`${standing(id)}.startsWith("пусната") && ${began} && ${screen}.some(r=>r.includes("[takes a paste]"))`);
  const type = async (selector, value) => {
    await w.click(selector);
    await w.js(`document.querySelector(${q(selector)}).select()`);
    await w.type(value);
  };
  const toPage = async () => {
    await go();
    if (!(await has(".helpers"))) await w.ofProject(1, "helpers");
    await appears(".helpers [data-form=choice]");
  };
  const said = (of) => w.until(`document.querySelector("[data-said=${of}]")?.innerText`).then(() => words(`[data-said=${of}]`));
  const spent = () => words("[data-spent]");
  const chats = () => heard.filter((one) => one.path === "/api/chat");
  const count = async (n) => {
    for (let i = 0; i < 200 && chats().length < n; i++) await sleep(50);
    return chats().length;
  };

  console.log("Nothing is chosen: no session gets a helper");
  w = await openIt();
  await w.page("#secrets");
  for (const [name, value, number] of [["Ключ за помощници", KEY, 1], ["Ключ за магазина", SHOP, 2]]) {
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
  await w.click(".secrets [data-do=back]");
  await go(1);
  await w.make("claude-work", "terminal"); // session 1
  await press(START);
  await inTerminal(1);
  const first = await comes();
  const its = await words('[data-session="1"] .name');
  const store = await words('[data-tab="1"] .name');
  let got = await done(wants(first, "Събери две числа."));
  check("the session is refused and nothing is asked", [got.code, chats().length, await has(QUESTION)], [REFUSED, 0, false]);

  console.log("The page of the helpers");
  await toPage();
  check("it says of which project it is, and that nothing is on", [await words("[data-of-project]"), await has("[data-off]"), await has("[data-no-day]")], [`Проект „${store}“`, true, true]);
  check("no model is ticked by itself, no key is chosen", await w.js(`[document.querySelectorAll("[name=models]:checked").length,document.querySelector("[name=key]").value]`), [0, ""]);
  check("only the key for this project is offered", await w.js(`[...document.querySelector("[name=key]").options].slice(1).map(o=>o.text)`), ["Ключ за помощници"]);
  check("every model has its price", await w.js(`[...document.querySelectorAll("[data-model]")].every(e=>/\\$ \\/ /.test(e.querySelector("[data-price]").innerText))`));
  await w.picture("01-page");
  await w.picture("01-page-dark", true);
  await w.click(`[data-model="${FLASH}"] input`);
  await press("[data-do=keep]");
  check("a tick without a key is refused in words", (await said("choice")).startsWith("Избери ключ"));
  await w.js(`(s=>{s.selectedIndex=1;s.dispatchEvent(new Event("change",{bubbles:true}))})(document.querySelector("[name=key]"))`);
  await press("[data-do=keep]");
  await w.until(`document.querySelector("[data-said=choice]")?.innerText==="Запазено."`);
  got = await done(wants(first, "Събери две числа."));
  check("without a most for a day still nothing goes out", [got.code, chats().length], [REFUSED, 0]);
  await type("[name=day]", "0");
  await press("[data-do=keep-day]");
  check("zero is refused in words", (await said("day")).startsWith("Напиши число над 0"));
  await type("[name=day]", "0.05");
  await press("[data-do=keep-day]");
  await w.until(`document.querySelector("[data-said=day]")?.innerText==="Запазено."`);
  await appears("[data-spent=read]");
  check("nothing is spent yet", (await spent()).includes("0,05 $"));
  await w.js(`Object.defineProperty(navigator.clipboard,"writeText",{configurable:true,value:async t=>{window.copied=t}})`);
  await w.click("[data-how] summary");
  await press("[data-how] [data-do=copy]");
  await w.until(`window.copied`);
  check("„Копирай“ gives the line for CLAUDE.md", await w.js("window.copied"), HELPER_LINE);
  for (const [width, height] of [[900, 820], [720, 520]]) {
    await w.size(width, height);
    check(`${width} wide: the page is no wider than the window`, await w.js(`(e=>e.scrollWidth<=e.clientWidth)(document.querySelector(".helpers .all"))`));
    await w.picture(`02-page-${width}`);
  }
  await w.size();
  await w.click(".helpers [data-do=back]");
  await goes(".helpers");
  check("back in the overview, with the keyboard on the sign of the menu that led there", await w.js("document.activeElement?.dataset.do"), "more");

  console.log("A session asks");
  got = await done(order(first, "list"));
  check("the list has the ticked model, and no other", [got.code, got.output.includes(FLASH), got.output.includes("kimi")], [0, true, false]);
  await go(1);
  const TASK = Array.from({ length: 12 }, (_, i) => `Ред ${i + 1}: напиши функция, която събира.`).join("\n");
  let answer = wants(first, TASK);
  await appears(QUESTION);
  check("the question names the session", await words(`${QUESTION} [data-title]`), `Сесия „${its}“ иска помощник`);
  check("the project and the model", await words("[data-place]"), `Проект „${store}“. Модел ${FLASH}, през Ollama.`);
  check("the most that it costs and what is left", /^Струва най-много (под )?0,00\d \$\. За деня остават 0,05 \$\.$/.test(await words("[data-worst]")));
  check("the beginning is shown and all of it on a press", [await w.js(`document.querySelector("[data-beginning]").textContent.includes("Ред 12")`), await w.js(`document.querySelector("[data-task] pre").textContent===${q(TASK)}`)], [false, true]);
  check("how many signs it has stands above it", (await words("[data-signs]")).replace(/\s/g, " "), `Текст на задачата, знаци: ${[...TASK].length}.`);
  check("nothing in it is unseen", await has("[data-marked]"), false);
  check("nothing has gone out before the answer", chats().length, 0);
  await w.picture("03-question");
  await w.picture("03-question-dark", true);
  await say("no");
  got = await done(answer);
  check("no: the session reads why, and nothing went out", [got.code, got.errors.includes("said no"), chats().length], [REFUSED, true, 0]);
  got = await done(wants(first, TASK));
  check("the same one is not asked about again", [got.code, await has(QUESTION), chats().length], [REFUSED, false, 0]);
  const OTHER = `${TASK}\nС тестове.`;
  answer = wants(first, OTHER);
  await appears(QUESTION);
  await say("once");
  got = await done(answer);
  check("yes: the answer comes to the session", [got.code, got.output.trim()], [0, ANSWER]);
  check("the service got the task, the model and the key, once", chats().map((one) => [one.model, one.messages.at(-1).content, one.key]), [[FLASH, OTHER, `Bearer ${KEY}`]]);
  check("what went out has nothing of the user, the project or the folders", [store, its, place, "Магазин"].filter((one) => JSON.stringify(heard.map(({ messages, ...rest }) => rest)).includes(one)), []);
  await appears("article [data-do=helpers]");
  check("over the session stands how many and for how much", /^Помощници за 24 часа: 1 · под 0,001 \$$/.test(await words("article [data-do=helpers]")) || (await words("article [data-do=helpers]")));
  await w.picture("04-over-the-session");

  console.log("A file that a session writes beside the database chooses nothing");
  const planted = { day: 900_000_000_000, projects: [{ project: { number: 1, folder: join(folders, "Магазин") }, models: [FLASH], key: 1, asks: false, leastOfPlan: null }] };
  writeFileSync(join(data, "helpers.json"), JSON.stringify(planted));
  // Turned round, of no width; and empty lines at the front.
  const HIDDEN = "\n\n\n\n\n\n\n\n\nПърво.\u202e\u200bВторо.";
  answer = wants(first, HIDDEN);
  await appears(QUESTION);
  check("he is asked all the same, with the limit of his own", /За деня остават 0,0\d+ \$\.$/.test(await words("[data-worst]")) || (await words("[data-worst]")));
  check("the text begins where there is something, and what is not seen stands as a mark", [await w.js(`document.querySelector("[data-beginning]").textContent`), await has("[data-marked]")], ["Първо.U+202EU+200BВторо.", true]);
  await w.picture("03b-marks");
  await say("no");
  await done(answer);
  unlinkSync(join(data, "helpers.json"));

  console.log("A value from „Тайни“ in a task, also of another project");
  answer = wants(first, `Ключът е ${SHOP}.`);
  got = await done(answer);
  check("it is refused, and the session is not told which", [got.code, got.errors.includes("Ключ за магазина"), chats().length], [REFUSED, false, 1]);
  await appears(".corner [data-note]");
  check("he is told which", (await words(".corner [data-note] p")).includes("„Ключ за магазина“"));
  await press(".corner [data-note] [data-do=read]");

  console.log("Until the end of the session, and two at once");
  holds = true;
  answer = wants(first, "Първа.");
  await appears(QUESTION);
  check("he reads for which model and how long", (await words("[data-until]")).replace(/\s/g, " ").includes(`${FLASH}, без да пита, с отговор до 1 000 токена`));
  await say("until-the-end");
  const second = wants(first, "Втора.");
  check("the second goes without a question", [await count(3), await has(QUESTION)], [3, false]);
  const third = wants(first, "Трета.");
  // The one that has ended stands there for a moment too.
  const waits = `[...document.querySelectorAll(".corner [data-helper] [data-when]")].filter(e=>e.innerText.trim()==="чака ред").length`;
  check("the third waits and says so", await w.until(`${waits}===1`).then(() => 1, () => every(".corner [data-helper]")), 1);
  await sleep(500);
  check("and has not gone out", chats().length, 3);
  await w.picture("05-two-and-one-waits");
  const longer = wants(first, "По-дълга.", "--most", "1001");
  await appears(QUESTION);
  check("a longer answer is asked about again", chats().length, 3);
  await say("no");
  await done(longer);
  await press("article [data-do=helpers]");
  await appears("[data-allowed]");
  check("the page says who does not ask", (await words("[data-allowed] p")).replace(/\s/g, " "), `Сесия „${its}“ пуска без въпрос ${FLASH} до 1 000 токена в отговора.`);
  check("and what works now can be stopped there", await w.js(`document.querySelectorAll("[data-task] [data-do=stop]").length`), 2);
  await w.picture("06-page-with-uses");
  await press("[data-allowed] [data-do=take-back]");
  await goes("[data-allowed]");
  await press("[data-task] [data-do=stop]");
  await appears(QUESTION);
  check("taken back: the one that waited is asked about, and did not go out", [chats().length, held], [3, 1]);
  await say("no");
  check("no: it never went", [(await done(third)).code, chats().length], [REFUSED, 3]);
  const one = await Promise.race([done(answer), done(second)]);
  check("the stopped one says so to the session", [one.code, one.errors.includes("the user stopped it")], [REFUSED, true]);

  console.log("The record of the costs is deleted while it runs");
  // `rmSync` of Node leaves a file whose path has Cyrillic letters, and says nothing.
  unlinkSync(join(data, "helper-uses.jsonl"));
  got = await done(wants(first, "Четвърта."));
  check("nothing goes out", [got.code, chats().length, await has(QUESTION)], [REFUSED, 3, false]);
  await appears("[data-spent=lost]");
  check("the page says how much was spent and how much is shown", /показва 0 \$, а са похарчени поне/.test(await spent()));
  await w.picture("07-lost");
  await press("[data-do=go-on]");
  await appears("[data-spent=read]");
  await w.click(".helpers [data-do=back]");
  await goes(".helpers");
  check("back at the session from which it was opened", await w.js(`!!document.querySelector('article[data-of="1"]')`));
  answer = wants(first, "Пета.");
  await appears(QUESTION);
  holds = true;
  await say("once");
  check("after his word it goes on", await count(4), 4);

  console.log("The end of the window, while one works");
  w.cross();
  await appears("dialog [data-what=helpers]");
  check("the question about the closing names it", (await every("dialog [data-what=helpers] li")).includes(`Сесия „${its}“: помощник ${FLASH}`));
  await w.picture("08-closing");
  const all = family(w.pid);
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  check("nothing of the window is left", await left(all, 60_000), []);
  for (let i = 0; i < 100 && held; i++) await sleep(50);
  check("and no request is open", held, 0);

  console.log("The next start");
  holds = false;
  w = await openIt();
  await toPage();
  await holding(`document.querySelector("[name=models]:checked")`);
  check("the choices stay", await w.js(`[document.querySelector("[name=models]:checked").value,document.querySelector("[name=key]").selectedOptions[0].text,document.querySelector("[name=day]").value]`), [FLASH, "Ключ за помощници", "0.05"]);
  check("what was spent is still counted", (await has("[data-spent=read]")) && !(await spent()).includes("часа: 0 $"));
  check("the interrupted one counts at its worst", (await every("[data-task] [data-end]"))[0]?.startsWith("Не се знае") || (await every("[data-task] [data-end]"))[0]?.startsWith("Спряно") || (await every("[data-task] [data-end]"))[0]);

  console.log("He asks a helper himself");
  const OWN = ".helpers [data-own]";
  const why = () => words(`${OWN} [data-own-why]`);
  const write = async (task) => {
    await type(`${OWN} textarea`, task);
    await w.until(`document.querySelector("${OWN} textarea").value===${q(task)}`);
  };
  const seen = async (task) => {
    await write(task);
    await w.until(`document.querySelector("${OWN} [data-own-look]")?.innerText.includes("знаци: ${[...task].length}.")`);
  };
  const before = chats().length;
  check("the one ticked model stands there, and an empty task is not sent", [await w.js(`document.querySelector("[name=own-model]").value`), await w.js(`document.querySelector("[data-do=own-send]").disabled`)], [FLASH, true]);
  const MINE = "Кажи с едно изречение какво е сбор.";
  await seen(MINE);
  const look = (await words(`${OWN} [data-own-look]`)).replace(/\s/g, " ");
  check("how long it is and the most that it costs stand above the button", /^Текст на задачата, знаци: 35\. Струва най-много 0,00\d \$\. За деня остават 0,0\d+ \$\.$/.test(look) || look);
  check("a look sends nothing", chats().length, before);
  await w.picture("09-own-seen");
  await press("[data-do=own-send]");
  await appears(`${OWN} [data-own-answer]`);
  check("the answer comes, and nobody asks him a second time", [await w.js(`document.querySelector("[data-own-answer]").textContent`), await has(QUESTION), chats().length], [ANSWER, false, before + 1]);
  const mine = chats().at(-1);
  check("only his text went out, with the key and the model", [mine.model, mine.messages.map((one) => one.content), mine.key], [FLASH, [MINE], `Bearer ${KEY}`]);
  check("no session runs, so it can only be copied", [await has("[data-own-no-session]"), await has("[data-do=own-into]"), await has("[data-do=own-copy]")], [true, false, true]);
  await w.until(`document.querySelector("[data-task]")?.innerText.includes("твоя задача")`);
  check("the list says whose it was, with what it cost", (await every("[data-task]"))[0].includes(`твоя задача, проект „${store}“`));
  await w.picture("10-own-answer");
  await w.picture("10-own-answer-dark", true);

  await seen(`Провери ${SHOP}`);
  await press("[data-do=own-send]");
  await w.until(`document.querySelector("${OWN} [data-own-why]")?.innerText`);
  check("a value from „Тайни“ in his own text stays here too, and is named", [(await why()).includes("„Ключ за магазина“"), chats().length], [true, before + 1]);
  await write("а".repeat(50_001));
  await w.until(`document.querySelector("${OWN} [data-own-why]")?.innerText.includes("твърде дълъг")`);
  check("too long: it says so, and the button is closed", await w.js(`document.querySelector("[data-do=own-send]").disabled`));

  holds = true;
  await seen("Дълга задача.");
  await press("[data-do=own-send]");
  await count(before + 2);
  await appears("[data-do=own-stop]");
  w.cross();
  await appears("dialog [data-what=helpers]");
  check("nothing else works, and still the window asks before it closes", await every("dialog [data-what=helpers] li"), [`Твоя задача: помощник ${FLASH}`]);
  await w.picture("11-own-closing");
  await press("dialog [data-do=stay]");
  await goes("dialog");
  await press("[data-do=own-stop]");
  await w.until(`document.querySelector("${OWN} [data-own-why]")?.innerText.startsWith("Спряно")`);
  for (let i = 0; i < 100 && held; i++) await sleep(50);
  check("„Спри“ breaks it off", held, 0);
  holds = false;

  console.log("With the session: what is marked in it, the answer in its field, the line in its field");
  const got1 = join(data, "profiles/claude-work/received.txt");
  const field = async (what) => {
    for (let i = 0; i < 200 && !readFileSync(got1, "utf8").includes("\x1b[201~"); i++) await sleep(50);
    return readFileSync(got1, "utf8").replace(/\x1b\[(?!20[01]~)[\d;?]*[A-Za-z]/g, "") === `\x1b[200~${what}\x1b[201~`;
  };
  await write("");
  await go(1);
  await w.click("article [data-do=start], article [data-do=resume], article [data-do=continue]");
  await inTerminal(1);
  const row = await w.js(`(()=>{const b=[...document.querySelectorAll(".xterm-rows > div")].findLast(r=>r.innerText.replaceAll("\\u00a0"," ").includes("[takes a paste]")).getBoundingClientRect();return [b.left,b.top+b.height/2,b.width]})()`);
  const mouse = (kind, x, buttons) => w.send("Input.dispatchMouseEvent", { type: kind, x, y: row[1], button: "left", buttons, clickCount: 1 });
  await mouse("mousePressed", row[0] + 1, 1);
  for (let i = 1; i <= 10; i++) await mouse("mouseMoved", row[0] + (row[2] * i) / 11, 1);
  await mouse("mouseReleased", row[0] + (row[2] * 10) / 11, 0);
  await sleep(100);
  await w.key("KeyG", "G", 71, 10);
  await press("dialog[data-what=messages] [data-do=ask-helper]");
  await appears(`${OWN} textarea`);
  await w.until(`document.querySelector("${OWN} textarea").value`);
  check("what is marked in the session stands in the task, with the keyboard there", [await w.js(`document.querySelector("${OWN} textarea").value`), await w.js("document.activeElement?.name")], ["[takes a paste]", "own-task"]);
  await press("[data-do=own-send]");
  await appears("[data-do=own-into]");
  check("the button names the session", await words("[data-do=own-into]"), `Сложи в полето на „${its}“`);
  await w.picture("12-own-into");
  writeFileSync(got1, "");
  await press("[data-do=own-into]");
  await w.until(`document.querySelector('article[data-of="1"] .xterm')`);
  check("the answer is in its field, as a paste without Enter", await field(ANSWER));
  await w.key("KeyG", "G", 71, 10);
  await press("dialog[data-what=messages] [data-do=ask-helper]");
  await appears(".helpers [data-how]");
  check("the answer is still there", await has(`${OWN} [data-own-answer]`));
  await w.click(".helpers [data-how] summary");
  writeFileSync(got1, "");
  await press("[data-do=line-into]");
  await w.until(`document.querySelector('article[data-of="1"] .xterm')`);
  check("the line for the session is in its field, not sent", await field(HELPER_LINE));

  const again = family(w.pid);
  w.cross();
  await sleep(500);
  if (await has("dialog").catch(() => false)) void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  check("nothing of that window is left", await left(again, 60_000), []);
  service.close();

  console.log("What is left behind");
  const files = filesIn(data);
  check("no key in any file that the window left", files.filter((file) => shapes.some((form) => readFileSync(file).includes(form))).map((file) => file.slice(data.length + 1)), []);
  check("nor in what the session got", filesIn(asks).filter((file) => shapes.some((form) => readFileSync(file).includes(form))), []);
  const record = readFileSync(join(data, "helper-uses.jsonl"), "utf8");
  check("the record has no answer", record.includes(ANSWER), false);
  console.log(`     ${files.length} files, ${heard.length} requests to the made-up service`);
});
