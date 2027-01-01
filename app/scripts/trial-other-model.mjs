// A model of another maker inside Claude Code, paid with a key: `npm run trial:other-model`. The
// key is made up, Claude Code is a stand-in, and nothing asks a model or the service: the stand-in
// writes down the names of its variables, and of a key never the value.
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { began, built, check, family, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const KEY = "example-ollama-key-not-real";
const SECOND_KEY = "example-second-key-not-real";
const START = "article [data-do=start]";
const HELD = "[data-what=other-model-held]";
const LOOKS = ["modern", "2026", "islands", "thin-line", "warm-paper", "project", "glass", "console", "colour-islands"];
const OURS = [
  "ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_BASE_URL", "ANTHROPIC_CONFIG_DIR", "ANTHROPIC_DEFAULT_FABLE_MODEL", "ANTHROPIC_DEFAULT_HAIKU_MODEL",
  "ANTHROPIC_DEFAULT_OPUS_MODEL", "ANTHROPIC_DEFAULT_SONNET_MODEL", "ANTHROPIC_MODEL", "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC",
  "CLAUDE_CODE_MAX_CONTEXT_TOKENS", "CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST", "CLAUDE_CODE_SUBAGENT_MODEL", "CLAUDE_CODE_SUBAGENT_MODEL_FORCE",
  "CLAUDE_CODE_SUBPROCESS_ENV_SCRUB", "CLAUDE_CONFIG_DIR",
];
const filesIn = (at) => readdirSync(at, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? filesIn(join(at, e.name)) : [join(at, e.name)]));
const shapes = [KEY, SECOND_KEY].flatMap((v) => [Buffer.from(v), Buffer.from(v, "utf16le"), Buffer.from(Buffer.from(v).toString("base64").slice(0, -4))]);

/** A paid press, past the page. */
const PAY = (id) => `window.__TAURI_INTERNALS__.invoke("pay_for_start",{id:${id},versionIsFine:false}).then(()=>"pressed",String)`;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const name of ["Проект 1", "Проект 2"]) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(programs, "desk-claude-plays.exe"));
  const home = (account) => join(data, "profiles", account);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  // A key and an address that the user has for something else: none of them may reach a session.
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, ANTHROPIC_API_KEY: "made-up", ANTHROPIC_BASE_URL: "http://127.0.0.1:9" });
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
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|desk-claude-.*)\.exe$/i.test(p.name));
  const refused = async (what, why, part) => {
    await appears(`${HELD}[data-why=${why}]`);
    const said = await words(HELD);
    check(what, [said.includes(part), said.includes("Сесията не е пусната и нищо не е изпратено."), agents().map((p) => p.name)], [true, true, []]);
  };
  const toAccounts = async () => {
    await w.click("#tab-overview");
    if (await has("#accounts")) await w.click("#accounts");
    await appears("[data-what=accounts]");
  };
  /** The tick of the account in „Настройки“ of the first project is turned over. */
  const tick = async () => {
    await w.click("#tab-overview");
    if (!(await has("[data-project='1']"))) await w.click("[data-control=quiet]");
    await press(`[data-project="1"] [data-do=change]`);
    await w.click(`[data-project="1"] input[name=allowed][value="${id}"]`);
    await press(`[data-project="1"] form button[type=submit]`);
    await goes(`[data-project="1"] form`);
  };
  const toProject = (n) => w.click(`[data-tab="${n}"] .name`);
  const secret = async (name, value) => {
    await press(".secrets [data-do=add]");
    await w.click("dialog [data-field=name]");
    await w.type(name);
    await w.click("dialog [data-field=value]");
    await w.type(value);
    await press("dialog [data-do=act]");
    await goes("dialog");
  };
  // The text of the start before can still be there: the session has to be started too.
  const works = () => w.until(`${began} && ${standing(1)}.startsWith("пусната") && ${screen}.some(r=>r.startsWith("[updates off"))`);
  const rows = () => w.js(screen);
  const end = async (id) => {
    await w.click(".xterm-screen");
    await w.line("exit 0");
    await w.until(`${standing(id)}.startsWith("приключи с код 0")`);
  };

  w = await start();
  await w.size(1500, 900);

  console.log("The key in „Тайни“, and the account in „Акаунти“");
  await toAccounts();
  await press("[data-do=add-account]");
  await w.click("input[name=client][value=other-model]");
  check("no key yet: nothing can be added, and it says where a key goes", [await w.js(`document.querySelector("[data-do=add-yes]").disabled`), (await words("[data-what=price]")).includes("Тук ключ не се пише и не се показва.")], [true, true]);
  check("there is no tick for all projects", await has("input[name=everywhere]"), false);
  check("there is no field in which a key could be written", await w.js(`document.querySelectorAll("[data-what=new-account] input[type=password], [data-what=new-account] textarea").length`), 0);
  await w.picture("1-no-key");
  await press("[data-do=to-secrets]");
  await appears(".secrets");
  await secret("Ollama, пробен", KEY);
  await toAccounts();
  await press("[data-do=add-account]");
  await w.click("input[name=client][value=other-model]");
  check("the name of the key is offered", (await pick("select[name=key]", "Ollama, пробен")) > 0);
  check("the price stands beside the model", (await words("[data-what=price]")).includes("0,15 $ / 0,50 $"));
  await w.picture("2-form");
  await w.picture("2-form-dark", true);
  await press("[data-do=add-yes]");
  await w.until(`[...document.querySelectorAll("[data-account-of]")].length===5`);
  const id = await w.js(`[...document.querySelectorAll("[data-account-of]")].map(s=>s.dataset.accountOf).find(i=>!["claude-personal","claude-work","codex-personal","codex-work"].includes(i))`);
  const card = `[data-account-of="${id}"]`;
  check("its card: the model, its price and the name of the key", [await words(`${card} [data-what=model]`), await words(`${card} [data-what=key]`)], ["glm-5.3-flash, 0,15 $ / 0,50 $", "Ollama, пробен"]);
  await w.picture("3-account");
  writeFileSync(join(home(id), "stand-in.txt"), "started commands remembers");

  console.log("In no project until it is ticked");
  await toProject(1);
  await w.make("claude-personal", "terminal"); // 1
  await w.click("input[name=program][value=other-model]");
  await sleep(500);
  check("the third choice does not move the session to it", await w.js(`document.querySelector("input[name=program]:checked").value`), "claude-code");
  await w.picture("4-not-allowed");
  await w.click("#tab-overview");
  if (!(await has("[data-project='1']"))) await w.click("[data-control=quiet]");
  await press(`[data-project="1"] [data-do=change]`);
  check("no project has it by itself", await w.js(`document.querySelector("[data-project='1'] input[name=allowed][value='${id}']").checked`), false);
  await w.click(`[data-project="1"] input[name=allowed][value="${id}"]`);
  await press(`[data-project="1"] form button[type=submit]`);
  await goes(`[data-project="1"] form`);

  console.log("The start");
  await toProject(1);
  await w.choose(1);
  await w.click("input[name=program][value=other-model]");
  await appears("[data-what=other-model-card]");
  const all = await words("[data-what=other-model-card]");
  check("before the first message: where the text goes, who pays, who approves", ["При Ollama, не при Anthropic", "0,15 $ за милион", "Кой разрешава Ти", "не може да им пише"].filter((one) => !all.includes(one)), []);
  check("the button says that it is paid", await words(START), "Пусни с Ollama, плаща се");
  await w.picture("5-before-start");
  await w.picture("5-before-start-dark", true);
  await w.js(`document.querySelector("article details:not([data-what])")?.setAttribute("open","")`);
  const plan = [await words("[data-what=arguments]"), await words("[data-what=own]")];
  check("the page never has the key, and names no value of a variable", plan.join(" ").includes(KEY), false);
  await press(START);
  await works();
  let seen = (await rows()).join("");
  check("the names that the program gets, and no key of another", OURS.filter((name) => !seen.includes(name)).concat(["ANTHROPIC_API_KEY", "OPENAI"].filter((name) => seen.includes(name))), []);
  check("one line says who is paid and where the text goes", await words("[data-what=pays]"), "Ollama glm-5.3-flash плаща се текстът отива при ollama.com Виж разхода ↗");
  await w.picture("6-terminal");
  // After one turn it is known that its field is empty: then only the money keeps the tick away.
  await w.click(".xterm-screen");
  for (const [word, mark] of [["work", "works"], ["done", "over"], ["clear", "open"]]) {
    await w.line(word);
    await appears(`.sessions-row [data-session="1"] [data-mark][data-class=${mark}]`);
  }
  // The page asks for it on its own, a moment after the mark.
  await appears("[data-what=answers]");
  check("after an answer it says which model was asked and through whom", await words("[data-what=pays]"), "Модел: glm-5.3-flash, през Ollama плаща се текстът отива при ollama.com Виж разхода ↗");
  check("the model is told in one line who it is", (await rows()).join("").includes("--append-system-prompt"));
  await w.picture("6-answers");
  await w.picture("6-answers-dark", true);
  await w.click("#tab-overview");
  // Ctrl+Shift+G, the list of the ready messages.
  await w.key("KeyG", "G", 71, 10);
  await press("dialog[data-what=messages] [data-do=to-several]");
  check("a message to several: it says „плаща се“ and is not ticked at first", await w.js(`(l=>[l.innerText.includes("плаща се"),l.querySelector("input").checked,l.querySelector("input").disabled,l.innerText.includes("Enter е от теб")])(document.querySelector("[data-what=several] li[data-session='1']"))`), [true, false, false, false]);
  await press("[data-what=several] [data-do=cancel]");
  await toProject(1);
  await end(1);
  check("each start waits for a press of its own", (await words(START)).endsWith("с Ollama, плаща се"));
  await press(START);
  await w.until(`${began} && ${screen}.some(r=>r.includes("--resume"))`);
  check("and that one press is enough: it goes on with its conversation", await has(HELD), false);
  await end(1);

  console.log("Each lock, once");
  const env = { ...process.env, CLAUDE_CONFIG_DIR: home(id) };
  const client = join(built, "desk-test-client.exe");
  execFileSync(client, ["--log-in", "ana"], { env, stdio: "ignore" });
  await press(START);
  await refused("somebody is logged in in its folder", "somebody-is-logged-in", "някой е влязъл");
  await w.picture("7-logged-in");
  execFileSync(client, ["--log-in", "damaged"], { env, stdio: "ignore" });
  await press(START);
  await refused("who is logged in is not known", "login-not-known", "не каза дали някой е влязъл");
  execFileSync(client, ["--log-in", "out"], { env, stdio: "ignore" });
  await tick();
  await toProject(1);
  await w.choose(1);
  await appears(`${HELD}[data-why=not-allowed-here]`);
  await goes(START);
  check("the project does not allow it any more: it says so, no button starts it, and the settings are one press away", [(await words(HELD)).includes("не е разрешен"), await has(`${HELD} [data-do=to-settings]`), agents().length], [true, true, 0]);
  await w.js(PAY(1));
  check("nor does it start past the page", (await w.js(`window.__TAURI_INTERNALS__.invoke("check_account",{id:1,moment:"start"}).then(s=>s.say,()=>"refused")`)) !== "go-on");
  await tick();
  const past = () => w.js(`window.__TAURI_INTERNALS__.invoke("check_account",{id:1,moment:"start"}).then(s=>s.held?.why??"goes on",String)`);
  check("straight to the start, past the button: the press that the project refused is not left for it", await past(), "not-pressed");
  await toAccounts();
  await press(`${card} [data-do=other-model]`);
  await press("[data-do=to-secrets]");
  await appears(".secrets");
  await press(`.secrets [data-secret="1"] [data-do=change]`);
  await w.click("dialog [data-field=value]");
  await w.type(SECOND_KEY);
  check("before the key is changed it says which account is paid with it", (await words("dialog [data-what=pays]")).includes("Ollama"));
  await w.picture("8-key-changed");
  await press("dialog [data-do=act]");
  await goes("dialog");
  await toProject(1);
  await w.choose(1);
  await press(START);
  await refused("another value of the key: only after he chooses it again", "key-changed", "е сменен, откакто го избра");
  await press(`${HELD} [data-do=to-accounts]`);
  await press(`${card} [data-do=other-model]`);
  await press("[data-do=other-model-yes]");
  await goes("[data-do=other-model-yes]");
  await toProject(1);
  await w.choose(1);
  await press(START);
  await works();
  check("chosen again it starts", (await rows()).join("").includes("ANTHROPIC_AUTH_TOKEN"));
  await end(1);

  console.log("As a conversation");
  await w.click("[data-new=claude-code]");
  await appears("input[name=program][value=other-model]");
  await w.click("input[name=program][value=other-model]"); // 2
  await appears("[data-what=other-model-card]");
  await w.click("article input[name=way][value=conversation]");
  await sleep(500);
  await press(START);
  await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
  if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  // The page can be ready before the program has written it.
  const file = join(home(id), "started.json");
  const whole = () => existsSync(file) && readFileSync(file, "utf8").endsWith("}");
  for (let i = 0; i < 200 && !whole(); i++) await sleep(50);
  const how = JSON.parse(readFileSync(file, "utf8"));
  const names = how.variables.map(([n]) => n.toUpperCase());
  check("the same names, and of the key only the name", [OURS.filter((n) => !names.includes(n)), names.includes("ANTHROPIC_API_KEY"), how.variables.find(([n]) => n === "ANTHROPIC_AUTH_TOKEN")?.[1]], [[], false, "not written"]);
  check("the address is that of the service, and not the one of the user", how.variables.find(([n]) => n === "ANTHROPIC_BASE_URL")?.[1], "https://ollama.com");
  const given = how.arguments.filter((a) => a === "--settings").length;
  const settings = JSON.parse(how.arguments[how.arguments.indexOf("--settings") + 1]);
  check("the settings stand once, with the rules for it", [given, settings.crossSessionInbound, ["Bash(claude *)", "SendMessage", "ListAgents"].every((rule) => settings.permissions.deny.includes(rule)), settings.env.CLAUDE_CODE_SUBPROCESS_ENV_SCRUB], [1, "refuse", true, "1"]);
  await w.click(".panel .write textarea");
  await w.type("Първи въпрос");
  await w.key("Enter", "Enter", 13);
  await sleep(1500);
  await w.picture("9-conversation");
  check("„Claude сам“ is not there", (await words(".panel")).includes("Claude сам"), false);

  console.log("After the window was closed and opened");
  const [GO, FRESH] = ["go-on", "fresh-now"].map((one) => `.panel [data-do=${one}]`);
  const ready = () => w.until(`document.querySelector(".panel[data-ready=true]")`);
  const say = async (said) => {
    await w.click(".panel .write textarea");
    await w.type(said);
    await w.key("Enter", "Enter", 13);
  };
  const answered = (said) => w.until(`document.querySelector(".panel .list")?.innerText.includes(${q(`You wrote: ${said}`)}) && document.querySelector(".panel[data-ready=true]")`);
  const again = async () => {
    w.cross();
    await sleep(700);
    if (await has("[data-do=close-all]").catch(() => false)) void w.click("[data-do=close-all]").catch(() => {});
    await w.gone();
    w = await start();
    await w.size(1500, 900);
    await toProject(1);
    await w.choose(2);
    await appears(GO);
  };
  /** What the program was started with by this press. The page can be ready before it is written. */
  const begins = async (button) => {
    const before = statSync(file).mtimeMs;
    await press(button);
    await ready();
    for (let i = 0; i < 200 && !(statSync(file).mtimeMs !== before && whole()); i++) await sleep(50);
    return statSync(file).mtimeMs === before ? ["nothing was started"] : JSON.parse(readFileSync(file, "utf8")).arguments;
  };
  await answered("Първи въпрос");
  check("the answers name another model than the chosen one: both are there", [await words("[data-what=answers]"), await words("[data-what=chosen]")], ["Отговаря: stand-in, през Ollama", "избран: glm-5.3-flash"]);
  await w.picture("10-both");
  await w.picture("10-both-dark", true);
  const speak = async (language) => {
    await w.click("[data-do=look]");
    await appears("#look-choice:popover-open");
    await w.click(`#look-choice input[name=language][value=${language}]`);
    await w.key("Escape", "Escape", 27);
    await w.until(`document.documentElement.lang===${JSON.stringify(language)}`);
  };
  await speak("en");
  check("the same in English", [await words("[data-what=answers]"), await words("[data-what=chosen]")], ["Answered by: stand-in, through Ollama", "chosen: glm-5.3-flash"]);
  await w.picture("10-both-english");
  await speak("bg");
  await again();
  check("nothing starts by itself, and both buttons say that they are paid", [agents().length, await words(GO), await words(FRESH)], [0, "Продължи с Ollama, плаща се", "Нов разговор с Ollama, плаща се"]);
  await w.picture("11-after-closing");
  // Past the page, by the way of the real start: a press, a start that the project refuses, the tick is back,
  // and a start for which nobody has pressed.
  const starts = () => w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-claude-talk|start",{place:"session-2",fresh:false}).then(()=>"it went",String)`);
  const back = async () => {
    await tick();
    await toProject(1);
    await w.choose(2);
  };
  const startedAt = statSync(file).mtimeMs;
  await back();
  await w.js(PAY(2));
  await starts();
  await back();
  await starts();
  await sleep(1500);
  check("a conversation that the project refused leaves no press for the next start", [agents().length, statSync(file).mtimeMs === startedAt], [0, true]);
  await appears(GO);
  check("one press goes on with the same conversation", [(await begins(GO)).includes("--resume"), await has(HELD)], [true, false]);
  await say("Втори въпрос");
  await answered("Втори въпрос");
  await again();
  const anew = await begins(FRESH);
  check("one press begins a new one", [anew.includes("--resume") || anew.includes("nothing was started"), await has(HELD)], [false, false]);

  console.log("The tick is taken away while it works");
  await say("allow");
  await appears(".panel [data-do=accept]");
  await tick();
  await toProject(1);
  await w.choose(2);
  await appears(`${HELD}[data-why=not-allowed-here]`);
  check("it says that the turn ends and nothing more is paid", (await words(HELD)).includes("Ход, който вече тече, ще свърши. Нищо друго не се изпраща и нищо не се плаща"));
  check("and the line above still names the model", (await words("[data-what=pays]")).includes("glm-5.3-flash"));
  await press(".panel [data-do=accept]");
  await w.until(`document.querySelector(".panel")?.dataset.turn==="none"`);
  await w.click(".panel .write textarea");
  await w.type("Трети въпрос");
  await w.picture("12-tick-away");
  check("the next message cannot be sent, and stays in the line", await w.js(`[document.querySelector(".panel [data-do=say]").disabled, document.querySelector(".panel .write textarea").value]`), [true, "Трети въпрос"]);
  const straight = await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-claude-talk|say",{place:"session-2",text:"Отстрани",pictures:[],files:[]}).then(()=>"it went",String)`);
  check("nor past the page", straight.includes("вече не е разрешен в този проект"), true);
  await tick();
  await toProject(1);
  await w.choose(2);
  await goes(HELD);
  await press(".panel [data-do=say]");
  await answered("Трети въпрос");
  check("with the tick back it goes", await has(HELD), false);
  await w.choose(1);
  await press(START);
  await works();
  await tick();
  await toProject(1);
  await w.choose(1);
  await appears(`${HELD}[data-why=not-allowed-here]`);
  check("a terminal goes on, and its page says so", (await words(HELD)).includes("Програмата в терминала продължава, докато ти не я спреш"));
  await w.picture("13-tick-away-terminal");
  await end(1);
  await w.until(`document.querySelector(${q(HELD)})?.innerText.includes("Програмата в терминала е спряла")`);
  check("once it has ended no button starts it, and the settings are one press away", [await has(START), await has(`${HELD} [data-do=to-settings]`)], [false, true]);
  await w.picture("14-ended-without-the-tick");
  await tick();
  await toProject(1);
  await w.choose(1);
  await goes(HELD);
  check("with the tick back it can be started again", (await words(START)).endsWith("с Ollama, плаща се"));

  console.log("In the nine looks");
  const opened = `document.querySelector("#look-choice")?.matches(":popover-open")`;
  const look = async (what, value) => {
    if (!(await w.js(opened))) await w.click("[data-do=look]");
    await w.until(opened);
    await w.click(`#look-choice input[name=${what}][value="${value}"]`);
    await w.until(`document.querySelector('#look-choice input[name=${what}][value="${value}"]').checked`);
    await sleep(150);
  };
  await w.click("[data-new=claude-code]"); // 3
  await appears("input[name=program][value=other-model]");
  await w.click("input[name=program][value=other-model]");
  await appears("[data-what=other-model-card]");
  for (const theme of ["light", "dark"]) {
    await look("theme", theme);
    for (const colours of LOOKS) {
      await look("colours", colours);
      await w.key("Escape", "Escape", 27);
      await w.until(`!${opened}`);
      check(`${colours}, ${theme}: nothing is cut`, await w.js(`[...document.querySelectorAll("article button, article [data-what=other-model-card]")].filter(b=>b.scrollWidth>b.clientWidth+1).map(b=>b.innerText.slice(0,40))`), []);
      await w.picture(`look-${colours}-${theme}`);
    }
  }
  await w.size(720, 700);
  await w.picture("10-narrow");
  check("at a width of 720 nothing goes past the edge", await w.js(`document.documentElement.scrollWidth<=720`));

  console.log("The key is in no file");
  check("not in the page", await w.js(`document.documentElement.outerHTML.includes(${q(KEY)})||document.documentElement.outerHTML.includes(${q(SECOND_KEY)})`), false);
  await w.close();
  const holds = [...filesIn(data), ...filesIn(folders)].filter((file) => existsSync(file) && shapes.some((one) => readFileSync(file).includes(one)));
  check("not in one file of the data, of the accounts and of the projects", holds, []);
});
