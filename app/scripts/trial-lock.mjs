// „Тайни“ locked with a password, in the main window: `npm run trial:lock`. The keys and the passwords are
// made up, a stand-in plays Claude Code (see trial-secret-use.mjs), and the window is on a desktop that
// nobody sees. That Windows is locked is played: the message of Windows is sent to the window that hears it,
// and nothing is locked. What the library does by itself is tried in crates/desk-secrets/tests/lock.rs.
//   node scripts/trial-lock.mjs [folder for pictures]
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { began, built, check, desktop, family, left, open, place, prepare, screen, seenHere, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const CTRL_SHIFT = 10;
const [SHOP, NEW] = ["example-shop-key-not-real", "example-new-key-not-real"];
const [PASSWORD, OTHER] = ["четири къси думи тук", "пет други къси думи там"];
const WRONG = "това не е паролата";
const SECRET = [SHOP, NEW, PASSWORD, OTHER];
const START = "article [data-do=start]";
const QUESTION = "[data-question]";

const filesIn = (at) => readdirSync(at, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? filesIn(join(at, e.name)) : [join(at, e.name)]));
const shapes = (words) => words.flatMap((v) => [Buffer.from(v), Buffer.from(v, "utf16le"), Buffer.from(Buffer.from(v).toString("base64").slice(0, -4))]);

await trial(async () => {
  // On the desktop that is seen „Копирай“ would write into the clipboard of the person there.
  if (seenHere) throw new Error("not with DESK_QUIET_SHOW");
  const [data, folders, programs, commands] = ["данни", "Моите проекти", "програми", "команди"].map((n) => join(place, n));
  for (const name of ["Магазин", "Списание"]) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  const real = join(programs, "real");
  for (const folder of [real, commands, join(data, "tools")]) mkdirSync(folder);
  renameSync(join(programs, "claude.exe"), join(real, "claude.exe"));
  const plays = join(built, "desk-secret-stand-in.exe");
  copyFileSync(plays, join(programs, "claude.exe"));
  const shop = join(commands, "shop.exe");
  copyFileSync(plays, shop);
  copyFileSync(join(built, "desk-secret.exe"), join(data, "tools/desk-secret.exe"));
  writeFileSync(join(data, "profiles/claude-work/stand-in.txt"), "started commands remembers");
  // With it the stand-in writes down every key that it gets.
  const typed = join(data, "profiles/claude-work/received.txt");
  writeFileSync(typed, "");
  const received = () => readFileSync(typed, "utf8");

  // ---------------------------------------------------------------- the session, from inside
  const asks = join(programs, "asks");
  const known = new Set();
  const comes = async () => {
    for (let i = 0; i < 400; i++) {
      const [name] = existsSync(asks) ? readdirSync(asks).filter((n) => /^\d+\.json$/.test(n) && !known.has(n)) : [];
      if (name) {
        known.add(name);
        return { pid: parseInt(name), orders: 0 };
      }
      await sleep(50);
    }
    throw new Error("no session with a word came");
  };
  const wants = (session, ...command) => {
    const name = join(asks, `${session.pid}-${++session.orders}`);
    writeFileSync(`${name}.new`, JSON.stringify({ program: "desk-secret", arguments: ["run", "--as", "KEY=Ключ за магазина", "--", shop, "say", "KEY", ...command] }));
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
  const works = (got) => [got.code, got.output.includes("plain [Ключ за магазина]"), SECRET.some((v) => `${got.output}${got.errors}`.includes(v))];

  // ---------------------------------------------------------------- the window, from outside
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const openIt = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await openIt();
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const press = async (selector) => {
    await w.until(`(e=>e&&!e.disabled&&e.getAttribute("aria-disabled")!=="true")(document.querySelector(${q(selector)}))`);
    await w.click(selector);
  };
  const put = async (box, field, value) => {
    const at = `${box} [data-field=${field}]`;
    await w.click(at);
    await w.js(`document.querySelector(${q(at)}).select()`);
    await w.type(value);
  };
  const active = () => w.js(`(e=>e.dataset.field??(e.closest(".terminal")?"the terminal":e.dataset.do??e.tagName))(document.activeElement)`);
  const hold = async (selector, during) => {
    const [x, y] = await w.js(`(()=>{const b=document.querySelector(${q(selector)}).getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
    const mouse = (type, buttons) => w.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
    await mouse("mousePressed", 1);
    await during();
    await mouse("mouseReleased", 0);
  };
  const byKey = () => w.key("KeyT", "T", 84, CTRL_SHIFT);
  const state = () => w.js(`document.querySelector("[data-lock]")?.dataset.lock ?? null`);
  const is = (what) => appears(`[data-lock=${what}]`);
  const row = (what) => `[data-secret="1"] [data-do=${what}]`;
  const problem = () => words("dialog [data-problem]");
  const [UNLOCK, ON, CHANGE, OFF, HELLO, FORM] = ["unlock", "lock-on", "lock-change", "lock-off", "lock-hello", "form"].map((name) => `dialog[data-dialog=${name}]`);
  const file = join(data, "secrets.desk");
  const version = () => readFileSync(file, "latin1").split("\n")[0];
  const copied = () => (existsSync(join(data, "copied.txt")) ? readFileSync(join(data, "copied.txt"), "utf8").split(" ")[0] : null);
  const onPage = `(()=>{const all=document.documentElement.outerHTML+[...document.querySelectorAll("input,textarea")].map(e=>e.value).join("\\n");return ${q(SECRET)}.filter(v=>all.includes(v))})()`;
  const unlock = async (password = PASSWORD) => {
    await appears(UNLOCK);
    await put(UNLOCK, "password", password);
    await press(`${UNLOCK} [data-do=act]`);
  };
  const end = async () => {
    const all = family(w.pid);
    w.cross();
    await sleep(500);
    if (await has("dialog").catch(() => false)) void w.click("[data-do=close-all]").catch(() => {});
    await w.gone();
    check("nothing of the window is left", await left(all, 60_000), []);
  };

  console.log("Off at first");
  await byKey();
  await appears(".secrets [data-do=add]:not(:disabled)");
  await press(".secrets [data-do=add]");
  await put(FORM, "name", "Ключ за магазина");
  await put(FORM, "value", SHOP);
  await w.click("dialog [data-whom=chosen]");
  await w.click(`dialog [data-project="1"]`);
  await press(`${FORM} [data-do=act]`);
  await goes("dialog");
  check("there is no lock, and the file is one that 0.4.0 opens", [await state(), version()], ["off", "project-desk-secrets 1"]);

  console.log("It is switched on");
  await press("[data-do=lock-on]");
  await appears(ON);
  check("what is locked, and why, stands first", (await words(`${ON} [data-what=locks]`)).startsWith("Заключват се самите ключове"));
  await put(ON, "new", PASSWORD);
  await put(ON, "again", PASSWORD);
  check("not before he has said that a forgotten password is lost", await w.js(`document.querySelector("${ON} [data-do=act]").disabled`));
  await w.click(`${ON} [data-field=understood]`);
  await w.picture("01-switch-on");
  await w.picture("01-switch-on-dark", true);
  await put(ON, "again", OTHER);
  await press(`${ON} [data-do=act]`);
  await appears("dialog [data-problem]");
  check("two that differ change nothing", [await problem(), version()], ["Двете пароли са различни.", "project-desk-secrets 1"]);
  await put(ON, "new", "къса");
  await put(ON, "again", "къса");
  await press(`${ON} [data-do=act]`);
  await w.until(`document.querySelector("dialog [data-problem]")?.innerText.includes("къса")`);
  check("nor does a short one", version(), "project-desk-secrets 1");
  await put(ON, "new", PASSWORD);
  await put(ON, "again", PASSWORD);
  await press(`${ON} [data-do=act]`);
  await goes("dialog");
  await is("locked");
  check("then it is locked, and the file says so", [version(), (await words("[data-news]")).startsWith("Готово. Ключовете вече се отварят с паролата.")], ["project-desk-secrets 2", true]);
  check("the name is still there, and no copy without the lock", [await words("[data-secret] [data-name]"), readdirSync(data).filter((n) => n.startsWith("secrets.")).sort()], ["Ключ за магазина", ["secrets.desk", "secrets.lock"]]);
  await w.picture("02-locked");
  await w.picture("02-locked-dark", true);

  console.log("The password, before what he pressed is done");
  await press(row("copy"));
  await appears(UNLOCK);
  check("the keyboard is in the field", await active(), "password");
  await unlock(WRONG);
  await appears("dialog [data-problem]");
  check("a wrong one: said, the field is empty, nothing is copied", [await problem(), await w.js(`document.querySelector("${UNLOCK} [data-field=password]").value`), copied()], ["Паролата не е тази.", "", null]);
  await w.picture("03-wrong");
  await unlock();
  await goes("dialog");
  for (let i = 0; i < 100 && copied() !== "holds"; i++) await sleep(50);
  check("the right one: the copy is made without a second press", [await state(), copied()], ["open", "holds"]);
  await press("[data-do=clear]");
  await hold(row("show"), async () => {
    await appears("[data-value]");
    check("open: it is shown while it is held", await words("[data-value]"), SHOP);
  });
  await w.picture("04-open");
  await press("[data-do=lock-now]");
  await is("locked");
  await press(row("show"));
  await appears(UNLOCK);
  await w.key("Escape", "Escape", 27);
  await goes("dialog");
  check("„Заключи сега“, and Escape gives nothing", [await state(), await w.js(onPage)], ["locked", []]);

  console.log("Windows is locked while he writes a new one");
  await press(".secrets [data-do=add]");
  await unlock();
  await appears(FORM);
  await put(FORM, "name", "Втори");
  await put(FORM, "value", NEW);
  desktop(w.pid, "LockSession");
  await press(`${FORM} [data-do=act]`);
  await appears(UNLOCK);
  check("saving asks for the password again, over what he wrote", await has(FORM));
  await unlock();
  await goes("dialog");
  await w.until(`document.querySelectorAll("[data-secret]").length===2`);
  check("and nothing of it is lost", await state(), "open");
  desktop(w.pid, "Suspend");
  await w.js(`window.dispatchEvent(new Event("focus"))`);
  await is("locked");
  check("a sleep locks it too", await state(), "locked");

  console.log("A session asks while it is locked");
  await byKey();
  await goes(".secrets");
  await w.click(`[data-tab="1"] .name`);
  await w.make("claude-work", "terminal"); // session 1
  await press(START);
  await w.until(`${standing(1)}.startsWith("пусната") && ${began} && ${screen}.some(r=>r.includes("[takes a paste]"))`);
  const session = await comes();
  const line = () => w.js(`document.querySelector("${QUESTION} [data-opening]")?.innerText.replace(/\\s+/g," ").trim() ?? null`);
  /** Reads the command to its end, as he must, and answers. */
  const say = async (what) => {
    await w.until(`document.querySelector("${QUESTION}")?.dataset.ready==="true"`);
    await w.js(`document.querySelector("${QUESTION} [data-end-of-command]").scrollIntoView({block:"nearest"})`);
    await w.until(`document.querySelector("${QUESTION}").dataset.read==="true"`);
    await press(`${QUESTION} [data-do=${what}]`);
  };
  await w.click(".terminal");
  let answer = wants(session);
  await appears(QUESTION);
  check("the question comes as always, without a field", [await line(), await active()], [null, "the terminal"]);
  await say("once");
  await appears("[data-opening]");
  check("after his yes the field stands in the same box, and nothing has run", [await active(), existsSync(answer), (await line()).startsWith("Напиши паролата на „Тайни“")], ["password", false, true]);
  await w.picture("05-password-in-the-question");
  await w.picture("05-password-in-the-question-dark", true);
  await w.type(WRONG);
  await w.key("Enter", "Enter", 13);
  await appears("[data-opening] [data-problem]");
  check("a wrong one is no „Не“: the question waits on", [await words("[data-opening] [data-problem]"), existsSync(answer), await active()], ["Паролата не е тази.", false, "password"]);
  await press("[data-opening] [data-do=back]");
  await goes("[data-opening]");
  check("the way back is to the same question", await has(`${QUESTION} [data-do=once]`));
  await say("until-the-end");
  await appears("[data-opening]");
  const before = received();
  await w.type(PASSWORD);
  await w.key("Enter", "Enter", 13);
  await goes(QUESTION);
  check("the right one: it runs, and shows no value", works(await done(answer)), [0, true, false]);
  check("nothing of the password went into the terminal", [received(), await active()], [before, "the terminal"]);

  console.log("Allowed until the end, and locked");
  desktop(w.pid, "LockSession");
  check("the same command goes on without a question", works(await done(wants(session))), [0, true, false]);
  check("and nobody was asked", await has(QUESTION), false);
  await byKey();
  await is("locked");
  check("the page counts it", await words("[data-stays]"), "1 ключ се ползва от сесии и след заключването.");
  await w.picture("06-locked-in-use");
  await byKey();
  await goes(".secrets");
  await w.click(".corner [data-do=take-back]").catch(() => {});
  await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-secret-use|take_back",{session:"session-1",secrets:[1]}).then(()=>1)`);

  console.log("The session ends while he types");
  await w.click(".terminal");
  answer = wants(session, "more");
  await appears(QUESTION);
  await say("once");
  await appears("[data-opening]");
  await w.type(PASSWORD.slice(0, 9));
  process.kill(session.pid);
  await appears("[data-opening][data-gone]");
  await w.type(PASSWORD.slice(9));
  await w.key("Enter", "Enter", 13);
  await sleep(300);
  check("the box stays, says so and takes the keys", [await words("[data-says-gone]"), await active()], ["Сесията вече не чака. Нищо не е дадено.", "password"]);
  await w.picture("07-the-session-is-gone");
  check("and nothing of it went anywhere else", [received(), await w.js(`${screen}.join("").includes(${q(PASSWORD.slice(9))})`)], [before, false]);
  await press("[data-opening] [data-do=close]");
  await goes(QUESTION);

  console.log("After a new start of the program");
  await end();
  w = await openIt();
  await byKey();
  await is("locked");
  await press("[data-do=lock-change]");
  await put(CHANGE, "old", WRONG);
  await put(CHANGE, "new", OTHER);
  await put(CHANGE, "again", OTHER);
  await press(`${CHANGE} [data-do=act]`);
  await appears("dialog [data-problem]");
  check("another password only with the one of now", await problem(), "Паролата не е тази.");
  await put(CHANGE, "old", PASSWORD);
  await put(CHANGE, "new", OTHER);
  await put(CHANGE, "again", OTHER);
  await press(`${CHANGE} [data-do=act]`);
  await goes("dialog");
  await is("locked");
  await press("[data-do=unlock]");
  await unlock(PASSWORD);
  await appears("dialog [data-problem]");
  check("the old one opens nothing", await problem(), "Паролата не е тази.");
  await unlock(OTHER);
  await goes("dialog");
  await is("open");

  // On a desktop that nobody sees a stand-in signs, and the one of Windows is never asked.
  console.log("Windows Hello beside the password, with a stand-in");
  const signer = (does) => writeFileSync(join(data, "hello.txt"), does);
  const switchOn = async () => {
    await put(HELLO, "old", OTHER);
    await press(`${HELLO} [data-do=act]`);
  };
  await press("[data-do=hello-on]");
  await appears(HELLO);
  await w.picture("09-hello");
  await w.picture("09-hello-dark", true);
  await switchOn();
  await appears("dialog [data-problem]");
  check("where there is none it is said, and the password stays", await problem(), "Windows Hello на този компютър не става за това. Остава паролата.");
  signer("differs");
  await switchOn();
  await appears("dialog [data-problem]");
  check("nor is it switched on when it would not open later", await problem(), "Windows Hello на този компютър не става за това. Остава паролата.");
  signer("signs");
  await switchOn();
  await goes("dialog");
  await appears("[data-do=hello-off]");
  await press("[data-do=lock-now]");
  await is("locked");
  await press(row("copy"));
  await appears(UNLOCK);
  await w.picture("10-unlock-with-hello");
  signer("cancel");
  await press(`${UNLOCK} [data-do=hello]`);
  await appears("dialog [data-problem]");
  check("closed by him: the password is asked for", [await problem(), await state()], ["Windows Hello не отвори ключовете. Напиши паролата.", "locked"]);
  signer("signs");
  await press(`${UNLOCK} [data-do=hello]`);
  await goes("dialog");
  await is("open");
  for (let i = 0; i < 100 && copied() !== "holds"; i++) await sleep(50);
  check("signed: it is open, and the copy is made", copied(), "holds");
  await press("[data-do=clear]");
  await press("[data-do=lock-change]");
  await w.click(`${CHANGE} [data-field=instead]`);
  check("a forgotten password: the old one is not asked for", await has(`${CHANGE} [data-field=old]`), false);
  await put(CHANGE, "new", PASSWORD);
  await put(CHANGE, "again", PASSWORD);
  await w.picture("11-forgotten");
  await press(`${CHANGE} [data-do=act]`);
  await goes("dialog");
  await is("locked");
  check("after another password Windows Hello is off", await has("[data-do=hello-on]"));
  // Back, for what comes below.
  await press("[data-do=lock-change]");
  await put(CHANGE, "old", PASSWORD);
  await put(CHANGE, "new", OTHER);
  await put(CHANGE, "again", OTHER);
  await press(`${CHANGE} [data-do=act]`);
  await goes("dialog");
  await is("locked");

  console.log("What is on the disk");
  const looks = shapes(SECRET);
  const held = [];
  const found = filesIn(place).filter((at) => {
    try {
      const all = statSync(at).size < 200e6 ? readFileSync(at) : Buffer.alloc(0);
      return looks.some((one) => all.includes(one));
    } catch {
      held.push(at);
      return false;
    }
  });
  // The orders and the answers of this trial hold neither a value nor a password.
  check("no key and no password in any file, those of WebView2 too", found, []);
  await end();
  check("nor in those that the window held open", held.filter((at) => existsSync(at) && looks.some((one) => readFileSync(at).includes(one))), []);
  w = await openIt();
  await byKey();
  await is("locked");
  await press("[data-do=lock-off]");
  await put(OFF, "old", OTHER);
  await w.picture("08-remove");
  await press(`${OFF} [data-do=act]`);
  await goes("dialog");
  await is("off");
  check("without the password the file is again one that 0.4.0 opens", version(), "project-desk-secrets 1");
  await hold(row("show"), async () => {
    await appears("[data-value]");
    check("with the same key", await words("[data-value]"), SHOP);
  });

  console.log("A forgotten password");
  await press("[data-do=lock-on]");
  await put(ON, "new", PASSWORD);
  await put(ON, "again", PASSWORD);
  await w.click(`${ON} [data-field=understood]`);
  await press(`${ON} [data-do=act]`);
  await goes("dialog");
  await press("[data-do=unlock]");
  await press(`${UNLOCK} [data-do=forgot]`);
  await appears("dialog[data-dialog=forgotten]");
  await w.picture("09-forgotten");
  await press("dialog [data-do=act]");
  await goes("dialog");
  await appears("[data-empty]");
  check("a new file is begun, and the old one is put aside", [await state(), existsSync(join(data, "secrets.locked-1.desk"))], ["off", true]);
});
