// Independent opinions in the window: `npm run trial:opinions`. One question to a conversation with Claude Code, to one
// with Codex, to a terminal and to a model. The programs are stand-ins and the service of the models is made up and
// listens on this computer: no model is asked and nothing is paid. The key is made up too.
//   node scripts/trial-opinions.mjs [folder for pictures]
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { measureHere } from "./contrast.mjs";
import { began, built, check, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const KEY = "example-helper-key-not-real";
const FLASH = "mimo-v2.6-flash";
const START = "article [data-do=start]";
/** By these words each text is known, wherever it lies. */
const [ASKED, CLAUDE, HIS, MODEL] = ["глухарче-17", "папратка-23", "кимион-41", "мащерка-03"];
const QUESTION = `Да сменим ли базата на каталога? ${ASKED}`;
const FROM_CLAUDE = `Аз съм Claude и бих изчакал. ${CLAUDE}\n\nПрепоръка: останете на сегашната база до пролетта\nРиск: справките ще се бавят още`;
const FROM_CLAUDE_EN = "I am Claude and I would wait. fern-23\n\nRecommendation: stay with the present database until spring\nRisk: the reports stay slow for longer";
const FROM_MODEL_EN = "Change it now. thyme-03\n\nRecommendation: change the database this week\nRisk: two days without search";
const FROM_MODEL = `Сменете я сега. ${MODEL}\n\nПрепоръка: сменете базата тази седмица\nРиск: два дни без търсене`;
const WAITS = "[data-asked]";

await trial(async () => {
  // ---------------------------------------------------------------- the made-up service
  const heard = [];
  /** What it answers with, or nothing: then it holds until it is let go or the other side leaves. */
  let says = null;
  const held = new Set();
  const service = createServer((asked, answer) => {
    let body = "";
    asked.setEncoding("utf8").on("data", (some) => (body += some));
    asked.on("end", () => {
      const it = body ? JSON.parse(body) : {};
      heard.push({ path: asked.url, ...it });
      answer.writeHead(200, { "content-type": "application/x-ndjson" });
      const line = (what) => answer.write(`${JSON.stringify(what)}\n`);
      const finish = (words) => {
        held.delete(finish);
        line({ message: { content: words }, done: false });
        line({ message: { content: "" }, done: true, done_reason: "stop", prompt_eval_count: 40, eval_count: 20 });
        answer.end();
      };
      if (says) return finish(says(it.messages.at(-1).content));
      held.add(finish);
      answer.on("close", () => held.delete(finish));
    });
  });
  await new Promise((ready) => service.listen(0, "127.0.0.1", ready));
  const chats = () => heard.filter((one) => one.path === "/api/chat");
  const settles = async (what) => {
    for (let i = 0; i < 200 && !what(); i++) await sleep(50);
    return what();
  };

  // ---------------------------------------------------------------- the data and the programs
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const shop = join(folders, "Магазин");
  mkdirSync(shop, { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(programs, "desk-claude-plays.exe"));
  const home = (account) => join(data, "profiles", account);
  writeFileSync(join(home("claude-work"), "stand-in.txt"), "started commands remembers play=say");
  /** What the conversation with Claude Code answers from now on. */
  const claudeSays = (text) => {
    const message = { id: "m1", role: "assistant", model: "stand-in", content: [{ type: "text", text }] };
    writeFileSync(join(home("claude-work"), "say.jsonl"), `${JSON.stringify({ type: "assistant", parent_tool_use_id: null, message })}\n`);
  };
  claudeSays(FROM_CLAUDE);
  writeFileSync(join(home("codex-work"), "stand-in.txt"), "record started play=formats");
  writeFileSync(join(home("claude-personal"), "received.txt"), "");
  const lines = (account) => {
    const file = join(home(account), "record.jsonl");
    if (!existsSync(file)) return [];
    const all = readFileSync(file, "utf8");
    return all.slice(0, all.lastIndexOf("\n") + 1).split("\n").filter(Boolean);
  };
  const toClaude = () => lines("claude-work").map((l) => JSON.parse(l)).filter((m) => m.type === "user").map((m) => [m.message.content].flat().map((part) => part.text ?? part).join(""));
  const toCodex = () => lines("codex-work").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7))).filter((m) => m.method === "turn/start").map((m) => m.params.input.map((part) => part.text).join(""));
  const typed = () => readFileSync(join(home("claude-personal"), "received.txt"), "utf8");
  const files = () => (existsSync(join(shop, "shared-tables")) ? readdirSync(join(shop, "shared-tables")) : []);
  /** The words of the answers in our own data, as anybody would search for them. The programs keep their own. */
  const filesIn = (at) => readdirSync(at, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? filesIn(join(at, e.name)) : [join(at, e.name)]));
  const found = () => filesIn(join(data, "tables")).filter((file) => [CLAUDE, HIS, MODEL].some((word) => [Buffer.from(word), Buffer.from(word, "utf16le")].some((one) => readFileSync(file).includes(one))));

  // ---------------------------------------------------------------- the window
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const openIt = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, PROJECT_DESK_TRIAL_HELPER_PORT: String(service.address().port) });
  let w = await openIt();
  await w.size(1700, 1250);
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const every = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const type = async (selector, value) => {
    await w.click(selector);
    await w.js(`document.querySelector(${q(selector)}).select()`);
    await w.type(value);
  };
  const go = (n) => w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  const both = async (name) => {
    await w.picture(name);
    await w.picture(`${name}-dark`, true);
  };
  const readable = async (name) => {
    const { window, panels } = await measureHere(w, name);
    check(`every text has a contrast of 4.5 or more: ${name}`, [...window, ...panels], []);
  };
  /** Nothing more goes to the service, also a while later. */
  const paysNoMore = async (what) => {
    const until = chats().length;
    await sleep(1500);
    check(what, [chats().length - until, held.size], [0, 0]);
  };
  const table = async () => {
    if (!(await has(".tables"))) await w.beside("table");
    await appears(".tables");
    if (await has(".tables [data-do=back]")) await press(".tables [data-do=back]");
  };
  const ask = async (question, sessions, model) => {
    await table();
    await press(".tables [data-do=new]");
    await w.click("[data-how=alone]");
    await type("[data-field=question]", question);
    for (const id of sessions) await w.click(`[data-seat="${id}"]`);
    if (model) await press(`[data-model="${model}"]`);
  };
  const states = () => w.js(`Object.fromEntries([...document.querySelectorAll(".tables ${WAITS}")].map(e=>[e.dataset.asked,e.dataset.state]))`);
  const become = async (wanted) => {
    await w.until(`${q(Object.entries(wanted))}.every(([n,s])=>document.querySelector('.tables [data-asked="'+n+'"]')?.dataset.state===s)`).catch(() => {});
    return states();
  };
  const out = () => w.js(`(()=>{const edge=document.querySelector(".tables").getBoundingClientRect().right;return [...document.querySelectorAll(".tables *")].filter(e=>!e.closest(".text")&&e.checkVisibility()&&e.getBoundingClientRect().right>edge+1).map(e=>e.className||e.tagName)})()`);

  console.log("The sessions, the key and the model");
  await go(1);
  for (const [account, way] of [["claude-work", "conversation"], ["codex-work", "conversation"], ["claude-personal", "terminal"]]) {
    const id = await w.make(account, way);
    await press(START);
    if (way === "terminal") {
      await w.until(`${standing(id)}.startsWith("пусната") && ${began} && ${screen}.some(r=>r.includes("[takes a paste]"))`);
      continue;
    }
    await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
    if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
    await appears(".panel[data-ready=true]");
  }
  await ask(QUESTION, [], null);
  check("without a ticked model the page says how one can take part", [await has("[data-model]"), (await words(".tables fieldset:has([data-seat])")).includes("Може да участва и модел на Ollama")], [false, true]);
  await press(".tables [data-do=cancel]");
  await go();
  await w.page("#secrets");
  await press(".secrets [data-do=add]");
  await type("dialog [data-field=name]", "Ключ за помощници");
  await type("dialog [data-field=value]", KEY);
  await w.click("dialog [data-whom=chosen]");
  await w.click('dialog [data-project="1"]');
  await w.click("dialog [data-do=act]");
  await goes("dialog");
  await w.click(".secrets [data-do=back]");
  await w.ofProject(1, "helpers");
  await appears(".helpers [data-form=choice]");
  await w.click(`[data-model="${FLASH}"] input`);
  await w.js(`(s=>{s.selectedIndex=1;s.dispatchEvent(new Event("change",{bubbles:true}))})(document.querySelector("[name=key]"))`);
  await press("[data-do=keep]");
  await w.until(`document.querySelector("[data-said=choice]")?.innerText==="Запазено."`);
  await type("[name=day]", "0.05");
  await press("[data-do=keep-day]");
  await w.until(`document.querySelector("[data-said=day]")?.innerText==="Запазено."`);
  await w.click(".helpers [data-do=back]");
  await goes(".helpers");

  console.log("The question");
  await go(1);
  await ask(QUESTION, [1, 2, 3], FLASH);
  await w.until(`/най-много/.test(document.querySelector('label:has([data-model])')?.innerText)`);
  check("each says what it costs, and the terminal that he puts the answer in", [(await words('label:has([data-seat="1"]) [data-is=way]')), (await words('label:has([data-seat="3"]) [data-is=way]')).includes("отговора слагаш ти"), /плаща се · най-много (под )?0,00\d \$/.test(await words("label:has([data-model]) [data-is=way]"))], ["едно съобщение от абонамента", true, true]);
  check("nothing has gone out before the press", [toClaude(), toCodex(), chats().length, typed().includes(ASKED)], [[], [], 0, false]);
  check("nor has the service heard of the question while its price was looked for", JSON.stringify(heard).includes(ASKED), false);
  check("nothing goes out at the side", await out(), []);
  await both("1-question");
  await readable("the question");
  await press(".tables [data-do=text]");
  await appears("dialog [data-is=text]");
  const whole = await w.js(`document.querySelector("dialog [data-is=text]").textContent`);
  await both("2-exact");
  await press('dialog [data-do="act"]');
  await goes("dialog");

  console.log("While one is still awaited");
  check("the conversations have answered; the terminal waits for him, and the model is asked", await become({ 0: "answered", 1: "answered", 2: "asked", 3: "asked" }), { 0: "answered", 1: "answered", 2: "asked", 3: "asked" });
  await settles(() => chats().length === 1);
  check("each got exactly the text that he has read, once", [toClaude(), toCodex(), chats().map((one) => one.messages.at(-1).content)], [[whole], [whole], [whole]]);
  check("the terminal has it too", typed().includes(ASKED));
  check("nothing of an answer is on the page", [(await words(".tables")).includes(CLAUDE), await has("[data-opinion]")], [false, false]);
  check("nor in the project or in our data", [files(), found()], [[], []]);
  check("it says that a session is not stopped by that button", (await words(".opinions")).includes("не спира сесията"));
  await press('[data-asked="2"] [data-do=answer]');
  await appears("dialog [data-field=opinion]");
  await type("dialog [data-field=opinion]", `Не знам. ${HIS}`);
  await both("3-put-answer");
  await press("dialog [data-do=act]");
  await goes("dialog");
  check("his is taken, and still nothing is shown", [(await become({ 2: "answered" }))["2"], await has("[data-opinion]")], ["answered", false]);
  await both("4-waits");
  await readable("while one is awaited");
  [...held].forEach((finish) => finish(FROM_MODEL));
  await appears("[data-opinion]");

  console.log("The answers, without names");
  check("four, with letters", await w.js(`[...document.querySelectorAll("[data-opinion]")].map(e=>e.dataset.opinion)`), ["А", "Б", "В", "Г"]);
  const all = await w.js(`document.querySelector(".opinions").textContent`);
  check("all four texts are there", [CLAUDE, HIS, MODEL].map((one) => all.includes(one)), [true, true, true]);
  check("the name in an answer is covered, and whose they are is not said", [all.includes("Аз съм ▇▇▇"), /Claude|Codex|mimo/i.test(all), await has("[data-is=who]")], [true, false, false]);
  check("our data has still no word of them that a search finds", found(), []);
  check("nothing goes out at the side", await out(), []);
  await both("5-answers");

  console.log("The comparison, by the model that has answered too");
  says = (asked) => {
    const letter = asked.match(new RegExp(`Мнение (.):(?:(?!Мнение .:)[\\s\\S])*${MODEL}`))[1];
    return `## Съгласни са\n- няма\n\n## Противоречат си\n- ${letter}: иска смяна сега | ${letter}: „Сменете я сега“\n\n## Риск, видян само от един\n- ${letter}: спиране | ${letter}: „три дни без търсене“\n\n## Какво препоръчва всеки\n- ${letter}: смяна | ${letter}: „сменете базата тази седмица“`;
  };
  await press(".opinions [data-do=compare]");
  await appears("dialog [data-by]");
  check("whoever has answered stands last and says so", (await every("dialog .seat")).at(-1).includes("сравнява и своето мнение"));
  await w.click(`dialog [data-by="${FLASH}"]`);
  await appears("[data-dialog=makers]");
  check("a model that is to read the words of others is asked about first, and nothing went", chats().length, 1);
  await both("6-makers");
  await press("[data-dialog=makers] [data-do=act]");
  await appears("dialog [data-by]");
  await w.click(`dialog [data-by="${FLASH}"]`);
  await appears("dialog [data-is=exact]");
  const sent = await w.js(`document.querySelector("dialog [data-is=exact] pre").textContent`);
  check("what goes to it has letters and no names", [/Claude|Codex|mimo/i.test(sent), sent.includes("▇▇▇")], [false, true]);
  check("it says that the answers go to Ollama", await has("dialog [data-is=to-ollama]"));
  await both("7-who-compares");
  await press("dialog [data-do=act]");
  await appears("[data-is=comparison] [data-part]");
  check("it went once, exactly so", chats().slice(1).map((one) => one.messages.at(-1).content), [sent]);
  check("the invented quotation is marked, the others are not", await w.js(`document.querySelectorAll("[data-is=not-found]").length`), 1);
  await both("8-comparison");
  await readable("the answers with a comparison");
  await paysNoMore("a comparison is paid once");

  console.log("His choice, and the file");
  check("no file before he wants one", files(), []);
  await press("[data-choose='0']");
  await appears("[data-is=chose]");
  check("then the names are there", (await every("[data-is=who]")).length, 4);
  await press(".opinions [data-do=write]");
  await w.until(`document.querySelector(".opinions [data-is=file]")?.innerText.startsWith("Записано")`);
  const [file] = files();
  const kept = readFileSync(join(shop, "shared-tables", file), "utf8");
  check("one file, with all of it", [files().length, [ASKED, CLAUDE, HIS, MODEL].every((one) => kept.includes(one))], [1, true]);
  await both("9-chosen");
  for (const [width, height] of [[1100, 820], [900, 700]]) {
    await w.size(width, height);
    check(`${width} wide: nothing goes out at the side`, await out(), []);
    await w.picture(`10-narrow-${width}`);
  }
  await w.size(1700, 1250);

  console.log("One that he does not wait for");
  says = null;
  await ask("Втори въпрос", [1], FLASH);
  await press(".tables [data-do=ask]");
  await become({ 0: "answered", 1: "asked" });
  check("the model holds", await settles(() => held.size === 1));
  await press('[data-asked="1"] [data-do=without]');
  await appears("[data-is=silent]");
  check("its request is broken off, and it says who gave no answer", [await settles(() => held.size === 0), (await words("[data-is=silent]")).startsWith(`${FLASH}: няма отговор, ти не го изчака.`), (await every("[data-opinion]")).length], [true, true, 1]);
  check("one answer alone is not compared", await has(".opinions [data-do=compare]"), false);
  await paysNoMore("and nothing more is asked or paid for it");
  check("Claude Code got this question once", toClaude().filter((one) => one.includes("Втори въпрос")).length, 1);
  await both("11-left");

  console.log("One that he removes while a model is asked");
  await ask("Излишен въпрос", [1], FLASH);
  await press(".tables [data-do=ask]");
  await become({ 0: "answered", 1: "asked" });
  await settles(() => held.size === 1);
  await press(".opinions [data-do=remove]");
  await appears("dialog[data-dialog=remove] [data-do=act]");
  await press("dialog [data-do=act]");
  await goes(".opinions");
  check("its request is broken off", await settles(() => held.size === 0));
  await paysNoMore("and nothing more is asked or paid for it either");
  await table();
  check("it is gone from the list, and the others stay", [(await every("[data-question]")).length, (await words(".tables")).includes("Излишен")], [2, false]);

  console.log("In English");
  await w.click("[data-do=look]");
  await w.until(`document.querySelector("#look-choice:popover-open")`);
  await w.click("#look-choice input[name=language][value=en]");
  await w.until(`document.documentElement.lang==="en"`);
  await w.key("Escape", "Escape", 27);
  claudeSays(FROM_CLAUDE_EN);
  /** Words in Bulgarian that are not a name or a text of the user. */
  const bulgarian = (at) => w.js(`(()=>{const own=[...document.querySelectorAll("[data-session] .name")].map(e=>e.innerText.trim()).filter(Boolean).concat("Служебен","Личен");
    const all=[...document.querySelectorAll(${q(at)}+" *")].flatMap(e=>[...e.childNodes].filter(n=>n.nodeType===3).map(n=>n.data)).join(" ");
    return own.reduce((rest,name)=>rest.replaceAll(name,""),all).match(/[а-я]+/gi)})()`);
  await go(1);
  await table();
  await ask("Should we change the database?", [1], FLASH);
  await w.until(`/at most/.test(document.querySelector('label:has([data-model])')?.innerText)`);
  check("the question: no Bulgarian", await bulgarian(".tables"), null);
  await both("13-english-question");
  await press(".tables [data-do=ask]");
  await become({ 0: "answered", 1: "asked" });
  await settles(() => held.size === 1);
  check("the waiting: no Bulgarian", await bulgarian(".opinions"), null);
  await both("14-english-waits");
  [...held].forEach((finish) => finish(FROM_MODEL_EN));
  await appears("[data-opinion]");
  check("the letters are Latin, and the two lines are found", [await w.js(`[...document.querySelectorAll("[data-opinion]")].map(e=>e.dataset.opinion)`), await has("[data-is=no-two]")], [["A", "B"], false]);
  says = (asked) => {
    const letter = asked.match(/Opinion (.):(?:(?!Opinion .:)[\s\S])*thyme-03/)[1];
    return `## They agree\n- none\n\n## They contradict each other\n- ${letter}: wants the change now | ${letter}: “Change it now”\n\n## A risk that only one saw\n- ${letter}: no search | ${letter}: “three days without search”\n\n## What each recommends\n- ${letter}: the change | ${letter}: “change the database this week”`;
  };
  await press(".opinions [data-do=compare]");
  await w.click(`dialog [data-by="${FLASH}"]`);
  await appears("dialog [data-is=to-ollama]");
  await w.until(`/at most/.test(document.querySelector('dialog label:has([data-by="${FLASH}"])')?.innerText)`);
  check("who compares: no Bulgarian", await bulgarian("dialog"), null);
  await both("15-english-who-compares");
  await press("dialog [data-do=act]");
  await appears("[data-is=comparison] [data-part]");
  check("the comparison: no Bulgarian, and the invented quotation is marked", [await bulgarian(".opinions"), await w.js(`document.querySelectorAll("[data-is=not-found]").length`)], [null, 1]);
  await both("16-english-comparison");
  await readable("the comparison in English");

  console.log("The next start, while a model was asked");
  says = null;
  await ask("The last question", [1], FLASH);
  await press(".tables [data-do=ask]");
  await become({ 0: "answered", 1: "asked" });
  await settles(() => held.size === 1);
  const before = chats().length;
  await sleep(500);
  w.cross();
  await appears("dialog [data-what=helpers]");
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  w = await openIt();
  await w.size(1700, 1250);
  await go(1);
  await appears("[data-is=silent]");
  check("it is not asked again, and it is said that it may have been paid", [chats().length, /may have been paid for/.test(await words("[data-is=silent]"))], [before, true]);
  await paysNoMore("nor a while later");
  await table();
  check("all four are in the list", (await every("[data-question]")).length, 4);
  await both("17-list");

  await w.close();
  service.close();
});
