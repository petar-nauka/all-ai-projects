// Conversations with Codex outside a terminal, in the window: `npm run trial:codex`. Codex is
// played by the stand-in of the library desk-codex, which the test client starts in its name,
// from a folder that is the only one in PATH with programs in it, until the review, which needs
// Git. The real one is not started.
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { basename, join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { call, check, desktop, family, left, lettersOf, middleOf, onScreen, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const DOT = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
const UUID = /^[0-9a-f]{8}-[0-9a-f-]{27}$/;
const BIRD = "Щъркелът ѝ каза: „Ю“ № 5";
const field = (name, value) => `input[name=${name}][value=${value}]`;
/** What its place says: runs no more. */
const rests = (id) => `!/^(пуска|пуснат)/.test(${standing(id)})`;
/** The mark of a session, when it says that it works, waits or is over. */
const mark = (id, what) => `[data-session="${id}"] [data-mark][data-class="${what}"]`;
const tab = (n) => `[data-tab="${n}"]`;
const READY = `document.querySelector(".panel[data-ready=true]")`;

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const programs = join(place, "програми");
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  const note = join(folders, "Проект 1", "бележка.md");
  writeFileSync(note, "Първи ред\n");

  /** The folder of an account, who is logged in there, and the words for its stand-in. */
  const home = (account) => join(data, "profiles", account);
  const play = (account, words, who = { type: "chatgpt", email: `${account}@example.com`, planType: "plus", workspaceName: "Проба" }) => {
    mkdirSync(home(account), { recursive: true });
    writeFileSync(join(home(account), "account.json"), JSON.stringify({ account: who, requiresOpenaiAuth: true }));
    writeFileSync(join(home(account), "stand-in.txt"), `record started ${words}`);
  };
  /** What the window sent to the stand-in of an account. */
  const sent = (account) => {
    const file = join(home(account), "record.jsonl");
    if (!existsSync(file)) return [];
    return readFileSync(file, "utf8").split("\n").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7)));
  };
  const answers = (account) => sent(account).filter((m) => !m.method && m.result).map((m) => m.result);
  /** The database lets nobody else in while the window is open. */
  const kept = (id) => {
    const db = new DatabaseSync(join(data, "project-desk.sqlite"), { readOnly: true });
    const found = db.prepare("SELECT conversation, model, effort FROM sessions WHERE id = ?").get(id);
    db.close();
    return found;
  };
  const choice = (id) => [kept(id).model, kept(id).effort];
  const given = (id) =>
    w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|standing").then(a=>a.find(t=>t.place==="session-${id}").conversation)`);

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = (more = "") =>
    open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32${more}`, OPENAI_API_KEY: "made-up", CODEX_API_KEY: "made-up" });
  let w;
  const servers = () => family(w.pid).filter((p) => /^(codex|claude|desk-codex-stand-in)\.exe$/.test(p.name));
  const has = (selector) => w.js(`!!document.querySelector(${JSON.stringify(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${JSON.stringify(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${JSON.stringify(selector)})`);
  const reads = (words, inside = ".panel .list") => w.until(`document.querySelector(${JSON.stringify(inside)})?.innerText.includes(${JSON.stringify(words)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  /** Also what a narrow place does not show. */
  const whole = async (selector) => (await w.js(`document.querySelector(${JSON.stringify(selector)})?.textContent`))?.replace(/\s+/g, " ").trim();
  const ready = () => w.until(READY);
  const draft = () => w.js(`document.querySelector(".panel .write textarea").value`);
  /** The model and the effort for the next turn, as they stand under the line. */
  const next = async () => [await words("[data-do=model]"), await words("[data-do=effort]")];
  const pick = async (what, value) => {
    await press(`[data-do=${what}]`);
    await appears(`[data-${what}="${value}"]`);
    await w.click(`[data-${what}="${value}"]`);
    await goes(".menu");
  };
  /** What the last turn of an account was given. */
  const turn = (account) => sent(account).filter((m) => m.method === "turn/start").at(-1).params;
  const told = (account) => [turn(account).model ?? null, turn(account).effort ?? null];
  /** Says it, and waits until the turn is over. */
  const answered = async (line) => {
    const before = await w.js(`document.querySelectorAll(".answer[data-over=true] .under").length`);
    await say(line);
    await w.until(`document.querySelectorAll(".answer[data-over=true] .under").length===${before + 1}`);
    await ready();
  };
  const links = () => (existsSync(join(data, "links.txt")) ? readFileSync(join(data, "links.txt"), "utf8").trim().split("\n") : []);
  const focused = () => w.js(`document.activeElement.getAttribute("aria-label")`);
  const enter = () => w.key("Enter", "Enter", 13);
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await enter();
  };
  const press = async (selector) => {
    await w.until(`document.querySelector(${JSON.stringify(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const go = (n) => w.click(`${tab(n)} .name`);
  const add = async (account, way) => {
    await w.make(account, way);
  };
  const choose = async (id) => {
    await w.choose(id);
  };
  const LIST = ".sessions-row";
  const question = "dialog[aria-labelledby=closing]";

  play("codex-work", "");
  play("codex-personal", "");
  prepare(data, folders, programs);
  w = await start();
  await go(1);

  console.log("Making a conversation starts nothing");
  await w.click("[data-new=codex]");
  await appears("article [data-do=start]");
  await w.click(field("program", "claude-code"));
  await goes(field("account", "codex-work"));
  await w.until(`document.querySelector("${field("way", "terminal")}")?.checked`);
  check("for Claude Code the terminal is chosen", await w.js(`document.querySelector("${field("way", "conversation")}").checked`), false);
  await w.click(field("program", "codex"));
  await w.until(`document.querySelector("${field("way", "conversation")}")?.checked`);
  check("two ways for Codex, the conversation first and chosen", await w.js(`[...document.querySelectorAll("input[name=way]")].map(i=>[i.value,i.checked])`), [["conversation", true], ["terminal", false]]);
  await w.picture("1-new");
  await w.click(field("account", "codex-work"));
  await w.until(`document.querySelector("${field("account", "codex-work")}").checked`);
  check("the tab says which way it is", (await w.js(`document.querySelector("[data-session='1']").title`)).split("\n")[1], "Codex · Служебен, разговор");
  check("nothing runs", [servers(), await w.js(standing(1))], [[], "не е пуснат · още няма разговор"]);
  check("it is said what Codex asks about", (await words("[data-what=asks]")).includes("За всяка команда и за всяка промяна на файл пита теб."));
  check("and that Codex says first who is logged in", (await words("[data-what=login]")).includes("Първо Codex казва кой е влязъл и ти потвърждаваш"));
  await w.click(".before-start > details summary");
  check("what would be started", [(await words("article dl")).includes("програми\\codex.exe"), await words("[data-what=arguments]"), await words("[data-what=own]")], [true, "app-server", "CODEX_HOME"]);
  await w.js(`[...document.querySelectorAll("article dd")].find(d=>d.innerText.endsWith("Проект 1")).id="folder"`);
  // Under the line at the foot of the window it would be that line that is compared.
  await w.js(`document.querySelector("#folder").scrollIntoView({block:"center"})`);
  await lettersOf(w)("what would be started", "#folder");
  await w.picture("2-before");

  console.log("Пусни, and a turn");
  await w.click("article [data-do=start]");
  await ready();
  check("one server runs", servers().map((p) => p.name).sort(), ["codex.exe", "desk-codex-stand-in.exe"]);
  check("the keyboard is in the line", await focused(), "Съобщение до Codex");
  const started = JSON.parse(readFileSync(join(home("codex-work"), "started.json"), "utf8"));
  const names = started.variables.map(([n]) => n.toUpperCase());
  check("started in the folder of the project", started.folder.endsWith("Проект 1"));
  check("with the folder of its account and no key", [started.variables.find(([n]) => n === "CODEX_HOME")[1].endsWith("profiles\\codex-work"), names.filter((n) => /KEY|OPENAI|CLAUDE|ANTHROPIC/.test(n)), names.filter((n) => n.startsWith("CODEX"))], [true, [], ["CODEX_HOME"]]);
  // The test client opens each new one as one that is there already: see its as_server.
  const rules = sent("codex-work").find((m) => m.method === "thread/resume").params;
  // The account says nothing of the project and of a sandbox, so the word of trust may not let it write.
  check("the person approves, each time; it is only to read", [rules.approvalsReviewer, rules.approvalPolicy, rules.sandbox, rules.cwd.endsWith("Проект 1")], ["user", "on-request", "read-only", true]);
  check("without a word there is nothing to return to", [await given(1), await w.js(standing(1))], [null, "пуснат · още няма разговор"]);
  await say("parts");
  await reads(BIRD);
  await ready();
  await w.until(`${standing(1)}.endsWith("започнат разговор")`);
  const number = await given(1);
  check("it has a number", [UUID.test(number), existsSync(join(home("codex-work"), `${number}.json`))], [true, true]);
  check("at rest there is no number", [await has(`${tab(1)} [data-waits]`), await has(`${tab(1)} [data-works]`), await w.js(standing(1))], [false, false, "пуснат · започнат разговор"]);
  await w.picture("3-turn");

  console.log("A turn that works, seen from another project");
  await say("long");
  await appears(mark(1, "works"));
  await go(2);
  await appears(`${tab(1)} [data-works]`);
  check("the tab says that it works, and not that something waits", [await has(`${tab(1)} [data-waits]`), await w.js(`document.querySelector('${tab(1)} [data-numbers]').getAttribute("aria-label")`)], [false, "работят: 1"]);
  check("the other tab has no mark", await has(`${tab(2)} [data-works]`), false);
  await w.picture("4-works");
  await go(1);
  await reads("5. Дъжд");
  await say("само за снимките");
  await appears("[data-middle=true]");
  const heard = (method) => sent("codex-work").filter((m) => m.method === method).length;
  check("Enter while Codex works adds to the same turn, and the conversation says so", [heard("turn/steer"), (await words("[data-middle=true]")).startsWith("добавено, докато Codex работеше")], [1, true]);
  await press(".panel [data-do=stop]");
  await ready();
  await goes(`${tab(1)} [data-works]`);
  check("stopped: the mark is gone", await w.js(standing(1)), "пуснат · започнат разговор");
  check("how much of the subscription is used stands under the line", /\d+%/.test(await words(".panel [data-is=limits]")));
  await w.click(".panel .write textarea");
  await w.type(`@${basename(note).slice(0, 4)}`);
  await appears("[data-menu=files] [data-file]");
  check("@ offers a file of the project", await w.js(`document.querySelector("[data-menu=files] [data-file]").dataset.file`), basename(note));
  await w.key("Escape", "Escape", 27);
  await w.key("KeyA", "a", 65, 2);
  await w.key("Delete", "Delete", 46);
  check("and nothing is left in the line", await draft(), "");

  console.log("An answer as formatted text, and its links");
  await answered("formats");
  const inside = (selector) => w.js(`[...document.querySelectorAll(".answer .page ${selector}")].map(e=>e.innerText)`);
  check("headings, a table and blocks of code", [await inside("h1"), await inside("th"), await inside(".bar span")], [["Как да подредим снимките"], ["Папка", "Файлове", "Размер", "Какво да стане"], ["python", "powershell", "код"]]);
  const exact = () => w.js(`[...document.querySelectorAll(".answer [data-do=exact]")].at(-1).click()`);
  await exact();
  check("„Покажи знаците на Markdown“ shows the signs of Markdown", (await words(".answer .exact"))?.includes("**три вида файлове**"));
  await exact();
  // In a narrow place the name of the program and the model give way to the state and the account.
  check("the account can be read whatever the width", (await words("article .line .about")).includes("Служебен"));
  check("one line: the state once, the account by the name of the window, no email", [(await words("article .line .mark > span")), await whole("article .line .about"), (await words("article .line")).includes("@"), await has(".panel > header")], ["Готово", "Codex · Служебен · stand-in", false, false]);
  await w.picture("13-answer");
  await w.size(1500, 1150);
  await w.js(`document.querySelector(".answer .page table").previousElementSibling.scrollIntoView({block:"start"})`);
  await w.picture("14-answer-tall");
  await w.size();
  await press("[data-do=model]");
  await appears("[data-model=stand-in-max]");
  await w.picture("15-models");
  await w.key("Escape", "Escape", 27);
  await goes(".menu");
  const PAGE = "https://docs.python.org/3/library/pathlib.html";
  await w.click(`.answer [data-link="${PAGE}"]`);
  await appears("[data-link-asks=open]");
  check("a press on a link asks, with the whole address, and opens nothing", [await words("[data-link-asks] pre"), links()], [PAGE, []]);
  await press("[data-do=link-no]");
  await goes("[data-link-asks]");
  check("a no opens nothing", links(), []);
  await w.click(`.answer [data-link="${PAGE}"]`);
  await press("[data-do=link-yes]");
  await goes("[data-link-asks]");
  for (let i = 0; i < 100 && !links().length; i++) await sleep(50);
  check("a yes opens that address, here in the file of the trial", links(), [PAGE]);
  await answered("bad");
  const others = await w.js(`[...new Set([...document.querySelectorAll(".answer [data-link]")].map(e=>e.dataset.link))].filter(a=>!/^https?:/i.test(a))`);
  check("the answer has links of other kinds", others.length > 1);
  for (const address of others) {
    await w.js(`[...document.querySelectorAll(".answer [data-link]")].find(e=>e.dataset.link===${JSON.stringify(address)}).click()`);
    await appears("[data-link-asks=refused]");
    if (await has("[data-do=link-yes]")) check(`refused: ${address}`, false);
    await press("[data-do=link-no]");
    await goes("[data-link-asks]");
  }
  const direct = (address) => w.js(call("plugin:desk-conversation|open_link", { address }));
  check("nor when the page asks for it past the question", [await direct("file:///C:/Windows/System32/calc.exe"), await direct("C:\\Windows\\System32\\calc.exe"), links()], ["refused", "refused", [PAGE]]);
  check("the window is still on its own page", await w.js("location.hostname"), "tauri.localhost");

  console.log("A picture under the line");
  await w.click(".panel .write textarea");
  await w.js(`(()=>{const d=new DataTransfer();d.items.add(new File([Uint8Array.from(atob("${DOT}"),c=>c.charCodeAt(0))],"снимка.png",{type:"image/png"}));
    document.querySelector(".panel .write textarea").dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}))})()`);
  await w.until(`document.querySelector(".panel .pictures img")?.naturalWidth===1`);
  check("a pasted picture is shown small, by the rules of this page", await w.js(`(()=>{const i=document.querySelector(".panel .pictures img");return [i.src.split(":")[0],i.offsetWidth,i.offsetHeight]})()`), ["blob", 40, 32]);
  await answered("which");
  check("it goes with the message", turn("codex-work").input.map((i) => i.type), ["text", "image"]);

  console.log("The model of one session");
  check("nothing chosen: that of Codex, and the turn names none", [await next(), told("codex-work")], [["stand-in ▾", "Мислене: средно ▾"], [null, null]]);
  await pick("model", "stand-in-max");
  await pick("effort", "xhigh");
  await answered("which");
  check("the chosen one goes with the turn and stands under the answer", [told("codex-work"), await w.js(`[...document.querySelectorAll("[data-is=by]")].at(-1).innerText`)], [["stand-in-max", "xhigh"], "stand-in-max · мислене: много високо"]);

  console.log("A request waits while another project is in front");
  await say("ask-command");
  await appears("[data-request]");
  await w.type("после ще питам ");
  const card = await words("[data-request]");
  check("the request is whole", ["Remove-Item -Recurse .\\стари-снимки", "C:\\Пробна папка", "Искам да изтрия папката", "Разреши", "Откажи"].filter((p) => !card.includes(p)), []);
  await appears(mark(1, "waits"));
  await go(2);
  await appears(`${tab(1)} [data-waits="1"]`);
  check("the tab shows how many, and no turn that works", [await has(`${tab(1)} [data-waits="1"]`), await has(`${tab(1)} [data-works]`), await has("[data-request]")], [true, false, false]);
  await w.picture("5-mark");
  await w.click("#tab-overview");
  check("so does the row in the list of projects", await has("li[data-project='1'] [data-waits='1']"));
  await w.picture("6-overview");
  await sleep(1500);
  const before = answers("codex-work").length;
  await go(1);
  await appears("[data-request]");
  check("back: the same request, the text not yet sent, nothing answered", [await words("[data-request]"), await draft(), answers("codex-work").length], [card, "после ще питам ", before]);
  check("the keyboard is again in the line", await focused(), "Съобщение до Codex");
  await w.picture("7-request");
  await w.picture("7-request-dark", true);
  await w.size(720, 520);
  await sleep(200);
  const seenWhole = `(()=>{const b=document.querySelector("[data-request] [data-do=accept]");b.scrollIntoView({block:"nearest"});const r=b.getBoundingClientRect();
    return [document.documentElement.scrollWidth<=720, r.left>=0&&r.right<=720&&r.bottom<=520, document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)===b]})()`;
  check("in the smallest window the button can still be reached", await w.js(seenWhole), [true, true, true]);
  await w.picture("7-request-small");
  await w.size();
  await press("[data-request] [data-do=accept]");
  await reads("Готово, направих го.");
  check("allowed, this once", answers("codex-work").slice(before), [{ decision: "accept" }]);
  await goes(`${tab(1)} [data-waits]`);
  await goes(mark(1, "waits"));
  check("the marks are gone", await w.js(standing(1)), "пуснат · започнат разговор");
  await ready();

  console.log("The keys of the window while the line has the keyboard");
  await w.click("#front [role=treeitem]");
  // The place of the text is there before the file is.
  await w.until(`document.querySelector(".cm-content")?.innerText.trim()`);
  await w.click(".cm-content");
  await w.type("Ново ");
  const editor = () => w.js(`document.querySelector(".cm-content").innerText`);
  const edited = await editor();
  await w.click(".panel .write textarea");
  await w.type("само тук");
  check("what is typed goes to Codex only", [await draft(), (await editor()) === edited], ["после ще питам само тук", true]);
  await w.key("KeyS", "s", 83, 2);
  await w.until(`document.querySelector("[data-record=saved]")`);
  check("Ctrl+S saves the file in front", readFileSync(note, "utf8").includes("Ново "));
  await w.key("KeyP", "p", 80, 2);
  await appears("dialog[open]");
  check("Ctrl+P opens the quick choice of a file", true);
  await w.key("Escape", "Escape", 27);
  await goes("dialog[open]");
  await w.click(".panel .write textarea");
  await w.key("KeyF", "F", 70, 10);
  await sleep(300);
  check("Ctrl+Shift+F goes to the search", await w.js(`!document.activeElement.closest(".panel") && document.activeElement.tagName==="INPUT"`));
  await w.key("Escape", "Escape", 27);
  await w.click(".panel .write textarea");
  await w.key("Tab", "Tab", 9, 2);
  await appears(`${tab(2)}.front`);
  check("Ctrl+Tab goes to the next project", true);
  await go(1);
  await appears(".cm-content");
  await sleep(300);
  check("back beside an open file, the keyboard is in the line and not in the file", await focused(), "Съобщение до Codex");

  console.log("Two accounts beside each other, and two terminals");
  await add("codex-personal", "conversation");
  await w.click("article [data-do=start]");
  await ready();
  check("the account of each is its own", await whole("article .line .about"), "Codex · Личен · stand-in");
  check("a new session begins with the model of Codex, not with that of the other", await next(), ["stand-in ▾", "Мислене: средно ▾"]);
  await say("parts");
  await reads(BIRD);
  await ready();
  await w.until(`${standing(2)}.endsWith("започнат разговор")`);
  const second = await given(2);
  check("and its turn names none", told("codex-personal"), [null, null]);
  check("two numbers, each kept in the folder of its account", [number !== second, existsSync(join(home("codex-personal"), `${second}.json`)), existsSync(join(home("codex-work"), `${second}.json`)), existsSync(join(home("codex-personal"), `${number}.json`))], [true, true, false, false]);
  await choose(1);
  check("the first is as it was", [await whole("article .line .about"), await draft(), await next()], ["Codex · Служебен · stand-in-max", "после ще питам само тук", ["stand-in-max ▾", "Мислене: много високо ▾"]]);
  for (const [account, id] of [["codex-work", 3], ["claude-work", 4]]) {
    await add(account, account.startsWith("codex") ? "terminal" : undefined);
    await w.click("article [data-do=start]");
    await w.until(`${screen}.some(r=>r.startsWith("[updates off"))`);
    await w.line(`echo ${id}`);
    await w.until(`${screen}.includes("<${id}>")`);
  }
  check("the terminal way of Codex is as before", (await w.js(`document.querySelector("[data-session='3']").title`)).split("\n")[1], "Codex · Служебен, в терминал");
  await sleep(2500);
  const all = family(w.pid);
  const sum = (list, of) => list.reduce((n, p) => n + p[of], 0);
  const ours = all.filter((p) => !/^(codex|claude|desk-codex-stand-in|conhost|OpenConsole)\.exe$/.test(p.name));
  console.log(`     one reading, two conversations and two terminals: ${all.length} processes, own ${sum(all, "own")} MB, working set ${sum(all, "set")} MB; without the stand-ins ${sum(ours, "own")} and ${sum(ours, "set")} MB`);
  const cost = await w.js(`(async()=>{const t=[];for(let i=0;i<200;i++){const a=performance.now();await window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|standing");t.push(performance.now()-a)}return t})()`);
  console.log(`     one question how the conversations stand: ${middleOf(cost)}`);
  const processor = () => Number(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", `(Get-Process -Id ${ours.map((p) => p.id).join(",")} -ErrorAction SilentlyContinue | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum.ToString([cultureinfo]::InvariantCulture)`], { encoding: "utf8" }));
  const quiet = async () => {
    const [at, used] = [Date.now(), processor()];
    await sleep(20_000);
    return `${Math.round(((processor() - used) / (Date.now() - at)) * 1000) / 10}%`;
  };
  // A terminal that has the keyboard costs by itself: its cursor blinks.
  await choose(1);
  console.log(`     processor of the window, 20 s, a conversation at rest in front: ${await quiet()} of one core`);
  await w.picture("8-four");

  console.log("What the page cannot start");
  const opening = (name, at) => w.js(`(async()=>{const id=window.__TAURI_INTERNALS__.transformCallback(()=>{});
    return window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|open",{place:${JSON.stringify(at)},name:${JSON.stringify(name)},panel:"__CHANNEL__:"+id}).then(()=>"allowed",()=>"refused")})()`);
  const now = servers().length;
  const strangers = ["codex", "codex-work", "C:\\Windows\\System32\\cmd.exe", "session-3", "session-4", "session-99", "session-1 --yolo", "terminal-1-1"];
  const refused = [];
  for (const name of strangers) refused.push(await opening(name, "made-up"));
  check("a path, an account, a terminal, an unknown session: refused", refused, strangers.map(() => "refused"));
  const terminal = (name) => w.js(`(async()=>{const id=window.__TAURI_INTERNALS__.transformCallback(()=>{});
    return window.__TAURI_INTERNALS__.invoke("plugin:desk-terminal|open",{name:${JSON.stringify(name)},columns:80,rows:25,output:"__CHANNEL__:"+id}).then(String,String)})()`);
  check("nor a terminal for a conversation", await terminal("session-1"), "Тази програма не е в списъка.");
  check("a number that is none, and one for a terminal", [await w.js(call("keep_conversation", { id: 1, number: "--last" })), await w.js(call("keep_conversation", { id: 3, number }))], ["refused", "refused"]);
  check("a conversation with Claude Code is not opened as one with Codex", [await w.js(call("set_way", { id: 4, way: "conversation" })), await opening("session-4", "made-up"), await w.js(call("set_way", { id: 4, way: "terminal" }))], ["allowed", "refused", "allowed"]);
  check("nothing more runs", servers().length, now);
  check("the same call with a session that is a conversation goes through", await opening("session-1", "made-up"), "allowed");
  await w.until(`window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|standing").then(a=>a.find(t=>t.place==="made-up").server.stage==="alive")`);
  await w.js(call("plugin:desk-conversation|close", { place: "made-up" }));

  console.log("Hidden in the corner");
  await choose(1);
  await ready();
  const corner = onScreen("a request that comes while the window is in the corner");
  if (corner) {
    await w.js(call("hide_window", {}));
    await sleep(500);
    check("the window is not on the screen", JSON.parse(desktop(w.pid, "Look")).visible, false);
  }
  const at = Date.now();
  await w.js(call("plugin:desk-conversation|say", { place: "session-1", text: "ask-command" }));
  await appears(`${tab(1)} [data-waits="1"]`);
  console.log(`     a request ${corner ? "that comes while the window is hidden " : ""}is marked after ${Date.now() - at} ms`);
  if (corner) {
    desktop(w.pid, "ClickIcon");
    await sleep(500);
    check("back on the screen", JSON.parse(desktop(w.pid, "Look")).visible);
  }
  check("the request waits", await has("[data-request]"));

  console.log("Closing a session, a project and the window");
  await w.menu("close");
  check("a session with a request asks", (await words(".ask")).includes("в разговора 1 искане чака теб."));
  await w.click(".ask [data-do=no]");
  await choose(2);
  await w.click(".panel .write textarea");
  await say("long");
  await appears(mark(2, "works"));
  w.cross();
  await appears(question);
  check("the window names all that runs, and of the conversations what waits and what works", await words(`${question} [data-what=programs]`), "Сесия 3 в „Проект 1“ Сесия 4 в „Проект 1“ Сесия 1 в „Проект 1“, разговор с Codex: 1 искане чака теб Сесия 2 в „Проект 1“, разговор с Codex: работи");
  await w.picture("9-closing");
  await w.click(`${question} [data-do=stay]`);
  await goes(question);
  await press(".panel [data-do=stop]");
  await goes(mark(2, "works"));
  await w.click(`${tab(1)} .close`);
  await appears(question);
  check("the tab of the project asks too", [(await words(question)).includes("„Общ преглед“ показва кой проект чака теб"), await words(`${question} [data-what=talks]`), await has(`${question} [data-do=hide]`)], [true, "Сесия 1 в „Проект 1“: 1 искане чака теб", false]);
  await w.picture("10-closing-tab");
  await w.click(`${question} [data-do=close-all]`);
  await goes(tab(1));
  await w.click("#tab-overview");
  check("without its tab it goes on, and the overview says so", [await has("li[data-project='1'] [data-waits='1']"), servers().length], [true, now]);
  await w.click("li[data-project='1'] .open");
  await choose(1);
  await appears("[data-request]");
  check("the same request again", await words("[data-request]"), card);
  await press("[data-request] [data-do=decline]");
  await reads("Добре, няма да го правя.");
  await ready();
  await goes(mark(1, "waits"));
  await choose(2);
  const ending = servers().length;
  await w.menu("close");
  await goes(`${LIST} [data-session='2']`);
  for (let i = 0; i < 50 && servers().length !== ending - 2; i++) await sleep(100);
  check("at rest a session closes without a question, and its server ends", servers().length, ending - 2);
  for (const id of [3, 4]) {
    await choose(id);
    await w.menu("close");
    await w.click(".ask [data-do=yes]");
    await goes(`${LIST} [data-session='${id}']`);
  }
  await choose(1);
  const said = sent("codex-work").length;
  await pick("effort", "high");
  check("another choice, and Codex is told nothing of it", sent("codex-work").length, said);
  const last = servers();
  check("one conversation at rest is left", last.map((p) => p.name).sort(), ["codex.exe", "desk-codex-stand-in.exe"]);
  await w.close();
  check("with it the window closes without a question, and nothing is left", await left(last), []);
  check("the two numbers are in the database, none for the terminal of Codex", [1, 2, 3].map((id) => kept(id).conversation), [number, second, null]);
  check("beside the first its last choice, beside the others none", [1, 2, 3].map(choice), [["stand-in-max", "high"], [null, null], [null, null]]);

  console.log("After a restart");
  const turns = sent("codex-work").length;
  w = await start();
  await appears(LIST);
  await sleep(1500);
  check("nothing starts by itself", [servers(), sent("codex-work").length, await words(".panel [data-do=go-on]")], [[], turns, "Продължи"]);
  await w.picture("11-restart");
  await press(".panel [data-do=go-on]");
  await ready();
  check("Продължи returns to the same conversation", sent("codex-work").slice(turns).find((m) => m.method === "thread/resume").params.threadId, number);
  check("with what was said in it", (await words(".panel .list")).includes(BIRD));
  check("and the model that was chosen last, after the last turn", await next(), ["stand-in-max ▾", "Мислене: високо ▾"]);
  await answered("which");
  check("it goes with the next turn", told("codex-work"), ["stand-in-max", "high"]);
  check("and the number stays", await given(1), number);

  /** A new start, with a model beside the session that the account no longer has. */
  const lose = async (words) => {
    await w.close();
    play("codex-work", words);
    const db = new DatabaseSync(join(data, "project-desk.sqlite"));
    db.prepare("UPDATE sessions SET model = 'made-up-gone', effort = 'high' WHERE id = 1").run();
    db.close();
    w = await start();
    await press(".panel [data-do=go-on]");
    await ready();
  };
  console.log("After a restart, a model that is gone");
  await lose("takes-any");
  check("until the first turn it is still the choice", (await next())[0], "made-up-gone ▾");
  await answered("which");
  check("the line says which one is gone and which one goes on", await words("[data-is=gone]"), "Моделът „made-up-gone“, с който се работеше тук, вече не се предлага за този акаунт. Продължава се с stand-in · мислене: средно.");
  check("the same turn goes on with the model of Codex, in the same conversation", [told("codex-work"), await next(), await given(1)], [[null, null], ["stand-in ▾", "Мислене: средно ▾"], number]);
  await w.picture("16-gone");
  await answered("which");
  check("it is said once", await has("[data-is=gone]"), false);

  console.log("The same, when Codex gives no list and refuses the model");
  await lose("no-models");
  await say("Къде остана моделът?");
  await reads("Codex не го прие");
  await ready();
  const line = await w.js(`[...document.querySelectorAll(".person")].at(-1).innerText`);
  check("the line says which one, and what was written stays", [line.includes("made-up-gone"), line.includes("Къде остана моделът?")], [true, true]);
  await w.picture("17-refused");
  await answered("which");
  check("the next turn goes on with the model of Codex", [told("codex-work"), (await next())[0], await given(1)], [[null, null], "stand-in ▾", number]);

  console.log("A review of the changes, and a finding that opens its file");
  await w.close();
  play("codex-work", "review=five");
  const git = (...what) => execFileSync("git", ["-C", join(folders, "Проект 1"), "-c", "user.name=Проба", "-c", "user.email=proba@example.com", ...what], { stdio: "ignore" });
  const script = join(folders, "Проект 1", "скриптове", "подреди.py");
  const code = (word) => Array.from({ length: 20 }, (_, n) => `${word}_${n + 1} = ${n + 1}\n`).join("");
  mkdirSync(join(script, ".."), { recursive: true });
  writeFileSync(script, code("старо"));
  git("init", "-q", "-b", "main");
  git("add", ".");
  git("commit", "-q", "-m", "Преди промяната");
  writeFileSync(script, code("ново"));
  w = await start(`;${join(execFileSync("where.exe", ["git"], { encoding: "utf8" }).split("\r\n")[0], "..")}`);
  await press(".panel [data-do=go-on]");
  await ready();
  await press(".panel [data-do=more]");
  await press("[data-do=review]");
  await press("[data-do=review-yes]");
  await appears('[data-finding="4"]');
  await ready();
  check("five findings", await w.js(`document.querySelectorAll("[data-finding]").length`), 5);
  await w.click('[data-finding="1"] [data-do=open-finding]');
  await w.until(`document.querySelector(".cm-activeLine")?.innerText==="ново_8 = 8"`);
  check("the second opens its file at its line, which is in sight", await w.js(`(()=>{const a=document.querySelector(".cm-activeLine").getBoundingClientRect(),b=document.querySelector(".cm-scroller").getBoundingClientRect();return [document.querySelector(".cm-activeLineGutter").innerText.trim(),a.top>=b.top&&a.bottom<=b.bottom]})()`), ["8", true]);
  await w.picture("18-finding");
  play("codex-work", "");

  console.log("Another version, and nobody logged in");
  play("codex-personal", "old");
  await go(2);
  await add("codex-personal", "conversation");
  await w.click("article [data-do=start]");
  await appears("[data-problem=version]");
  check("the refusal names the version", (await words("[data-problem=version]")).startsWith("Намерен е Codex 0.130.0. Този прозорец е проверен само с 0.180."));
  await w.until(rests(5));
  await w.menu();
  check("and the terminal is offered", await words("[role=menu] [data-do=way]"), "Отвори в терминал");
  await w.picture("12-version");
  await w.click("[role=menu] [data-do=way]");
  await w.until(`document.querySelector("[data-session='5']").title.includes(", в терминал") && document.querySelector("article [data-do=start]")`);
  check("it is the same session, and nothing started", [await words("article [data-do=start]"), servers().length], ["Пусни", 2]);
  await w.click("article [data-do=start]");
  await appears("[data-account=not-enough]");
  check("a version that cannot be asked who is logged in: the user is asked, and nothing starts", [await w.js(`[...document.querySelectorAll("[data-face]")].map(f=>f.dataset.face)`), servers().length], [["Потвърден"], 2]);
  await press("[data-do=account-yes]");
  await w.until(`${screen}.some(r=>r.includes("--no-daemon"))`);
  check("in the terminal it runs", await w.js(standing(5)), "пусната · разговорът е в списъка на Codex");
  await w.line("exit 0");
  await w.until(rests(5));
  play("codex-personal", "", null);
  await w.menu("way");
  await w.until(`document.querySelector("[data-session='5']").title.includes(", разговор") && document.querySelector("article [data-do=start]")`);
  await w.click("article [data-do=start]");
  await appears("[data-account=logged-out]");
  check("nobody logged in: it says so, and offers Codex itself for the login", [(await words("[data-account=logged-out]")).startsWith("Спряно: в Codex никой не е влязъл."), await has("[data-do=account-visit]"), await has(".panel")], [true, true, false]);
  await go(1);
  await w.click("article .line [data-do=end]");
  await w.click(".panel [data-do=end-yes]");
  await w.until(rests(1));
  await w.menu("way");
  await w.until(`document.querySelector("[data-session='1']").title.includes(", в терминал") && document.querySelector("article [data-do=start]")`);
  await w.click("article [data-do=start]");
  await w.until(`${screen}.some(r=>r.includes("resume"))`);
  const back = await w.js(`${screen}.join("")`);
  check("a conversation with a number is returned to in the terminal, and only to read", [back.includes(number), back.includes("--sandbox read-only")], [true, true]);
  await w.line("exit 0");
  await w.until(rests(1));
  await w.menu("way");
  await appears(".panel [data-is=from]");
  check("and back here its line does not speak of a closing, for nothing was closed", (await words("[data-is=from]")).startsWith("↺ Разговор отпреди, запазен на "));

  console.log("Who approves, seen from everywhere");
  await add("codex-work", "conversation");
  await w.click("article [data-do=start]");
  await ready();
  const ALL = "[data-is=all-allowed]";
  check("the person approves, and nothing is said on a tab", [await words("[data-do=who]"), await has(ALL)], ["Разрешава: ти ▾", false]);
  await press("[data-do=who]");
  await w.click("[data-row][data-who=all]");
  await press("[data-do=all-yes]");
  await appears(`.panel ${ALL}`);
  await ready();
  const restarted = sent("codex-work").filter((m) => /^thread\/(start|resume)$/.test(m.method)).at(-1).params;
  check("Codex was started again with it", [restarted.approvalsReviewer, restarted.approvalPolicy, restarted.sandbox], ["user", "never", "danger-full-access"]);
  await appears(`${LIST} ${ALL}`);
  check("the tab of the session and that of the project say it", [await words(`${LIST} ${ALL}`), await words(`${tab(1)} ${ALL}`)], ["без питане", "без питане"]);
  await w.picture("19-all");
  await go(2);
  check("also with another project in front", [await has(`${tab(1)} ${ALL}`), await has(`${tab(2)} ${ALL}`)], [true, false]);
  await w.click("#tab-overview");
  await appears("[data-part=all-allowed]");
  check("and „Общ преглед“, by its name", [(await words("[data-part=all-allowed]")).startsWith("Всичко е позволено: Codex не пита."), (await words("[data-part=all-allowed] button")).startsWith("Проект 1 · ")], [true, true]);
  await w.picture("20-all-overview");
  await w.click("[data-part=all-allowed] button");
  await w.click(`.panel ${ALL} [data-do=who-person]`);
  await goes(ALL);
  await ready();
  check("back with one press, everywhere", [await words("[data-do=who]"), await has(ALL)], ["Разрешава: ти ▾", false]);
  await w.menu("close");
  await w.until(`!document.querySelector("[data-do=end]")`);

  console.log("Removing a project with a request that waits");
  play("codex-personal", "");
  await go(2);
  await press("[data-do=account-again]");
  // It began when Codex could not say with whom.
  await appears("[data-account=not-enough]");
  await press("[data-do=account-yes]");
  await ready();
  await say("ask-command");
  await appears(`${tab(2)} [data-waits="1"]`);
  await w.click("#tab-overview");
  await w.ofProject(2, "remove");
  await w.click("li[data-project='2'] [data-do=remove]");
  await appears(question);
  check("it asks and names it", await words(`${question} [data-what=talks]`), "Сесия 1 в „Проект 2“: 1 искане чака теб");
  const asked = servers();
  await w.click(`${question} [data-do=close-all]`);
  await goes("li[data-project='2']");
  await goes(question);
  check("the server ended with it", [asked.length, await left(asked)], [2, []]);

  console.log("From Пусни to a line that takes text");
  await go(1);
  const times = [];
  for (let i = 0; i < 3; i++) {
    await add("codex-work", "conversation");
    await w.js(`document.querySelector("article [data-do=start]").addEventListener("click",()=>{const at=performance.now();window.took=null;
      const look=()=>${READY}?window.took=performance.now()-at:requestAnimationFrame(look);look()},{once:true,capture:true})`);
    await w.click("article [data-do=start]");
    await w.until("window.took");
    times.push(await w.js("window.took"));
    await w.menu("close");
    await w.until(`!document.querySelector("[data-do=end]")`);
  }
  console.log(`     ${middleOf(times)}`);
  await w.close();
  check("a choice that was dropped does not come back", choice(1), [null, null]);
});
