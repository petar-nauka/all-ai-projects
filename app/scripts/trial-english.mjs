// The whole program in English, page by page: `npm run trial:english -- <folder for the pictures>`. The other
// trials find their way by the Bulgarian words and prove what the program does; this one proves the words. At
// each page it keeps a picture in light and in dark, and looks for a Bulgarian letter that nobody but the program
// can have put there, and for a text that is cut off. Then the places where the program reads a text of its own
// again, and a change of the language to and fro on data that were made in Bulgarian.
//
// The projects, the files and all that is typed have Latin names, so what is Bulgarian on a page is the program's,
// or was said by a stand-in: those texts are known from the sources of the stand-ins. Every page is a step of its
// own: one that fails is counted, and the walk goes on.
import { execFileSync } from "node:child_process";
import { appendFileSync, copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { dirname, join } from "node:path";
import { built, check, mayBeGone, open, place, prepare, screen, seenHere, sleep, titleOf, trial } from "./window.mjs";

const q = JSON.stringify;
const [CTRL, SHIFT, CTRL_SHIFT] = [2, 8, 10];
const START = "article [data-do=start]";
const READY = ".panel[data-ready=true]";
const CLOSING = "dialog[aria-labelledby=closing]";
const LETTER = /[Ѐ-ӿ]/;
/** The language of a first start of a trial: app/src-tauri/src/language.rs. */
const FIRST = "PROJECT_DESK_FIRST_LANGUAGE";
/** Only a part of the walk, by the words in its name: for a person who repairs one page. */
const ONLY = process.env.TRIAL_ONLY && new RegExp(process.env.TRIAL_ONLY, "i");

/** What the stand-ins say in Bulgarian, the longest first: the literals of their sources, in the pieces that a page
 * can show by themselves. */
const root = join(import.meta.dirname, "../..");
const spoken = [
  "crates/desk-claude/src/bin/stand_in.rs",
  "crates/desk-codex/src/bin/stand_in.rs",
  ...readdirSync(join(root, "app/src-tauri/crates/test-client/src")).map((name) => `app/src-tauri/crates/test-client/src/${name}`),
]
  // A comment and a sign between two ' are read first: a quotation mark in them begins no text.
  .flatMap((file) => [...readFileSync(join(root, file), "utf8").matchAll(/\/\/[^\n]*|'(?:[^'\\]|\\.)'|r#"(.*?)"#|"((?:[^"\\]|\\.)*)"/gs)].flatMap((m) => m[1] ?? m[2] ?? []))
  // And the answers that stand in files beside them, line by line, and without the word of the form before each.
  .concat(
    ["panels/tasks/trial/example.txt", ...["formats", "talk", "bad"].map((name) => `crates/desk-codex/plays/${name}.txt`)]
      .flatMap((file) => readFileSync(join(root, file), "utf8").split(/\r?\n/))
      .flatMap((line) => [line, line.replace(/^[А-Яа-я ]+: /, "")]),
  )
  .filter((literal) => LETTER.test(literal))
  .flatMap((literal) => literal.replace(/\\\r?\n\s*/g, "").replaceAll('\\"', '"').split(/\\n|\\r|\{[^}]*\}|\*\*|`|\s@\S+|(?:^|\s)\/\w+\s|\\\\|\\u\{[0-9a-f]+\}/))
  .map((piece) => piece.replace(/^(\[P\d\])?[\s\-+#|\d.[\]]+|\s+$/g, "").replace(/\s+/g, " "))
  .filter((piece) => LETTER.test(piece) && piece.length > 2)
  .sort((a, b) => b.length - a.length);
/** Names of folders, given once by an earlier version. */
const FOLDERS = ["Проба 1", "Проба 2", "Проба 3", "Проба 4"].map((name) => `test-folders\\${name}`);
/** Longer than this it is no word of the program that a stand-in happens to say too: it may stand in a hint or in
 * the list of what waits. */
const LONG = 7;
/** Where a program speaks, or shows what it was given: here also the short ones. */
/** In the choice of the language each has its own name. */
const ITS_OWN_NAME = "Български";
/** The stand-in proposed a task with this name, and approved it stands wherever its session does. */
const OF_A_TASK = "Каталог";
const SPOKEN = ".panel, .corner, .tasks, .tables, .past, dialog [data-is], [data-what=to-tasks], [data-form=paper]";

/** What a person can read on the page now, each with where it stands. A terminal and the text of a file are not the
 * program's. */
const SEEN = `(()=>{
  const out=[],own=".xterm, .cm-content, script, style",name=(e)=>{const n=e.closest("[data-do],[data-what],[data-is],[data-field],[class]");return n?(n.dataset.do||n.dataset.what||n.dataset.is||n.dataset.field||n.className||n.tagName)+"":e.tagName};
  const add=(e,what,text)=>{if(text&&text.trim())out.push({what,at:name(e),text:text.replace(/\\s+/g," ").trim(),spoken:!!e.closest(${q(SPOKEN)})})};
  for(const e of document.body.querySelectorAll("*")){
    if(e.closest(own)||!e.checkVisibility({visibilityProperty:true}))continue;
    for(const n of e.childNodes)if(n.nodeType===3)add(e,"text",n.data);
    for(const a of ["title","aria-label","placeholder","alt","aria-description"])add(e,a,e.getAttribute(a));
    if(e.matches("input:not([type=radio],[type=checkbox],[type=password]),textarea"))add(e,"value",e.value);
    if(e.matches("option"))add(e,"option",e.label);
  }
  add(document.body,"title of the page",document.title);
  return out})()`;

/** Texts that are cut off: a button or a heading always, anything else when nothing near it says the whole. */
const CUT = `(()=>{
  const out=[],stands=[];
  for(const e of document.body.querySelectorAll("*")){
    // By their style: the words of the check of an account, which says all when it is opened, and the beginning of
    // a ready message under its name.
    if(e.closest(".xterm, .cm-editor, svg, textarea, pre, code, .checked > summary, #messages-found small")||!e.checkVisibility({visibilityProperty:true}))continue;
    const own=[...e.childNodes].filter(n=>n.nodeType===3&&n.data.trim()).map(n=>n.data).join(" ").replace(/\\s+/g," ").trim();
    if(!own)continue;
    const range=document.createRange();range.selectNodeContents(e);const r=range.getBoundingClientRect();
    if(!r.width)continue;
    let cut="";
    for(let n=e;n&&n!==document.body;n=n.parentElement){
      const s=getComputedStyle(n),b=n.getBoundingClientRect();
      if(s.position==="fixed")break;
      // What scrolls is only somewhere else.
      if(/auto|scroll/.test(s.overflowX)||n.matches(".row"))break;
      if(s.overflowX!=="visible"&&b.width>1&&(r.right>b.right+1.5||r.left<b.left-1.5)){cut="side";break}
      if(s.overflowY==="hidden"&&b.height>1&&r.bottom>b.bottom+3&&s.webkitLineClamp==="none"){cut="under";break}
    }
    if(!cut&&!e.closest("[popover],dialog")&&r.right>innerWidth+1&&!([...function*(){for(let n=e.parentElement;n;n=n.parentElement)yield n}()].some(n=>/auto|scroll/.test(getComputedStyle(n).overflowX))))cut="the window";
    if(!cut){stands.push(own);continue}
    let whole=false;
    for(let n=e;n&&!whole;n=n.parentElement)whole=[n.title,n.getAttribute("aria-label")].some(t=>t&&t.replace(/\\s+/g," ").includes(own));
    const strict=e.closest("button, h1, h2, h3, legend, th, label")&&!e.closest(".name, [data-session], [data-tab], [data-place], [data-doc]");
    if(!whole||strict)out.push([own,cut+(whole?", whole in a hint":""),strict]);
  }
  // The line above a session gives way before its tab does, and says the same.
  return [...new Set(out.filter(([own,,strict])=>strict||!stands.some(t=>t.includes(own))).map(([own,cut])=>own.slice(0,90)+" ("+cut+")"))]})()`;

/** The letters that only the program can have put there. */
function foreign(all, more = []) {
  return [...new Set(
    all.flatMap(({ what, at, text, spoken: said }) => {
      let left = text;
      for (const piece of [...more, ...spoken.filter((one) => said || one.length > LONG), ...FOLDERS, ITS_OWN_NAME, OF_A_TASK]) if (LETTER.test(left)) left = left.replaceAll(piece, " ");
      return LETTER.test(left) ? [`${at}, ${what}: ${text.slice(0, 160)}`] : [];
    }),
  )];
}

const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
const realGit = execFileSync("where.exe", ["git"], { encoding: "utf8" }).trim().split(/\r?\n/)[0];
const own = { GIT_CONFIG_GLOBAL: "NUL", GIT_CONFIG_NOSYSTEM: "1" };

/** A computer of its own: a data folder, a folder with projects and the programs. */
function computer(name) {
  const [data, folders] = ["data", "My projects"].map((n) => join(place, name, n));
  const programs = join(place, "programs");
  const shop = join(folders, "Shop");
  for (const folder of ["notes", "src", "pictures"]) mkdirSync(join(shop, folder), { recursive: true });
  mkdirSync(join(folders, "Magazine"), { recursive: true });
  writeFileSync(join(shop, "notes/plan.md"), "# Plan\n\nThe first **important** line with a [link](https://example.com).\n\n- one\n- two\n");
  writeFileSync(join(shop, "src/prices.js"), "export const VAT = 0.2;\nexport const LIMIT = 20;\n");
  writeFileSync(join(shop, "page.html"), "<title>A page</title><p>A page of the shop</p>");
  writeFileSync(join(shop, "pictures/dot.png"), Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==", "base64"));
  const git = (...what) => execFileSync(realGit, ["-C", shop, "-c", "user.name=Trial", "-c", "user.email=trial@example.com", ...what], { stdio: "ignore", env: { ...process.env, ...own } });
  git("init", "-q", "-b", "main");
  git("add", "-A");
  git("commit", "-q", "-m", "The beginning");
  writeFileSync(join(shop, "src/prices.js"), "export const VAT = 0.09;\nexport const LIMIT = 20;\n");
  writeFileSync(join(shop, "new.md"), "# New\n");
  const home = (account) => join(data, "profiles", account);
  const path = { COMPUTERNAME: `PC-${name}`.toUpperCase(), [nameOfPath]: `${programs};${dirname(realGit)};${process.env.SystemRoot}\\System32`, ...own };
  return { name, data, folders, programs, shop, home, path, git };
}

/** The stand-ins that speak in the conversations, beside those that `prepare` puts there. */
function speakers({ programs, home }) {
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(programs, "desk-claude-plays.exe"));
  for (const account of ["claude-work", "claude-personal"]) writeFileSync(join(home(account), "stand-in.txt"), "started commands remembers");
  for (const account of ["codex-work", "codex-personal"]) writeFileSync(join(home(account), "stand-in.txt"), "record started holds review=five");
}

/** The hands of the trial, in one window. */
function hands(w) {
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const press = async (selector) => {
    await w.until(`(e=>e&&!e.disabled&&e.checkVisibility())(document.querySelector(${q(selector)}))`);
    await w.click(selector);
  };
  const words = async (selector) => (await w.js(`document.querySelector(${q(selector)})?.innerText`))?.replace(/\s+/g, " ").trim();
  const raw = (selector) => w.js(`document.querySelector(${q(selector)})?.textContent`);
  const value = (selector) => w.js(`document.querySelector(${q(selector)})?.value`);
  const fill = async (selector, what) => {
    await appears(selector);
    await w.js(`(e=>{e.focus();e.select?.()})(document.querySelector(${q(selector)}))`);
    await w.type(what);
  };
  const pick = (selector, at) => w.js(`(()=>{const e=document.querySelector(${q(selector)});e.selectedIndex=${at};e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  const enter = () => w.key("Enter", "Enter", 13);
  const escape = () => w.key("Escape", "Escape", 27);
  const key = (letter, modifiers = CTRL_SHIFT) => w.key(`Key${letter}`, letter, letter.charCodeAt(0), modifiers);
  const right = async (selector) => {
    const [x, y] = await w.js(`(()=>{const b=document.querySelector(${q(selector)}).getBoundingClientRect();return [b.x+Math.min(60,b.width/2),b.y+b.height/2]})()`);
    for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "right", buttons: type === "mousePressed" ? 2 : 0, clickCount: 1 });
  };
  const go = async (n) => {
    if (n && !(await has(`[data-tab="${n}"]`))) {
      await w.click("#tab-overview");
      await press(`li[data-project="${n}"] .open`);
    } else await w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  };
  /** A page behind „Общ преглед“, wherever the window is now. */
  const home = async (button) => {
    await go();
    for (let i = 0; i < 4 && !(await has(button)); i++) {
      const back = await w.js(`(b=>{b?.click();return !!b})(document.querySelector("#front [data-do=back], #front .page header button, #front header button"))`);
      await sleep(back ? 200 : 100);
      await go();
    }
    await press(button);
  };
  const mark = (id, what) => appears(`[data-session="${id}"] [data-mark][data-class="${what}"]`);
  const ready = () => appears(READY);
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await enter();
  };
  const inTerminal = () => w.until(`!document.querySelector("article .earlier") && ${screen}.some(r=>/^\\[(events:|updates off|takes a paste)/.test(r))`);
  const begin = async () => {
    await press(START);
    await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(${q(READY)})||${screen}.some(r=>/^\\[(events:|updates off|takes a paste)/.test(r))`);
  };
  const open = async (path) => {
    const folder = path.split("/")[0];
    const row = (p) => `.tree [data-path="${p}"], .row[data-path="${p}"]`;
    await appears(row(folder));
    if (!(await has(row(path)))) await w.click(row(folder));
    await appears(row(path));
    await w.click(row(path));
    await w.until(`document.querySelector(".tab[data-doc].front")?.dataset.doc===${q(path)}`);
  };
  const ask = (command, given = {}) => w.js(`window.__TAURI_INTERNALS__.invoke(${q(command)},${q(given)})`);
  /** Back to where the next step can begin: nothing is open above the page. */
  const clear = async () => {
    for (let i = 0; i < 4 && (await has("dialog[open], [popover]:popover-open, .ask")); i++) {
      const stay = await w.js(`(b=>{b?.click();return !!b})(document.querySelector("dialog[open] [data-do=cancel], dialog[open] [data-do=stay], dialog[open] [data-do=close], .ask [data-do=no]"))`);
      if (!stay) await escape();
      await sleep(200);
    }
  };
  /** By a press in „Облик“. */
  const speak = async (language) => {
    await w.click("[data-do=look]");
    await w.until(`document.querySelector("#look-choice:popover-open")`);
    await w.click(`#look-choice input[name=language][value=${language}]`);
    await escape();
    await sleep(500);
    return !(await has("#look-choice:popover-open"));
  };
  return { has, appears, goes, press, words, raw, value, fill, pick, enter, escape, key, right, go, home, mark, ready, say, begin, inTerminal, open, ask, clear, speak };
}

const failedSteps = [];
const kept = [];
/** One page: its way there, its pictures, its words. */
async function step(name, h, work) {
  if (ONLY && !ONLY.test(name)) return;
  console.log(name);
  try {
    await work();
  } catch (e) {
    if (e.message === "the window closed by itself") throw e;
    failedSteps.push(name);
    const why = `${e.message.slice(0, 300)}${h ? `; on the page: ${(await h.words("dialog[open]").catch(() => "")) || (await h.words("#front").catch(() => ""))?.slice(0, 300)}` : ""}`;
    check(`${name}: the way there`, why, "it is there");
  }
  await h?.clear().catch(() => {});
}
const named = new Set();
/** Each fault by its words on the first page that has it; on the next ones only how many they are. */
function once(faults, what) {
  const fresh = faults.filter((one) => !named.has(one));
  fresh.forEach((one) => named.add(one));
  const again = faults.length - fresh.length;
  return again ? [...fresh, `${again}${what}, named above`] : fresh;
}
let number = 0;
async function shot(w, name, more = []) {
  await sleep(250);
  // What is under the mouse has a hint and another ground.
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
  const file = `${String(++number).padStart(2, "0")}-${name.toLowerCase().replaceAll(/[^a-z0-9]+/g, "-")}`;
  await w.picture(file);
  await w.picture(`${file}-dark`, true);
  kept.push([file, name]);
  check(`${name}: not one Bulgarian letter of the program`, once(foreign(await w.js(SEEN), more), " Bulgarian texts"), []);
  check(`${name}: no text is cut off`, once(await w.js(CUT), " texts that are cut off"), []);
}

await trial(async () => {
  // On the desktop that is seen „Copy“ in “Secrets” would write into the clipboard of the person there.
  if (seenHere) throw new Error("not with DESK_QUIET_SHOW");
  const one = computer("one");
  // In a trial the program asks only this port for a helper, so nothing goes to Ollama. What it answers is made up.
  const service = createServer((asked, answer) => {
    asked.resume().on("end", () => {
      answer.writeHead(200, { "content-type": "application/x-ndjson" });
      answer.end([{ message: { content: "Done: add(a, b) gives the sum." }, done: false }, { message: { content: "" }, done: true, done_reason: "stop", prompt_eval_count: 40, eval_count: 20 }].map((line) => `${JSON.stringify(line)}\n`).join(""));
    });
  });
  await new Promise((ready) => service.listen(0, "127.0.0.1", ready));
  service.unref();
  /** Names that the program gave in Bulgarian, and that stay. */
  const BG = ["Личен", "Служебен", "Сесия", "Терминал"];
  let w, h;
  const start = async (of, more = {}) => {
    w = await open(of.data, { ...of.path, PROJECT_DESK_TRIAL_HELPER_PORT: String(service.address().port), ...more });
    await w.size(1400, 900);
    h = hands(w);
  };
  const end = async () => {
    w.cross();
    await sleep(600);
    if (await h.has("dialog").catch(() => false)) await w.click(`${CLOSING} [data-do=close-all]`).catch(mayBeGone);
    await w.gone();
  };
  const see = (name, more) => shot(w, name, more);
  const at = (name, work) => step(name, h, work);
  /** A step of which only a part is another page: it is seen under its own name. */
  const page = (name, work, more) => at(name, async () => (await work(), await see(name, more)));

  console.log("The first start in English, on nothing");
  mkdirSync(one.programs, { recursive: true });
  // Of its own: a new computer begins with one account of each program, and the other steps count on four.
  const none = computer("none");
  await start({ ...none, path: { ...none.path, [nameOfPath]: `${process.env.SystemRoot}\\System32` } }, { [FIRST]: "en" });
  await page("First start", () => h.appears("[data-tool=git]"));
  await page("First steps, how to install", async () => {
    await h.press("[data-tool=git] [data-do=how]").catch(() => {});
  });
  await page("First start, the accounts", async () => {
    await h.home("#accounts");
    await h.appears("[data-what=accounts]");
  });
  await w.close();
  check("the language is kept for the next start", readFileSync(join(none.data, "language.txt"), "utf8").trim(), "en");
  prepare(one.data, one.folders, one.programs);
  writeFileSync(join(one.data, "language.txt"), "en");
  speakers(one);
  for (const account of ["claude-work", "claude-personal"]) writeFileSync(join(one.home(account), "received.txt"), "");
  mkdirSync(join(one.data, "tools"), { recursive: true });
  for (const tool of ["desk-secret.exe", "desk-helper.exe", "desk-claude-limits.exe"]) copyFileSync(join(built, tool), join(one.data, "tools", tool));

  await start(one);
  // The four of the trials have the names of a Bulgarian start. Here a person would have given others.
  for (const [account, name] of [["claude-personal", "Personal"], ["claude-work", "Work"], ["codex-personal", "Personal"], ["codex-work", "Work"]]) await h.ask("rename_account", { account, name });
  await w.close();
  await start(one);
  const projects = await w.js(`Object.fromEntries([...document.querySelectorAll("[data-tab]")].map(t=>[t.querySelector(".name").textContent.trim(),t.dataset.tab]))`);
  const [SHOP, MAGAZINE] = ["Shop", "Magazine"].map((n) => projects[n]);
  check("both projects are open", [!!SHOP, !!MAGAZINE], [true, true]);

  console.log("\nThe pages of the overview");
  await page("Overview", () => h.go());
  await page("Appearance", () => w.click("[data-do=look]"));
  await page("Overview, a project is changed", () => h.press(`li[data-project="${SHOP}"] [data-do=change]`));
  await page("Overview, a project is removed", async () => {
    await h.go();
    await h.press(`li[data-project="${MAGAZINE}"] [data-do=ask]`);
  });
  await page("Accounts", async () => {
    await h.home("#accounts");
    await h.appears("[data-what=accounts]");
  });
  await page("Accounts, a new one", () => h.press("[data-do=add-account]"));
  await page("Accounts, another model", () => w.click("input[name=client][value=other-model]"));
  await page("Accounts, one is taken off", async () => {
    await h.home("#accounts");
    await h.press("[data-account-of=codex-work] [data-do=take-off]");
  });
  await page("Accounts, one is forgotten", async () => {
    await h.home("#accounts");
    await h.press("[data-account-of=codex-work] [data-do=forget-account]");
  });
  await page("Limits of all accounts", async () => {
    await h.home("#all-limits");
    await h.appears("[data-what=all-limits]");
  });
  await page("Keys", async () => {
    await h.home("#keys");
    await h.appears("[data-command]");
  });
  await page("Keys, one is changed", () => h.press("[data-command] [data-do=change]"));
  await page("Diagnostics", async () => {
    await h.home("#diagnostics");
    await h.appears("[data-what=version]");
  });
  await page("Diagnostics, the four checks", async () => {
    await w.click("#four");
    await w.until(`!document.querySelector("#four").disabled`);
  });
  await page("Ready messages", async () => {
    await h.home("#messages");
    await h.appears(".messages");
  });
  await page("Ready messages, a new one", () => h.press(".messages [data-do=add]"));
  await page("Ideas, none yet", async () => {
    await h.home("#ideas");
    await h.appears(".ideas");
  });
  await page("A new idea", async () => {
    await h.key("I");
    await h.appears("dialog[data-ideas=new] textarea");
    await w.type("a button for the export");
  });
  await page("Ideas", async () => {
    await h.key("I");
    await h.fill("dialog[data-ideas=new] textarea", "a button for the export");
    await h.enter();
    await h.goes("dialog[data-ideas=new]");
    await h.home("#ideas");
    await h.appears(".ideas [data-idea]");
  });
  await page("Ideas, to a file", async () => {
    await h.press(".ideas [data-idea] [data-do=move]");
    // The list of the projects is under the button.
    await w.until(`[...document.querySelectorAll("[role=menu] button, [role=menuitem]")].some(b=>b.textContent.trim()==="Shop")`);
    await w.js(`[...document.querySelectorAll("[role=menu] button, [role=menuitem]")].find(b=>b.textContent.trim()==="Shop").click()`);
    await h.press(".ideas [data-do=to-file]");
  });
  await page("The day, empty", async () => {
    await h.home("#day");
    await h.appears(".day [data-what=record]");
  });

  console.log("\nSecrets");
  const secret = async (name, value, all) => {
    await h.press(".secrets [data-do=add]");
    await h.fill("dialog [data-field=name]", name);
    await h.fill("dialog [data-field=value]", value);
    await w.click(all ? "dialog [data-whom=all]" : `dialog [data-project="${SHOP}"]`);
  };
  await page("Secrets, none yet", async () => {
    await h.home("#secrets");
    await h.appears("[data-empty]");
  });
  await page("Secrets, a new one", () => secret("Key of the shop", "example-shop-key-not-real"));
  await page("Secrets", async () => {
    if (!(await h.has(".secrets"))) await h.home("#secrets");
    await secret("Key of the shop", "example-shop-key-not-real");
    await h.press("dialog [data-do=act]");
    await h.goes("dialog");
    await secret("Key for all", "example-common-key-not-real", true);
    await h.press("dialog [data-do=act]");
    await h.goes("dialog");
    await w.until(`document.querySelectorAll("[data-secret]").length===2`);
  });
  await page("Secrets, one is copied", async () => {
    await h.press('[data-secret="1"] [data-do=copy]');
    await h.appears("[data-copied]");
  });
  await page("Secrets, one is removed", () => h.press('[data-secret="2"] [data-do=remove]'));
  await page("Secrets, a password", () => h.press("[data-lock] [data-do=lock-on]"));
  await page("Secrets, their use", () => h.press(".secrets [data-do=uses]"));

  console.log("\nThe helpers");
  const FLASH = "mimo-v2.6-flash";
  await page("Helpers, nothing is chosen", async () => {
    await h.home(`li[data-project="${SHOP}"] [data-do=helpers]`);
    await h.appears(".helpers [data-form=choice]");
  });
  await page("Helpers, chosen for the project", async () => {
    await w.click(`[data-model="${FLASH}"] input`);
    await w.js(`(s=>{s.selectedIndex=1;s.dispatchEvent(new Event("change",{bubbles:true}))})(document.querySelector("[name=key]"))`);
    await h.press("[data-do=keep]");
    await w.until(`document.querySelector("[data-said=choice]")?.innerText`);
    await w.click("[name=day]");
    await w.type("0.05");
    await h.press("[data-do=keep-day]");
    await h.appears("[data-spent=read]");
  });
  await page("Ask a helper", async () => {
    await w.click("[name=own-task]");
    await w.type("Write a function that adds two numbers.");
    await h.appears("[data-own-look]");
  });
  await page("Ask a helper, the answer", async () => {
    await h.press("[data-do=own-send]");
    await h.appears("[data-own-answer]");
  });
  await page("Helpers, the line for CLAUDE.md", async () => {
    await w.click(".helpers [data-how] summary");
    await w.js(`document.querySelector(".helpers [data-how]").scrollIntoView({block:"center"})`);
  });

  console.log("\nThe files of a project");
  await page("Files, the tree", async () => {
    await h.go(SHOP);
    await h.appears(".row[data-path]");
  });
  await page("Files, the editor", async () => {
    await h.open("notes/plan.md");
    await w.js(`document.querySelector(".cm-content").focus()`);
    await w.key("End", "End", 35, CTRL);
    await w.type("not saved");
    await w.until(`document.querySelector("footer [data-record]")?.dataset.record==="unsaved"`);
  });
  await page("Files, the menu of one", async () => {
    await h.right(`.row[data-path="notes/plan.md"]`);
    await h.appears("[role=menu]:popover-open [data-menu]");
  });
  await page("Files, the preview", async () => {
    await w.click(".cm-content");
    await h.key("V");
    await sleep(500);
  });
  await page("Files, find inside", async () => {
    await h.key("V");
    await h.press("[data-do=inside]");
    await w.type("VAT");
    await h.enter();
    await h.appears("[data-hit]");
  });
  await page("Files, open quickly", async () => {
    await h.press("[data-do=tree]").catch(() => {});
    await h.key("P", CTRL);
    await h.appears("dialog[open]");
  });
  await page("Files, another program changed one", async () => {
    writeFileSync(join(one.shop, "notes/plan.md"), "# Plan\n\nSomebody else wrote this.\n");
    await w.until(`document.querySelector("footer [data-record]")?.dataset.record==="changed"`);
  });
  await page("Files, a picture", async () => {
    await h.open("pictures/dot.png");
  });
  await page("Changes", async () => {
    await h.press(".wide [data-do=changes]");
    await h.appears("[data-change]");
  });
  await page("Changes, one file", async () => {
    await w.click("[data-change='src/prices.js']");
    await h.appears("[data-both] .cm-content");
  });

  console.log("\nA session of Claude Code in a terminal");
  let terminal;
  await page("A new session", async () => {
    if (await h.has(".wide [data-do=changes][aria-pressed=true]")) await h.press(".wide [data-do=changes]");
    terminal = await w.make("claude-work", "terminal");
    await w.click(".before-start > details summary");
  });
  await page("A session waits for a permission", async () => {
    await h.begin();
    await h.inTerminal();
    await w.line("work");
    await h.mark(terminal, "works");
    await w.line("ask");
    await h.mark(terminal, "waits");
  });
  await at("The title of the window", async () => {
    await sleep(500);
    check("the title of the window, which the taskbar shows, has no Bulgarian letter", LETTER.test(titleOf(w.pid)), false);
    console.log(`     it is ${titleOf(w.pid)}`);
  });
  await page("The menu of a session", () => w.menu(null));
  await page("The question before a session is closed", () => w.menu("close"));
  await page("The question before a session goes for good", () => w.menu("ask"));
  await page("Overview, a session waits", () => h.go());
  await page("The quick choice", async () => {
    await h.key("K", CTRL);
    await h.appears("dialog [role=combobox]");
  });
  await page("The menu of ready messages", async () => {
    await h.go(SHOP);
    await w.choose(terminal);
    await h.key("G");
    await h.appears("dialog[data-what=messages]");
  });
  await page("A plain terminal", async () => {
    await w.click("[data-new=terminal]");
    await h.appears("[data-place] .second, .terminal .xterm");
    await w.until(`/PS .*>$/.test(${screen}.join(""))`);
  });

  console.log("\nA conversation with Claude Code");
  let claude;
  await page("Claude Code, the folder", async () => {
    claude = await w.make("claude-personal", "conversation");
    await h.begin();
    await h.appears("[data-is=trust]");
  });
  await page("Claude Code, before the first message", async () => {
    await h.press("[data-do=trust-yes]");
    await h.ready();
  });
  await page("Claude Code, a request", async () => {
    await h.say("allow");
    await h.appears("[data-request]");
  });
  await at("Claude Code hears a no in English", async () => {
    await h.press("[data-request] [data-do=decline]");
    await h.mark(claude, "over");
    const all = readFileSync(join(one.home("claude-personal"), "record.jsonl"), "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
    const said = all.filter((m) => m.type === "control_response").map((m) => m.response.response?.message).filter(Boolean);
    check("it got a sentence, and in English", [said.length > 0, said.filter((s) => LETTER.test(s))], [true, []]);
  });
  await page("Claude Code, a question", async () => {
    await h.say("question");
    await h.appears("[data-question]");
  });
  await page("Claude Code, tools", async () => {
    await h.press(".panel [data-do=cancel], .panel [data-do=stop]");
    await h.goes("[data-question]");
    await h.ready();
    for (const play of ["tool", "helper"]) {
      await h.say(play);
      await sleep(700);
      await h.mark(claude, "over");
      await h.ready();
    }
    await w.js(`document.querySelectorAll(".panel [data-do=work]").forEach(b=>b.getAttribute("aria-expanded")==="false"&&b.click())`);
  });
  await page("Claude Code, a model", () => h.press(".panel [data-do=model]"));
  await page("Claude Code, who approves", async () => {
    await h.escape();
    await h.press(".panel [data-do=who]");
  });
  await page("Claude Code, the commands", async () => {
    await h.escape();
    await w.click(".panel .write textarea");
    await w.type("/");
    await h.appears("[data-menu=slash], [data-is=commands-list]");
  });
  await page("Claude Code, the details", async () => {
    await h.escape();
    await w.key("KeyA", "a", 65, CTRL);
    await w.key("Delete", "Delete", 46);
    await h.press(".sessions .line [data-do=details]");
  });
  await page("Claude Code, the limit is reached", async () => {
    await h.press(".sessions .line [data-do=details]");
    await h.say("limit-hit");
    await h.mark(claude, "failed");
  });
  await page("Claude Code ended by itself", async () => {
    await h.say("crash");
    await h.appears(`${START}, article .line [data-do=start]`);
  });

  console.log("\nA conversation with Codex");
  let codex;
  await page("Codex, before the first message", async () => {
    codex = await w.make("codex-work", "conversation");
    await h.begin();
    await h.ready();
  });
  await page("Codex, who gives permission", () => h.press("[data-do=who]"));
  await page("Codex, before everything is allowed", async () => {
    await h.press("[data-row][data-who=all]");
    await h.appears("[data-do=all-yes]");
  });
  // The longest name on the button.
  await page("Codex, everything is allowed", async () => {
    await h.press("[data-do=all-yes]");
    await h.appears(".panel [data-is=all-allowed]");
    await h.ready();
  });
  await h.press(".panel [data-is=all-allowed] [data-do=who-person]");
  await h.goes("[data-is=all-allowed]");
  await h.ready();
  for (const [name, play] of [["a command", "ask-command"], ["files", "ask-files"], ["the network", "ask-network"], ["more permissions", "ask-permissions"]])
    await page(`Codex asks for ${name}`, async () => {
      if (await h.has("[data-request]")) await h.press("[data-request] [data-do=decline]");
      await h.goes("[data-request]");
      await h.ready();
      await h.say(play);
      await h.appears("[data-request]");
    });
  await page("Codex, a question", async () => {
    if (await h.has("[data-request]")) await h.press("[data-request] [data-do=decline]");
    await h.goes("[data-request]");
    await h.ready();
    await h.say("ask-question");
    await h.appears("[data-question]");
  });
  await page("Codex, a review", async () => {
    await h.press(".panel [data-do=cancel], .panel [data-do=stop]");
    await h.goes("[data-question]");
    await h.ready();
    await h.press(".panel [data-do=more]");
    await h.press(".panel [data-do=review]");
  });
  await page("Codex, its findings", async () => {
    if (!(await h.has(".panel [data-what=uncommitted]"))) {
      if (!(await h.has(".panel [data-do=review]"))) await h.press(".panel [data-do=more]");
      await h.press(".panel [data-do=review]");
    }
    await h.press(".panel [data-what=uncommitted], .panel .menu [data-what]");
    if (await h.has("[data-do=review-yes]")) await h.press("[data-do=review-yes]");
    await h.appears("[data-finding]");
  });
  await page("Codex, the details", async () => {
    await h.ready();
    await h.press(".sessions .line [data-do=details]");
  });
  await page("Codex, the earlier conversations", async () => {
    await h.press(".sessions .line [data-do=details]");
    await h.press("[data-do=past]");
    await h.appears("[data-is=past]");
  });

  console.log("\nTasks: the program reads the form of a proposal again");
  await page("Tasks, no lead session", async () => {
    if (await h.has("[data-do=past-close]")) await h.press("[data-do=past-close]");
    await h.press(".wide [data-do=tasks]");
    await h.appears(".tasks");
  });
  await page("Tasks, the request", async () => {
    await w.choose(terminal);
    await w.menu("lead");
    await h.press("[data-do=request]");
    await h.appears("[data-field=request]");
    await w.type("Sort the pictures of the shop.");
    const asked = await h.value("[data-field=request]");
    check("the whole request is in English, with the form in it", [LETTER.test(asked), asked.includes("\n=== TASKS ===\nTask: ")], [false, true]);
  });
  await page("Tasks, from an answer in the usual form", async () => {
    await h.press("[data-do=request-cancel]");
    await w.click(".xterm-screen");
    await w.line("answer");
    await w.line("propose");
    await h.mark(terminal, "over");
    await h.press("[data-do=create-tasks]");
    await h.appears('[data-draft="3"]');
  });
  await page("Tasks, the queue", async () => {
    await sleep(500);
    for (let n = 0; n < 4; n++) if (!(await h.value(`[data-draft="${n}"] [data-field=session]`))) await h.pick(`[data-draft="${n}"] [data-field=session]`, 1);
    await h.press("[data-do=approve]");
    await h.appears('[data-task="1"]');
    check("four tasks were read from it", await w.js(`document.querySelectorAll("[data-task]").length`), 4);
  });
  await page("Tasks, a proposal in English", async () => {
    await h.press("[data-view=create]");
    await h.fill("[data-field=proposal]", "=== TASKS ===\nTask: Prices\nGoal: Read the price list.\nResult: A list\nFile: src\nAccepted when: Each price is there\n=== END ===");
    await h.press("[data-do=read]");
    await h.appears('[data-draft="0"]');
    check("it is read, with no fault", [await h.value('[data-draft="0"] [data-field=name]'), await h.has('[data-draft="1"]'), await h.has("[data-is=wrong]")], ["Prices", false, false]);
  });
  await page("Tasks, one of them", async () => {
    await h.press("[data-view=queue]");
    await w.click('[data-task="1"]');
    await h.appears('[data-task-open="1"]');
  });
  await page("Tasks, what a session is given", () => h.press("[data-do=hand-over]"));
  const tasks = (name, what) => w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-tasks|${name}",${JSON.stringify(what)})`);
  await page("Tasks, a result, and what the session says of it", async () => {
    await h.press("[data-do=cancel]");
    // As at a hand-over whose text has arrived: no session is asked for anything here.
    const { Taken: run } = await tasks("take", { number: 1 });
    const { task } = await tasks("task", { number: 1 });
    writeFileSync(join(one.shop, "prices.txt"), "1");
    const proofs = task.accept.map((_, accept) => ({ accept, text: "Counted them: 24" }));
    await tasks("result", { run, outcome: { text: "24 queries", files: ["prices.txt", "."], proofs } });
    await h.appears("[data-do=confirm]");
  });
  await page("Tasks, a file changed after the check", async () => {
    await h.press("[data-do=confirm]");
    await h.appears("[data-is=conditions] .proof");
    writeFileSync(join(one.shop, "prices.txt"), "2");
    await tasks("look", { project: (await tasks("task", { number: 1 })).task.project });
    await h.appears("[data-is=stale]");
  });
  await page("Tasks, the result once more", () => h.press("[data-do=result]"));
  await page("Tasks, files that are not followed", async () => {
    await h.press("[data-do=cancel]");
    await h.press("[data-do=unfollow]");
    await h.appears("[data-is=not-followed]");
  });

  await page("What each session takes of the computer", async () => {
    if (await h.has("[data-do=give], [data-do=cancel]")) await h.press("[data-do=cancel]").catch(() => {});
    await w.click("footer details summary");
    await w.until(`document.querySelector("[data-load=sum] [data-what=part]")?.innerText.includes("%")`);
  });
  await w.click("footer details summary");

  console.log("\nA table: the program reads its paper again");
  let paper;
  const tables = join(one.shop, "shared-tables");
  await page("Table, none yet", async () => {
    if (await h.has("[data-do=give], [data-do=cancel]")) await h.press("[data-do=cancel]").catch(() => {});
    await h.press(".wide [data-do=table]");
    await h.appears(".tables");
  });
  await page("Table, a new one", async () => {
    await h.press(".tables [data-do=new]");
    await h.fill("[data-field=question]", "Where do we begin?");
    for (const id of [terminal, claude]) await w.click(`[data-seat="${id}"]`);
  });
  await page("Table, two at it", async () => {
    await h.press(".tables [data-do=begin]");
    await w.until(`document.querySelector("[data-top]")||document.querySelector("[data-dialog=makers]")`);
    if (await h.has("[data-dialog=makers]")) await h.press("dialog [data-do=act]");
    await h.appears("[data-top]");
    [paper] = readdirSync(tables).filter((n) => n.endsWith(".md"));
  });
  let turn;
  await page("Table, the text of a turn", async () => {
    await h.press('.table [data-seat="0"] [data-do=give]');
    await h.appears("dialog [data-is=text]");
    turn = await h.raw("dialog [data-is=text]");
    check("the whole text for the session is in English", LETTER.test(turn), false);
  });
  await page("Table, a session has its turn", async () => {
    await h.press('.table [data-seat="0"] [data-do=give]');
    await h.press("dialog [data-do=act]");
    await h.appears("[data-is=turn]");
  });
  await page("Table, the turn is over", async () => {
    // The line for the end as the text of the turn itself asks for it.
    const line = /End of turn \d+\./.exec(turn)?.[0];
    check("the text says with which line a turn ends", !!line);
    appendFileSync(join(tables, paper), `\nWe begin with the numbers.\n\n${line}\n`);
    await h.goes(".table [data-is=turn]");
    check("the program has read it from the paper", (await h.words(".table")).includes("We begin with the numbers."));
  });
  await at("The table after a new start", async () => {
    await end();
    await start(one);
    await h.go(SHOP);
    if (!(await h.has(".tables"))) await h.press(".wide [data-do=table]");
    if (!(await h.has("[data-top]"))) await h.press(".tables [data-table]");
    await w.until(`document.querySelector(".table")?.innerText.includes("We begin with the numbers.")`);
    await see("Table, after a new start");
  });

  console.log("\nA project in one file, and back");
  const stick = join(place, "stick");
  mkdirSync(stick);
  const answer = (of, path) => writeFileSync(join(of.data, "dialogs.txt"), `${path ?? ""}\n`);
  const at_ = (name) => w.until(`document.querySelector("dialog")?.dataset.step===${q(name)}`);
  let file;
  await page("Save the project", async () => {
    await h.go();
    await h.press(`li[data-project="${SHOP}"] [data-do=save]`);
    await at_("choose");
  });
  await page("The project is saved", async () => {
    await h.go();
    if (!(await h.has("dialog"))) await h.press(`li[data-project="${SHOP}"] [data-do=save]`);
    await at_("choose");
    answer(one, stick);
    await h.press("dialog [data-do=act]");
    await at_("done");
    [file] = readdirSync(stick);
    console.log(`     ${file}`);
    check("the name of the file has no Bulgarian letter", LETTER.test(file), false);
  });
  await page("The day", async () => {
    await h.home("#day");
    await h.appears(".day [data-what=record]");
    await sleep(800);
  });
  await page("The end of the day", async () => {
    await h.home("#ending");
    await h.appears(".ending [data-what=count]");
    await w.js(`document.querySelector(".ending footer details").open=true`);
  });
  await page("The question at the end", async () => {
    await h.go(SHOP);
    await w.click("[data-new=terminal]");
    await w.until(`/PS .*>$/.test(${screen}.join(""))`);
    w.cross();
    await h.appears(CLOSING);
  });
  await end();

  /** Takes a project from a file that was written on another computer. */
  const known = async (of, path) => {
    await h.home("#bring");
    await at_("file");
    answer(of, path);
    await h.press("dialog [data-do=choose]");
    await at_("checked");
    check("it is known as a file of a project", await h.has("dialog [data-problem]"), false);
  };

  console.log("\nAnother computer, which speaks Bulgarian: it knows the file that was made in English");
  const two = computer("two");
  prepare(two.data, two.folders, two.programs);
  speakers(two);
  await start(two);
  await at("The file from the English program", () => known(two, join(stick, file)));

  console.log("\nData that were made in Bulgarian");
  let talk;
  const shopOfTwo = await w.js(`[...document.querySelectorAll("[data-tab]")].find(t=>t.querySelector(".name").textContent.trim()==="Shop").dataset.tab`);
  await at("A conversation in Bulgarian, with tools and a refusal", async () => {
    await h.go(shopOfTwo);
    talk = await w.make("claude-personal", "conversation");
    await h.begin();
    await h.press("[data-do=trust-yes]");
    await h.ready();
    for (const play of ["tool", "allow"]) {
      await h.say(play);
      if (play === "allow") {
        await h.appears("[data-request]");
        await h.press("[data-request] [data-do=decline]");
      }
      await sleep(700);
      await h.mark(talk, "over");
      await h.ready();
    }
    await h.ask("plugin:desk-secrets|keep", { number: null, draft: { name: "Key for all", value: "example-common-key-not-real", all: true, projects: [], ask: false } });
  });
  const bgStick = join(place, "stick 2");
  mkdirSync(bgStick);
  await at("A file from the Bulgarian program", async () => {
    await h.go();
    await h.press(`li[data-project="${shopOfTwo}"] [data-do=save]`);
    await at_("choose");
    answer(two, bgStick);
    await h.press("dialog [data-do=act]");
    await at_("done");
  });
  /** The words of these pages, without what the time changes. */
  const WAYS = [
    ["overview", () => h.go()],
    ["accounts", () => h.home("#accounts")],
    ["secrets", () => h.home("#secrets")],
    ["keys", () => h.home("#keys")],
    ["ideas", () => h.home("#ideas")],
    ["the conversation", async () => (await h.go(shopOfTwo), await w.choose(talk), await sleep(500))],
  ];
  const read = async () => {
    const all = {};
    for (const [name, way] of WAYS) {
      await way();
      await sleep(500);
      all[name] = (await w.js(SEEN)).map(({ what, text }) => `${what}: ${text}`).filter((t) => !/\d\d:\d\d|\b\d+ (мин|сек|min|sec)/.test(t));
    }
    return all;
  };
  const change = async (language) => {
    await h.go();
    check(`one press in the look, and the page is in ${language} with no new start`, [await h.speak(language), await w.js("document.documentElement.lang")], [true, language]);
  };
  await at("To English and back", async () => {
    await change("bg");
    const before = await read();
    // From a language to the same one shows nothing: this is the press that is tried.
    await change("en");
    for (const [name, way] of WAYS) {
      await way();
      // What Claude heard then, in the language of then, is in its answer.
      await see(`From Bulgarian data, ${name}`, [...BG, "Човекът отказа, без да каже защо."]);
    }
    check("the names that were made in Bulgarian stay", (await h.words("body")).includes("Сесия"));
    await change("bg");
    const after = await read();
    for (const [name] of WAYS) {
      const gone = before[name].filter((t) => !after[name].includes(t));
      check(`back in Bulgarian, ${name}: every word is as it was`, gone, []);
    }
  });
  await end();

  console.log("\nAgain in English, and a session asks for a secret");
  const asks = join(one.programs, "asks");
  const real = join(one.programs, "real");
  mkdirSync(real);
  for (const name of ["claude.exe", "desk-claude-stand-in.exe", "desk-claude-plays.exe"]) renameSync(join(one.programs, name), join(real, name));
  const plays = join(built, "desk-secret-stand-in.exe");
  for (const name of ["claude.exe", "desk-claude-stand-in.exe"]) copyFileSync(plays, join(one.programs, name));
  const tool = join(place, "shop.exe");
  copyFileSync(plays, tool);
  await start(one);
  let pid;
  await page("A question for a secret", async () => {
    await h.go(SHOP);
    await w.make("claude-work", "terminal");
    await h.begin();
    await h.inTerminal();
    for (let i = 0; i < 200 && !pid; i++, await sleep(50)) pid = existsSync(asks) && parseInt(readdirSync(asks).find((n) => /^\d+\.json$/.test(n)) ?? "");
    const order = join(asks, `${pid}-1`);
    writeFileSync(`${order}.new`, JSON.stringify({ program: "desk-secret", arguments: ["run", "--as", "KEY=Key of the shop", "--", tool, "say", "KEY"] }));
    renameSync(`${order}.new`, `${order}.order`);
    await h.appears("[data-question]");
    await w.until(`document.querySelector("[data-question]").dataset.ready==="true"`);
  });
  await page("Secrets, a use after the answer", async () => {
    await w.js(`document.querySelector("[data-question] [data-end-of-command]").scrollIntoView({block:"nearest"})`);
    await w.until(`document.querySelector("[data-question]").dataset.read==="true"`);
    await h.press("[data-question] [data-do=once]");
    await h.goes("[data-question]");
    await sleep(800);
    await h.home("#secrets");
    await h.press(".secrets [data-do=uses]");
    await h.appears("[data-use]").catch(() => sleep(300));
  });
  await page("A question for a helper", async () => {
    await h.go(SHOP);
    const task = join(place, "task.md");
    writeFileSync(task, "Write a function that adds two numbers.");
    const order = join(asks, `${pid}-2`);
    writeFileSync(`${order}.new`, JSON.stringify({ program: "desk-helper", arguments: ["ask", "--model", FLASH, "--task", task, "--most", "1000"] }));
    renameSync(`${order}.new`, `${order}.order`);
    await h.appears("[data-question]");
    await w.until(`document.querySelector("[data-question]").dataset.ready==="true"`);
  });
  await page("Import a project", async () => {
    await h.home("#bring");
    await at_("file");
  });
  await page("Import a project, a file from the Bulgarian program", () => known(one, join(bgStick, readdirSync(bgStick)[0])));
  await page("Import a project, the choices", async () => {
    await known(one, join(bgStick, readdirSync(bgStick)[0]));
    const into = join(place, "taken");
    mkdirSync(into, { recursive: true });
    answer(one, into);
    await h.press("dialog [data-do=folder]");
    await at_("choices");
  }, BG);
  await end();

  if (process.argv[2]) writeFileSync(join(process.argv[2], "pages.md"), `# The pages of the program in English\n\n${kept.map(([f, name]) => `- ${name}: [light](${f}.png), [dark](${f}-dark.png)`).join("\n")}\n`);
  console.log(`\n${kept.length} pages in light and in dark${failedSteps.length ? `; not reached: ${failedSteps.join("; ")}` : ""}`);
});
