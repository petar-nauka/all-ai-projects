// The check of the account before a session works: `npm run trial:accounts`. Claude Code and
// Codex are stand-ins, and those who log in do not exist. The real programs are not started
// and nobody logs in anywhere.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { began, built, check, family, left, middleOf, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const field = (name, value) => `input[name=${name}][value=${value}]`;
const START = "article [data-do=start]";
const READY = `document.querySelector(".panel[data-ready=true]")`;
const LIST = ".sessions-row";
const REFUSED = "Тази програма не е в списъка.";
const ANA = "Имейл ana@example.com Организация Example Lab План";
const BORIS = "Имейл boris@example.com Организация Example Studio План";

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const programs = join(place, "програми");
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  prepare(data, folders, programs, false);

  const home = (account) => join(data, "profiles", account);
  const logIn = (account, who) => {
    mkdirSync(home(account), { recursive: true });
    const env = { ...process.env, [account.startsWith("codex") ? "CODEX_HOME" : "CLAUDE_CONFIG_DIR"]: home(account) };
    execFileSync(join(built, "desk-test-client.exe"), ["--log-in", who], { env, stdio: "ignore" });
  };
  const lines = (account, file) => {
    const path = join(home(account), file);
    return existsSync(path) ? readFileSync(path, "utf8").split("\n").filter(Boolean) : [];
  };
  /** How many times Claude Code was asked who is logged in. */
  const asked = (account) => lines(account, "asked.txt").length;
  const sent = (account, method) =>
    lines(account, "record.jsonl").filter((l) => l.startsWith("client ") && JSON.parse(l.slice(7)).method === method).length;

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  // The keys of the parent must not reach the client that is asked, either.
  const start = () =>
    open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, ANTHROPIC_API_KEY: "made-up", OPENAI_API_KEY: "made-up" });
  let w;
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|desk-codex-stand-in)\.exe$/.test(p.name));
  const names = () => agents().map((p) => p.name).sort();
  const has = (selector) => w.js(`!!document.querySelector(${JSON.stringify(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${JSON.stringify(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${JSON.stringify(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  /** The code of the box, and each login in it under its heading. */
  const box = () =>
    w.js(`(()=>{const b=document.querySelector("[data-account]");return b&&[b.dataset.account,b.dataset.say,...[...b.querySelectorAll("[data-face]")].map(f=>f.innerText.replace(/\\s+/g," ").trim())]})()`);
  const press = async (selector) => {
    await w.until(`document.querySelector(${JSON.stringify(selector)})?.disabled===false`);
    await w.click(selector);
  };
  /** A box that says something new: every check has a time of its own. */
  const at = (id) => w.js(`window.__TAURI_INTERNALS__.invoke("seen_accounts").then(a=>a.find(s=>s[0]===${id})?.[1].at??0)`);
  const after = async (id, selector) => {
    const before = await at(id);
    await press(selector);
    for (let i = 0; i < 100 && (await at(id)) === before; i++) await sleep(50);
    await w.until(`!document.querySelector("[data-do=account-again][disabled]")`);
  };
  const add = async (account, way) => {
    await w.make(account, way);
  };
  const choose = async (id) => {
    await w.choose(id);
  };
  /** The client that only logs in asks for a name here, and ends by itself. */
  const logsIn = async (who) => {
    await w.until(`${screen}.includes("Кой влиза?")`);
    await w.click(".xterm-screen");
    await w.line(who);
    await goes("[data-what=visit]");
  };
  // The text from before the closing has the same words.
  const works = () => w.until(`${began} && ${screen}.some(r=>r.startsWith("[updates off"))`);
  const end = async (id) => {
    await w.line("exit 0");
    await w.until(`${standing(id)}.startsWith("приключи с код 0")`);
  };
  const ask = (command, given) =>
    w.js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(given)}).then(a=>a??"allowed",String)`);
  const records = async () => Object.fromEntries((await ask("accounts", {})).map((a) => [a.profile, a.confirmed?.email ?? null]));
  const terminal = (name) => w.js(`(async()=>{const id=window.__TAURI_INTERNALS__.transformCallback(()=>{});
    return window.__TAURI_INTERNALS__.invoke("plugin:desk-terminal|open",{name:${JSON.stringify(name)},columns:80,rows:25,output:"__CHANNEL__:"+id}).then(()=>"allowed",String)})()`);
  const restart = async () => {
    const running = agents();
    await w.close();
    check("  closed, and nothing is left", await left(running), []);
    w = await start();
    await appears(LIST);
  };

  w = await start();
  await w.click(`[data-tab="1"] .name`);

  console.log("Nobody is logged in: the way to log in");
  await add("claude-personal");
  check("before the start it is said what will come", (await words("[data-what=login]")).includes("Първо Claude Code казва кой е влязъл и ти потвърждаваш"));
  check("a session made asks nobody", asked("claude-personal"), 0);
  check("the client does not open for a login before that is needed", [await terminal("login-1"), names()], [REFUSED, []]);
  await after(1, START);
  check("it holds, and offers no other account", [await box(), await words("[data-account] p:first-child"), names()], [["logged-out", "hold"], "Още никой не е влязъл в Claude Code с акаунта „Личен“.", []]);
  check("nor can the page start it by itself", [await terminal("session-1"), names()], [REFUSED, []]);
  check("only to log in, to check again and to see the accounts", await w.js(`[...document.querySelectorAll("[data-account] button")].map(b=>b.dataset.do)`), ["account-visit", "account-again", "to-accounts"]);
  await w.picture("1-logged-out");
  await w.click("input[name=account][value=claude-work]");
  await w.until(`document.querySelector("input[name=account][value=claude-work]").checked`);
  await sleep(300);
  check("another account chosen: what was heard of the first is gone", await has("[data-account]"), false);
  await w.click("input[name=account][value=claude-personal]");
  await w.until(`document.querySelector("input[name=account][value=claude-personal]").checked`);
  await after(1, START);
  check("the first again: it holds again", (await box())[0], "logged-out");
  await press("[data-do=account-visit]");
  await w.until(`${screen}.includes("Кой влиза?")`);
  const steps = `[...document.querySelectorAll(".step .says p")].map(p=>p.innerText)`;
  check("three short lines, and the first one says what to do", await w.js(steps), ["Влез в акаунта „Личен“ в страницата, която Claude Code отваря.", "Това е само входът. Сесията още не е пусната.", "Щом влезеш, прозорецът сам проверява кой е влязъл."]);
  check("each of them on one line", await w.js(`[...document.querySelectorAll(".step .says p")].every(p=>p.offsetHeight<30)`));
  check("only the command that logs in was started", [await w.js(`${screen}.includes("[login only]")`), names()], [true, ["claude.exe"]]);
  check("one state: the tab, its tooltip and the line say the same", [await words("[data-session='1'] .second"), (await w.js(`document.querySelector("[data-session='1']").title`)).split("\n").slice(2), await words(".line .about"), await has(".visiting header")], ["Личен отворен за вход", ["отворен за вход", "още няма разговор"], "Claude Code · Личен · отворен за вход, сесията не е пусната", false]);
  await w.picture("2-visit");
  await w.picture("2-visit-dark", true);
  w.cross();
  await appears("dialog[aria-labelledby=closing]");
  check("closing the window names it", (await words("dialog[aria-labelledby=closing]")).includes("Claude Code, отворен за вход от „Сесия 1“"));
  await w.click("[data-do=stay]");
  let before = asked("claude-personal");
  await logsIn("ana");
  await appears("[data-account=never-confirmed]");
  await w.until(`!document.querySelector("[data-do=account-again][disabled]")`);
  check("the login ended: the question comes with no press", [await box(), asked("claude-personal") - before, names()], [["never-confirmed", "ask", `Claude Code показва ${ANA} team Плащане абонамент`], 1, []]);
  check("right after a login from here: is it yours", (await words("[data-account]")).includes("Твоят ли е?"));

  console.log("A look at the official screen");
  await press("[data-do=account-visit]");
  await works();
  check("the whole client, not in the folder of the project", [(await w.js(screen)).includes("[login]"), (await w.js(steps))[0], names()], [true, "Напиши /status, виж кой е влязъл и натисни „Затвори Claude Code“.", ["claude.exe"]]);
  await w.picture("2-look");
  before = asked("claude-personal");
  await press("[data-do=visit-again]");
  await appears("[data-account=never-confirmed]");
  check("Провери пак, with the client open", [await box(), asked("claude-personal") - before, names()], [["never-confirmed", "ask", `Claude Code показва ${ANA} team Плащане абонамент`], 1, ["claude.exe"]]);
  before = asked("claude-personal");
  await press("[data-do=visit-close]");
  await goes("[data-what=visit]");
  await appears("[data-account=never-confirmed]");
  await w.until(`!document.querySelector("[data-do=account-again][disabled]")`);
  check("closed by its button: it is asked again by itself", [asked("claude-personal") - before, await left(agents())], [1, []]);

  console.log("The first start asks");
  check("the words, and what is shown", [await words("[data-account] p:first-child"), (await words("[data-account]")).includes("виж дали това е акаунтът за „Claude · Личен“")], ["Този акаунт още не е потвърден. Claude Code казва кой е влязъл:", true]);
  await w.picture("3-first");
  await w.picture("3-first-dark", true);
  await w.size(720, 520);
  check("in the smallest window nothing is cut off at the side", await w.js(`document.documentElement.scrollWidth<=720 && document.querySelector("[data-do=account-yes]").getBoundingClientRect().right<=720`));
  await w.picture("3-first-small");
  await w.size();
  await press("[data-do=account-no]");
  await w.until(`document.querySelector("[data-account]")?.dataset.say==="hold"`);
  check("Не е: nothing starts and nothing is kept", [names(), (await records())["claude-personal"], await has("[data-do=account-yes]")], [[], null, false]);
  check("nor past the page", [await ask("confirm_account", { id: 1, at: await at(1), yes: true }), await terminal("session-1")], ["Междувременно акаунтът беше проверен отново. Виж какво пише сега и отговори пак.", REFUSED]);
  // From the moment when the new answer is there until its button can be pressed. An earlier answer can stand there already.
  await w.until(`!document.querySelector("[data-do=account-again][disabled]")`);
  await w.js(`(()=>{window.lock=null;const yes=()=>document.querySelector("[data-do=account-yes]");const asks=()=>document.querySelector("[data-account] .buttons .soft");
    const look=(since)=>{const b=yes();if(since&&b&&!b.disabled)return void(window.lock=performance.now()-since);requestAnimationFrame(()=>look(since??(b?.disabled&&!asks()?performance.now():undefined)))};look()})()`);
  await after(1, "[data-do=account-again]");
  await w.until("window.lock!==null");
  check("a click meant for what stood there before decides nothing", (await w.js("window.lock")) > 400);
  await press("[data-do=account-yes]");
  await works();
  check("Да, това е: it is kept and the program starts", [(await records())["claude-personal"], names()], ["ana@example.com", ["claude.exe"]]);
  check("the details say who and when", /^Акаунтът е проверен в \d\d:\d\d/.test(await words("[data-what=checked]")));
  await w.picture("4-works");
  await end(1);
  let count = asked("claude-personal");
  await w.click("article .line [data-do=start]");
  await works();
  check("Пусни отново: one question to the client, none to the user", [asked("claude-personal") - count, await has("[data-account]")], [1, false]);
  await end(1);
  await restart();
  await choose(1);
  check("after a restart nothing is asked before Продължи", [names(), await has("[data-account]")], [[], false]);
  count = asked("claude-personal");
  await w.click(START);
  await works();
  check("Продължи: one question to the client, none to the user", [asked("claude-personal") - count, await has("[data-account]")], [1, false]);
  check("the client was asked with the variables of the session, and no key", [...new Set(lines("claude-personal", "asked.txt"))], ["ANTHROPIC_CONFIG_DIR CLAUDE_CONFIG_DIR"]);
  await end(1);

  console.log("Another one is logged in");
  for (const [who, now] of [["boris", BORIS], ["ana-org", "Имейл ana@example.com Организация Example Press План"]]) {
    logIn("claude-personal", who);
    await w.click("article .line [data-do=start]");
    await appears("[data-account=other]");
    check(`${who}: it holds and shows both`, [await box(), names()], [["other", "hold", `Потвърден ${ANA} team Плащане абонамент`, `Сега ${now} team Плащане абонамент`], []]);
    check("  no yes is offered", [await has("[data-do=account-yes]"), (await records())["claude-personal"]], [false, "ana@example.com"]);
    if (who === "boris") await w.picture("5-other");
    logIn("claude-personal", "ana");
    await after(1, "[data-do=account-again]");
    check("  back to the confirmed one: it may start", [await has("[data-account]"), await has(START), names()], [false, true, []]);
    await w.click(START);
    await works();
    await end(1);
  }

  console.log("Another plan");
  logIn("claude-personal", "ana-plan");
  await w.click("article .line [data-do=start]");
  await works();
  check("it goes on, and it is told", [await words("[data-what=new-plan]"), await has("[data-account]")], ["Акаунтът е същият, но абонаментът вече е max.", false]);
  await w.picture("6-new-plan");
  await end(1);

  console.log("Not enough");
  logIn("claude-personal", "ana-part");
  await w.click("article .line [data-do=start]");
  await appears("[data-account=not-enough]");
  check("what is missing is shown as missing", [await box(), names()], [["not-enough", "ask", `Потвърден ${ANA} team Плащане абонамент`, "Сега Имейл ana@example.com Организация не е показана План team Плащане абонамент"], []]);
  await w.picture("7-not-enough");
  await press("[data-do=account-yes]");
  await works();
  check("with a yes it goes on", [names(), (await words("[data-what=checked]")).startsWith("Акаунтът е проверен")], [["claude.exe"], true]);
  await add("claude-personal"); // Сесия 2
  await after(2, START);
  check("for this session only: the next one asks", [(await box()).slice(0, 2), names()], [["not-enough", "ask"], ["claude.exe"]]);
  await press("[data-do=account-visit]");
  await works();
  await w.line("login boris");
  await w.until(`${screen}.includes("<login boris>")`);
  await w.line("exit 0");
  await goes("[data-what=visit]");
  await appears("[data-account=other]");
  await choose(1);
  check("somebody else logged in from there: the session that runs says so, and is not stopped", [await words("[data-account] p:first-child"), (await words("[data-account]")).includes("Това, което вече работи в сесията, не е спряно."), names()], ["Влязъл е друг акаунт.", true, ["claude.exe"]]);
  await w.picture("7-runs");
  logIn("claude-personal", "ana-part");
  await w.click(".xterm-screen");
  await end(1);
  await w.click("article .line [data-do=start]");
  await appears("[data-account=not-enough]");
  check("and the next start of the same one asks", names(), []);
  logIn("claude-personal", "damaged");
  await after(1, "[data-do=account-again]");
  check("an answer that cannot be read is no yes", [await box(), names()], [["not-enough", "ask", `Потвърден ${ANA} team Плащане абонамент`], []]);

  console.log("Who pays, and which folder");
  logIn("claude-personal", "ana-key");
  await after(1, "[data-do=account-again]");
  check("a key of the environment is named, and no login is offered", [(await box()).slice(0, 2), await words("[data-account] p:first-child"), await has("[data-do=account-visit]")], [["payer", "hold"], "Спряно: заради ANTHROPIC_API_KEY може да плаща друг акаунт или ключ.", false]);
  await w.picture("8-payer");
  logIn("claude-personal", "ana-folder");
  await after(1, "[data-do=account-again]");
  check("the login of another folder", [(await box()).slice(0, 2), await words("[data-account] p:first-child"), await has("[data-do=account-visit]")], [["other-folder", "hold"], "Спряно: Claude Code не е ползвал папката на този акаунт.", false]);
  check("nothing runs", names(), []);

  console.log("The two accounts of one client");
  logIn("claude-personal", "ana");
  await add("claude-work"); // Сесия 3
  await after(3, START);
  check("the other one is asked about apart", [(await box()).slice(0, 2), await records()], [["logged-out", "hold"], { "claude-personal": "ana@example.com", "claude-work": null, "codex-personal": null, "codex-work": null }]);
  logIn("claude-work", "boris");
  await after(3, "[data-do=account-again]");
  await press("[data-do=account-yes]");
  await works();
  check("each keeps its own", await records(), { "claude-personal": "ana@example.com", "claude-work": "boris@example.com", "codex-personal": null, "codex-work": null });
  await end(3);

  console.log("A session stays with its first account");
  await w.click("#tab-overview");
  await w.click("#accounts");
  const mine = "[data-account-of=claude-personal]";
  await w.until(`${text(mine)}?.includes("ana@example.com")`);
  check("the time of the last check is there", /^\d\d:\d\d$/.test(await words(`${mine} [data-what=last-check]`)));
  check("four accounts, and no name is broken in two", await w.js(`[document.querySelectorAll("[data-account-of]").length,[...document.querySelectorAll("[data-account-of] dd")].filter(d=>d.getClientRects().length!==1||d.offsetHeight>30).map(d=>d.innerText)]`), [4, []]);
  await w.picture("9-accounts");
  await w.click(`${mine} [data-do=forget-account]`);
  await w.click(`${mine} [data-do=forget-no]`);
  check("forgetting asks first, and a no changes nothing", (await records())["claude-personal"], "ana@example.com");
  await w.click(`${mine} [data-do=forget-account]`);
  await w.picture("9-accounts-asks");
  await w.click(`${mine} [data-do=forget-yes]`);
  await w.until(`${text(mine)}?.includes("още няма")`);
  logIn("claude-personal", "boris");
  await w.click(`[data-tab="1"] .name`);
  await choose(2);
  await after(2, "[data-do=account-again]");
  check("a changed account is confirmed anew", (await box()).slice(0, 2), ["never-confirmed", "ask"]);
  await press("[data-do=account-yes]");
  await works();
  await end(2);
  await choose(1);
  await after(1, "[data-do=account-again]");
  check("the one that began with Ana does not go on with Boris", [await box(), await words("[data-account] p:first-child"), names()], [["new-session", "hold", `Започна с ${ANA} team Плащане абонамент`, `Сега ${BORIS} team Плащане абонамент`], "Спряно: тази сесия започна с друг акаунт и остава с него.", []]);
  await w.picture("10-new-session");
  await w.menu("fresh");
  await w.click(".ask [data-do=yes]");
  // The choice of the account comes above the button and moves it, while the old text is removed.
  await appears("input[name=account]");
  await sleep(500);
  await after(1, "[data-do=account-again]");
  await press(START);
  await works();
  check("with a new conversation it begins again", names(), ["claude.exe"]);
  await end(1);

  console.log("Codex, in a terminal and as a conversation");
  writeFileSync(join(home("codex-work"), "stand-in.txt"), "record");
  await w.click(`[data-tab="2"] .name`);
  await add("codex-work", "conversation"); // Сесия 4
  await after(4, START);
  await appears("[data-account=logged-out]");
  check("nobody: no conversation is opened", [sent("codex-work", "thread/start") + sent("codex-work", "thread/resume"), await has(".panel")], [0, false]);
  check("and no server is left", await left(agents()), []);
  await press("[data-do=account-visit]");
  await logsIn("ana");
  await appears("[data-account=never-confirmed]");
  check("Codex shows who it is", (await box())[2], `Codex показва ${ANA} business Плащане абонамент`);
  await w.picture("11-codex");
  count = sent("codex-work", "account/read");
  await press("[data-do=account-yes]");
  await w.until(READY);
  check("Да, това е: the conversation opens; it was asked once", [names(), sent("codex-work", "account/read") - count], [["codex.exe", "desk-codex-stand-in.exe"], 1]);
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
  };
  const turns = () => sent("codex-work", "turn/start");
  await say("parts");
  await w.until(READY);
  await say("refused");
  await appears("[data-account=refused]");
  check("a turn that failed because of the login", [await box(), await words("[data-account] p:first-child")], [["refused", "hold"], "Спряно: Codex отказа входа. Може да е изтекъл."]);
  await w.picture("12-refused");
  let held = turns();
  const push = () =>
    w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|say",{place:"session-4",text:"parts"}).then(()=>"allowed",()=>"refused")`);
  check("nothing more is sent, not past the page either", [await push(), turns() - held], ["refused", 0]);
  await press("[data-do=account-visit]");
  await logsIn("ana");
  await goes("[data-account]");
  await w.until(READY);
  check("after the login the same conversation goes on", await has(".panel"));
  await say("account");
  await appears("[data-account=other]");
  check("another one logs in, in the middle", [(await box())[3], names()], ["Сега Имейл drug@example.com Организация не е показана План plus Плащане абонамент", ["codex.exe", "desk-codex-stand-in.exe"]]);
  check("the line above names the other account", (await w.js(`document.querySelector("[data-what=codex-account]")?.innerText`))?.includes("drug@example.com"));
  await w.picture("13-codex-other");
  held = turns();
  check("nothing goes to them, also by the button of the panel", [await push(), await ask("plugin:desk-conversation|account_seen", { place: "session-4" }), await push(), turns() - held], ["refused", "allowed", "refused", 0]);
  logIn("codex-work", "ana");
  await press("[data-do=account-again]");
  await goes("[data-account]");
  await w.until(READY);
  await say("parts");
  await w.until(READY);
  check("the confirmed one is back: a turn goes", turns() - held, 1);
  await w.click("article .line [data-do=end]");
  if (await has(".panel [data-do=end-yes]")) await w.click(".panel [data-do=end-yes]");
  await w.until(`!${READY}`);
  logIn("codex-work", "boris");
  await press("article .line [data-do=start]");
  await appears("[data-account=other]");
  // What was said in it stays to be read, under the reason.
  await appears(".panel [data-do=go-on]");
  check("Пусни отново with another one: no conversation", [(await box())[0], await left(agents()), await has(".panel[data-ready=true]")], ["other", [], false]);
  logIn("codex-work", "ana");
  await add("codex-work", "terminal"); // Сесия 5
  await after(5, START);
  await works();
  check("a terminal of the same account asks nobody", [await has("[data-account]"), names()], [false, ["codex.exe"]]);
  await end(5);

  console.log("A window that was closed while it held");
  logIn("claude-work", "boris");
  await restart();
  await choose(4);
  await press(".panel [data-do=go-on]");
  await w.until(READY);
  check("the record is there after the restart, for Codex too", [await records(), await has("[data-account]")], [{ "claude-personal": "boris@example.com", "claude-work": "boris@example.com", "codex-personal": null, "codex-work": "ana@example.com" }, false]);
  await w.menu("close");
  await goes(`${LIST} [data-session='4']`);

  console.log("Measured, with stand-ins");
  const one = (id, way) => w.js(`(async()=>{const t=performance.now();const s=await window.__TAURI_INTERNALS__.invoke("check_account",{id:${id},moment:"${way}"});return [s.say,performance.now()-t]})()`);
  for (const [what, id] of [["Claude Code", 1], ["Codex in a terminal", 5]])
    for (let round = 1; round <= 3; round++) {
      const all = [];
      for (let i = 0; i < 20; i++) all.push(await one(id, "look"));
      if (all.some(([s]) => s !== "go-on")) check("the check says go on", false);
      console.log(`     ${round}. the check, ${what}: ${middleOf(all.map(([, ms]) => ms))}`);
    }
  await w.close();

  console.log("Where an email is kept");
  const db = new DatabaseSync(join(data, "project-desk.sqlite"), { readOnly: true });
  check("in the database", db.prepare("SELECT count(*) AS n FROM accounts WHERE confirmed LIKE '%@example.com%'").get().n, 3);
  check("the first one with the session", db.prepare("SELECT id FROM sessions WHERE first_account LIKE '%ana@example.com%' ORDER BY id").all().map((r) => r.id), [4, 5]);
  db.close();
  const found = [];
  // WebView2 lets go of its own files, or takes them away, a moment after its window is gone.
  const read = async (path) => {
    for (let i = 0; ; i++)
      try {
        return readFileSync(path);
      } catch (e) {
        if (e.code === "ENOENT") return null;
        if (e.code !== "EBUSY" || i === 100) throw e;
        await sleep(100);
      }
  };
  const look = async (folder) => {
    for (const e of readdirSync(folder, { withFileTypes: true })) {
      const path = join(folder, e.name);
      // The folders of the accounts are of the client: there the stand-in keeps who is logged in.
      if (e.isDirectory()) path === join(data, "profiles") || (await look(path));
      else {
        const all = await read(path);
        if (!all) continue;
        if (["utf8", "utf16le"].some((c) => all.includes(Buffer.from("@example.com", c)))) found.push(path.slice(data.length + 1));
      }
    }
  };
  await look(data);
  const kept = (f) => /^kept\\conversations\\project-\d+\\codex-session-\d+\.kept$/.test(f);
  check("and in no other file of Project Desk but the kept conversations with Codex", found.filter((f) => !f.startsWith("project-desk.sqlite") && !kept(f)), []);
});
