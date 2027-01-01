// Conversations with Claude Code outside a terminal, in the window: `npm run trial:claude`. Claude
// Code is played by the stand-in of the library desk-claude, which the test client starts in the
// name of the only program that a conversation may start here, `desk-claude-stand-in.exe`. The
// folder with the stand-ins is the only one in PATH with programs in it. The real one is not
// started, and no message goes anywhere.
import { appendFileSync, copyFileSync, existsSync, readdirSync, mkdirSync, readFileSync, renameSync, unlinkSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, relative } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { measureHere } from "./contrast.mjs";
import { built, call, check, family, left, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const UUID = /^[0-9a-f]{8}-[0-9a-f-]{27}$/;
const START = "article [data-do=start]";
const LINE = "article .line";
const question = "dialog[aria-labelledby=closing]";
/** What the window starts for a conversation, and what that one starts. */
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];
const PAIR = [PLAYS, STAND_IN];
/** By these words each text is known, wherever it lies. */
const [ONE, HELD, UNSENT] = ["Щъркелът ѝ каза: „Ю“ № 5", "глухарче-17", "папратка-23"];
const CTRL = 2;
const CTRL_SHIFT = 10;
const LOOKS = ["modern", "2026", "islands", "thin-line", "warm-paper", "project", "glass", "console", "colour-islands"];

const field = (name, value) => `input[name=${name}][value=${value}]`;
/** The mark of a session, when it says that it works, waits, is over or has failed. */
const mark = (id, what) => `[data-session="${id}"] [data-mark][data-class="${what}"]`;
const tab = (n) => `[data-tab="${n}"]`;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  writeFileSync(join(folders, "Проект 1", "бележка.md"), "Първи ред\n/clear сега\nПоследен ред");
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, STAND_IN));
  copyFileSync(join(built, STAND_IN), join(programs, PLAYS));

  const home = (account) => join(data, "profiles", account);
  /** `remembers`: it goes on only with what was said to it, as Claude Code with what it has kept. */
  const play = (account, modes = "remembers") => writeFileSync(join(home(account), "stand-in.txt"), `started commands ${modes}`);
  for (const account of ["claude-work", "claude-personal"]) play(account);
  /** What was written to the stand-in of an account, since `from`. */
  const sent = (account) => {
    const file = join(home(account), "record.jsonl");
    if (!existsSync(file)) return [];
    // The last line can still be on its way.
    const all = readFileSync(file, "utf8");
    return all.slice(0, all.lastIndexOf("\n") + 1).split("\n").filter(Boolean).map((line) => JSON.parse(line));
  };
  const said = (account) => sent(account).filter((m) => m.type === "user").map((m) => m.message.content);
  const answers = (account) => sent(account).filter((m) => m.type === "control_response").map((m) => m.response.response);
  const started = (account) => JSON.parse(readFileSync(join(home(account), "started.json"), "utf8"));
  /** How often Claude Code was asked who is logged in. */
  const asked = (account) => {
    const file = join(home(account), "asked.txt");
    return existsSync(file) ? readFileSync(file, "utf8").split("\n").filter(Boolean).length : 0;
  };
  /** The database lets nobody else in while the window is open. */
  const base = (what) => {
    const db = new DatabaseSync(join(data, "project-desk.sqlite"));
    try {
      return what(db);
    } finally {
      db.close();
    }
  };
  const kept = (id) => base((db) => ({ ...db.prepare("SELECT way, conversation FROM sessions WHERE id = ?").get(id) }));
  const under = (folder) =>
    existsSync(folder) ? readdirSync(folder, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => relative(folder, join(e.parentPath, e.name)).replaceAll("\\", "/")).sort() : [];
  /** Where a word lies on the disk, outside the folders of the accounts, which are the programs' own. */
  const holds = (word) => {
    const forms = [Buffer.from(word), Buffer.from(word, "utf16le"), Buffer.from(q(word).slice(1, -1))];
    return under(data).filter((f) => {
      if (f.startsWith("profiles/")) return false;
      try {
        const bytes = readFileSync(join(data, f));
        return forms.some((b) => bytes.includes(b));
      } catch {
        return false; // WebView2 has it open; it is looked at again when the window is closed
      }
    });
  };

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () =>
    open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, ANTHROPIC_API_KEY: "made-up", ANTHROPIC_AUTH_TOKEN: "made-up", CLAUDE_CODE_USE_BEDROCK: "1" });
  let w;
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|desk-(codex|claude)-.*)\.exe$/i.test(p.name));
  const names = () => agents().map((p) => p.name).sort();
  /** Until just these run: a program needs a moment to end. */
  const run = async (these) => {
    let now = names();
    for (let i = 0; i < 20 && q(now) !== q(these); i++) {
      await sleep(250);
      now = names();
    }
    return now;
  };
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const reads = (words, inside = ".panel .list") => w.until(`document.querySelector(${q(inside)})?.innerText.includes(${q(words)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  /** Also what a narrow place does not show. */
  const whole = async (selector) => (await w.js(`document.querySelector(${q(selector)})?.textContent`))?.replace(/\s+/g, " ").trim();
  const every = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const ready = () => appears(".panel[data-ready=true]");
  const draft = () => w.js(`document.querySelector(".panel .write textarea").value`);
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
  };
  /** Says it, and waits until the mark says how the turn went. */
  const turn = async (id, line, how = "over") => {
    await say(line);
    await appears(mark(id, how));
  };
  const go = (n) => w.click(n ? `${tab(n)} .name` : "#tab-overview");
  const markOf = async (id) => (await w.js(`document.querySelector('[data-at="session-${id}"] [data-mark]')?.innerText`))?.replace(/\s+/g, " ").trim();
  const talk = (id) => w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-claude-talk|standing").then(a=>a.find(t=>t.place==="session-${id}")??null)`);
  /** Whether the window counts a session of this account as at work; asks the client who is logged in. */
  const works = (id) => w.js(`window.__TAURI_INTERNALS__.invoke("check_account",{id:${id},moment:"look"}).then(s=>s.open)`);
  /** From „Пусни“ to a line that takes text. */
  const begin = async () => {
    await press(START);
    await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
    if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
    await ready();
  };
  /** „Продължи“, until the new program has written down with what it was started. */
  const goesOn = async (selector) => {
    const files = ["claude-work", "claude-personal"].map((account) => join(home(account), "started.json"));
    // `rmSync` of Node 24.12.0 leaves a file whose path has Bulgarian letters, and says nothing.
    for (const file of files) if (existsSync(file)) unlinkSync(file);
    await press(selector);
    await ready();
    const whole = (file) => existsSync(file) && readFileSync(file, "utf8").endsWith("}");
    for (let i = 0; i < 200 && !files.some(whole); i++) await sleep(50);
  };
  /** The same for a conversation that was in the terminal: another program plays there, so the
   * stand-in cannot know what was said, and is told of it. */
  const goesOnFromTerminal = async (account) => {
    play(account, "");
    await goesOn(".panel [data-do=go-on]");
    play(account);
    appendFileSync(join(home(account), "talks.txt"), `${started(account).arguments.at(-1)}\n`);
  };
  const end = async (id) => {
    await press(`${LINE} [data-do=end]`);
    await press(".panel [data-do=end-yes]");
    await w.until(`${standing(id)}.startsWith("спрян")`);
  };
  const crash = () => execFileSync("taskkill", ["/F", "/PID", `${w.pid}`], { stdio: "ignore" });
  const inTerminal = (id) => w.until(`${standing(id)}.startsWith("пусната") && ${screen}.some(r=>r.startsWith("[events:"))`);
  const title = async (id) => (await w.js(`document.querySelector("[data-session='${id}']").title`)).split("\n")[1];

  try {
  w = await start();
  await go(1);

  console.log("Both ways, and the terminal first");
  await w.click("[data-new=claude-code]");
  await appears(START);
  await appears("input[name=way]");
  const ways = () => w.js(`[...document.querySelectorAll("input[name=way]")].map(i=>[i.value,i.checked,i.closest("label").innerText.replace(/\\s+/g," ").trim()])`);
  check("a new session of Claude Code offers both, and the terminal is chosen by itself", await ways(), [
    ["terminal", true, "В терминал самият Claude Code, с всичките му команди"],
    ["conversation", false, "Разговор (пробно) всяко искане за разрешение се вижда цяло и се отбелязва на таба"],
  ]);
  check("its tab says nothing of it, as before", await title(1), "Claude Code · Личен");
  await w.click(field("account", "claude-work"));
  await w.until(`document.querySelector("${field("account", "claude-work")}").checked`);
  await press(START);
  await inTerminal(1);
  check("in a terminal only Claude Code itself runs", names(), ["claude.exe"]);
  check("and nothing says that this is a trial", await has("[data-what=trial]"), false);
  await w.line("exit 0");
  await w.until(`!/^(пуска|пусната)/.test(${standing(1)})`);

  console.log("The account, then the folder, then the start");
  const login = join(home("claude-personal"), "login.json");
  const loggedIn = readFileSync(login);
  execFileSync(join(built, "desk-test-client.exe"), ["--log-in", "out"], { env: { ...process.env, CLAUDE_CONFIG_DIR: home("claude-personal") }, stdio: "ignore" });
  await w.make("claude-personal", "conversation"); // session 2
  check("the tab says which way it is", await title(2), "Claude Code · Личен, разговор");
  check("nothing runs", [names(), await w.js(standing(2))], [[], "не е пуснат · още няма разговор"]);
  check("it is said what it asks about", await words("[data-what=asks]"), "Каквото поиска разрешение, пита теб. В разговора това се сменя от „Разрешава“. Преди първото пускане в тази папка ще бъдеш попитан и за нея.");
  await w.click(".before-start > details summary");
  const plan = (await words("[data-what=arguments]")).split(" ");
  check("what would be started", [(await words("article dl")).includes("програми\\claude.exe"), await words("[data-what=own]")], [true, "CLAUDE_CONFIG_DIR, ANTHROPIC_CONFIG_DIR, DISABLE_UPDATES, DISABLE_AUTOUPDATER"]);
  await w.picture("1-before");
  await w.picture("1-before-dark", true);
  let before = asked("claude-personal");
  await press(START);
  await appears("[data-account=logged-out]");
  check("nobody is logged in: it says so, and nothing starts", [asked("claude-personal") - before, await has("[data-is=trust]"), await has("[data-do=account-visit]"), names()], [1, false, true, []]);
  await w.picture("2-logged-out");
  writeFileSync(login, loggedIn);
  await press("[data-do=account-again]");
  await goes("[data-account]");
  await press(START);
  await appears("[data-is=trust]");
  check("the folder is asked about next, by its whole name", (await words("[data-is=folder]")).endsWith("\\Моите проекти\\Проект 1"));
  await appears(mark(2, "waits"));
  check("the tab says that it waits, and no program runs yet", [await words(`${LINE} .mark > span`), names(), await works(2)], ["Чака те", [], false]);
  await w.picture("3-folder");
  await w.picture("3-folder-dark", true);
  await press("[data-do=trust-no]");
  await w.until(`document.querySelector(${q(START)})?.innerText==="Пусни"`);
  check("„Не сега“ brings the form back, with nothing started", [await has(".panel"), names(), await has(mark(2, "waits")), await words(START)], [false, [], false, "Пусни"]);
  await press(START);
  await press("[data-do=trust-yes]");
  await ready();
  check("„Да“ starts the stand-in, and only it", names(), PAIR);
  check("a session of this account works now", await works(2));

  console.log("What it was started with");
  const how = started("claude-personal");
  const own = how.arguments.slice(how.arguments.indexOf("-p"));
  check("the arguments are those that were shown, and the number of the conversation", [own.slice(0, plan.length), own.length, own.at(-2), UUID.test(own.at(-1))], [plan, plan.length + 2, "--session-id", true]);
  check("every request comes to the person", [own[own.indexOf("--permission-mode") + 1], own[own.indexOf("--permission-prompt-tool") + 1]], ["manual", "stdio"]);
  check("in the folder of the project", how.folder.endsWith("Моите проекти\\Проект 1"));
  const variable = (name) => how.variables.find(([n]) => n.toUpperCase() === name)?.[1];
  const family_ = how.variables.map(([n]) => n.toUpperCase()).filter((n) => /KEY|TOKEN|CLAUDE|ANTHROPIC|OPENAI|CODEX/.test(n)).sort();
  check("with the folder of its account and no key", [variable("CLAUDE_CONFIG_DIR").endsWith("profiles\\claude-personal"), variable("DISABLE_AUTOUPDATER"), family_], [true, "1", ["ANTHROPIC_CONFIG_DIR", "CLAUDE_CONFIG_DIR"]]);

  console.log("Before the first message, and the first answer");
  check("one line says that it is a trial, what counts and what can cost more", await words("[data-what=trial-says]"), "Това е проба: Claude Code като разговор още не е изпитван с истинския. Всяко съобщение се брои към абонамента ти. С модела Fable може да се плаща допълнително, извън абонамента, и тук няма да бъдеш попитан.");
  check("and the line of the session says it too", [await whole("[data-what=trial]"), await w.js(standing(2))], ["· пробно", "пуснат · още няма разговор"]);
  check("the keyboard is in the line", await w.js(`document.activeElement===document.querySelector(".panel .write textarea")`));
  check("nothing was sent by itself", said("claude-personal"), []);
  await w.picture("4-first");
  await w.picture("4-first-dark", true);
  await turn(2, ONE);
  await reads(`wrote: ${ONE}`);
  check("the message goes as it is written, once", said("claude-personal"), [ONE]);
  await w.until(`${standing(2)}.endsWith("започнат разговор")`);
  const number = (await talk(2)).conversation;
  check("it has the number that it was started with", number, own.at(-1));
  check("the words about the trial have made room, and the turn is done", [await has("[data-what=trial-says]"), await words(`${LINE} .mark > span`)], [false, "Готово"]);

  console.log("A turn that works, seen from another project");
  await say("long");
  await appears(mark(2, "works"));
  await go(2);
  await appears(`${tab(1)} [data-works]`);
  check("the tab of the project says that it works", [await has(`${tab(1)} [data-waits]`), await w.js(`document.querySelector('${tab(1)} [data-numbers]').getAttribute("aria-label")`)], [false, "работят: 1"]);
  await go();
  check("so does the list of the projects", await has("li[data-project='1'] [data-works]"));
  await go(1);
  await press(".panel [data-do=stop]");
  await reads("Ходът е прекъснат.");
  await goes(mark(2, "works"));
  check("stopped: it is not said to be done", [(await markOf(2)).includes("Готово"), await has(mark(2, "failed"))], [false, false]);
  console.log(`     its mark: ${await markOf(2)}`);

  console.log("A request waits while another project is in front");
  await say("allow");
  await appears("[data-request]");
  await w.click(".panel .write textarea");
  await w.type("после ");
  const card = await words("[data-request]");
  check("the request is whole", ["иска да промени файлове", "trial.txt", "ready", "Разреши", "Откажи"].filter((p) => !card.includes(p)), []);
  await appears(mark(2, "waits"));
  await go(2);
  await appears(`${tab(1)} [data-waits="1"]`);
  await go();
  check("the tab and the list of the projects say that one waits", [await has(`${tab(1)} [data-waits="1"]`), await has("li[data-project='1'] [data-waits='1']")], [true, true]);
  const row = await words(`#front [data-row="s2"]`);
  check("„Общ преглед“ has it, with what it waits for", [row?.includes("Сесия 2"), /разрешение/.test(row ?? "")], [true, true]);
  console.log(`     its row: ${row}`);
  await w.picture("5-overview");
  await go(1);
  await appears("[data-request]");
  check("back: the same request, the text not sent, nothing answered", [await words("[data-request]"), await draft(), answers("claude-personal")], [card, "после ", []]);
  await w.picture("6-request");
  await w.picture("6-request-dark", true);
  await w.size(720, 520);
  await sleep(200);
  const inSight = `(()=>{const b=document.querySelector("[data-request] [data-do=accept]");b.scrollIntoView({block:"nearest"});const r=b.getBoundingClientRect();
    return [document.documentElement.scrollWidth<=720, r.left>=0&&r.right<=720&&r.bottom<=520, document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)===b]})()`;
  check("in the smallest window the button can still be reached", await w.js(inSight), [true, true, true]);
  const inLine = `[...document.querySelectorAll("article .line button")].filter(b=>b.checkVisibility()).map(b=>{const r=b.getBoundingClientRect();return r.left>=0&&r.right<=innerWidth&&document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)?.closest("button")===b})`;
  check("and every button in the line of the session", (await w.js(inLine)).every(Boolean));
  await w.picture("6-request-small");
  await w.size();
  await press("[data-request] [data-do=accept]");
  await reads("It is written.");
  check("allowed, this once and just this", answers("claude-personal"), [{ behavior: "allow", updatedInput: { content: "ready", file_path: "trial.txt" } }]);
  await appears(mark(2, "over"));
  await goes(`${tab(1)} [data-waits]`);
  await w.click(".panel .write textarea");
  await w.key("KeyA", "a", 65, CTRL);
  await w.key("Delete", "Delete", 46);
  await say("allow");
  await appears("[data-request]");
  await press("[data-request] [data-do=decline]");
  await reads("Refused");
  check("„Откажи“ is a refusal", answers("claude-personal").at(-1).behavior, "deny");
  await appears(mark(2, "over"));
  await say("question");
  await appears("[data-question]");
  await appears(mark(2, "waits"));
  check("a question of Claude waits too", (await markOf(2)).includes("Чака"));
  console.log(`     its mark: ${await markOf(2)}`);
  await press(".panel [data-do=cancel], .panel [data-do=stop]");
  await goes("[data-question]");
  await goes(mark(2, "waits"));

  console.log("What goes wrong is never „Готово“");
  await turn(2, "fail", "failed");
  check("a failed turn", [(await words(`${LINE} .mark > span`)).startsWith("Грешка"), await has(mark(2, "over"))], [true, false]);
  console.log(`     its mark: ${await markOf(2)}`);
  await w.picture("7-failed");
  await turn(2, "limit-hit", "failed");
  check("the limit is said by its name", (await words(`${LINE} .mark > span`)).includes("лимитът"));
  await turn(2, "crash", "failed");
  await run([]);
  check("a turn that was lost, with the program", [await words(`${LINE} .mark > span`), await words(`${LINE} [data-do=start]`), await has(mark(2, "over"))], ["Грешка: Claude Code спря неочаквано", "Продължи", false]);
  check("no session of the account works after it", await works(2), false);
  await w.picture("8-lost");
  const lines = said("claude-personal").length;
  before = asked("claude-personal");
  await goesOn(`${LINE} [data-do=start]`);
  check("„Продължи“ asks who is logged in, and goes back to the same conversation with nothing sent", [asked("claude-personal") - before, started("claude-personal").arguments.slice(-2), said("claude-personal").length], [1, ["--resume", number], lines]);
  await turn(2, "отново");
  check("and it goes on", said("claude-personal").at(-1), "отново");

  console.log("Who approves: Claude by itself");
  const approves = () => words(".panel [data-do=who]");
  const modes = () => sent("claude-personal").filter((m) => m.request?.subtype === "set_permission_mode").map((m) => m.request.mode);
  check("until now it was the person, and nobody asked for another", [await approves(), modes()], ["Разрешава: ти ▾", []]);
  await press(".panel [data-do=who]");
  await w.click('.panel [data-menu=who] [data-who="claude"]');
  await w.until(`document.querySelector(".panel [data-do=who]")?.innerText.includes("Claude сам")`);
  await ready();
  const decided = answers("claude-personal").length;
  await turn(2, "works");
  await reads("Written.");
  check("a file is written with no question, in the same program", [modes(), answers("claude-personal").length, started("claude-personal").arguments.slice(-2)], [["auto"], decided, ["--resume", number]]);
  await w.picture("8-by-itself");
  await w.picture("8-by-itself-dark", true);

  console.log("An excerpt with its marks, and a file from the tree");
  const waits = said("claude-personal").length;
  await w.click("#front [role=treeitem]");
  await appears(".cm-content");
  await w.js(`document.querySelector(".cm-content").focus()`);
  await w.key("KeyA", "a", 65, CTRL);
  await w.key("KeyE", "е", 69, CTRL_SHIFT);
  await appears("dialog [data-recipient]");
  check("the session is offered by its program", (await every("dialog [data-recipient]")).map((one) => one.includes("Сесия 2") && one.includes("Claude Code")), [true]);
  const marked = await every("dialog [data-is=marks] li");
  check("what Claude Code may take as a command is marked with its name", [marked.length, marked[0]?.startsWith("/clear"), marked[0]?.includes("Claude Code")], [1, true, true]);
  await w.picture("9-excerpt");
  await press("dialog [data-do=hand]");
  await goes("dialog");
  const EXCERPT = "Файл: бележка.md\nРедове: 1–3\n\nПърви ред\n/clear сега\nПоследен ред";
  check("it stands in the line, and nothing is sent", [await draft(), said("claude-personal").length], [EXCERPT, waits]);
  await w.key("Enter", "Enter", 13);
  await w.until(`document.querySelector(".panel .write textarea").value===""`);
  await appears(mark(2, "over"));
  for (let i = 0; i < 50 && said("claude-personal").length === waits; i++) await sleep(100);
  check("the Enter of the user sends it", said("claude-personal").slice(waits), [EXCERPT]);
  await ready();
  const [x, y] = await w.js(`(()=>{const b=document.querySelector("#front [role=treeitem]").getBoundingClientRect();return [b.x+40,b.y+b.height/2]})()`);
  for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "right", buttons: type === "mousePressed" ? 2 : 0, clickCount: 1 });
  await appears("[data-menu=give]");
  await w.click("[data-menu=give]");
  await appears("dialog[data-give] [data-recipient]");
  await w.click(`dialog[data-give] [data-recipient="2"]`);
  await press("dialog[data-give] [data-do=give]");
  await goes("dialog[data-give]");
  check("a file is named in the line, as with @", (await draft()).trim(), "@бележка.md");
  await w.key("Enter", "Enter", 13);
  for (let i = 0; i < 50 && said("claude-personal").length === waits + 1; i++) await sleep(100);
  check("and goes as the name of the file in the project", said("claude-personal").at(-1).trim(), "@бележка.md");
  await appears(mark(2, "over"));
  await ready();

  console.log("To a terminal and back");
  await say("long");
  await appears(mark(2, "works"));
  await press(`${LINE} [data-do=way]`);
  await appears("[role=alert]");
  check("not while a turn goes on: it stays a conversation, and says why", [await title(2), (await every("[role=alert]")).join(" ").length > 0, names()], ["Claude Code · Личен, разговор", true, PAIR]);
  console.log(`     it says: ${(await every("[role=alert]")).join(" ")}`);
  await press(".panel [data-do=stop]");
  await goes(mark(2, "works"));
  await ready();
  check("the button says that „Claude сам“ goes along", (await w.js(`document.querySelector(${q(`${LINE} [data-do=way]`)}).title`)).endsWith("„Claude сам“ важи и там."));
  await press(`${LINE} [data-do=way]`);
  await w.until(`document.querySelector("[data-session='2']").title.split("\\n")[1]==="Claude Code · Личен" && document.querySelector(${q(START)})`);
  check("the program has ended, no terminal started, and it waits for „Продължи“", [await run([]), await words(START), await works(2)], [[], "Продължи", false]);
  check("and before the press it is said that this is the same conversation", await words("[data-what=same-talk]"), "„Продължи“ отваря в терминал същия разговор: Claude Code го помни, макар че тук още няма текст от него.");
  check("and that „Claude сам“ goes on there", (await words("[data-what=by-itself]"))?.startsWith("В разговора беше избрано „Claude сам“, и терминалът продължава така"));
  await w.picture("10-in-terminal");
  await press(START);
  await inTerminal(2);
  /** What it was started with, as it shows it: a row of the screen loses the blank at its end. */
  const shows = async (line) => (await w.js(`${screen}.join("")`)).replace(/\s/g, "").includes(line.replace(/\s/g, ""));
  check("the terminal goes on with the same conversation, and with who approves in it", await shows(`--resume ${number} --permission-mode auto`));
  check("only Claude Code in the terminal runs", names(), ["claude.exe"]);
  check("the page cannot open the conversation meanwhile", await w.js(`(async()=>{const id=window.__TAURI_INTERNALS__.transformCallback(()=>{});
    return window.__TAURI_INTERNALS__.invoke("plugin:desk-claude-talk|open",{place:"made-up",name:"session-2",panel:"__CHANNEL__:"+id}).then(()=>"allowed",()=>"refused")})()`), "refused");
  await w.menu();
  check("while it runs there, the menu does not turn it", await w.js(`[!!document.querySelector("[role=menu]"),!!document.querySelector("[role=menu] [data-do=way]")]`), [true, false]);
  await w.key("Escape", "Escape", 27);
  await goes("[role=menu]");
  await w.click(".xterm-screen");
  await w.line("exit 0");
  await w.until(`!/^(пуска|пусната)/.test(${standing(2)})`);
  await w.menu("way");
  await appears(".panel [data-do=go-on]");
  await appears("[data-is=handed]");
  check("back: what was said here stands, with a line for the way there and one for the way back", [(await words(".panel .list")).includes(ONE), (await every("[data-is=handed]")).length, names()], [true, 2, []]);
  check("the line does not speak of a closing, for nothing was closed", (await words("[data-is=from]")).startsWith("↺ Разговор отпреди, запазен на "));
  await w.picture("11-back");
  await goesOn(".panel [data-do=go-on]");
  check("„Продължи“ goes back to the same conversation", started("claude-personal").arguments.slice(-2), ["--resume", number]);

  console.log("Another conversation after /clear in the terminal");
  await press(`${LINE} [data-do=way]`);
  await w.until(`document.querySelector(${q(START)})?.innerText==="Продължи" && !document.querySelector(".panel")`);
  await press(START);
  await inTerminal(2);
  await w.line("open");
  await w.line("clear");
  await sleep(1000);
  await w.line("exit 0");
  await w.until(`!/^(пуска|пусната)/.test(${standing(2)})`);
  await w.menu("way");
  await appears(".panel [data-do=go-on]");
  await goesOnFromTerminal("claude-personal");
  const other = started("claude-personal").arguments.at(-1);
  check("it goes on with the one that is in the terminal now", [started("claude-personal").arguments.at(-2), other !== number, UUID.test(other)], ["--resume", true, true]);
  check("and a line says that from there on it is another one", (await every("[data-is=unseen]")).some((one) => one.startsWith("Оттук нататък разговорът е друг")));
  await ready();
  check("for that one nothing was chosen here: the person approves", await approves(), "Разрешава: ти ▾");
  await press(".panel [data-do=who]");
  await w.click('.panel [data-menu=who] [data-who="claude"]');
  await w.until(`document.querySelector(".panel [data-do=who]")?.innerText.includes("Claude сам")`);
  await ready();
  await w.picture("12-other");
  await turn(2, "след това");

  console.log("A session that began in a terminal");
  await w.choose(1);
  await w.menu("way");
  await appears(".panel [data-do=go-on]");
  check("it becomes a conversation, and nothing starts by it", [await title(1), names()], ["Claude Code · Служебен, разговор", PAIR]);
  await goesOnFromTerminal("claude-work");
  await appears("[data-is=unseen]");
  check("with its own number, and it is said that Claude knows more than what stands here", [started("claude-work").arguments.at(-2), (await every("[data-is=unseen]")).length], ["--resume", 1]);
  check("the same folder is not asked about again, also with another account", await has("[data-is=trust]"), false);
  await turn(1, "здравей");
  check("two conversations, each in its account", [names(), said("claude-work")], [[PLAYS, PLAYS, STAND_IN, STAND_IN], ["здравей"]]);

  console.log("A sudden end between the two steps, in both directions");
  /** Holds back a word of the page to the Rust side, so that the window can fall before it. */
  const hold = (command) => w.js(`(()=>{const f=window.fetch;window.fetch=(to,...more)=>decodeURIComponent(String(to)).endsWith(${q(command)})?(window.held=${q(command)},new Promise(()=>{})):f(to,...more)})()`);
  const held = (command) => w.until(`window.held===${q(command)}`);
  const falls = async () => {
    const all = family(w.pid);
    const web = all.filter((p) => p.name === "msedgewebview2.exe");
    crash();
    check("  a fall of the window leaves no program behind", (await left(all.filter((p) => !web.includes(p)))).map((p) => p.name), []);
    check("  nor anything of WebView2", (await left(web, 60_000)).map((p) => p.name), []);
  };
  const handed = async (id) => (await talk(id))?.handed;
  await w.choose(2);
  await hold("set_way");
  await press(`${LINE} [data-do=way]`);
  await held("set_way");
  check("to a terminal: Claude Code has ended here, and the way is not changed yet", [await handed(2), await title(2)], [true, "Claude Code · Личен, разговор"]);
  await falls();
  check("so it is in the database", kept(2), { way: "conversation", conversation: other });
  const quietly = [asked("claude-personal"), said("claude-personal").length];
  w = await start();
  await go(1);
  await w.choose(2);
  await appears(".panel [data-do=go-on]");
  for (let i = 0; i < 100 && (await handed(2)); i++) await sleep(50);
  check("opened again it is a conversation that waits for a press, and nothing started", [await has("[data-is=in-terminal]"), await title(2), names(), [asked("claude-personal"), said("claude-personal").length]], [false, "Claude Code · Личен, разговор", [], quietly]);
  await goesOn(".panel [data-do=go-on]");
  check("and goes on with the same one", started("claude-personal").arguments.slice(-2), ["--resume", other]);
  await press(`${LINE} [data-do=way]`);
  await w.until(`document.querySelector(${q(START)})?.innerText==="Продължи" && !document.querySelector(".panel")`);
  await press(START);
  await inTerminal(2);
  await w.line("exit 0");
  await w.until(`!/^(пуска|пусната)/.test(${standing(2)})`);
  await hold("take_back");
  await w.menu("way");
  await held("take_back");
  check("from a terminal: the way is changed, and it is not taken back yet", await handed(2));
  await falls();
  check("so it is in the database", kept(2), { way: "conversation", conversation: other });
  w = await start();
  await go(1);
  await w.choose(2);
  await appears(".panel [data-do=go-on]");
  check("opened again it waits for a press here too", [await has("[data-is=in-terminal]"), names()], [false, []]);
  await goesOn(".panel [data-do=go-on]");
  check("and goes on", started("claude-personal").arguments.slice(-2), ["--resume", other]);

  console.log("Closing");
  await turn(2, HELD);
  await say("allow");
  await appears("[data-request]");
  await w.click(".panel .write textarea");
  await w.type(UNSENT);
  await w.choose(1);
  await goesOn(".panel [data-do=go-on]");
  await say("long");
  await appears(mark(1, "works"));
  w.cross();
  await appears(question);
  check("the question names both, and what each does", await words(`${question} [data-what=programs]`), "Сесия 1 в „Проект 1“, разговор с Claude Code: работи Сесия 2 в „Проект 1“, разговор с Claude Code: 1 искане чака теб");
  await w.picture("13-closing");
  await w.picture("13-closing-dark", true);
  await press(`${question} [data-do=stay]`);
  await goes(question);
  await w.click(`${tab(1)} .close`);
  await appears(question);
  check("the tab of the project asks too", [await words(`${question} [data-what=talks]`), (await words(question)).includes("2 разговора с Claude Code не са свършили")], ["Сесия 1 в „Проект 1“: работи Сесия 2 в „Проект 1“: 1 искане чака теб", true]);
  await press(`${question} [data-do=stay]`);
  await goes(question);
  await w.menu("close");
  await appears(".ask");
  check("a session whose turn goes on asks before its tab is closed", (await words(".ask")).length > 0);
  await press(".ask [data-do=no]");
  const all = agents();
  const until = answers("claude-personal").length;
  w.cross();
  await appears(question);
  void w.click(`${question} [data-do=close-all]`).catch(() => {});
  await w.gone();
  check("every program has ended, and the request got no answer", [all.length, await left(all), answers("claude-personal").length], [4, [], until]);
  for (const [what, word] of [["what was said", HELD], ["what was not sent", UNSENT]]) {
    const at = holds(word);
    check(`${what} lies only under "kept"`, [at.length > 0, at.filter((f) => !f.startsWith("kept/"))], [true, []]);
  }

  console.log("Opened again");
  const then = [asked("claude-personal"), asked("claude-work"), said("claude-personal").length, said("claude-work").length];
  w = await start();
  await go(1);
  await w.choose(2);
  await reads(HELD);
  await sleep(1500);
  check("it is there to read, with the line that was not sent, and nothing started", [await draft(), await words(".panel [data-do=go-on]"), names(), [asked("claude-personal"), asked("claude-work"), said("claude-personal").length, said("claude-work").length]], [UNSENT, "Продължи", [], then]);
  check("who approves is seen before anything starts, as it was chosen; the other session has its own", [await approves(), await has(".panel [data-do=who] .warn")], ["Разрешава: Claude сам ▾", true]);
  check("its line says that it is from before the closing", (await words("[data-is=from]")).startsWith("↺ Разговор отпреди затварянето, запазен на "));
  check("no mark says „Готово“ of the turn that was cut", (await markOf(2) ?? "").includes("Готово"), false);
  console.log(`     its mark: ${await markOf(2)}`);
  await w.picture("14-again");
  await w.picture("14-again-dark", true);
  await press("[data-do=tasks]");
  await appears("[data-do=tasks][aria-pressed=true]");
  // At the upper and the lower edge too: a button that is half under the field can still be pressed.
  const inFull = `[...document.querySelectorAll(".panel [data-is=earlier] button")].map(b=>{const r=b.getBoundingClientRect();return [r.top+2,r.y+r.height/2,r.bottom-2].every(y=>document.elementFromPoint(r.x+r.width/2,y)===b)})`;
  const stand = async (how, sizes) => {
    for (const [width, height] of sizes) {
      await w.size(width, height);
      await sleep(300);
      check(`„Продължи“ and „Нов разговор“ are whole beside „Задачи“, ${how}, ${width} × ${height}`, await w.js(inFull), [true, true]);
      await w.picture(`14-again-${how.replace(" ", "-")}-${width}-${height}`);
    }
  };
  await stand("one row", [[1280, 820], [1100, 520], [900, 520], [720, 600], [720, 520]]);
  await w.click(".panel .write textarea");
  await w.key("End", "End", 35, CTRL);
  for (const more of ["втори ред", "трети ред"]) {
    await w.key("Enter", "Enter", 13, 8);
    await w.type(more);
  }
  // In 720 × 520 three rows leave 32 pixels above the field: there one scrolls.
  await stand("three rows", [[1280, 820], [1100, 520], [900, 520], [720, 600]]);
  await w.size();
  await w.click(".panel .write textarea");
  await w.key("KeyA", "a", 65, CTRL);
  await w.type(UNSENT);
  await press("[data-do=tasks]");
  await goesOn(".panel [data-do=go-on]");
  check("„Продължи“ goes back to it", [started("claude-personal").arguments.slice(-2), said("claude-personal").length, names()], [["--resume", other], then[2], PAIR]);
  const again = started("claude-personal").arguments;
  check("in the mode that was chosen for it", [again[again.indexOf("--permission-mode") + 1], modes().at(-1), await approves()], ["auto", "auto", "Разрешава: Claude сам ▾"]);
  await w.choose(1);
  await appears(".panel [data-do=who]");
  check("the session beside it still asks the person", await approves(), "Разрешава: ти ▾");

  console.log("All nine looks");
  await w.choose(2);
  await w.click(".panel .write textarea");
  for (let i = 0; i < 40 && (await draft()); i++) await w.key("Backspace", "Backspace", 8);
  await say("allow");
  await appears("[data-request]");
  const opened = `document.querySelector("#look-choice")?.matches(":popover-open")`;
  const look = async (what, value) => {
    if (!(await w.js(opened))) await w.click("[data-do=look]");
    await w.until(opened);
    await w.click(`#look-choice input[name=${what}][value="${value}"]`);
    await w.until(`document.querySelector('#look-choice input[name=${what}][value="${value}"]').checked`);
    await sleep(150);
  };
  for (const theme of ["light", "dark"]) {
    await look("theme", theme);
    for (const colours of LOOKS) {
      await look("colours", colours);
      await w.key("Escape", "Escape", 27);
      await w.until(`!${opened}`);
      const seen = await w.js(`(()=>{const b=[...document.querySelectorAll("article .line button, [data-request] button, .panel .write button")].filter(e=>e.checkVisibility());
        return [document.querySelector("style[data-colours]").dataset.colours,b.length>5,b.filter(e=>e.scrollWidth>e.clientWidth+1).map(e=>e.innerText)]})()`);
      check(`${colours}, ${theme}: its colours are on the page, and no word of a button is cut`, seen, [colours, true, []]);
      const who = await w.js(`(()=>{const e=document.querySelector(".panel [data-do=who] b"),b=getComputedStyle(e.closest("button"));return [e.innerText,getComputedStyle(e).color!==b.color,e.getBoundingClientRect().width>0]})()`);
      check(`${colours}, ${theme}: „Claude сам“ stands out in the line`, who, ["Claude сам", true, true]);
      check(`${colours}, ${theme}: and every text of the panel can be read`, (await measureHere(w, colours)).panels, []);
      await w.picture(`look-${colours}-${theme}`);
    }
  }
  await look("theme", "system");
  await look("colours", "modern");
  await w.key("Escape", "Escape", 27);
  await press("[data-request] [data-do=decline]");
  await appears(mark(2, "over"));

  console.log("Texts that are not kept");
  await w.click("[data-do=look]");
  await w.until(opened);
  await w.click("#look-choice input[name=keep-texts]");
  await appears("[data-do=texts-off]");
  check("the question names with whom the conversations are that end", (await words("[data-what=ends]"))?.includes("Claude Code (1)"));
  await press("[data-do=texts-off]");
  await goes("#look-choice .ask");
  // The question goes at the press, the tick when all is removed.
  await w.until(`document.querySelector("#look-choice input[name=keep-texts]").checked===false`);
  await w.key("Escape", "Escape", 27);
  check("they are gone from the disk, and the program with them", [holds(HELD), await run([])], [[], []]);
  await w.choose(2);
  await w.until(`document.querySelector(".panel")?.innerText.includes("Тук няма запазен текст") && document.querySelector(".panel [data-do=go-on]")`);
  check("what stood on the page is gone from it too, and nothing goes on by itself", [(await words(".panel .list"))?.includes(HELD) ?? false, names()], [false, []]);
  await goesOn(".panel [data-do=go-on]");
  check("it goes on all the same: the number is in the database", started("claude-personal").arguments.slice(-2), ["--resume", other]);
  await sleep(500);
  check("and the line above it has its buttons again", await w.js(`["details","end","way"].map(d=>!!document.querySelector("article .line [data-do="+d+"]"))`), [true, true, true]);
  check("and it is said that Claude knows more than what stands here", (await every("[data-is=unseen]")).length > 0);
  await turn(2, "без следа-41");
  await sleep(500);
  check("nothing of it is written down here", holds("без следа-41"), []);

  console.log("A conversation that Claude Code has no more");
  await end(2);
  await run([]);
  play("claude-personal", "remembers forgets");
  const had = said("claude-personal").length;
  await press(`${LINE} [data-do=start]`);
  await appears(".panel [data-problem=gone]");
  check("it is said, and nothing begins in its place", [(await words("[data-problem=gone]")).startsWith("Claude Code вече не пази този разговор"), await run([]), said("claude-personal").length], [true, [], had]);
  check("what was said here can still be read", (await words(".panel .list")).includes("без следа-41"));
  await w.picture("14-gone");
  play("claude-personal");
  await goesOn("[data-problem=gone] [data-do=fresh]");
  const [flag, fresh] = started("claude-personal").arguments.slice(-2);
  check("„Нов разговор“ begins another", [flag, UUID.test(fresh), fresh !== other, said("claude-personal").length], ["--session-id", true, true, had]);
  await turn(2, "отначало");

  console.log("Without its program");
  await end(2);
  await run([]);
  renameSync(join(programs, STAND_IN), join(programs, "away.exe"));
  await press(`${LINE} [data-do=start]`);
  await appears(".panel [data-is=missing], .panel [data-problem=start], article [role=alert]");
  await sleep(500);
  check("claude.exe is there, and is not started in its place", [existsSync(join(programs, "claude.exe")), names()], [true, []]);
  console.log(`     it says: ${(await every(".panel [data-is=missing], .panel [role=alert], article > [role=alert]")).join(" ")}`);
  await w.picture("15-missing");
  renameSync(join(programs, "away.exe"), join(programs, STAND_IN));

  console.log("What the page cannot start");
  const opening = (name) => w.js(`(async()=>{const id=window.__TAURI_INTERNALS__.transformCallback(()=>{});
    return window.__TAURI_INTERNALS__.invoke("plugin:desk-claude-talk|open",{place:"made-up",name:${q(name)},panel:"__CHANNEL__:"+id}).then(()=>"allowed",()=>"refused")})()`);
  const strangers = ["claude", "claude-work", "C:\\Windows\\System32\\cmd.exe", "session-99", "session-2 --dangerously-skip-permissions", "terminal-1-1"];
  const refused = [];
  for (const name of strangers) refused.push(await opening(name));
  check("a path, an account, an unknown session: refused", refused, strangers.map(() => "refused"));
  const link = (address) => w.js(call("plugin:desk-claude-talk|open_link", { address }));
  check("nor a program by a link", [await link("file:///C:/Windows/System32/calc.exe"), await link("C:\\Windows\\System32\\calc.exe")], ["refused", "refused"]);
  check("nothing more runs", names(), []);
  await w.close();
  check("at rest the window closes without a question", kept(1).way, "conversation");
  } catch (e) {
    // What stood on the page then says more than what was waited for.
    await w?.picture("failed").catch(() => {});
    throw e;
  }
});
