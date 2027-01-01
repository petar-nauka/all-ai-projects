// A project opens as it was left: `npm run trial:kept`. Two projects with sessions of Claude Code
// in a terminal, conversations with Codex and plain terminals; a closing, a start, and what
// stands in each before a press; a closed tab, "Махни", a removed project, a sudden end, the
// choice switched off, and data of an older form. The agent programs are stand-ins; the plain
// terminals are real Windows PowerShell, with a history of the trial. The pictures are made up,
// and neither a paste nor a drop here touches the clipboard or the mouse of Windows.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { BEFORE_12, check, family, left, named, open, place, plains, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const DOT = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
/** The words by which each text is known, wherever it lies. */
const [ONE, TWO, SHUT, GONE, BIRD] = ["глухарче-17", "папратка-23", "минзухар-31", "кокиче-47", "Щъркелът ѝ каза: „Ю“ № 5"];
/** What only PowerShell writes: the line that is typed does not hold it. */
const [PLAIN, NEXT] = ["лопен-61", "равнец-73"];
const powershell = (word) => `'${word.slice(0, 3)}' + '${word.slice(3)}'`;
const UNSENT = "още не е пратено";
const question = "dialog[aria-labelledby=closing]";
const front = `document.querySelector(".sessions-row [role=tab][aria-selected=true] .name")?.innerText`;
const EARLIER = "article .earlier .earlier";
const q = JSON.stringify;
/** The listeners of the page for a file that Windows drops, as Tauri has written them down. */
const HEARS = `(()=>{const all=window.__internal_unstable_listeners_object_id__?.["tauri://drag-drop"]??{};return Object.getOwnPropertyNames(all).map(n=>all[n].handlerId)})()`;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  const note = join(folders, "Проект 1", "бележка.md");
  writeFileSync(note, "Първи ред\n");
  const home = (account) => join(data, "profiles", account);
  for (const account of ["codex-work", "codex-personal"]) {
    mkdirSync(home(account), { recursive: true });
    const who = { type: "chatgpt", email: `${account}@example.com`, planType: "plus", workspaceName: "Проба" };
    writeFileSync(join(home(account), "account.json"), JSON.stringify({ account: who, requiresOpenaiAuth: true }));
    writeFileSync(join(home(account), "stand-in.txt"), "record started ");
  }
  prepare(data, folders, programs);
  // This one understands a paste: see paste.rs of the test client.
  writeFileSync(join(home("claude-work"), "received.txt"), "");

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w;
  /** Every program that the window has started, by name. */
  const run = () => family(w.pid).filter((p) => /^(claude|codex|desk-codex-stand-in|powershell)\.exe$/i.test(p.name));
  const names = () => run().map((p) => p.name).sort();
  /** What Codex was asked, and how often a client was asked who is logged in. */
  const asked = () =>
    ["codex-work/record.jsonl", "codex-personal/record.jsonl", "claude-work/asked.txt", "claude-personal/asked.txt"].map((f) => {
      const file = join(data, "profiles", f);
      return existsSync(file) ? readFileSync(file).length : 0;
    });
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const go = (n) => w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  const shows = (word) => w.until(`${screen}.some(r=>r.includes(${q(word)}))`);
  const lists = (word) => w.until(`document.querySelector(".panel .list")?.innerText.includes(${q(word)})`);
  const plain = (n, project = 1) => `[data-place="terminal-${project}-${n}"] [role=tab]`;
  const claude = async (account, word) => {
    const id = await w.make(account);
    await press("article [data-do=start]");
    await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
    await w.line(`echo ${word}`);
    await shows(`<${word}>`);
    return id;
  };
  /** „Продължи“ in a terminal. The text from before may hold the same words as the new one. */
  const goesOn = async (id) => {
    await press("article [data-do=start]");
    await w.until(`${standing(id)}.startsWith("пусната") && !document.querySelector("article .earlier")`);
    await w.until(`${screen}.some(r=>r.includes("--resume"))`);
    await w.until(`document.activeElement?.closest("article .terminal")`);
  };
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
  };
  const ready = () => w.until(`document.querySelector(".panel[data-ready=true]")`);
  const codex = async (account) => {
    const id = await w.make(account, "conversation");
    await press("article [data-do=start]");
    await ready();
    await say("parts");
    await lists(BIRD);
    await ready();
    return id;
  };
  const terminal = async (word) => {
    await w.click("[data-new=terminal]");
    await w.until(`/PS .*>$/.test(${screen}.join(""))`);
    if (await has("[data-do=noted]")) await w.click("[data-do=noted]");
    await w.line(powershell(word));
    await shows(word);
  };
  const change = async (id, item, answer) => {
    await w.choose(id);
    await w.menu(item);
    if (answer) await press(`.ask [data-do=${answer}]`);
  };
  /** The cross of the window, and the answer that ends all. */
  const finish = async () => {
    const all = run();
    w.cross();
    await appears(question);
    void w.click(`${question} [data-do=close-all]`).catch(() => {});
    await w.gone();
    return left(all);
  };
  /** All files under a folder, as paths from it. */
  const under = (folder) =>
    existsSync(folder) ? readdirSync(folder, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => relative(folder, join(e.parentPath, e.name)).replaceAll("\\", "/")).sort() : [];
  const kept = (what) => under(join(data, "kept", what)).filter((f) => !f.endsWith(".kept-new"));
  /** Where a word lies on the disk, outside the folders of the accounts, which are the programs' own. */
  const holds = (word) => {
    const forms = [Buffer.from(word), Buffer.from(word, "utf16le"), Buffer.from(q(word).slice(1, -1))];
    const found = [data, folders].flatMap((all) =>
      under(all).filter((f) => {
        if (f.startsWith("profiles/")) return false;
        try {
          const bytes = readFileSync(join(all, f));
          return forms.some((b) => bytes.includes(b));
        } catch {
          return false; // WebView2 has it open; it is looked at again when the window is closed
        }
      }),
    );
    return found;
  };
  /** A text is removed after the answers to what was asked before it: at most ten seconds. */
  const emptied = async (word) => {
    for (let i = 0; i < 40 && holds(word).some((f) => f.startsWith("kept/")); i++) await sleep(250);
  };
  const before = under(folders);
  const nothingRuns = async (what, then) => {
    await sleep(1500);
    check(what, [names(), asked()], [[], then]);
  };
  const markOf = (id) => w.js(`document.querySelector('[data-at="session-${id}"] [data-mark]')?.innerText.trim().split("\\n").at(-1)`);
  /** The word of the state over the session, and where the overview has its row. */
  const above = () => words("article .line .mark > span:last-of-type");

  console.log("An evening of work");
  w = await start();
  await go(1);
  const one = await claude("claude-work", ONE);
  const talk = await codex("codex-work");
  await w.click(".panel .write textarea");
  await w.type(UNSENT);
  const shut = await claude("claude-personal", SHUT);
  const gone = await claude("claude-work", GONE);
  await terminal(PLAIN);
  await terminal("здравец-83");
  const rename = async (name) => {
    await w.menu("rename", "terminal-1-1");
    await appears("input[name=session-name]");
    await w.key("KeyA", "a", 65, 2);
    await w.type(name);
    await w.key("Enter", "Enter", 13);
    await w.until(`${q(q([name, "Терминал 2"]))}===JSON.stringify(${plains})`);
  };
  await rename("Превод");

  console.log("Pictures for a session");
  await w.choose(gone);
  const paste = () =>
    w.js(`(()=>{const d=new DataTransfer();d.items.add(new File([Uint8Array.from(atob("${DOT}"),c=>c.charCodeAt(0))],"image.png",{type:"image/png"}));
      document.querySelector(".terminal textarea").dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}))})()`);
  /** Gives the page what Tauri gives it when Windows drops a file over the middle of the terminal.
   * The page may not say it in the name of Tauri, so it is given to the listener itself. */
  const drop = (file) =>
    w.js(`(()=>{const b=document.querySelector("article .terminal").getBoundingClientRect(),s=devicePixelRatio;
      window.__TAURI_INTERNALS__.runCallback(${HEARS}[0],{event:"tauri://drag-drop",id:0,
        payload:{paths:[${q(file)}],position:{x:(b.x+b.width/2)*s,y:(b.y+b.height/2)*s}}})})()`);
  /** The program writes down what it got a moment after the panel has said that it gave it. */
  const received = async (path) => {
    const has = () => readFileSync(join(home("claude-work"), "received.txt"), "utf8").includes(path);
    for (let i = 0; i < 50 && !has(); i++) await sleep(100);
    return has();
  };
  const pictures = () => under(join(data, "pictures"));
  await paste();
  await appears("article .notice");
  check("a pasted picture is a file of its project in the data folder", [pictures().length, pictures()[0]?.startsWith("project-1/")], [1, true]);
  check("and its path is what the program got", await received(join(data, "pictures", "project-1")));
  await w.click("article .notice [data-do=hush]");
  const mine = join(place, "моя снимка.png");
  writeFileSync(mine, Buffer.from(DOT, "base64"));
  check("one listener hears a dropped file, that of the panel", await w.js(`${HEARS}.length`), 1);
  await drop(mine);
  await appears("article .notice");
  check("a dropped one stays where it is, and its path goes in", [await received(mine), pictures().length], [true, 1]);
  await w.click("article .notice [data-do=hush]");
  await w.click(plain(2));
  await w.until(`${front}==="Терминал 2"`);
  await paste();
  await appears("article .notice");
  check("a plain terminal takes none", [(await words("article .notice")).includes("само текст"), pictures().length], [true, 1]);

  console.log("The other project, with its tasks in front, and the closing");
  await change(shut, "close", "yes");
  await goes(`[data-at="session-${shut}"]`);
  check("a closed tab keeps its text", holds(`<${SHUT}>`).length, 1);
  await w.choose(one);
  await go(2);
  const two = await claude("claude-personal", TWO);
  const other = await codex("codex-personal");
  await terminal(NEXT);
  await press("[data-do=tasks]").catch(() => {});
  w.cross();
  await appears(question);
  check("the question at closing is as it was", await w.js(`[...document.querySelectorAll("${question} .actions button")].map(b=>b.innerText)`), ["Остани", "Скрий в ъгъла", "Спри ги и затвори"]);
  await w.click("[data-do=stay]");
  await go(1);
  // The last thing before the closing, so that nothing after it writes the name too.
  await rename("Преводи");
  check("everything has ended", await finish(), []);
  for (const [what, word] of [["a terminal", `<${ONE}>`], ["the closed one", `<${SHUT}>`], ["the other project", `<${TWO}>`], ["a plain terminal", PLAIN], ["what is not sent", UNSENT]]) {
    const at = holds(word);
    check(`the text of ${what} lies in one file, under "kept"`, [at.length, at.every((f) => f.startsWith("kept/"))], [1, true]);
  }
  check("the conversations too, one file for each", holds(BIRD).map((f) => f.split("/").slice(0, 3).join("/")), ["kept/conversations/project-1", "kept/conversations/project-2"]);
  check("nothing is in the folders of the projects but what was", under(folders), before);

  console.log("The next morning, before a press");
  let then = asked();
  w = await start();
  await appears(EARLIER);
  await shows(`<${ONE}>`);
  check("the same project is in front, with the same tab", [await w.js(text("[role=tab][aria-selected=true]")), await w.js(front)], ["Проект 1", "Сесия 1"]);
  check("its tabs are there in their order, the plain ones with their names", [await w.js(named), await w.js(plains)], [["Сесия 1", "Сесия 2", "Сесия 4"], ["Преводи", "Терминал 2"]]);
  check("the text is marked as from before, with its hour", /^↺ Текст отпреди затварянето, запазен на .*\d\d:\d\d.* Сега тук нищо не работи\.$/.test(await words(EARLIER)));
  check("beside it stand the two buttons", [await words("article [data-do=start]"), await words("article [data-do=fresh-ask]")], ["Продължи", "Нов разговор"]);
  check("it does not run", (await w.js(standing(one))).split(" · ")[0], "не е пусната");
  const rested = await markOf(one);
  check("the word of its state is the same in the tab and over the text", await above(), rested);
  console.log(`     the word: ${rested}`);
  await w.picture("1-terminal-before");
  await w.choose(talk);
  await lists(BIRD);
  check("the conversation is there too, marked by its panel", [(await words("[data-is=from]")).startsWith("↺ Разговор отпреди затварянето,"), await words("[data-do=go-on]"), await words("[data-do=fresh-now]")], [true, "Продължи", "Нов разговор"]);
  const finished = await markOf(talk);
  check("the word of its state is the same too", await above(), finished);
  console.log(`     the word: ${finished}`);
  await w.picture("2-codex-before");
  await w.picture("2-codex-before-dark", true);
  await w.click(plain(1));
  await shows(PLAIN);
  check("the plain terminal shows its text and does not run", [await words("article [data-do=start]"), (await words("article .about")).endsWith("не е пуснат")], ["Пусни", true]);
  await w.picture("3-plain-before");
  await go(2);
  await shows(NEXT);
  check("the other project: its plain terminal in front", [await w.js(front), await w.js(named)], ["Терминал 1", ["Сесия 1", "Сесия 2"]]);
  await w.choose(two);
  await shows(`<${TWO}>`);
  await go();
  const rows = await w.js(`[...document.querySelectorAll("#front [data-row]")].map(r=>[r.dataset.row,r.querySelector(".state").innerText.trim()])`);
  // A turn is in the list until the user has seen its end, and that asks for the keyboard of Windows.
  check("the overview says no more than the tabs: the same word, or no row", rows.filter(([row, says]) => ![`s${talk}`, `s${other}`].includes(row) || says !== finished), []);
  check("no session is counted as working or waiting", [await has("li[data-project] [data-works]"), await has("li[data-project] [data-waits]"), await has("li[data-project] .live")], [false, false, false]);
  await nothingRuns("with all that seen nothing was started and nobody was asked anything", then);

  console.log("Продължи");
  await go(1);
  await w.choose(one);
  await goesOn(one);
  check("the terminal goes on in the same conversation, and the old text made room", [(await w.js(standing(one))).split(" · ")[0], await has("article .earlier"), (await w.js(screen)).some((r) => r.includes(ONE))], ["пусната", false, false]);
  await w.picture("4-terminal-after");
  await w.choose(talk);
  await press("[data-do=go-on]");
  await ready();
  check("the conversation goes on, with what was said", (await words(".panel .list")).includes(BIRD));
  check("and with the line that was not sent", await w.js(`document.querySelector(".panel .write textarea").value`), UNSENT);
  await w.picture("5-codex-after");
  await w.click(plain(1));
  await press("article [data-do=start]");
  // The old text ends with the sign of PowerShell too: what is waited for is the new one, and the keyboard in it.
  await w.until(`document.querySelector("article .about").innerText.trim().endsWith("· пуснат")&&document.activeElement?.matches(".terminal textarea")`);
  await w.until(`/PS [^>]*>$/.test(${screen}.join(""))`);
  await w.line(powershell("невен-79"));
  await shows("невен-79");
  check("a new PowerShell under the old text", [(await words("article .about")).endsWith("· пуснат"), names()], [true, ["claude.exe", "codex.exe", "desk-codex-stand-in.exe", "powershell.exe"]]);
  await w.picture("6-plain-after");

  console.log("A closed tab, and Махни");
  await w.click("[data-do=closed]");
  await press("[data-do=reopen], .box [data-do=open]");
  await appears(`[data-at="session-${shut}"]`);
  await shows(`<${SHUT}>`);
  check("Отвори brings it back with its text, and starts nothing", [await words("article [data-do=start]"), (await w.js(standing(shut))).split(" · ")[0]], ["Продължи", "не е пусната"]);
  check("the one that will go has a text and a picture", [holds(`<${GONE}>`).length, pictures().length], [1, 1]);
  await change(gone, "ask");
  const says = await words(".ask");
  check("the question says that the text goes", /текст/.test(says));
  console.log(`     it says: ${says}`);
  await press(".ask [data-do=remove]");
  await goes(`[data-at="session-${gone}"]`);
  await w.until(`!document.querySelector(".ask")`);
  await sleep(500);
  check("Махни removes its text and its picture, and no other", [holds(`<${GONE}>`), pictures(), holds(`<${SHUT}>`).length], [[], [], 1]);
  check("the dropped file is where it was", existsSync(mine));
  await w.click(plain(2));
  await w.menu("close");
  await goes(plain(2));
  await emptied("здравец-83");
  check("a closed plain terminal takes its text with it", holds("здравец-83").filter((f) => f.startsWith("kept/")), []);

  console.log("Нов разговор");
  await w.choose(shut);
  await press("article [data-do=fresh-ask]");
  await press(".ask [data-do=yes], .ask [data-do=fresh]");
  await w.until(`!document.querySelector("article .earlier")`);
  await emptied(`<${SHUT}>`);
  await sleep(300);
  check("it takes the place of the old text, and starts nothing", [holds(`<${SHUT}>`), await words("article [data-do=start]")], [[], "Пусни"]);

  console.log("A removed project");
  await go(2);
  await w.choose(other);
  await press("[data-do=go-on]");
  await ready();
  await change(other, "ask");
  check("the question before a conversation is removed names what is not sent", (await words(".ask")).includes("Неизпратеното в полето"));
  await press(".ask [data-do=no]");
  await go();
  await w.click("li[data-project='2'] [data-do=ask]");
  check("the one before its project is removed names it too", await words("li[data-project='2'] [data-what=unsent]"), "Неизпратеното в полетата на разговорите, ако има такова, също се изтрива.");
  check("the question says that the texts go", await words("li[data-project='2'] [data-what=texts]"), "Запазеното от сесиите му, текстове и поставени картини, също се изтрива.");
  await w.picture("7-remove-project");
  await w.click("li[data-project='2'] [data-do=remove]");
  await goes("li[data-project='2']");
  await w.until(`!document.querySelector("[role=alert]")`);
  for (let i = 0; i < 50 && [...kept("terminals"), ...kept("conversations")].some((f) => f.startsWith("project-2/")); i++) await sleep(100);
  check("the texts of its sessions are gone, and those of the other are not", [[...kept("terminals"), ...kept("conversations")].filter((f) => f.startsWith("project-2/")), existsSync(join(data, "kept/terminals/project-2")), kept("conversations").some((f) => f.startsWith("project-1/"))], [[], false, true]);
  check("its folder is as it was", under(folders), before);

  console.log("A sudden end");
  await go(1);
  await w.choose(one);
  await w.line("echo чубрица-97");
  await shows("<чубрица-97>");
  await w.choose(talk);
  await w.click(".panel .write textarea");
  await w.key("KeyA", "a", 65, 2);
  await w.key("Delete", "Delete", 46);
  await say("long");
  await appears(`[data-session="${talk}"] [data-mark][data-class=works]`);
  await lists("5. Дъжд");
  // The panel of the terminal writes every 20 seconds.
  for (let i = 0; i < 300 && !holds("<чубрица-97>").length; i++) await sleep(100);
  const all = run();
  w.stop();
  await w.gone();
  await left(all);
  then = asked();
  w = await start();
  await lists("long");
  check("the conversation that worked: what was kept last, with its hour, and nothing works", [/запазен на .*\d\d:\d\d/.test(await words("[data-is=from]")), await has(`[data-session="${talk}"] [data-mark][data-class=works]`)], [true, false]);
  console.log(`     its state: ${await markOf(talk)}`);
  await w.picture("8-codex-cut");
  await w.choose(one);
  await shows("<чубрица-97>");
  check("the terminal too, with its hour", /запазен на .*\d\d:\d\d/.test(await words(EARLIER)));
  console.log(`     its state: ${await markOf(one)}`);
  await nothingRuns("and nothing was started", then);

  console.log("Пази текста на сесиите след затваряне");
  await goesOn(one);
  await w.line("echo мащерка-03");
  await shows("<мащерка-03>");
  await w.choose(talk);
  await press("[data-do=go-on]");
  await ready();
  const box = "#look-choice input[name=keep-texts]";
  await w.click("[data-do=look]");
  await appears("#look-choice:popover-open");
  check("it is on", await w.js(`document.querySelector("${box}").checked`));
  await w.picture("9-choice");
  await w.click(box);
  await appears("#look-choice .ask");
  check("it asks first, and says which conversation stops", [await w.js(`document.querySelector("${box}").checked`), (await words("#look-choice [data-what=ends]")).startsWith("Пуснатите разговори с Codex (1) спират")], [true, true]);
  check("and that what is not sent goes, also of those that rest", (await words("#look-choice .ask")).includes("заедно с неизпратеното в полетата на разговорите"));
  await w.picture("10-choice-asks");
  await press("[data-do=texts-stay]");
  check("a no changes nothing", [kept("terminals").length > 0, kept("conversations").length > 0, names().includes("codex.exe")], [true, true, true]);
  await w.click(box);
  await press("[data-do=texts-off]");
  await w.until(`document.querySelector("${box}").checked===false`);
  check("a yes removes every text", [kept("terminals"), kept("conversations")], [[], []]);
  await w.key("Escape", "Escape", 27);
  check("the terminal goes on, the conversation waits for Продължи", [(await w.js(standing(one))).split(" · ")[0], names().filter((n) => n !== "powershell.exe")], ["пусната", ["claude.exe"]]);
  check("and what it said is not shown any more", (await words(".panel")).includes(BIRD), false);
  await press("[data-do=go-on]");
  await ready();
  await lists(BIRD);
  check("Codex gives the conversation back", true);
  check("and the line above it has its buttons again", await w.js(`["details","end"].map(d=>!!document.querySelector("article .line [data-do="+d+"]"))`), [true, true]);
  check("it closes as before", await finish(), []);
  check("nothing more was kept, anywhere", [kept("terminals"), kept("conversations"), holds("<мащерка-03>")], [[], [], []]);
  w = await start();
  await go(1);
  await w.choose(one);
  await appears("article [data-do=start]");
  await sleep(500);
  check("the session comes back without its text", [await words("article [data-do=start]"), await has(EARLIER)], ["Продължи", false]);
  await w.picture("11-no-text");
  await w.click("[data-do=look]");
  check("it stays off", await w.js(`document.querySelector("${box}").checked`), false);
  await w.click(box);
  await w.until(`document.querySelector("${box}").checked && !document.querySelector("${box}").disabled`);
  await w.key("Escape", "Escape", 27);
  await goesOn(one);
  await w.line("echo синчец-53");
  await shows("<синчец-53>");
  await finish();
  check("switched on, it keeps again", holds("<синчец-53>").length, 1);

  console.log("Data of an older form");
  const file = join(data, "project-desk.sqlite");
  const db = new DatabaseSync(file);
  const { user_version: form } = db.prepare("PRAGMA user_version").get();
  db.exec(`PRAGMA wal_checkpoint(TRUNCATE); ${BEFORE_12} DROP TABLE left_as; DROP TABLE keeping; PRAGMA user_version = 10`);
  db.close();
  const copies = () => under(join(data, "database-copies"));
  const had = copies();
  w = await start();
  await shows("<синчец-53>");
  check("it opens, with the sessions and the choice on", [await w.js(named), await w.js(plains), (await w.click("[data-do=look]"), await w.js(`document.querySelector("${box}").checked`))], [["Сесия 1", "Сесия 2", "Сесия 3"], [], true]);
  await w.key("Escape", "Escape", 27);
  await w.close();
  const again = new DatabaseSync(file, { readOnly: true });
  check("the form is the new one", again.prepare("PRAGMA user_version").get().user_version, form);
  again.close();
  check("and a copy of the old was made first", copies().filter((c) => !had.includes(c)).map((c) => c.startsWith("form-10-")), [true]);

  check("in all this nothing was written into a project", [under(folders), readFileSync(note, "utf8")], [before, "Първи ред\n"]);
});
