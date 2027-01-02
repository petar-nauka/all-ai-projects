// A conversation with OpenCode in the window, paid with a key: `npm run trial:opencode`. OpenCode is played by
// `desk-opencode-play`, the key is made up, and the model is a made-up service of this file, on a port of this
// computer. The window and its relay are real. Nothing leaves the computer and nothing is paid.
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { CLOUD, tellsLists } from "./made-up-cloud.mjs";
import { built, check, family, open, place, prepare, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const KEY = "example-ollama-key-not-real";
const START = "article [data-do=start]";
const HELD = "[data-what=other-model-held]";
const ONE = 12_000 * 150 + 900 * 500;
const filesIn = (at) => readdirSync(at, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? filesIn(join(at, e.name)) : [join(at, e.name)]));
const shapes = [Buffer.from(KEY), Buffer.from(KEY, "utf16le"), Buffer.from(Buffer.from(KEY).toString("base64").slice(0, -4))];

/** What came to the made-up service: whether with the key, and whether a conversation was named to it. */
const asked = [];
/** What was asked of its lists and of the money. */
const lists = [];
/** Commands that the made-up model asks for, when the message says „мрежа“. The relay lets none through. */
const ways = [String.raw`dir \\127.0.0.1\none\x`, "cd $env:TEMP"].map((command) => JSON.stringify({ command }));
const service = createServer((request, answer) => {
  let body = "";
  request.setEncoding("utf8").on("data", (part) => (body += part)).on("end", async () => {
    if (tellsLists(request, answer, KEY, lists)) return;
    asked.push({ key: request.headers.authorization === `Bearer ${KEY}`, talk: Object.keys(request.headers).filter((name) => name.includes("session")).length > 0 });
    const calls = body.includes("мрежа") && ways.length ? [{ index: 0, id: "call-1", type: "function", function: { name: "shell", arguments: ways.shift() } }] : null;
    const said = calls ? `data: ${JSON.stringify({ choices: [{ delta: { tool_calls: calls } }] })}\n\ndata: {"choices":[{"delta":{},"finish_reason":"tool_calls"}],"usage":{"prompt_tokens":12000,"completion_tokens":900}}\n\ndata: [DONE]\n\n` : `data: {"choices":[{"delta":{"content":"да"}}]}\n\ndata: {"choices":[],"usage":{"prompt_tokens":12000,"completion_tokens":900}}\n\ndata: [DONE]\n\n`;
    if (body.includes("бавно")) await sleep(6000);
    answer.writeHead(200, { "content-length": Buffer.byteLength(said) }).end(said);
  });
});
await new Promise((r) => service.listen(0, "127.0.0.1", r));

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const [one, two] = ["Проект 1", "Проект 2"].map((name) => join(folders, name));
  for (const folder of [one, two]) mkdirSync(folder, { recursive: true });
  writeFileSync(join(one, "план.md"), "# План\n\n1. Купи семена\n2. Полей\n3. Окопай\n4. Чакай\n5. Бери\n");
  prepare(data, folders, programs);
  // It is found by this name, and in a trial only the one beside it is started.
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "opencode.exe"));
  copyFileSync(join(built, "desk-opencode-play.exe"), join(programs, "desk-opencode-play.exe"));
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, PROJECT_DESK_MODEL_PORTS: `ollama-cloud=${service.address().port}` });
  let w;
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const pick = (selector, part) =>
    w.js(`(()=>{const s=document.querySelector(${q(selector)});s.selectedIndex=[...s.options].findIndex(o=>o.text.includes(${q(part)}));s.dispatchEvent(new Event("change",{bubbles:true}));return s.selectedIndex})()`);
  const played = () => family(w.pid).filter((p) => /opencode/i.test(p.name)).map((p) => p.name);
  const toProject = (n) => w.click(`[data-tab="${n}"] .name`);
  let id;
  const tick = async () => {
    await w.click("#tab-overview");
    if (!(await has("[data-project='1']"))) await w.click("[data-control=quiet]");
    await press(`[data-project="1"] [data-do=change]`);
    await w.click(`[data-project="1"] input[name=place][value="ollama-cloud"]`);
    await press(`[data-project="1"] form button[type=submit]`);
    await goes(`[data-project="1"] form`);
  };
  /** The cross, and then the question about what still runs. */
  const close = async () => {
    w.cross();
    await sleep(700);
    if (await has("[data-do=close-all]").catch(() => false)) void w.click("[data-do=close-all]").catch(() => {});
    await w.gone();
  };
  const reads = (part) => w.until(`document.querySelector(".panel .list")?.innerText.includes(${q(part)})`);
  const ready = () => w.until(`document.querySelector(".panel")?.dataset.ready==="true"`).catch(async (e) => {
    console.log(await w.js(`document.querySelector("article")?.innerText`), played());
    await w.picture("not-ready");
    throw e;
  });
  const type = async (said) => {
    await w.click(".panel .write textarea");
    await w.type(said);
  };
  const say = async (said) => {
    await type(said);
    await w.key("Enter", "Enter", 13);
  };
  const line = () => w.js(`document.querySelector(".panel .write textarea").value`);
  const cost = () => w.js(`+(document.querySelector("[data-is=cost]")?.dataset.cost??-1)`);
  const mark = (id) => w.js(`document.querySelector('.sessions-row [data-session="${id}"] [data-mark]')?.dataset.class??""`);

  w = await start();
  await w.size(1500, 900);

  /** „Друг модел“, with a session of its own in this project. */
  const another = async () => {
    await w.click("[data-new=opencode]");
    await appears("[data-what=model-choice]");
  };

  console.log("The key, in the new session itself");
  await toProject(1);
  await another();
  check("nothing can be started before a model is chosen, and nobody was asked", [await has(START), lists.length + asked.length], [false, 0]);
  check("beside Claude Code and Codex stands one choice for all others", await w.js(`[...document.querySelectorAll("input[name=program]")].map(i=>i.value)`), ["claude-code", "codex", "opencode"]);
  await appears("[data-place=ollama-cloud] [data-do=connect]");
  await w.picture("01-nothing-connected");
  await w.picture("01-nothing-connected-dark", true);
  await w.click("[data-place=ollama-cloud] [data-field=key]");
  await w.type(KEY);
  await press("[data-place=ollama-cloud] [data-do=connect]");
  await appears("[data-what=models]");
  const offered = () => w.js(`[...document.querySelectorAll('[data-what=models] [data-group="ollama-cloud"] [data-model]')].map(b=>b.dataset.model)`);
  await w.until(`document.querySelectorAll('[data-group="ollama-cloud"] [data-model]').length>=5`);
  await w.picture("02-list");
  await w.click(`[data-group="ollama-cloud"] [data-do=all]`);
  check("all models of the cloud, none left out", (await offered()).sort(), [...CLOUD].sort());
  check("one without tools is there and cannot be chosen", await w.js(`document.querySelector('[data-model="minimax-m3"]').getAttribute("aria-disabled")`), "true");
  await w.click("[data-field=find]");
  await w.type("new");
  await w.until(`document.querySelectorAll("[data-model]").length===1`);
  check("the search", await offered(), ["a-new-one:7b"]);
  await w.js(`(i=>{i.value="";i.dispatchEvent(new Event("input",{bubbles:true}))})(document.querySelector("[data-field=find]"))`);
  await w.click(`[data-group="ollama-cloud"] [data-model="glm-5.3-flash"]`);
  await w.until(`document.querySelector("[data-what=chosen][data-chosen]")?.dataset.chosen==="glm-5.3-flash"`);

  console.log("Before the start");
  id = await w.js(`window.__TAURI_INTERNALS__.invoke("model_places").then(all=>all.find(p=>p.id==="ollama-cloud").accounts.find(a=>a.startsWith("opencode")))`);
  check("who is paid stands over the button", await words("[data-what=pays-how]"), "Плаща се от сметката ти в Ollama.");
  check("the button", await words(START), "Пусни");
  check("a conversation, and no other way is offered", [await has("article input[name=way]"), await has("article [data-do=way]")], [false, false]);
  await w.click("[data-what=more] summary");
  const card = await words("[data-what=more]");
  check("where the text goes, who approves, and what works underneath", ["Работи чрез: OpenCode", "При Ollama, не при Anthropic", "Кой разрешава Ти", "не може да им пише", "докато натиснеш „Спри хода“"].filter((part) => !card.includes(part)), []);
  check("the relay was asked nothing and nothing of OpenCode is there before a press", [played(), asked.length], [[], 0]);
  await w.picture("04-before-start");
  await w.picture("04-before-start-dark", true);

  console.log("The conversation");
  await press(START);
  await ready();
  check("one OpenCode, the stand-in", played(), ["desk-opencode-play.exe"]);
  check("it says that it is a trial and what is paid", (await words("[data-is=first]")).includes("още не е изпитван с истински проект"));
  check("one line says who is paid and where the text goes", (await words("[data-what=pays]")).includes("текстът отива при ollama.com"));
  await w.picture("05-ready");
  await say("команда");
  await appears(".panel [data-do=accept]");
  check("the mark of the session: it waits for him", await mark(1), "waits");
  await w.picture("06-asks");
  await press(".panel [data-do=accept]");
  await reads("В папката има два файла");
  await ready();
  check("the cost is that of the two questions", await cost(), 2 * ONE);
  await w.until(`document.querySelector('.sessions-row [data-session="1"] [data-mark]')?.dataset.class==="over"`);
  await w.picture("07-answered");
  await w.picture("07-answered-dark", true);

  check("the day of the prices is written as a day", (await words("[data-is=cost]")).endsWith("по цени от 01.01.2027"));

  console.log("A ready message in the middle of a turn");
  await say("бавно");
  await w.until(`document.querySelector(".panel")?.dataset.turn!=="none"`);
  check("the button is that for sending, and is shut", await w.js(`(b=>[b.innerText,b.disabled])(document.querySelector(".panel [data-do=add]"))`), ["Изпрати", true]);
  await w.key("KeyG", "G", 71, 10);
  await appears("dialog[data-what=messages]");
  check("the list says that it only goes into the field", await w.js(`document.querySelector("dialog[data-what=messages] [aria-selected=true]")?.dataset.how`), "put");
  await w.picture("07-message");
  await w.key("Enter", "Enter", 13);
  await goes("dialog[data-what=messages]");
  await w.until(`document.querySelector(".panel .write textarea").value`);
  const put = await line();
  await reads("Получих: „бавно“");
  await ready();
  await sleep(1000);
  check("it stays in the field after the turn, and was not sent", [(await line()) === put, await w.js(`document.querySelectorAll(".panel .list .person").length`)], [true, 2]);
  await w.js(`document.querySelector(".panel .write textarea").select()`);
  await w.key("Delete", "Delete", 46);

  console.log("What the end of the day asks");
  const tell = (command, given) => w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-opencode-talk|${command}",${JSON.stringify({ place: "session-1", ...given })}).then(a=>JSON.stringify(a??null),String)`);
  await tell("say", { text: "промяна", pictures: [], files: [], mark: "day-1" });
  await press(".panel [data-do=accept]");
  await reads("Готово, заглавието е ново.");
  await ready();
  const became = JSON.parse(await tell("outcome", { mark: "day-1" }));
  check("it knows its message, that it is done, and the file that it wrote", [became.stage, became.wrote.map((file) => file.split("\\").at(-1))], ["done", ["план.md"]]);

  console.log("The tick is taken away while it runs");
  await tick();
  await toProject(1);
  await w.choose(1);
  await appears(`${HELD}[data-why=not-allowed-here]`);
  const before = asked.length;
  await type("Отнето");
  check("nothing can be sent, and it stays in the line", [await w.js(`document.querySelector(".panel [data-do=say]").disabled`), await line()], [true, "Отнето"]);
  const straight = await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-opencode-talk|say",{place:"session-1",text:"Отстрани",pictures:[],files:[]}).then(()=>"it went",String)`);
  check("nor past the page", [straight.includes("вече не е разрешен в този проект"), asked.length], [true, before]);
  await w.picture("08-tick-away");
  await tick();
  await toProject(1);
  await w.choose(1);
  await goes(HELD);
  await press(".panel [data-do=say]");
  await reads("Получих: „Отнето“");

  console.log("A helper goes on after the answer, and is stopped");
  await say("помощник");
  await press(".panel [data-do=accept]");
  await appears("[data-is=rest]");
  await sleep(700);
  check("the mark says that it still works", await mark(1), "works");
  await w.picture("09-after-the-answer");
  await press("[data-do=stop-rest]");
  await goes("[data-is=rest]");
  const after = asked.length;
  await sleep(4000);
  check("nothing is asked after the stop, and nothing of it is left", [asked.length - after, played()], [0, []]);
  await say("здравей отново");
  await reads("Получих: „здравей отново“");

  console.log("What the relay holds back is said, with what was written");
  const held = () => w.js(`JSON.stringify([...document.querySelectorAll("[data-is=held-back]")].map(p=>[p.dataset.why,p.querySelector("code")?.innerText]))`).then(JSON.parse);
  await say("мрежа");
  await w.until(`document.querySelectorAll("[data-is=held-back]").length===1`);
  await ready();
  await say("мрежа");
  await w.until(`document.querySelectorAll("[data-is=held-back]").length===2`);
  await ready();
  check("why, and which place or path", await held(), [["network", String.raw`\\127.0.0.1\none\x`], ["unclear", "$env:TEMP"]]);
  check("nothing asked for a permission", await has(".panel [data-do=accept]"), false);
  await w.picture("09-held-back");
  const paid = await cost();

  console.log("The process is stopped, and goes on by the button above");
  await press("article [data-do=end]");
  await press(".panel [data-do=end-yes]");
  await w.until(`document.querySelector("article [data-do=start]")?.innerText.includes("Продължи")`);
  check("the button above says that it is paid, and nothing of it is left", [await words(START), played()], ["Продължи", []]);
  await w.picture("10-stopped");
  await press(START);
  await ready();
  check("one press is enough", [await has(HELD), played()], [false, ["desk-opencode-play.exe"]]);

  console.log("A second conversation beside it");
  await another();
  await appears("[data-what=chosen]");
  check("the last one stands chosen", await w.js(`document.querySelector("[data-what=chosen]").dataset.chosen`), "glm-5.3-flash");
  await press(START);
  await ready();
  await say("втора");
  await reads("Получих: „втора“");
  check("each has its own OpenCode and its own cost", [played().length, await cost()], [2, ONE]);
  await w.choose(1);
  await w.until(`document.querySelector("[data-is=cost]")`);
  check("the first is as it was", await cost(), paid);
  await say("помни ли");
  await reads("Получих: „помни ли“");
  const together = await cost();

  console.log("Its place in the list");
  const menu = `document.querySelector('.sessions-row [data-session="1"]').dispatchEvent(new MouseEvent("contextmenu",{bubbles:true,clientX:200,clientY:120}))`;
  await w.js(menu);
  await sleep(400);
  check("the menu offers no terminal", [await has("[role=menu] [data-do=rename]"), await has("[role=menu] [data-do=way]")], [true, false]);
  await w.picture("10-menu");
  await w.key("Escape", "Escape", 27);

  console.log("After the window was closed and opened");
  await close();
  w = await start();
  await w.size(1500, 900);
  await toProject(1);
  await w.choose(1);
  await reads("Получих: „здравей отново“");
  check("the conversation is there with its cost, and nothing starts by itself", [await cost(), played()], [together, []]);
  const GO = ".panel [data-do=go-on]";
  await appears(GO);
  check("to go on is paid", await words(GO), "Продължи");
  await w.picture("11-after-closing");
  await press(GO);
  await ready();
  await say("още едно");
  await reads("Получих: „още едно“");
  check("it goes on", await cost(), together + ONE);
  await w.click("[data-do=look]");
  await appears("#look-choice:popover-open");
  await w.click("#look-choice input[name=language][value=en]");
  await w.key("Escape", "Escape", 27);
  await w.until(`document.documentElement.lang==="en"`);
  await w.picture("12-english");
  await w.size(720, 700);
  await w.picture("13-narrow");
  check("at a width of 720 nothing goes past the edge", await w.js(`document.documentElement.scrollWidth<=720`));

  console.log("Whose key came, and where the key is");
  check("every question had the key, and none tells the service which conversation it is", [asked.filter((a) => !a.key).length, asked.filter((a) => a.talk).length], [0, 0]);
  await close();
  const holds = [...filesIn(data), ...filesIn(folders)].filter((file) => existsSync(file) && shapes.some((shape) => readFileSync(file).includes(shape)));
  check("the key is in no file of the data and of the projects", holds, []);
});
