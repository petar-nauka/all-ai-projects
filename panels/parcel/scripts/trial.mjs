// Works in the built trial window as a person would, on a desktop of Windows that nobody sees: two
// made-up computers, each with its data folder, and a folder that plays the disk between them. The
// library, the files, Git and the sudden end are real; the dialogs of Windows, the clipboard, the
// database and the faults of the disk are played.
//   npm run trial -- [folder for pictures]
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { forms } from "../../files/scripts/forms.mjs";
import { contrast, SEVEN_THEMES, wear } from "../../files/scripts/looks.mjs";
import { colours, THEMES } from "../../terminal/scripts/colours.mjs";
import { checks } from "../../terminal/scripts/wait.mjs";
import { SIGNS } from "./signs.mjs";
import { leftOver, open } from "./window.mjs";
import { NAME } from "../../../words/both.ts";

const pictures = process.argv[2] && resolve(process.argv[2]);
if (pictures) mkdirSync(pictures, { recursive: true });
const all = checks();
const { check } = all;
const part = (name) => console.log(`\n${name}`);
const q = JSON.stringify;
const SHOP = "Пробен магазин";
const PLAN = "бележки/план.md";
const TYPED = "made-up-example-77";

let w = await open(pictures);
const js = (what) => w.js(what);
const text = (selector) => js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim() ?? null`);
const has = (selector) => js(`!!document.querySelector(${q(selector)})`);
const list = (selector, what = "e.innerText.trim()") => js(`[...document.querySelectorAll(${q(selector)})].map(e=>${what})`);
const step = () => js(`document.querySelector("dialog")?.dataset.step ?? null`);
const press = (what) => w.click(`dialog [data-do=${q(what)}]`);
const problem = () => text("dialog [data-problem]");
const at = (name) => w.until(`document.querySelector("dialog")?.dataset.step===${q(name)}`);
const box = async (selector, on) => {
  if ((await js(`document.querySelector(${q(selector)}).checked`)) !== on) await w.click(selector);
};
const pick = (selector, value) => js(`(()=>{const e=document.querySelector(${q(selector)});e.value=${q(value)};e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
const call = (what, how = {}) => js(`window.__TAURI_INTERNALS__.invoke(${q(what)},${q(how)})`);
const disk = async (kind) => {
  await call("disk", { kind });
  await w.until(`document.querySelector("#disk").value===${q(kind)}`);
};
/** What the next dialog of Windows answers: a path in the folder of the trial, or that it was closed. */
const answer = (path) => call("answer", { path: path?.replaceAll("/", "\\") ?? null });
const seen = () => call("seen");
const asked = async () => (await seen()).asked.at(-1);
const computer = async (which) => {
  await pick("#computer", String(which));
  await w.until(`document.querySelector("#place").dataset.computer===${q(String(which))}`);
};
const NAMES = ["ПЪРВИ", "ВТОРИ"];
const root = (which, ...rest) => join(w.place, NAMES[which], ...rest);
const folder = (which, ...rest) => root(which, "Проекти", SHOP, ...rest);
const read = (which, file) => (existsSync(folder(which, file)) ? readFileSync(folder(which, file), "utf8") : null);
const stick = (...rest) => join(w.place, "флашка", ...rest);
const files = (from) => readdirSync(from, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(join(from, e.name)) : [join(from, e.name)]));
const closed = () => w.until(`!document.querySelector("dialog,[data-folded]")`);
/** Saves a project of the computer that is in front into this file, with the usual ticks. */
async function save(name, of = "") {
  await w.click(`${of} [data-open=save]`);
  await at("choose");
  await answer(`флашка/${name}`);
  await press("act");
  await at("done");
  await press("close");
  await closed();
}
/** Opens „Вземи проект“ with this file, until it is read. */
async function choose(name, which = "bring") {
  await w.click(`[data-open=${which}]`);
  await answer(`флашка/${name}`);
  await press("choose");
}
/** The list of what a bringing changed, by the titles of its parts. */
const did = async () => Object.fromEntries(await js(`[...document.querySelectorAll("[data-came] [data-did]")].map(s=>[s.querySelector("h3").innerText,[...s.querySelectorAll("li")].map(l=>l.innerText)])`));
const row = (name, what = "") => `[data-line=${q(name)}] ${what}`.trim();
const rows = (group) => js(`[...document.querySelectorAll('[data-group="${group}"] [data-line]')].map(e=>e.dataset.line+" "+e.dataset.take)`);

try {
  part("Before the projects are shown");
  await check("the first computer has the made-up project", () => list("main section strong"), [SHOP]);
  await check("nothing was cut, so nothing is said", () => has("dialog"), false);
  await w.click("[data-open=bring]");
  await at("file");
  await check("nothing was replaced yet, so no line says it", () => has("[data-before]"), false);
  await press("cancel");
  await closed();

  part("„Запази проекта“: what goes in, and how large it is");
  await w.click("[data-open=save]");
  await at("choose");
  await check("for which project", () => text("dialog h2"), `Запази „${SHOP}“`);
  await check("the ticks as they are by themselves", () => list("dialog [data-tick]", "e.dataset.tick+' '+e.checked"), ["files true", "git true", "records false", "lock false"]);
  await check("what looks like a key is off, each with its own tick", () => list("[data-list=keys]", "e.dataset.path+' '+e.checked"), [".env false", "ключове/server.key false"]);
  await check("what programs make again is off", () => list("[data-list=again]", "e.dataset.path+' '+e.checked"), ["node_modules false"]);
  const size = () => text("[data-size]");
  await check("the size is said before he presses", async () => /^Файлът ще е най-много 6(,\d)? MB\.$/.test(await size()));
  await w.picture("01-save-light");
  const usual = await size();
  await w.click("dialog details summary");
  await box("[data-path='снимки']", false);
  await check("without the largest folder it is small", async () => /^Файлът ще е най-много [\d,]+ KB\.$/.test(await size()));
  await w.picture("02-save-ticks-light");
  await box("[data-path='снимки']", true);
  await check("and as before with it", size, usual);
  await box("[data-tick=files]", false);
  await check("only the texts of the sessions", async () => /^Файлът ще е най-много \d+(,\d)? KB\.$/.test(await size()));
  await check("then nothing is asked of the files", () => has("[data-list]"), false);
  await box("[data-tick=files]", true);
  await answer(null);
  await press("act");
  await check("the dialog of Windows gets a name with the project and the hour", async () => new RegExp(`^place Пробен магазин \\(${NAME} 20\\d\\d-\\d\\d-\\d\\d \\d\\d-\\d\\d\\)\\.zip$`).test(await asked()));
  await check("closed: the ticks are still there, and nothing is written", async () => [await step(), readdirSync(stick())], ["choose", []]);
  await answer(`ПЪРВИ/Проекти/${SHOP}/копие.zip`);
  await press("act");
  await check("a place in the project itself is refused", async () => (await problem())?.startsWith("Това място е в самата папка на проекта."));
  await answer("флашка/първо.zip");
  await press("act");
  await at("done");
  await check("saved and checked", async () => /^Запазен и проверен: [56],\d MB\.$/.test(await text("[data-saved]")));
  await check("the file is there, and no other", () => readdirSync(stick()), ["първо.zip"]);
  await w.click("[data-left-out] summary");
  await check("what stayed out, and why", () => list("[data-why]", "e.dataset.why+': '+[...e.querySelectorAll('li')].map(l=>l.innerText).join(', ')"), ["key: .env, ключове/server.key", "madeAgain: node_modules", "login: auth.json", "gitProgram: .git/config: user.email, .git/config: user.name"]);
  await w.picture("03-saved-light");
  await press("show");
  await check("„Покажи файла“", asked, "show първо.zip");
  await press("close");
  await closed();

  part("While it is written: the corner, the other work, a stop");
  await disk("slow");
  await w.click("[data-open=save]");
  await at("choose");
  await answer("флашка/бавно.zip");
  await press("act");
  await at("saving");
  await check("how far it is", async () => /^[1-9]\d?%$/.test(await js(`document.querySelector("[data-far]").dataset.far`)));
  await w.picture("04-saving-light");
  await press("fold");
  await check("folded into one line, with no question over the window", async () => [await has("dialog"), await has("[data-folded]")], [false, true]);
  await w.click("#other");
  await w.send("Input.insertText", { text: "пиша в друг проект" });
  await check("he works on meanwhile", () => js(`document.querySelector("#other").value`), "пиша в друг проект");
  const waited = await js(`(async()=>{const all=[];for(let i=0;i<40;i++){const t=performance.now();await window.__TAURI_INTERNALS__.invoke("other");all.push(performance.now()-t)}return Math.max(...all)})()`);
  check(`the program answers the rest of the window: 40 questions, the slowest ${waited.toFixed(0)} ms`, waited < 250);
  await check("and it is still being written", () => js(`document.querySelector("[data-folded]")?.dataset.step`), "saving");
  await w.picture("05-folded-light");
  await w.click("[data-do=unfold]");
  await press("stop");
  await check("a stop: said, and nothing is left on the disk", async () => [await step(), await problem(), readdirSync(stick())], ["choose", "Спряно е. Нищо не е променено.", ["първо.zip"]]);
  // Over a copy that is there already, stopped in the middle.
  const older = readFileSync(stick("първо.zip"));
  const isWhole = () => [readdirSync(stick()), readFileSync(stick("първо.zip")).equals(older)];
  await answer("флашка/първо.zip");
  await press("act");
  await at("saving");
  await w.until(`parseInt(document.querySelector("[data-far]")?.dataset.far)>0`);
  await press("stop");
  await at("choose");
  await check("a stop over an older copy leaves the older one as it was", isWhole, [["първо.zip"], true]);
  await answer("флашка/бавно.zip");
  await press("act");
  await at("saving");
  await w.key("Escape");
  await check("Esc folds it, and stops nothing", () => js(`document.querySelector("[data-folded]")?.dataset.step`), "saving");
  await check("the line says when it is saved", () => text("[data-folded] [role=status]"), `Запазен и проверен е „${SHOP}“.`);
  await w.picture("06-folded-done-light");
  await w.click("[data-folded] [data-do=close]");
  await closed();

  part("What the disk refuses");
  await disk("usual");
  await box("#held", true);
  await w.click("[data-open=save]");
  await at("choose");
  await answer("флашка/заето.zip");
  await press("act");
  await check("a file that does not open is named", problem, `Не се прочете 1 файл: „${PLAN}“.`);
  await w.picture("07-not-read-light");
  await press("without");
  await at("done");
  await check("and he goes on without it", () => list("[data-why=unread] li", "e.textContent.trim()"), [PLAN]);
  await press("close");
  await closed();
  await box("#held", false);
  await w.click("[data-open=save]");
  await at("choose");
  for (const [kind, words] of [
    ["full", /^На диска има 1,2 MB, а трябват 6,\d MB\. Нищо не е записано\.$/],
    ["small", /^Този диск не приема файл над 4 GB\. Махни голяма папка или избери друг диск\.$/],
    ["pulled", /^Записът прекъсна: дискът го няма или се напълни\. Няма запазен файл\.$/],
  ]) {
    await disk(kind);
    await answer(`флашка/${kind}.zip`);
    await press("act");
    await check(`the disk is „${kind}“`, async () => words.test(await problem()));
  }
  await check("no file of theirs is left", () => readdirSync(stick()).sort(), ["бавно.zip", "заето.zip", "първо.zip"]);
  for (const [kind, words] of [["full", /^На диска има /], ["pulled", /^Записът прекъсна: /]]) {
    await disk(kind);
    await answer("флашка/първо.zip");
    await press("act");
    await check(`„${kind}“ over an older copy: the older one is as it was`, async () => [words.test(await problem()), await step(), ...isWhole()], [true, "choose", ["бавно.zip", "заето.zip", "първо.zip"], true]);
  }
  await disk("usual");
  await answer("флашка/първо.zip");
  await press("act");
  await at("done");
  await check("a whole one goes beside it, with a number, and the page says its name", async () => [readFileSync(stick("първо.zip")).equals(older), readdirSync(stick()).length, (await text("dialog")).includes(readdirSync(stick()).find((f) => /^първо.+\.zip$/.test(f)) ?? "none")], [true, 4, true]);
  await press("close");
  await closed();
  unlinkSync(stick(readdirSync(stick()).find((f) => /^първо.+\.zip$/.test(f))));

  part("With a password");
  await w.click("[data-open=save]");
  await at("choose");
  await box("[data-tick=lock]", true);
  await check("a warning stands there before he types", () => text("[data-lost]"), `Забравена парола не може да се върне: без нея файлът не се отваря от никого, и от ${NAME} не.`);
  await w.type("[data-field=password]", "къса");
  await w.key("Tab");
  await check("what is not good is said as he leaves the field", async () => (await text("[data-weak]"))?.startsWith("В паролата може само латински букви"));
  await w.type("[data-field=password]", TYPED);
  await w.type("[data-field=again]", `${TYPED}8`);
  await press("act");
  await check("the two differ", problem, "Двете пароли не са еднакви.");
  await check("it is not seen while it is typed", () => js(`document.querySelector("[data-field=password]").type`), "password");
  await press("make-up");
  await w.until(`document.querySelector("[data-made]")`);
  await check("and that they differ is not said of others", problem, null);
  const made = await js(`document.querySelector("[data-field=password]").value`);
  check("a made-up one: four groups of four", /^([2-9a-km-z]{4}-){3}[2-9a-km-z]{4}$/.test(made));
  await check("in both fields, to be seen, with the words to write it down", () => js(`[document.querySelector("[data-field=again]").value===document.querySelector("[data-field=password]").value,document.querySelector("[data-field=again]").type,!!document.querySelector("[data-made]")]`), [true, "text", true]);
  await w.picture("08-password-light");
  await press("copy");
  await check("copied into the stand-in", async () => (await seen()).copied, made);
  await check("and said", () => text("[data-news]"), "Копирана е. След 30 секунди се маха от копираното.");
  await answer("флашка/заключено.zip");
  await press("act");
  await at("done");
  await check("the name that is offered does not say the project", async () => new RegExp(`^place ${NAME} 20\\d\\d-\\d\\d-\\d\\d \\d\\d-\\d\\d\\.zip$`).test(await asked()));
  await check("the password is nowhere in the page", () => js(`!(document.querySelector("main").outerHTML+[...document.querySelectorAll("input")].map(e=>e.value).join()).includes(${q(made)})`));
  check("nor is the project in the open part of the file", !readFileSync(stick("заключено.zip")).includes(Buffer.from(SHOP)));
  await press("close");
  await closed();

  part("„Провери копието“ on the other computer");
  await computer(1);
  await check("it has nothing yet", () => text("#none"), "На този компютър още няма проекти.");
  await choose("първо.zip", "check");
  await at("checked");
  await check("it is whole, and of whom", async () => /^Цял е: „Пробен магазин“, \d\d\.\d\d\.20\d\d, \d\d:\d\d, от ПЪРВИ\. 2 сесии, 6\d файла, 6(,\d)? MB\. Нищо не е променено тук\.$/.test(await text("[data-whole]")));
  await w.picture("09-checked-light");
  await press("close");
  await closed();
  await w.click("[data-open=bring]");
  await at("file");
  await answer("флашка/първо.zip");
  await press("check");
  await at("checked");
  await check("„Вземи проект“ offers the same in its first step", async () => [await text("dialog h2"), (await text("[data-whole]")).startsWith("Цял е:"), await has("dialog [data-next]")], ["Провери копието", true, false]);
  await press("close");
  await closed();
  const good = readFileSync(stick("първо.zip"));
  const bad = Buffer.from(good);
  bad[Math.floor(good.length / 2)] ^= 1;
  writeFileSync(stick("повредено.zip"), bad);
  writeFileSync(stick("чуждо.zip"), "нещо друго");
  writeFileSync(stick("отрязано.zip"), good.subarray(0, good.length - 5000));
  for (const [name, words] of [
    ["повредено.zip", /^Файлът е повреден: „.+“ не е каквото беше записано\. Нищо не е взето\.$/],
    ["чуждо.zip", new RegExp(`^Това не е проект, запазен от ${NAME}\\.$`)],
    ["отрязано.zip", /^Файлът не е цял: краят му липсва\. Копирай го пак\.$/],
  ]) {
    await choose(name, "check");
    await check(name, async () => words.test(await problem()));
    await press("cancel");
    await closed();
  }
  await choose("заключено.zip", "check");
  await at("locked");
  await check("a locked one asks, and that is no fault", problem, null);
  await w.type("[data-field=password]", TYPED);
  await w.key("Enter");
  await check("a wrong password", async () => (await problem())?.startsWith("Паролата не е тази. Нищо не е взето."));
  await w.picture("10-locked-light");
  await w.type("[data-field=password]", made);
  await w.key("Enter");
  await at("checked");
  await check("the right one opens it", async () => (await text("[data-whole]")).startsWith("Цял е: „Пробен магазин“"));
  check("nothing of a check stays on this computer", readdirSync(root(1, "данни")), []);

  part("„Вземи проект“: into an empty folder");
  await press("bring");
  await check("after a check it can be taken at once", () => js(`document.querySelector("[data-next]").dataset.next`), "new");
  mkdirSync(folder(1), { recursive: true });
  writeFileSync(folder(1, "нещо.txt"), "негово");
  await answer(`ВТОРИ/Проекти/${SHOP}`);
  await press("folder");
  await check("a folder that is not empty is refused", async () => (await problem())?.startsWith("Папката не е празна."));
  await answer("ВТОРИ/данни");
  await press("folder");
  await check("and the folder with the data of the program", async () => (await problem())?.startsWith(`Тук ${NAME} пази своите данни.`));
  unlinkSync(folder(1, "нещо.txt")); // rmSync does nothing here, and says nothing: a path in Cyrillic
  await answer(null);
  await press("folder");
  await check("a closed dialog leaves everything", step, "checked");
  await answer(`ВТОРИ/Проекти/${SHOP}`);
  await press("folder");
  await at("choices");
  await check("what comes, and where", async () => (await text("[data-new]")).replace(/6\d файла/, "N файла"), `Ще се вземат N файла и 2 сесии в: ${folder(1)}`);
  await check("an account that is not here: it waits, or one of the same program", () => list("[data-account] option"), ["Нека чакат", "Домашен"]);
  await check("he is told that the conversations begin anew", async () => (await text("[data-anew]")).startsWith("Файлът е от друг компютър."));
  await w.picture("11-new-light");
  await pick("[data-account] select", "codex-one");
  await press("take");
  await at("done");
  await check("taken", async () => (await text("[data-brought]")).replace(/6\d/, "N"), "Взето: N файла, 2 сесии, историята на Git, 1 незаписан текст.");
  await w.picture("12-brought-light");
  await press("open");
  await closed();
  await check("the project is in the list, with its sessions and the account he chose", () => list("main section li"), ["Преглед на кода · Claude Code · Служебен", "Превод на каталога · Codex · Домашен"]);
  await check("and is the one in front", () => has("section.opened"));
  check("the files are the same", files(folder(0)).filter((f) => !/[\\/]\.git[\\/]|node_modules|\.env$|server\.key$|auth\.json$/.test(f)).every((f) => readFileSync(f).equals(readFileSync(f.replace(root(0), root(1))))));
  check("no key and no login came", [existsSync(folder(1, ".env")), existsSync(folder(1, "auth.json")), existsSync(folder(1, ".git", "HEAD"))], [false, false, true]);

  part("Changed on both computers, and brought in again");
  await computer(0);
  await w.click("#work");
  await w.until(`document.querySelector("[data-session]").textContent==="Преглед на търсенето"`);
  await save("второ.zip");
  await computer(1);
  await w.click("#work");
  await check("this one changed too", () => read(1, "код/цени.js"), "export const VAT = 0.09;\n");
  await choose("второ.zip");
  await at("checked");
  await check("it is known as the project that is here", () => js(`document.querySelector("[data-next]").dataset.next`), "known");
  await press("differences");
  await at("choices");
  await check("how many of each", () => text("[data-counts]"), "По-ново във файла: 4 · По-ново тук: 3 · Различно на двете места: 1");
  await check("newer in the file is proposed from there", async () => (await rows("there")).sort(), ["Преглед на търсенето there", "бележки/ново от ПЪРВИ.md there", "бележки/стари цени.md here", "код/търсене.js there"].sort());
  await check("newer here is proposed as it is", async () => (await rows("here")).sort(), ["бележки/въпроси.md here", "бележки/ново от ВТОРИ.md here", "код/цени.js here"].sort());
  await check("changed on both: he has to say", () => rows("both"), [`${PLAN} none`]);
  await check("and until then nothing can be taken", async () => [await js(`document.querySelector("dialog [data-do=take]").disabled`), await text("dialog [data-open]")], [true, "Остава едно нещо, за което не е избрано."]);
  await w.picture("13-differences-light");
  await w.click("[data-group=there] [data-all=here]");
  await check("all of a group at once", async () => (await rows("there")).every((one) => one.endsWith(" here")));
  await w.click("[data-group=there] [data-all=there]");
  await check("but nothing here goes with that press", () => js(`document.querySelector(${q(row("бележки/стари цени.md"))}).dataset.take`), "here");
  await w.click("[data-group=there] [data-all=gone]");
  await check("it goes with its own", () => js(`document.querySelector(${q(row("бележки/стари цени.md"))}).dataset.take`), "there");
  await w.click(row(PLAN, "[data-way=both]"));
  await check("chosen", async () => [await rows("both"), await js(`document.querySelector("dialog [data-do=take]").disabled`)], [[`${PLAN} both`], false]);
  await press("take");
  await at("done");
  await check("taken", () => text("[data-brought]"), "Взето: 3 файла, 1 сесия. Махнато и тук: 1.");
  await check("what was replaced has a file of its own", async () => /^Замененото е запазено в „.+\.zip“\. Покажи$/.test(await text("[data-replaced]")));
  await w.picture("14-taken-light");
  await press("show");
  await check("and it can be opened", async () => /^show .+\.zip$/.test(await asked()));
  check("it is one file in the data folder", readdirSync(root(1, "данни", "replaced")).filter((name) => name.endsWith(".zip")).length, 1);
  await check("it is said how a file is put back, and that a draft is only read", async () => /двойно щракване.*„files“.*Копирай.*не се връща в програмата/.test(await text("[data-way-back]")));
  await check("the text of the session stands apart", async () => /^Предишният текст на сесиите е запазен в „.+ сесии\.zip“\. Покажи$/.test(await text("[data-texts]")));
  await press("show-texts");
  await check("and it can be opened too", async () => /^show .+ сесии\.zip$/.test(await asked()));
  check("in a folder of its own", readdirSync(root(1, "данни", "replaced", "texts")).filter((name) => name.endsWith(".zip")).length, 1);
  await check("and he has a list of what came, what was replaced and what went", did, {
    "Ново тук (1)": ["бележки/ново от ПЪРВИ.md"],
    "Заменено (2)": ["код/търсене.js", "Преглед на търсенето · сесия"],
    "Махнато и тук (1)": ["бележки/стари цени.md"],
    "Взето до тукашното (1)": [PLAN],
  });
  await press("close");
  await closed();
  await check("the files as he chose", () => [read(1, PLAN), read(1, "код/търсене.js"), read(1, "код/цени.js"), read(1, "бележки/стари цени.md"), read(1, "бележки/въпроси.md")], ["# План\n\nПроменен на ВТОРИ.\n", "export const LIMIT = 50;\n", "export const VAT = 0.09;\n", null, null]);
  check("both plans are there", readdirSync(folder(1, "бележки")).filter((name) => name.startsWith("план")).length, 2);
  await w.click("[data-open=bring]");
  await check("later one line leads to it, before a file is chosen", () => text("[data-before]"), "Заменено при предишно вземане Покажи");
  await w.picture("14b-before-light");
  await press("show-before");
  await check("to the files of the project, not to the texts", async () => /^show .+\.zip$/.test(await asked()) && !(await asked()).endsWith(" сесии.zip"));
  await press("cancel");
  await closed();
  await check("the session has the name from the other computer", () => list("[data-session]"), ["Преглед на търсенето", "Превод на каталога"]);
  await save("обратно.zip");
  await computer(0);
  await choose("обратно.zip");
  await at("checked");
  await press("differences");
  await at("choices");
  await check("back on the first one everything newer comes from there", async () => [await rows("here"), await rows("both"), (await rows("there")).length > 0], [[], [], true]);
  await w.click("[data-group=there] [data-all=gone]");
  await press("take");
  await at("done");
  await press("close");
  await closed();
  check("both computers have the same now", [PLAN, "код/търсене.js", "код/цени.js"].map((one) => read(0, one) === read(1, one)), [true, true, true]);
  await choose("обратно.zip");
  await at("checked");
  await press("differences");
  await at("choices");
  await check("the same file once more: no differences", () => text("[data-same]"), "Няма разлики: проектът тук е същият като във файла.");
  await press("close");
  await closed();

  part("What is refused, and what is asked");
  await box("#running", true);
  await choose("второ.zip");
  await at("checked");
  await press("differences");
  await check("a session that runs is named", problem, "В проекта работи сесията „Преглед на търсенето“. Спри я и опитай пак.");
  await w.picture("15-runs-light");
  await box("#running", false).catch(() => {});
  await call("run", { on: false });
  await press("differences");
  await at("choices");
  await check("stopped: it goes on", () => has("[data-counts]"));
  await press("cancel");
  await closed();
  // As if the program had never seen the project: it knows only the name.
  renameSync(root(0, "данни", "carried"), root(0, "carried-aside"));
  await choose("второ.zip");
  await at("checked");
  await check("the same name: he is asked", () => text("[data-next]"), `Тук вече има проект „${SHOP}“. Същият ли е?`);
  await w.picture("16-same-light");
  await answer(`ПЪРВИ/Проекти/${SHOP}`);
  await press("folder");
  await check("the folder of a project that is here", problem, `Тази папка е на проекта „${SHOP}“, който е в списъка.`);
  await press("same");
  await at("choices");
  await check("it is the same: compared, and what differs is asked", async () => (await rows("both")).length > 0);
  await check("he sees that they have much in common, also the beginning of the history", async () => /^Еднакви файлове: 6\d \(във файла са 6\d, тук са 6\d\)\. Историята на Git има общо начало\.$/.test(await text("[data-common]")));
  await check("then what is newer in the file is proposed as before", async () => (await rows("there")).filter((one) => one.endsWith(" there")).length > 0);
  await press("cancel");
  await closed();
  check("only to look and to compare writes nothing", existsSync(root(0, "данни", "carried")), false);
  renameSync(root(0, "carried-aside"), root(0, "данни", "carried"));
  await call("keep_texts", { on: false });
  await choose("второ.zip");
  await at("checked");
  await press("differences");
  await at("choices");
  await check("texts are not kept here: said", () => text("[data-no-texts]"), "Пазенето на текстове тук е изключено, затова текстовете на сесиите не се вземат.");
  await press("cancel");
  await closed();
  await call("keep_texts", { on: true });

  part("Another project with the same name, and „Същият е“ pressed by mistake");
  const SHELF = "Рафтове";
  const shelf = (which, ...rest) => root(which, "Проекти", SHELF, ...rest);
  const contents = (which) => Object.fromEntries(files(shelf(which)).map((file) => [file.slice(shelf(which).length + 1).replaceAll("\\", "/"), readFileSync(file, "utf8")]));
  const first = await call("same_name");
  await w.until(`document.querySelector('[data-project="${first}"]')`);
  await save("рафтове.zip", `[data-project="${first}"]`);
  await computer(1);
  const second = await call("same_name");
  const mark = () => existsSync(root(1, "данни", "carried", `project-${second}`));
  await w.until(`document.querySelector('[data-project="${second}"]')`);
  const mine = contents(1);
  const mistake = async () => {
    await choose("рафтове.zip");
    await at("checked");
    await check("he is asked whether it is the same", () => text("[data-next]"), `Тук вече има проект „${SHELF}“. Същият ли е?`);
    await press("same");
    await at("choices");
  };
  await mistake();
  await check("1: the first line says that they have nothing in common", () => text("[data-common=strangers]"), "Двата проекта нямат нито един еднакъв файл. Вероятно са различни. Затова нищо не е избрано. Ако не са един и същ проект, натисни „Назад“ и избери „Отделен проект“.");
  await check("„Назад“ is the first button, and has the keyboard", () => js(`[document.querySelector("dialog .ways [data-control]").dataset.do,document.activeElement.dataset.do,document.querySelector("dialog [data-do=take]").type]`), ["back", "back", "button"]);
  await w.picture("16-strangers-light");
  await check("2: nothing of the file is chosen by itself", async () => [...(await rows("there")), ...(await rows("both"))].sort(), ["Подредба на книгите none", "книги.md none", "план.md none", "рафтове/1.md none", "рафтове/2.md none"].sort());
  await check("and so nothing can be taken", () => js(`document.querySelector("dialog [data-do=take]").disabled`), true);
  await press("back");
  await at("checked");
  await check("back: the same question, with both ways", async () => [await text("[data-next]"), await list("dialog .ways [data-do]", "e.dataset.do")], [`Тук вече има проект „${SHELF}“. Същият ли е?`, ["same", "folder", "cancel"]]);
  await press("cancel");
  await closed();
  check("3: he went back, so his project has no mark and no other text", [mark(), contents(1)], [false, mine]);
  await mistake();
  for (const group of ["there", "both"]) await w.click(`[data-group=${group}] [data-all=here]`);
  await press("take");
  await at("done");
  await check("he kept all of his own", () => text("[data-brought]"), "Всичко тук остана каквото беше.");
  await check("so there is nothing to list", () => has("[data-came]"), false);
  await press("close");
  await closed();
  check("then it has no mark either", [mark(), contents(1)], [false, mine]);
  await save("свои рафтове.zip", `[data-project="${second}"]`);
  await mistake();
  await check("3: one that has a mark of its own is told before", () => text("[data-other-mark]"), "Проектът тук вече е запазван отделно. Ако вземеш нещо, той ще се води един и същ с този във файла.");
  for (const group of ["there", "both"]) await w.click(`[data-group=${group}] [data-all=here]`);
  await w.click(row("план.md", "[data-way=there]"));
  await w.click(row("книги.md", "[data-way=there]"));
  await press("take");
  await at("done");
  await check("4: what came and what was replaced, by name", did, { "Ново тук (1)": ["книги.md"], "Заменено (1)": ["план.md"] });
  await w.picture("16-strangers-taken-light");
  await press("close");
  await closed();
  const byName = (all) => Object.entries(all).sort(([a], [b]) => (a < b ? -1 : 1));
  check("only these two changed", byName(contents(1)), byName({ ...mine, "план.md": "# План за читалнята\n", "книги.md": "# Книгите за читалнята\n" }));
  await choose("рафтове.zip");
  await at("checked");
  await check("only now it is known as the same", () => js(`document.querySelector("[data-next]").dataset.next`), "known");
  await press("cancel");
  await closed();
  await computer(0);

  part("The folder of the project is lost");
  await save("преди загубата.zip");
  renameSync(folder(0), root(0, "загубена"));
  await choose("преди загубата.zip");
  await at("checked");
  await press("differences");
  await check("he is told", async () => [await problem(), await js(`document.querySelector(".next")?.innerText`)], [`Папката на „${SHOP}“ я няма: ${folder(0)}`, "Ако дискът не е включен, включи го и опитай пак. Ако папката е изтрита, може да се направи наново от файла."]);
  await w.picture("17-lost-light");
  await press("restore");
  await at("choices");
  await check("everything is proposed from the file", async () => [(await rows("there")).every((one) => one.endsWith(" there")), await rows("here"), await rows("both")], [true, [], []]);
  await press("take");
  await at("done");
  await press("close");
  await closed();
  check("the folder is there again, with its history", [read(0, PLAN) === readFileSync(root(0, "загубена", PLAN), "utf8"), existsSync(folder(0, ".git", "HEAD"))], [true, true]);

  part("A sudden end in the middle, and a disk that is away");
  await w.click("#work");
  await w.until(`document.querySelector("#place")`);
  await check("changed on the first computer", () => read(0, PLAN), "# План\n\nПроменен на ПЪРВИ.\n");
  await save("трето.zip");
  await computer(1);
  await choose("трето.zip");
  await at("checked");
  await press("differences");
  await at("choices");
  await check("the plan comes from there", async () => (await rows("there")).includes(`${PLAN} there`));
  await disk("ends");
  const before = read(1, PLAN);
  // Read now: when the program ends, the page finds nobody to ask.
  check("no fault in the page until then", w.problems, []);
  await press("take").catch(() => {});
  await w.ended();
  check("the program ended before the plan got its place", read(1, PLAN), before);
  const place = w.place;
  const away = join(place, "изваден диск");
  renameSync(join(place, "ВТОРИ", "Проекти", SHOP), away);
  w = await open(pictures, place);
  await at("away");
  await check("at the next start it is said first, with the folder that is away", () => text("[data-told]"), `Вземането на „${SHOP}“ беше прекъснато, а папката му сега я няма: ${folder(1)}`);
  await check("and the projects are not shown yet", () => has("main section"), false);
  await w.picture("18-away-light");
  await press("again");
  await check("tried again: still away", step, "away");
  await press("onward");
  await closed();
  await check("he can go on without it", () => list("main section strong"), [SHOP, SHELF]);
  renameSync(away, folder(1));
  await choose("трето.zip");
  await at("checked");
  await press("differences");
  await at("choices");
  await js(`document.querySelectorAll('[data-take=none] [data-way=there]').forEach(e=>e.click())`);
  await press("take");
  await check("nothing else comes in before it is over", async () => (await problem())?.startsWith("Предишното вземане прекъсна"));
  await press("waits");
  await at("finished");
  await check("the disk is back: it is finished, and he is told what came", async () => [await text("[data-told]"), await text("[data-brought]")], [`Вземането на „${SHOP}“ беше прекъснато и сега е довършено.`, "Взето: 1 файл."]);
  await w.picture("19-finished-light");
  await press("onward");
  await closed();
  check("the plan is there", read(1, PLAN), "# План\n\nПроменен на ПЪРВИ.\n");
  check("nothing of it is left in the project", files(folder(1)).filter((f) => f.includes(".desk-parcel")), []);

  part("Given up, when the folder is gone for good");
  await computer(0);
  writeFileSync(folder(0, PLAN), "още веднъж\n");
  await save("четвърто.zip");
  await computer(1);
  await choose("четвърто.zip");
  await at("checked");
  await press("differences");
  await at("choices");
  await disk("ends");
  await press("take").catch(() => {});
  await w.ended();
  renameSync(folder(1), away);
  w = await open(pictures, place);
  await at("away");
  await press("give-up");
  await check("it asks", () => text("dialog h2"), "Да се откажа ли от това вземане?");
  await w.picture("20-give-up-light");
  await w.key("Escape");
  await check("Esc goes back", step, "away");
  await press("give-up");
  await press("forget");
  await closed();
  await check("the projects are shown", () => list("main section strong"), [SHOP, SHELF]);
  renameSync(away, folder(1));
  await w.close({ keep: true });
  w = await open(pictures, place);
  await check("and at the next start nothing is said", async () => [await list("main section strong"), await has("dialog")], [[SHOP, SHELF], false]);

  part("With the keyboard alone");
  await js(`document.querySelector("[data-open=bring]").focus()`);
  await answer("флашка/четвърто.zip");
  await w.key("Enter");
  await at("file");
  await check("the keyboard is on the main button", () => js(`document.activeElement.dataset.do`), "choose");
  await w.key("Enter");
  await at("checked");
  await check("and again after the check", () => js(`document.activeElement.dataset.do`), "differences");
  await w.key("Enter");
  await at("choices");
  await check("with the choices it is at their beginning", () => js(`document.activeElement.matches("dialog .lines")&&document.activeElement.contains(document.querySelector("[data-group]"))`), true);
  const chosen = () => js(`[...document.querySelectorAll("dialog [data-line]")].map(e=>e.dataset.line+" "+e.dataset.take)`);
  const untouched = await chosen();
  await w.key("Enter");
  await w.key("Tab");
  await check("Tab goes to the first of them", () => js(`document.activeElement===document.querySelector("dialog .lines [data-control]")`), true);
  await check("and the Enter before it chose nothing", async () => [await js(`document.querySelector("dialog").dataset.step`), await chosen()], ["choices", untouched]);
  await w.key("Escape");
  await closed();

  part("The look");
  const c = colours(w, check);
  const f = forms(w, check, c.choose, "main", SIGNS);
  /** Every page that has buttons or colours of its own, opened, looked at by `look`, and closed. */
  const places = async (look) => {
    await w.click("[data-open=save]");
    await at("choose");
    await box("[data-tick=lock]", true);
    await press("make-up");
    await w.until(`document.querySelector("[data-made]")`);
    await look("save");
    await press("cancel");
    await closed();
    await choose("второ.zip");
    await at("checked");
    await look("checked");
    await press("differences");
    await at("choices");
    await look("choices");
    await press("cancel");
    await closed();
    await choose("свои рафтове.zip");
    await at("checked");
    await press("same");
    await at("choices");
    await look("strangers");
    await press("cancel");
    await closed();
  };
  // A file from before: there is something to choose in each group.
  await w.click("#work");
  await computer(0);
  writeFileSync(folder(0, ".env"), "KEY=made-up\n"); // a key that he is asked for: it did not come back with the folder
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await w.click("[data-open=save]");
    await at("choose");
    await box("[data-tick=lock]", true);
    await c.have("a page", look, theme, [["dialog", "backgroundColor", "float"], ["dialog", "color", "text"], ["dialog .ways", "backgroundColor", "float"], [".much", "color", "soft"], ["[data-field=password]", "backgroundColor", "field"], ["[data-field=password]", "color", "on-field"], ["fieldset", "borderTopColor", "line"]]);
    await press("cancel");
    await closed();
  }
  await places(async (name) => void (await f.place(name)));
  console.log(`     ${f.told()}`);
  /** Nothing goes out of a page to the side, and its buttons are in the window. */
  const fits = () => js(`(()=>{const d=document.querySelector("dialog"),b=d.getBoundingClientRect();const out=[...d.querySelectorAll("*")].filter(e=>e.checkVisibility()&&e.getBoundingClientRect().right>b.right+0.5).map(e=>e.className||e.tagName);return [d.scrollWidth<=d.clientWidth,b.left>=0&&b.right<=innerWidth&&b.bottom<=innerHeight,[...new Set(out)]]})()`);
  const wrong = {};
  let least = 99;
  const worn = (look, theme) =>
    places(async (name) => {
      const [[words, which]] = await js(contrast("dialog"));
      const [narrow, inside, out] = await fits();
      least = Math.min(least, words);
      if (words < 4.5 || !narrow || !inside || out.length) (wrong[`${look} ${theme}`] ??= []).push([name, words, which, narrow, inside, out]);
      await w.picture(`look-${look}-${theme}-${name}`);
    });
  for (const [look, theme] of SEVEN_THEMES) {
    await wear(w, look, theme, { panels: ["parcel"], around: "main{background:var(--page);color:var(--text)}" });
    await worn(look, theme);
  }
  await wear(w, null, "light", { panels: [] });
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await worn(look, theme);
  }
  check("nine looks, light and dark: every word is read at 4.5 to 1 or more, and nothing goes out", wrong, {});
  console.log(`     the lowest contrast of a word ${least.toFixed(2)} to 1`);
  await c.choose("modern", "light");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 640, height: 560, deviceScaleFactor: 1, mobile: false });
  await w.until("innerWidth===640");
  await places(async (name) => {
    await check(`${name}: at 640 by 560 nothing goes out, and the buttons are seen`, fits, [true, true, []]);
    await w.picture(`23-${name}-narrow`);
  });
  await w.send("Emulation.clearDeviceMetricsOverride");

  part("The end");
  check("no fault in the page", w.problems, []);
  await w.close({ keep: true });
  await check("the browser of the window has ended", leftOver, []);
  const left = files(place);
  const holding = (...words) => {
    const shapes = words.flatMap((one) => [Buffer.from(one), Buffer.from(one, "utf16le")]);
    return left.filter((one) => shapes.some((shape) => readFileSync(one).includes(shape)));
  };
  check("no password in any file that the window left", holding(made, TYPED), []);
  check("and the search finds what is there", holding("VAT = 0.09").length > 0);
  console.log(`     ${left.length} files, ${(left.reduce((sum, one) => sum + statSync(one).size, 0) / 1e6).toFixed(0)} MB`);
} catch (why) {
  all.failed++;
  console.log(`FAIL ${why.stack ?? why}\n${w.problems.join("\n")}`);
} finally {
  await w.close().catch((why) => check("the window closes", `${why.message}`));
}
await check("nothing of the window is left", leftOver, []);
check("nor its folder", existsSync(w.place), false);
process.exitCode = all.finish(167);
