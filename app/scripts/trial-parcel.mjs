// A project in one file, in the window: `npm run trial:parcel`. Two made-up computers, each with a
// data folder and projects of its own, and a folder that plays the disk between them. The library,
// the files, Git, the database and the sudden ends are real; Claude Code and Codex are stand-ins,
// and what the dialogs of Windows and the clipboard would do is played by files in the data folder.
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { join, relative } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { built, check, family, left, named, open, place, plains, prepare, screen, sleep, standing, text, trial } from "./window.mjs";
import { NAME } from "../../words/both.ts";

const q = JSON.stringify;
const [FIRST, SECOND] = ["ПЪРВИ", "ВТОРИ"];
const [SHOP, GARDEN, HERE] = ["Магазин", "Градина", "Друг проект"];
const PLAN = "бележки/план.md";
const MANY = 1500;
const many = (n) => `данни/${String(n).padStart(4, "0")}.txt`;
/** By these words each text is known, wherever it lies. */
const [IN_TERMINAL, IN_PLAIN, TO_CODEX, TO_CLAUDE, DRAFT, LATER] = ["глухарче-17", "лопен-61", "папратка-23", "кимион-41", "мащерка-03", "мента-59"];
/** The address of who is logged in on the first computer. It goes nowhere. */
const EMAIL = "only-here@example.com";
const FOR_ALL = "example-common-key-not-real";
/** The account that the second computer does not have. */
const LAB = "Лаборатория";
const START = "article [data-do=start]";
const question = "dialog[aria-labelledby=closing]";
const row = (path) => `[data-path="${path}"]`;
const record = `document.querySelector("footer [data-record]")?.dataset.record`;
const docInFront = `document.querySelector(".tab[data-doc].front")?.dataset.doc`;
const front = `document.querySelector(".sessions-row [role=tab][aria-selected=true]")?.closest("[data-session]")?.dataset.session`;

let w;
const work = async () => {
  const programs = join(place, "програми");
  const stick = (...rest) => join(place, "флашка", ...rest);
  mkdirSync(stick());
  const computer = (name) => ({ name, data: join(place, name, "данни"), projects: join(place, name, "Проекти") });
  const [one, two] = [computer(FIRST), computer(SECOND)];
  const file = (of, path = "", project = SHOP) => join(of.projects, project, path);
  const read = (of, path) => (existsSync(file(of, path)) ? readFileSync(file(of, path), "utf8") : null);
  const write = (of, path, what) => writeFileSync(file(of, path), what);
  const home = (of, account) => join(of.data, "profiles", account);
  const under = (folder, again = 5) => {
    try {
      return existsSync(folder) ? readdirSync(folder, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => relative(folder, join(e.parentPath, e.name)).replaceAll("\\", "/")).sort() : [];
    } catch (e) {
      // WebView2 removes folders of its own while they are read.
      if (e.code !== "ENOENT" || !again) throw e;
      return under(folder, again - 1);
    }
  };

  // What stands on the two computers before the work.
  for (const folder of ["бележки", "код", "данни", "снимки"]) mkdirSync(file(one, folder), { recursive: true });
  mkdirSync(file(one, "", GARDEN));
  for (const name of [HERE, "Още един"]) mkdirSync(file(two, "", name), { recursive: true });
  write(one, PLAN, "# План\n\nПървият.\n");
  write(one, "код/цени.js", "export const VAT = 0.2;\n");
  write(one, "код/търсене.js", "export const LIMIT = 20;\n");
  write(one, ".env", "KEY=made-up\n");
  for (let n = 0; n < MANY; n++) write(one, many(n), `ред ${n}\n`);
  // What does not get smaller: then the saving is long enough to be looked at.
  writeFileSync(file(one, "снимки/голяма.bin"), randomBytes(90 * 1024 * 1024));
  const git = (...given) => execFileSync("git", ["-c", "user.name=Проба", "-c", "user.email=trial@example.com", ...given], { cwd: file(one), stdio: "ignore", env: { ...process.env, GIT_CONFIG_GLOBAL: "NUL", GIT_CONFIG_NOSYSTEM: "1" } });
  git("init", "-q");
  git("add", "бележки", "код");
  git("commit", "-q", "-m", "начало");

  mkdirSync(home(one, "codex-personal"), { recursive: true });
  writeFileSync(join(home(one, "codex-personal"), "account.json"), q({ account: { type: "chatgpt", email: EMAIL, planType: "plus", workspaceName: "Проба" }, requiresOpenaiAuth: true }));
  for (const of of [one, two]) {
    prepare(of.data, of.projects, programs);
    for (const account of ["claude-work", "claude-personal"]) writeFileSync(join(home(of, account), "stand-in.txt"), "started commands remembers");
    for (const account of ["codex-work", "codex-personal"]) writeFileSync(join(home(of, account), "stand-in.txt"), "record started holds");
  }
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(programs, "desk-claude-plays.exe"));
  /** The database lets nobody else in while the window is open. */
  const base = (of, what) => {
    const db = new DatabaseSync(join(of.data, "project-desk.sqlite"));
    try {
      return what(db);
    } finally {
      db.close();
    }
  };
  base(one, (db) => db.exec(`UPDATE profiles SET name = '${LAB}' WHERE id = 'codex-personal'`));
  /** The numbers of its conversations in the database, by the name of the session. */
  const talks = (of, project) => base(of, (db) => Object.fromEntries(db.prepare("SELECT name, conversation FROM sessions WHERE project_id = ?").all(project).map((s) => [s.name, s.conversation])));
  /** The numbers of the conversations that Codex was asked to open on this computer. Its stand-in is
   * asked for a new one as for a return, with a number that was made a moment before. */
  const asked = (of, account) => {
    const all = join(home(of, account), "record.jsonl");
    if (!existsSync(all)) return [];
    return readFileSync(all, "utf8").split("\n").filter((l) => l.startsWith("client {") && l.endsWith("}")).map((l) => JSON.parse(l.slice(7))).filter((m) => m.method === "thread/start" || m.method === "thread/resume").map((m) => m.params.threadId ?? "new");
  };
  /** With what Claude Code was started. The stand-in writes it a moment after it is there. */
  const started = async (of, account) => {
    const file = join(home(of, account), "started.json");
    const whole = () => existsSync(file) && readFileSync(file, "utf8").endsWith("}");
    for (let i = 0; i < 200 && !whole(); i++) await sleep(50);
    return JSON.parse(readFileSync(file, "utf8")).arguments;
  };

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  let on;
  const turnOn = async (of) => {
    on = of;
    w = await open(of.data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, COMPUTERNAME: of.name });
    await w.size(1400, 900);
  };
  const run = () => family(w.pid).filter((p) => /^(codex|claude|powershell|desk-(codex|claude)-.*)\.exe$/i.test(p.name));
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const texts = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const act = (what) => press(`dialog [data-do=${q(what)}]`);
  /** For what takes as long as the disk and the other programs of the computer let it. */
  const long = async (expression) => {
    for (let i = 0; i < 2400 && !(await w.js(`!!(${expression})`)); i++) await sleep(50);
    await w.until(expression);
  };
  const at = (step) => long(`document.querySelector("dialog")?.dataset.step===${q(step)}`);
  const closed = () => goes("dialog,[data-folded]");
  const problem = async () => {
    await appears("dialog [data-problem]");
    return words("dialog [data-problem]");
  };
  /** What the next dialogs of Windows answer: a path in the trial, or null for one that is closed. */
  const answer = (...paths) => writeFileSync(join(on.data, "dialogs.txt"), paths.map((p) => `${p ?? ""}\n`).join(""));
  const tick = async (selector, to) => {
    await appears(selector);
    if ((await w.js(`document.querySelector(${q(selector)}).checked`)) !== to) await w.click(selector);
  };
  const go = async (n) => {
    if (n && !(await has(`[data-tab="${n}"]`))) {
      await w.click("#tab-overview");
      await w.click(`li[data-project="${n}"] .open`);
    } else await w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  };
  const shows = (word) => w.until(`${screen}.some(r=>r.includes(${q(word)}))`);
  const lists = (word) => w.until(`document.querySelector(".panel .list")?.innerText.includes(${q(word)})`);
  const ready = () => appears(".panel[data-ready=true]");
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
    await lists(line);
    await ready();
  };
  /** The button that starts the program of a conversation, and its question about the folder. */
  const begin = async (selector) => {
    await press(selector);
    await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
    if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
    await ready();
  };
  const tellTerminal = async (line) => {
    await w.click(".terminal .xterm-screen");
    await w.line(line);
  };
  const plain = async (word) => {
    await w.click("[data-new=terminal]");
    await w.until(`/PS .*>$/.test(${screen}.join(""))`);
    if (await has("[data-do=noted]")) await w.click("[data-do=noted]");
    await w.line(`'${word.slice(0, 3)}' + '${word.slice(3)}'`);
    await shows(word);
  };
  const openFile = async (path) => {
    const folder = path.split("/")[0];
    await appears(row(folder));
    if (!(await has(row(path)))) await w.click(row(folder));
    await appears(row(path));
    await w.click(row(path));
    await w.until(`${docInFront}===${q(path)} && ${record} && ${record}!=="waiting"`);
  };
  const add = async (what) => {
    await w.js(`document.querySelector(".cm-content").focus()`);
    await w.key("End", "End", 35, 2);
    await w.type(what);
    await w.until(`${record}==="unsaved"`);
  };
  const inEditor = () => w.js(`document.querySelector(".cm-content")?.innerText`);
  /** The cross of the window, and the answer that ends all when there is a question. */
  const turnOff = async () => {
    const all = run();
    w.cross();
    await w.until(`document.querySelector(${q(question)})`).catch(() => {});
    void w.click(`${question} [data-do=close-all]`).catch(() => {});
    await w.gone();
    return left(all);
  };
  const crash = async () => {
    const all = family(w.pid);
    process.kill(w.pid);
    await w.gone();
    return left(all, 60_000);
  };
  /** The buttons of the window that something else lies over, by the middle of each. */
  const covered = () =>
    w.js(`[...document.querySelectorAll("button")].filter(b=>b.checkVisibility({opacityProperty:true,visibilityProperty:true})).filter(b=>{
      const r=b.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
      if(!r.width||x<0||y<0||x>=innerWidth||y>=innerHeight)return false;
      const over=document.elementFromPoint(x,y);
      return !!over?.closest("[data-folded]")&&!over.closest("[data-folded]").contains(b);
    }).map(b=>b.innerText||b.ariaLabel||b.dataset.do)`);
  /** „Запази проекта…“ of the project with this number, from its row in the list. */
  const saves = async (n) => {
    await go();
    await w.ofProject(n, "save");
    await at("choose");
  };
  const save = async (n) => {
    await saves(n);
    const before = readdirSync(stick());
    answer(stick());
    await act("act");
    await at("done");
    await act("close");
    await closed();
    return readdirSync(stick()).find((f) => !before.includes(f));
  };
  /** „Вземи проект…“ with this file, until it is read whole. */
  const takes = async (name, only = false) => {
    await go();
    await press("#bring");
    await at("file");
    answer(stick(name));
    await act(only ? "check" : "choose");
    await at("checked");
  };
  /** A text that is not saved is asked about first, and stays as a draft. */
  const differences = async () => {
    await act("differences");
    await long(`document.querySelector(${q(question)})||document.querySelector("dialog")?.dataset.step==="choices"`);
    if (await has(question)) await press(`${question} [data-do=close-all]`);
    await at("choices");
  };
  const rows = async (group) => (await w.js(`[...document.querySelectorAll('[data-group="${group}"] [data-line]')].map(e=>e.dataset.line+" "+e.dataset.take)`)).sort();
  /** Without the many files that are there only to take time. */
  const few = (all) => all.filter((r) => !r.startsWith("данни/"));
  const line = (name, what = "") => `[data-line=${q(name)}] ${what}`.trim();
  const both = async (name) => {
    await w.picture(name);
    await w.picture(`${name}-dark`, true);
  };
  /** Where this lies in the folders of a computer, but in the profiles, which are the programs' own. */
  const holds = (of, word) => {
    const forms = [Buffer.from(word), Buffer.from(word, "utf16le")];
    return under(of.data).filter((f) => {
      if (f.startsWith("profiles/")) return false;
      try {
        const bytes = readFileSync(join(of.data, f));
        return forms.some((b) => bytes.includes(b));
      } catch {
        return false; // WebView2 has it open; it is looked at again when the window is closed
      }
    });
  };

  console.log("The first computer: a day of work");
  await turnOn(one);
  check("nothing was cut, so nothing is asked before the projects", await has("dialog"), false);
  // For all projects, so for this one too: and still it does not go with it.
  await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-secrets|keep",{number:null,draft:{name:"Общ ключ",address:"",note:"",value:${q(FOR_ALL)},all:true,projects:[],ask:false}}).then(()=>1)`);
  check("a key for all projects is kept here", existsSync(join(one.data, "secrets.desk")), true);
  await go(1);
  const other = await w.make("claude-personal");
  await press(START);
  await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
  await go(2);
  const terminal = await w.make("claude-work");
  await press(START);
  await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
  await w.line(`echo ${IN_TERMINAL}`);
  await shows(`<${IN_TERMINAL}>`);
  await w.line(`echo ${EMAIL}`);
  await shows(`<${EMAIL}>`);
  const codex = await w.make("codex-personal", "conversation");
  await begin(START);
  await say(TO_CODEX);
  const claude = await w.make("claude-personal", "conversation");
  await begin(START);
  await say(TO_CLAUDE);
  await plain(IN_PLAIN);
  await w.beside("table");
  await press(".tables [data-do=new]");
  await w.js(`document.querySelector("[data-field=question]").focus()`);
  await w.type("Откъде да започнем?");
  for (const id of [terminal, claude]) await w.click(`[data-seat="${id}"]`);
  await press(".tables [data-do=begin]");
  await appears("[data-top]");
  await w.beside("table");
  // This name looks like a key to the library and not to the editor: there is a draft, and it goes
  // in only with the tick.
  const LIKE_A_KEY = "secrets.yaml";
  write(one, LIKE_A_KEY, "key: made-up\n");
  await openFile(LIKE_A_KEY);
  await add("new: made-up");
  await saves(2);
  check("no draft of what looks like a key is promised without its tick", [await words("[data-note]"), await w.js(`[...document.querySelectorAll("[data-list=keys]")].map(e=>e.dataset.path+" "+e.checked)`)], [`Незаписаното в „${LIKE_A_KEY}“ влиза само ако горе сложиш отметка на файла: прилича на ключ.`, [".env false", `${LIKE_A_KEY} false`]]);
  await both("01-like-a-key");
  await act("cancel");
  await closed();
  await go(2);
  await w.until(`${docInFront}===${q(LIKE_A_KEY)}`);
  await w.js(`document.querySelector(".cm-content").focus()`);
  for (let i = 0; i < 20 && (await w.js(record)) === "unsaved"; i++) {
    await w.key("KeyZ", "z", 90, 2);
    await sleep(100);
  }
  await press(`.tab[data-doc=${q(LIKE_A_KEY)}] [data-do=close]`);
  await goes(`.tab[data-doc=${q(LIKE_A_KEY)}]`);
  unlinkSync(file(one, LIKE_A_KEY)); // `rmSync` of Node 24 leaves a path with Cyrillic where it is, and says nothing
  await goes(row(LIKE_A_KEY));
  // The text of a key becomes no draft: its line says so before he saves.
  await openFile(".env");
  await add("NEW=незаписано");
  await openFile(PLAN);
  await add(DRAFT);
  const names = await w.js(named);

  console.log("„Запази проекта“ while another project works");
  await saves(2);
  check("he is told what of his unsaved text goes in", (await words("dialog")).includes("Незаписаното в „план.md“ влиза като чернова"));
  check("and that the one of a key does not", /„\.env“[^.]*не влиза/.test(await words("[data-note]")));
  check("and what never goes in", (await words("[data-never]"))?.startsWith("Входовете ти и ключовете от „Тайни“ никога не влизат."));
  check("what looks like a key has its own tick, and it is off", await w.js(`[...document.querySelectorAll("[data-list=keys]")].map(e=>e.dataset.path+" "+e.checked)`), [".env false"]);
  await both("01-save");
  await w.size(1000, 700);
  await both("02-save-1000");
  await w.size(1400, 900);
  answer(null);
  await act("act");
  await sleep(300);
  check("a dialog that is closed changes nothing", [await w.js(`document.querySelector("dialog").dataset.step`), readdirSync(stick())], ["choose", []]);
  answer(stick());
  await act("act");
  await at("saving");
  await act("fold");
  await goes("dialog");
  await go(1);
  await w.choose(other);
  await tellTerminal("echo равнец-73");
  await shows("<равнец-73>");
  check("folded beside the tabs it goes on, and a session of another project answers meanwhile", await w.js(`document.querySelector("[data-folded]")?.dataset.step`), "saving");
  await both("03-folded");
  const wasThere = readdirSync(stick());
  w.cross();
  await appears(question);
  check("a closing names what is being saved, and what will become of it", await texts(`${question} [data-what=parcels]`), [`Запазва се „${SHOP}“. Ако затвориш, файлът не се прави.`]);
  await both("04-closing");
  await press(`${question} [data-do=stay]`);
  await goes(question);
  await long(`document.querySelector("[data-folded]")?.dataset.step==="done"`);
  check("he stays, and it is saved and checked", await words("[data-folded] [role=status]"), `Запазен и проверен е „${SHOP}“.`);
  // A conversation without an editor has its „Изпрати“ at the lower right.
  await go(2);
  await w.choose(codex);
  await ready();
  const editor = 'section[aria-label="Редактор"]';
  await w.click(`${editor} [data-do=fold]`);
  await appears(`${editor}.folded`);
  check("the line lies over no button, also not over „Изпрати“ of a conversation", await covered(), []);
  await both("03-folded-talk");
  await w.size(1000, 700);
  check("nor in a narrow window", await covered(), []);
  check("where all of it is in the window", await w.js(`(()=>{const all=[...document.querySelectorAll("[data-folded], [data-folded] button")].map(e=>e.getBoundingClientRect());return all.every(r=>r.left>=0&&r.top>=0&&r.right<=innerWidth&&r.bottom<=innerHeight&&r.width>0)})()`), true);
  await both("03-folded-1000");
  await w.size(1400, 900);
  await w.click(`${editor} [data-unfold]`);
  await goes(`${editor}.folded`);
  await go(1);
  await press("[data-folded] [data-do=close]");
  await closed();
  const [saved] = readdirSync(stick());
  check("nothing that was not saved was written into his files", [read(one, PLAN), read(one, ".env")], ["# План\n\nПървият.\n", "KEY=made-up\n"]);
  check("one file, with the name of the project and the hour", [wasThere.length <= 1, readdirSync(stick()).length, new RegExp(`^Магазин \\(${NAME} 20\\d\\d-\\d\\d-\\d\\d \\d\\d-\\d\\d\\)\\.zip$`).test(saved)], [true, 1, true]);

  console.log("The program is closed while it saves");
  await saves(2);
  answer(stick());
  await act("act");
  await at("saving");
  await act("fold");
  check("everything ends, also the saving", await turnOff(), []);
  check("half a file is not left on the disk", readdirSync(stick()), [saved]);
  const numbers = Object.values(talks(one, 2)).filter(Boolean);
  check("the first computer has a number for each conversation", numbers.length, 3);

  console.log("The second computer: „Провери копието“");
  await turnOn(two);
  // Its sessions then have other numbers than those of the first one.
  await go(1);
  for (let n = 0; n < 4; n++) await w.make("claude-personal");
  await go();
  check("where one adds a project, one can take one too", [await words("#add"), await words("#bring")], ["Добави проект", "Вземи проект…"]);
  const before = under(two.data).filter((f) => !f.startsWith("webview/"));
  await takes(saved, true);
  check("it is whole, and of whom", new RegExp(`^Цял е: „${SHOP}“, .+, от ${FIRST}\\. 3 сесии, .+ Нищо не е променено тук\\.$`).test(await words("[data-whole]")));
  await both("05-checked");
  const written = under(two.data).filter((f) => !f.startsWith("webview/") && !before.includes(f) && f !== "dialogs.txt");
  check("and nothing is written on this computer", written, []);

  console.log("„Вземи проект“, into an empty folder");
  await act("bring");
  mkdirSync(file(two));
  answer(file(two));
  await act("folder");
  await at("choices");
  check("the account that is not here is named, and its sessions wait", [await w.js(`[...document.querySelectorAll("[data-account]")].map(e=>e.dataset.account)`), await w.js(`document.querySelector("[data-account] select").selectedOptions[0].innerText`)], [[LAB], "Нека чакат"]);
  check("he is told that the conversations begin anew", (await words("[data-anew]")).startsWith("Файлът е от друг компютър."));
  await both("06-choices");
  await w.size(1000, 700);
  await both("07-choices-1000");
  await w.size(1400, 900);
  await act("take");
  await at("bringing");
  w.cross();
  await appears(question);
  check("the cross while it comes in: the question names it, and what will become of it", await texts(`${question} [data-what=parcels]`), [`Взема се „${SHOP}“ от файл. Ако затвориш, при следващото пускане ще се довърши или ще е, както беше.`]);
  await both("07-closing-while-it-comes");
  await press(`${question} [data-do=stay]`);
  await goes(question);
  await at("done");
  check("he stays, and it is taken", /^Взето: \d.+ файла, 3 сесии, историята на Git, 1 незаписан текст\.$/.test(await words("[data-brought]")), true);
  console.log(`     ${await words("[data-brought]")}`);
  await both("08-brought");
  await act("open");
  await closed();
  await w.until(`${q(q(names))}===JSON.stringify(${named})`);
  check("it is in front, with its sessions, its plain terminal and nothing that runs", [await w.js(plains), run().length], [["Терминал 1"], 0]);
  const files = under(file(one)).filter((f) => !f.startsWith(".git/") && f !== ".env");
  check("every file is the same", files.filter((f) => !existsSync(file(two, f)) || !readFileSync(file(one, f)).equals(readFileSync(file(two, f)))), []);
  check("the key did not come, the history did", [read(two, ".env"), existsSync(file(two, ".git/HEAD"))], [null, true]);
  const id = async (name) => Number(await w.js(`[...document.querySelectorAll(".sessions-row [data-session]")].find(t=>t.querySelector(".name")?.innerText===${q(name)})?.dataset.session`));
  const [ofTerminal, ofCodex, ofClaude] = [await id(names[0]), await id(names[1]), await id(names[2])];
  check("they have numbers of this computer", [ofTerminal, ofCodex, ofClaude].filter((n) => [terminal, codex, claude].includes(n)), []);

  console.log("A conversation from another computer");
  const went = "[data-is=brought]";
  await w.choose(ofClaude);
  await lists(TO_CLAUDE);
  check("its text is there, with a line that says where it stopped", [await words(went), await words("[data-is=from]")], [
    "Тук разговорът мина на друг компютър. Claude Code не помни написаното над този ред.",
    (await words("[data-is=from]"))?.replace(/^.*$/, (all) => (/^↺ Разговор от друг компютър, запазен на .* Сега тук нищо не работи\. Следващото съобщение започва нов под него\.$/.test(all) ? all : "other words")),
  ]);
  await both("09-claude");
  check("and what a terminal would do with it", (await words(".rests")).includes("В терминала започва нов разговор. Този текст остава тук."));
  await press(".rests [data-do=way]");
  await appears("input[name=way][value=conversation]");
  await w.click("input[name=way][value=conversation]");
  await lists(TO_CLAUDE);
  check("it is there also after a look at the other way", await words(went), "Тук разговорът мина на друг компютър. Claude Code не помни написаното над този ред.");
  await begin(".panel [data-do=go-on]");
  const given = await started(two, "claude-personal");
  check("it is started with a number of its own, and with none from there", [given.includes("--resume"), given.includes("--session-id"), numbers.some((n) => given.includes(n))], [false, true, false]);
  const gives = "[data-do=above]";
  check("the text above can be given to it, and nobody has ticked that", [await words("[data-is=above] label"), await w.js(`document.querySelector("${gives}").checked`)], ["Дай на Claude Code и текста отгоре", false]);
  await both("09b-claude-can-have-it");
  await w.click(gives);
  await say("равнец-73");
  check("with the tick it got the text, and the page says so", [await has(gives), await words(went), (await words(".panel .list")).includes("<earlier-conversation-0>")], [
    false, "Тук разговорът мина на друг компютър. Claude Code получи текста над този ред, но не и файловете и резултатите, които е чел там.", true,
  ]);
  check("the old text stays above the new", (await words(".panel .list")).indexOf(TO_CLAUDE) < (await words(".panel .list")).indexOf("равнец-73"));
  await both("10-claude-goes-on");
  await w.choose(ofTerminal);
  await shows(`<${IN_TERMINAL}>`);
  await shows("Тук текстът мина на друг компютър");
  check("the address of the login of the first computer is not in it", (await w.js(screen)).some((r) => r.includes(EMAIL)), false);
  await both("11-terminal");
  await press(START);
  await w.until(`${standing(ofTerminal)}.startsWith("пусната") && ${screen}.some(r=>r.includes("--session-id"))`);
  check("the terminal too begins with a number of its own, under the old text", [(await w.js(screen)).some((r) => r.includes("--resume")), await w.js(`${screen}.some(r=>numbersOf.some(n=>r.includes(n)))`.replace("numbersOf", q(numbers)))], [false, false]);
  await both("12-terminal-goes-on");
  await tellTerminal("exit 0");
  await w.until(`!/^(пуска|пусната)/.test(${standing(ofTerminal)})`);
  await w.click(`[data-place="terminal-3-1"] [role=tab]`);
  await shows(IN_PLAIN);
  check("the plain terminal shows its text and does not run", await words(START), "Пусни");
  await w.beside("table");
  await appears(".tables");
  await w.until(`document.querySelector(".tables")?.innerText.includes("Откъде да започнем?")`).catch(() => {});
  check("the table came with the files", (await words(".tables")).includes("Откъде да започнем?"));
  await w.beside("table");
  await openFile(PLAN);
  check("the text that was not saved came as a draft", [(await inEditor()).includes(DRAFT), await w.js(record), read(two, PLAN).includes(DRAFT)], [true, "unsaved", false]);

  console.log("The account that was not here");
  const runsBefore = run().length;
  await w.choose(ofCodex);
  await lists(TO_CODEX);
  check("its session shows the text, and says why it does not start", (await words("article")).includes("махнат от списъка"));
  check("no button starts it, and nothing says that Codex is not on this computer", [await has(".panel [data-do=go-on]"), await has(START), await has(".panel [data-is=missing]")], [false, false, false]);
  const typed = `document.querySelector(".panel .write textarea")?.value`;
  await w.click(".panel .write textarea");
  await w.type(LATER);
  await w.key("Enter", "Enter", 13);
  await sleep(500);
  check("Enter keeps what he writes there, sends nothing and starts nothing", [await w.js(typed), (await words(".panel .list")).includes(LATER), await has(".panel [role=alert]"), run().length], [LATER, false, false, runsBefore]);
  await both("13-waits");
  await go();
  await w.page("#accounts");
  const off = await w.js(`document.querySelector("[data-off]")?.dataset.off`);
  check("it is in „Акаунти“, off the list", await texts("[data-off] h2"), [`Codex · ${LAB}`]);
  await both("14-off-the-list");
  await press("[data-off] [data-do=put-back]");
  await appears(`[data-account-of="${off}"]`);
  mkdirSync(home(two, off), { recursive: true });
  execFileSync(join(built, "desk-test-client.exe"), ["--log-in", "ana"], { env: { ...process.env, CODEX_HOME: home(two, off) }, stdio: "ignore" });
  writeFileSync(join(home(two, off), "stand-in.txt"), "record started holds");
  await go(3);
  await w.choose(ofCodex);
  await press(".panel [data-do=go-on]");
  await w.until(`document.querySelector("[data-do=account-yes]")||document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
  if (await has("[data-do=account-yes]")) await press("[data-do=account-yes]");
  await w.until(`document.querySelector(".panel [data-do=go-on]")||document.querySelector(".panel[data-ready=true]")`);
  if (await has(".panel [data-do=go-on]")) await press(".panel [data-do=go-on]");
  await ready();
  check("what he wrote while it waited is still in the line, and was not sent", [await w.js(typed), (await words(".panel .list")).includes(LATER)], [LATER, false]);
  await w.click(".panel .write textarea");
  await w.key("Enter", "Enter", 13);
  await lists(LATER);
  await ready();
  check("Codex got only what he wrote, for he ticked nothing", [readFileSync(join(home(two, off), "record.jsonl"), "utf8").includes("earlier-conversation"), await has("[data-do=above]"), (await words(went)).includes("не помни")], [false, false, true]);
  const own = asked(two, off);
  check("put back and logged in with, it begins a conversation of its own, and never asks for one from there", [own.length, own.some((n) => numbers.includes(n))], [1, false]);
  await say("синчец-53");
  check("under the text from there", (await words(".panel .list")).indexOf(TO_CODEX) < (await words(".panel .list")).indexOf("синчец-53"));

  console.log("A session that runs, and an unsaved text");
  await takes(saved);
  check("it is known as the project that is here", await w.js(`document.querySelector("[data-next]").dataset.next`), "known");
  await act("differences");
  check("the session that was started first of those that run is named, and nothing is changed", await problem(), `В проекта работи сесията „${names[2]}“. Спри я и опитай пак.`);
  await both("15-runs");
  await act("cancel");
  await closed();
  await go(3);
  for (const one of [ofCodex, ofClaude]) {
    await w.choose(one);
    await press("article .line [data-do=end]");
    if (await has(".panel [data-do=end-yes]")) await press(".panel [data-do=end-yes]");
    await w.until(`${standing(one)}.startsWith("спрян")`);
  }
  await w.until(`!document.querySelector("li[data-project='3'] .live")`);
  write(two, ".env", "KEY=other\n");
  await openFile(".env");
  await add("NEW=незаписано");
  await takes(saved);
  await act("differences");
  await appears(question);
  check("he is asked about the text that is not saved", [await words(`${question} h2`), await texts(`${question} .actions button`)], [`Да се вземе ли файлът в „${SHOP}“?`, ["Не вземай", "Запиши всичко и вземи", "Вземи без запис"]]);
  await appears(`${question} [data-what=no-draft]`);
  check("in red: the text of a key would be lost", await words(`${question} [data-what=no-draft]`), "Няма чернова и без запис ще се загуби: „.env“.");
  await both("16-asks");
  await press(`${question} [data-do=stay]`);
  await goes(question);
  await sleep(300);
  check("his no leaves everything as it was, the draft too", [read(two, PLAN), holds(two, DRAFT).filter((f) => f.startsWith("drafts/")).length], ["# План\n\nПървият.\n", 1]);
  if (await has("dialog")) await act("cancel");
  await closed();
  await go(3);
  check("and the text of the key is still in the editor, not saved", [await w.js(docInFront), (await inEditor()).includes("NEW=незаписано"), await w.js(record)], [".env", true, "unsaved"]);
  await openFile(PLAN);
  check("as the other one", [(await inEditor()).includes(DRAFT), await w.js(record)], [true, "unsaved"]);
  await takes(saved);
  await act("differences");
  await appears(question);
  await press(`${question} [data-do=close-all]`);
  await at("choices");
  await act("cancel");
  await closed();
  check("„Вземи без запис“, and then he takes nothing: his files are as they were", [read(two, PLAN), read(two, ".env")], ["# План\n\nПървият.\n", "KEY=other\n"]);
  await go(3);
  await openFile(PLAN);
  check("and what has a draft is still there to go on with", [(await inEditor()).includes(DRAFT), await w.js(record)], [true, "unsaved"]);

  console.log("Changed on both computers");
  write(two, "код/цени.js", "export const VAT = 0.09;\n");
  write(two, PLAN, "# План\n\nПроменен на ВТОРИ.\n");
  await turnOff();
  const ofSecond = talks(two, 3);
  await turnOn(one);
  write(one, "код/търсене.js", "export const LIMIT = 50;\n");
  write(one, PLAN, "# План\n\nПроменен на ПЪРВИ.\n");
  await go(2);
  await w.choose(codex);
  await begin(".panel [data-do=go-on]");
  await say("чубрица-97");
  await w.menu("rename");
  await appears("input[name=session-name]");
  await w.key("KeyA", "a", 65, 2);
  await w.type("Търсене");
  await w.key("Enter", "Enter", 13);
  await w.until(`${named}.includes("Търсене")`);
  const second = await save(2);
  await turnOff();
  await turnOn(two);
  await takes(second);
  await differences();
  const groups = Object.fromEntries(await Promise.all(["there", "here", "both"].map(async (g) => [g, few(await rows(g))])));
  console.log(`     ${q(groups)}`);
  check("newer in the file", groups.there.includes("код/търсене.js there"));
  check("newer here stays", groups.here.includes("код/цени.js here"));
  check("changed on both: he has to say", [groups.both.includes(`${PLAN} none`), await w.js(`document.querySelector("dialog [data-do=take]").disabled`)], [true, true]);
  check("he is told that a session with a conversation here goes on with it", (await words("[data-anew]")).includes("продължава с него"));
  await both("17-differences");
  await w.size(1000, 700);
  await both("18-differences-1000");
  await w.size(1400, 900);
  // By what is still open and not by name: a file and its draft have the same one.
  const undecided = '[data-group="both"] [data-take=none]';
  for (let left = groups.both.length; left && (await has(undecided)); left--) await w.click(`${undecided} [data-way=there]`);
  check("he has said for each", await has(undecided), false);
  await act("take");
  await at("done");
  console.log(`     ${await words("[data-brought]")}`);
  check("what was replaced lies in one file, and can be shown", /^Замененото е запазено в „.+\.zip“\. Покажи$/.test(await words("[data-replaced]")));
  await act("show");
  await sleep(300);
  const shown = () => readFileSync(join(two.data, "links.txt"), "utf8").trim();
  check("„Покажи“ shows it", shown().endsWith(".zip") && !shown().endsWith(" сесии.zip"));
  check("he is told how a file is put back", /двойно щракване.*„files“.*Копирай.*не се връща в програмата/.test(await words("[data-way-back]")));
  check("the text of the session stands apart", /^Предишният текст на сесиите е запазен в „.+ сесии\.zip“\. Покажи$/.test(await words("[data-texts]")));
  await act("show-texts");
  await sleep(300);
  check("and is shown too", shown().endsWith(" сесии.zip"));
  const changed = Object.fromEntries(await w.js(`[...document.querySelectorAll("[data-came] [data-did]")].map(s=>[s.dataset.did,[...s.querySelectorAll("li")].map(l=>l.innerText)])`));
  check("the names of what was replaced are on the page", [changed.replaced?.includes(PLAN), changed.replaced?.includes("код/търсене.js"), changed.replaced?.includes("код/цени.js")], [true, true, false]);
  await both("19-taken");
  const [kept] = readdirSync(join(two.data, "replaced")).filter((name) => name.endsWith(".zip"));
  const opened = join(place, "отворено");
  execFileSync("powershell.exe", ["-NoProfile", "-Command", "Expand-Archive -LiteralPath $env:FROM -DestinationPath $env:TO"], { env: { ...process.env, FROM: join(two.data, "replaced", kept), TO: opened }, stdio: "ignore" });
  check("Windows opens it, and his own text is in it under the same path", readFileSync(join(opened, "files", PLAN), "utf8"), "# План\n\nПроменен на ВТОРИ.\n");
  check("no text of a session is in it", under(opened).filter((f) => !/^(files|git|drafts)\/|^ПРОЧЕТИ\.txt$/.test(f)), []);
  await act("open");
  await closed();
  await go();
  await press("#bring");
  await at("file");
  await appears("[data-before]");
  await both("19-before");
  await act("show-before");
  await sleep(300);
  check("later one line leads to it", shown().endsWith(".zip") && !shown().endsWith(" сесии.zip"));
  await act("cancel");
  await closed();
  await go(3);
  check("the files as he chose", [read(two, PLAN), read(two, "код/търсене.js"), read(two, "код/цени.js")], ["# План\n\nПроменен на ПЪРВИ.\n", "export const LIMIT = 50;\n", "export const VAT = 0.09;\n"]);
  await w.choose(await id("Търсене"));
  await lists("чубрица-97");
  check("the text that came takes the place of the one here, and the program knows only its own", await w.js(`[...document.querySelectorAll(${q(went)})].at(-1)?.innerText`), "Тук разговорът мина на друг компютър. Codex помни само своята част от написаното над този ред.");
  await both("20-knows-its-own");
  await begin(".panel [data-do=go-on]");
  check("it goes back to the conversation of this computer", [asked(two, off).length, asked(two, off).at(-1)], [2, own[0]]);
  await turnOff();
  check("whose number is the same", talks(two, 3)["Търсене"], ofSecond[names[1]]);

  console.log("The same file once more");
  await turnOn(two);
  const back = await save(3);
  await takes(back);
  await differences();
  check("no difference to the file that was made here", await words("[data-same]"), "Няма разлики: проектът тук е същият като във файла.");
  await act("close");
  await closed();
  await turnOff();
  await turnOn(one);
  await takes(back);
  await differences();
  check("on the first computer all that is newer comes from there", [few(await rows("here")), few(await rows("both")), few(await rows("there")).includes("код/цени.js there")], [[], [], true]);
  await act("take");
  await at("done");
  await act("close");
  await closed();
  await takes(back);
  await differences();
  check("after it there is no difference", await words("[data-same]"), "Няма разлики: проектът тук е същият като във файла.");
  await act("close");
  await closed();

  console.log("A sudden end in the middle");
  for (let n = 0; n < MANY; n++) write(one, many(n), `променен ${n}\n`);
  const third = await save(2);
  await turnOff();
  await turnOn(two);
  await takes(third);
  await differences();
  /** How many of the many files are the new ones. */
  const came = (word = "променен") => Array.from({ length: MANY }, (_, n) => read(two, many(n)) === `${word} ${n}\n`).filter(Boolean).length;
  const cut = async () => {
    await act("take");
    for (let i = 0; i < 60_000 && read(two, many(0)) !== "променен 0\n"; i++) await new Promise((r) => setImmediate(r));
    return crash();
  };
  check("nothing of it is left running", await cut(), []);
  const half = came();
  check(`it was in the middle: ${half} of ${MANY} files were in their places`, half > 0 && half < MANY);
  const away = join(place, "изваден диск");
  renameSync(file(two), away);
  await turnOn(two);
  await at("away");
  check("at the next start this is said first, and the projects are not shown yet", [(await words("[data-told]")).startsWith(`Вземането на „${SHOP}“ беше прекъснато, а папката му сега я няма:`), await has("[data-tab]"), await has("li[data-project]")], [true, false, false]);
  await both("20-away");
  await act("again");
  await sleep(300);
  check("tried again: still away", await w.js(`document.querySelector("dialog").dataset.step`), "away");
  await act("onward");
  await closed();
  await appears("[data-tab]");
  check("he can go on without it", await has(`li[data-project="1"], [data-tab="1"]`));
  await turnOff();
  renameSync(away, file(two));
  await turnOn(two);
  await at("finished");
  check("the disk is back: it is finished, and he is told", await words("[data-told]"), `Вземането на „${SHOP}“ беше прекъснато и сега е довършено.`);
  await both("21-finished");
  await act("onward");
  await closed();
  await appears("[data-tab]");
  check("every file is in its place, and nothing else is in the folder", [came(), under(file(two)).filter((f) => f.includes("desk-parcel"))], [MANY, []]);

  console.log("He closes while a file comes in");
  for (let n = 0; n < MANY; n++) write(one, many(n), `още ${n}\n`);
  await turnOff();
  await turnOn(one);
  const next = await save(2);
  await turnOff();
  await turnOn(two);
  await takes(next);
  await differences();
  const works = run();
  await act("take");
  await at("bringing");
  w.cross();
  await appears(question);
  await press(`${question} [data-do=close-all]`).catch(() => {});
  await w.gone();
  check("the program ends, and leaves nothing running", await left(works), []);
  await turnOn(two);
  await w.until(`["undone","finished"].includes(document.querySelector("dialog")?.dataset.step)||document.querySelector("[data-tab]")`);
  const how = (await has("dialog")) ? await w.js(`document.querySelector("dialog").dataset.step`) : "none";
  const some = came("още");
  check(`at the next start it is „${how}“, and the files are as that says: ${some} of ${MANY}`, some, how === "finished" ? MANY : 0);
  if (how !== "none") await act("onward");
  await closed();
  await appears("[data-tab]");
  check("and nothing of it is left in the folder", under(file(two)).filter((f) => f.includes("desk-parcel")), []);

  console.log("The folder is gone for good");
  for (let n = 0; n < MANY; n++) write(one, many(n), `променен ${n}\n`.toUpperCase());
  await turnOff();
  await turnOn(one);
  const fourth = await save(2);
  await turnOff();
  await turnOn(two);
  await takes(fourth);
  await differences();
  await act("take");
  for (let i = 0; i < 60_000 && read(two, many(0)) !== "ПРОМЕНЕН 0\n"; i++) await new Promise((r) => setImmediate(r));
  await crash();
  renameSync(file(two), away);
  await turnOn(two);
  await at("away");
  await act("give-up");
  await both("22-give-up");
  await act("forget");
  await closed();
  await appears("[data-tab]");
  await turnOff();
  await turnOn(two);
  await appears("[data-tab]");
  check("given up: at the next start nothing is said", await has("dialog"), false);

  console.log("„Изтрий ги и не пази“ takes the replaced texts too");
  const zips = (...folder) => (existsSync(join(two.data, "replaced", ...folder)) ? readdirSync(join(two.data, "replaced", ...folder)) : []).filter((name) => name.endsWith(".zip"));
  const [ofProjects, ofTexts] = [zips(), zips("texts")];
  check("there are some of each", ofProjects.length > 0 && ofTexts.length > 0);
  await w.page("#settings");
  await w.click(".settings input[name=keep-texts]");
  await appears(".settings .ask");
  check("he is told what is not deleted, and where it is", /не се изтрива: то е в папката „replaced“/.test(await words(".settings .ask")));
  await both("22-texts-off");
  await press("[data-do=texts-off]");
  await w.until(`!document.querySelector(".settings .ask")&&document.querySelector(".settings input[name=keep-texts]")?.disabled===false`);
  check("the replaced texts are gone, what was replaced of the projects is there", [zips("texts"), zips()], [[], ofProjects]);
  await turnOff();

  console.log("With the records of Claude Code, by a tick that is off");
  await turnOn(one);
  await go(1);
  const TO_RECORD = "маточина-88";
  await w.make("claude-personal", "conversation");
  await begin(START);
  await say(TO_RECORD);
  const twoNames = await w.js(named);
  await turnOff();
  // The stand-in writes no record. So the trial puts down some, with all that must not go beside them.
  const OF_ACCOUNT = "example-login-not-real";
  const recordOf = (of, number) => join(home(of, "claude-personal"), "projects", file(of, "", GARDEN).replace(/[^a-zA-Z0-9]/g, "-"), `${number}.jsonl`);
  const [ofLine, ofTalk] = twoNames.map((name) => talks(one, 1)[name]);
  const recorded = (number) => `${q({ sessionId: number, text: TO_RECORD })}\n`;
  const beside = join(recordOf(one, ofTalk), "..");
  mkdirSync(join(beside, ofTalk, "tool-results"), { recursive: true });
  for (const number of [ofLine, ofTalk]) writeFileSync(recordOf(one, number), recorded(number));
  for (const path of [".credentials.json", "auth.json", "99999999-2222-4333-8444-555555555555.jsonl", join(ofTalk, "tool-results", "1.txt"), "..\\..\\.credentials.json"]) writeFileSync(join(beside, path), OF_ACCOUNT);
  execFileSync("cmd", ["/d", "/c", "mklink", "/J", join(beside, "..", "link"), home(one, "codex-personal")], { stdio: "ignore" });
  const inAccount = under(home(one, "claude-personal"));
  const recordsTick = "dialog [data-tick=records]";
  const isTicked = (selector) => w.js(`document.querySelector(${q(selector)})?.checked`);
  await turnOn(one);
  await saves(1);
  check("the tick is there and off, and nothing is said of how many they are", [await isTicked(recordsTick), await words("dialog [data-records]"), await isTicked("dialog [data-tick=lock]")], [false, "", false]);
  check("what is in them is said before he sets it", await words("#parcel-records"), "В тях е всичко, което сесиите са прочели: файлове, резултати от команди, също пароли и ключове, ако са ги виждали.");
  await both("24-records-off");
  await tick(recordsTick, true);
  await w.until(`document.querySelector("dialog [data-records]")?.innerText.trim()`);
  check("with it he sees how many and how large, and a password is proposed", [(await words("dialog [data-records]")).startsWith("2 файла"), await isTicked("dialog [data-tick=lock]")], [true, true]);
  await both("25-records-on");
  await w.size(1000, 700);
  await both("26-records-on-1000");
  await w.size(1400, 900);
  // Without a password here: then the trial can look into the file.
  await tick("dialog [data-tick=lock]", false);
  const savesHere = async () => {
    const before = readdirSync(stick());
    answer(stick());
    await act("act");
    await at("done");
    await act("close");
    await closed();
    return readdirSync(stick()).find((f) => !before.includes(f));
  };
  const inside = (name) => {
    const to = join(place, `отворено ${under(place).length}`);
    execFileSync("powershell.exe", ["-NoProfile", "-Command", "Expand-Archive -LiteralPath $env:FROM -DestinationPath $env:TO"], { env: { ...process.env, FROM: stick(name), TO: to }, stdio: "ignore" });
    return under(to).map((path) => [path, readFileSync(join(to, path), "utf8")]);
  };
  const withThem = await savesHere();
  const went2 = inside(withThem);
  check("only the two records are in the file, whole", went2.filter(([path]) => path.startsWith("records/")).map(([, text]) => text).sort(), [recorded(ofLine), recorded(ofTalk)].sort());
  check("nothing else of the account is in it", went2.filter(([path, text]) => text.includes(OF_ACCOUNT) || text.includes(EMAIL) || /credentials|auth\.json|tool-results/.test(path)).map(([path]) => path), []);
  await saves(1);
  check("the next time the tick is off again", await isTicked(recordsTick), false);
  const withoutThem = await savesHere();
  check("and without it none of them goes", inside(withoutThem).filter(([path, text]) => path.startsWith("records") || text.includes(OF_ACCOUNT)).map(([path]) => path), []);
  await turnOff();
  check("nothing changed in the account by the saving", under(home(one, "claude-personal")).filter((f) => !inAccount.includes(f)), []);

  console.log("The same conversation goes on on the second computer");
  await turnOn(two);
  // Texts are kept here again: they were switched off above.
  const keeping = ".settings input[name=keep-texts]";
  await w.page("#settings");
  await w.click(keeping);
  await w.until(`(e=>e?.checked&&!e.disabled)(document.querySelector(${q(keeping)}))`);
  await w.click(".settings [data-do=back]");
  await goes(".settings");
  await takes(withThem);
  mkdirSync(file(two, "", GARDEN));
  answer(file(two, "", GARDEN));
  await act("folder");
  await at("choices");
  check("he is told that they go on here, and under which account", (await words("dialog [data-records]")).startsWith("Във файла са и записите на Claude Code за 2 сесии."), true);
  check("and whom to take them from", await words("dialog [data-trust]"), "Взимай записи само от човек, на когото вярваш. Тук разговорът започва в „Разговор“ и разрешаваш ти. В терминал може да продължи и с целта и задачите по график, които е имал там.");
  await both("27-records-come");
  await act("take");
  await at("done");
  check("and after it, for how many", await words("dialog [data-records]"), "Със записите на Claude Code: 2 сесии. Разговорите им могат да продължат оттам, докъдето са стигнали.");
  await both("28-records-came");
  await act("open");
  await closed();
  await w.until(`${q(q(twoNames))}===JSON.stringify(${named})`);
  check("the records lie where Claude Code of this computer looks for this folder", [ofLine, ofTalk].map((n) => existsSync(recordOf(two, n)) && readFileSync(recordOf(two, n), "utf8") === recorded(n)), [true, true]);
  check("and nothing else came into the account", under(home(two, "claude-personal")).filter((f) => f.startsWith("projects/")).length, 2);
  // The stand-in keeps a list of its own instead of reading records. The trial writes the number there.
  const list = join(home(two, "claude-personal"), "talks.txt");
  writeFileSync(list, `${existsSync(list) ? readFileSync(list, "utf8") : ""}${ofTalk}\n`);
  await w.choose(await id(twoNames[1]));
  await lists(TO_RECORD);
  check("the page says that all of it is remembered", await words(went), "Тук разговорът мина на друг компютър. Claude Code помни и написаното над този ред: записът му дойде с файла.");
  await both("29-remembers-all");
  const startedBefore = join(home(two, "claude-personal"), "started.json");
  if (existsSync(startedBefore)) unlinkSync(startedBefore);
  /** Here nobody knows yet with which login they began. So it is asked, once for each. */
  const saysYes = async (selector) => {
    const seen = `document.querySelector("[data-is=trust]")||document.querySelector("[data-do=account-yes]")`;
    await press(selector);
    await w.until(seen);
    if (await has("[data-is=trust]")) {
      await press("[data-do=trust-yes]");
      await appears("[data-do=account-yes]");
    }
    const shown = await words("[data-account]");
    await press("[data-do=account-yes]");
    await w.until(`!document.querySelector("[data-do=account-yes]")`);
    // It goes on by itself, or by the same button once more.
    await w.until(`document.querySelector(${q(selector)})?.disabled===false||document.querySelector(".panel[data-ready=true]")||${screen}.join("").trim()`);
    // Between the two it can have gone on by itself: then the button is no more there.
    await w.js(`document.querySelector(${q(selector)})?.click()`);
    return shown;
  };
  check("before it goes on he is asked whether this is the same account, and sees which one is logged in", (await saysYes(".panel [data-do=go-on]")).includes("ana@example.com"));
  await ready();
  const goesOn = await started(two, "claude-personal");
  check("Claude Code is asked for that same conversation", goesOn[goesOn.indexOf("--resume") + 1], ofTalk);
  await say("невен-12");
  check("and what is said goes under the old text", (await words(".panel .list")).indexOf(TO_RECORD) < (await words(".panel .list")).indexOf("невен-12"));
  const lineThere = await id(twoNames[0]);
  await w.choose(lineThere);
  await appears(".panel [data-do=go-on]");
  check("the one that was in a terminal begins in „Разговор“ too, and nothing of it runs", await w.js(`!${standing(lineThere)}.startsWith("пусната")`), true);
  await both("30-was-in-a-terminal");
  await press(".rests [data-do=way]");
  await appears(START);
  check("also before the terminal", (await saysYes(START)).includes("ana@example.com"));
  await w.until(`${standing(lineThere)}.startsWith("пусната") && ${screen}.join("").includes("--permission-mode")`);
  const inTerminal = (await w.js(`${screen}.join("")`)).replace(/\s/g, "");
  check("in a terminal it asks for the same conversation, and for a mode that asks him", [inTerminal.includes(`--resume${ofLine}`), inTerminal.includes("--permission-modemanual")], [true, true]);
  await both("31-terminal-goes-on");
  await turnOff();

  console.log("With a password, and what is left behind");
  await turnOn(one);
  await saves(2);
  await tick("dialog [data-tick=lock]", true);
  await act("make-up");
  await appears("[data-made]");
  const password = await w.js(`document.querySelector("[data-field=password]").value`);
  await both("23-password");
  await act("copy");
  await sleep(300);
  check("the copying is played, and does not say what", [existsSync(join(one.data, "copied-password.txt")), readFileSync(join(one.data, "copied-password.txt"), "utf8").includes(password)], [true, false]);
  answer(stick());
  await act("act");
  await at("done");
  await act("close");
  await closed();
  const locked = readdirSync(stick()).filter((f) => f.startsWith(NAME));
  check("its name does not say the project, nor does what can be read in it", [locked.length, readFileSync(stick(locked[0])).includes(Buffer.from(SHOP))], [1, false]);
  await turnOff();
  check("the password is in no file of the window", [holds(one, password), under(stick()).filter((f) => readFileSync(stick(f)).includes(Buffer.from(password)))], [[], []]);
  check("the address of the first computer is nowhere on the second", holds(two, EMAIL), []);
  check("nor is its key for all projects", [existsSync(join(two.data, "secrets.desk")), holds(two, "Общ ключ"), holds(two, FOR_ALL)], [false, [], []]);
  check("nothing of its own is left in the folders of the projects", [one, two].flatMap((of) => under(of.projects)).filter((f) => /desk-parcel|\.tmp$|\.zip$/.test(f)), []);
  console.log(`     the largest file on the disk between them: ${Math.round(Math.max(...readdirSync(stick()).map((f) => statSync(stick(f)).size)) / 1024 / 1024)} MB`);
};

await trial(async () => {
  try {
    await work();
  } catch (e) {
    await w?.picture("stopped-here").catch(() => {});
    throw e;
  }
});
