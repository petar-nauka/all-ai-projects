// The notes on lines in „Промени“: `npm run trial:change-notes`. The repository is made up, Git answers without the
// settings of this computer, and the session is a stand-in that writes down every byte that it gets.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { check, open, place, prepare, screen, sleep, trial } from "./window.mjs";

const q = JSON.stringify;
const [CTRL, SHIFT] = [2, 8];
const file = (path) => `[data-change="${path}"]`;
const CARD = ".changes [data-note-of]";
const FIELD = ".changes [data-writes] textarea";
/** Every file of a folder with `.git`: a note writes nothing there. */
const whole = (folder) =>
  readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile())
    .map((e) => join(e.parentPath, e.name))
    .sort()
    .map((f) => `${f} ${createHash("sha1").update(readFileSync(f)).digest("hex")}`);

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const [one, two] = [1, 2].map((n) => join(folders, `Проект ${n}`));
  const realGit = execFileSync("where.exe", ["git"], { encoding: "utf8" }).trim().split(/\r?\n/)[0];
  const own = { GIT_CONFIG_GLOBAL: join(place, "празни настройки"), GIT_CONFIG_NOSYSTEM: "1" };
  writeFileSync(own.GIT_CONFIG_GLOBAL, "");
  const git = (...what) =>
    execFileSync(realGit, ["-C", one, "-c", "user.name=Проба", "-c", "user.email=proba@example.invalid", ...what], { env: { ...process.env, ...own }, encoding: "utf8" });
  const before = Array.from({ length: 40 }, (_, n) => `ред номер ${n + 1}`);
  const now = before.toSpliced(9, 2, "const title = \"Cart\";").toSpliced(29, 1, "променен към края");
  mkdirSync(join(one, "src"), { recursive: true });
  mkdirSync(two, { recursive: true });
  const cart = join(one, "src/cart.ts");
  writeFileSync(cart, `${before.join("\n")}\n`);
  writeFileSync(join(one, ".npmrc"), "registry=https://example.invalid\n");
  git("init", "-q", "-b", "главен");
  git("add", "-A");
  git("commit", "-q", "-m", "Начало");
  writeFileSync(cart, `${now.join("\n")}\n`);
  writeFileSync(join(one, ".npmrc"), "registry=https://example.invalid\n//example.invalid/:_authToken=MADE-UP\n");
  prepare(data, folders, programs);
  const got = join(data, "profiles/claude-work/received.txt");
  writeFileSync(got, "");
  const received = () => readFileSync(got, "utf8");
  const kept = () => (existsSync(join(data, "change-notes.json")) ? JSON.parse(readFileSync(join(data, "change-notes.json"), "utf8")) : null);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32;${join(realGit, "..")}`, ...own });

  let w = await start();
  /** The session runs, so the window asks before it closes. */
  const closeAll = async () => {
    w.cross();
    await w.until(`document.querySelector("[data-do=close-all]")`);
    void w.click("[data-do=close-all]").catch(() => {});
    await w.gone();
  };
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(`document.querySelector(${q(selector)})?.innerText`))?.replace(/\s+/g, " ").trim();
  const esc = () => w.key("Escape", "Escape", 27);
  const enter = (modifiers = 0) => w.key("Enter", "Enter", 13, modifiers);
  const show = async (path) => {
    await w.click(file(path));
    await w.until(`document.querySelector("[data-chosen]")?.textContent===${q(path)} && document.querySelector("[data-both] .cm-content")`);
  };
  /** A press on the line with these words, in the text `n`. */
  const press = async (line, n = 0, modifiers = 0) => {
    const found = `[...document.querySelectorAll("[data-both] .cm-content")].at(${n}).querySelectorAll(".cm-line")`;
    await w.until(`[...${found}].some(e=>e.textContent===${q(line)})`);
    const [x, y] = await w.js(`(()=>{const e=[...${found}].find(e=>e.textContent===${q(line)});e.scrollIntoView({block:"center"});const b=e.getBoundingClientRect();return[b.left+30,b.top+b.height/2]})()`);
    for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: type === "mousePressed" ? 1 : 0, clickCount: 1, modifiers });
    await sleep(80);
  };
  const write = async (text) => {
    await w.until(`document.activeElement===document.querySelector(${q(FIELD)})`);
    await w.type(text);
    await enter(CTRL);
    await goes(FIELD);
  };
  const inText = `!!document.activeElement?.closest("[data-both] .cm-content")`;
  /** What stands right over a card: the words of the line before it in the same text. */
  const over = (text) => w.js(`(c=>{let e=c?.closest("[data-beside]");while(e&&!(e=e.previousElementSibling)?.matches?.(".cm-line, .cm-deletedChunk"));return e?.textContent})([...document.querySelectorAll(${q(CARD)})].find(c=>c.innerText.includes(${q(text)})))`);

  await w.click(`[data-tab="1"] .name`);
  const session = await w.make("claude-work");
  await w.click("article [data-do=start]");
  await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
  await w.click("[data-do=changes]");
  await appears(file("src/cart.ts"));
  const untouched = whole(one);

  console.log("Written beside a line");
  check("with no note there is nothing about notes at the top", await has("[data-do=notes]"), false);
  await show("src/cart.ts");
  check("it is said how a note is made", await words(".choose"), "Избери ред и натисни Enter, за да добавиш бележка.");
  await press(now[9]);
  check("the button names the line, and what was removed there", [await words("[data-do=note]"), await words("[data-do=note-removed]")], ["Бележка за ред 10", "Бележка за махнатото (редове 10–11)"]);
  await enter();
  await write("този текст да е на български");
  check("it stands under its line", await over("на български"), now[9]);
  check("the keyboard is back in the text", await w.js(inText));
  check("the count is at the top and at the file", [await words("[data-do=notes]"), (await words(file("src/cart.ts"))).includes("Бележки: 1")], ["Бележки: 1", true]);
  check("it is on the disk, with the words of the line", kept()?.map(({ path, side, from, lines, text }) => [path, side, from, lines, text]), [["src/cart.ts", "new", 10, [now[9]], "този текст да е на български"]]);
  await w.picture("1-note");
  await w.picture("1-note-dark", true);

  await w.click("[data-do=note-removed]");
  await write("върни тези два");
  check("one for the removed lines stands under them", await over("върни тези два"), before.slice(9, 11).join(""));
  await press(now[29]);
  await w.key("ArrowDown", "ArrowDown", 40, SHIFT);
  check("with Shift and the arrows some lines are chosen", await words("[data-do=note]"), "Бележка за редове 30–31");
  await enter();
  await w.until(`document.activeElement===document.querySelector(${q(FIELD)})`);
  await w.type("няма да остане");
  await esc();
  await goes(FIELD);
  check("Esc leaves the note and not the comparison", [await has("[data-chosen]"), kept().length, await w.js(inText)], [true, 2, true]);

  console.log("Two texts beside each other");
  await w.size(2160, 1000);
  await w.until(`document.querySelectorAll("[data-both] .cm-content").length===2`);
  await w.until(`document.querySelectorAll(${q(CARD)}).length===2`);
  check("each stands in its own text", await w.js(`[...document.querySelectorAll("[data-both] .cm-content")].map(t=>[...t.querySelectorAll("[data-note-of] .text")].map(e=>e.innerText))`), [["върни тези два"], ["този текст да е на български"]]);
  const level = () => w.js(`[...document.querySelectorAll("[data-both] .cm-content")].map(t=>[...t.querySelectorAll(".cm-line")].find(l=>l.textContent==="ред номер 13")?.getBoundingClientRect().top).map(Math.round)`);
  // Under both notes, and near enough to a change not to be folded.
  await press("ред номер 13", 1);
  check("and a press under a note chooses the line that was pressed", await words("[data-do=note]"), "Бележка за ред 12");
  await sleep(300);
  const [left, right] = await level();
  check("the same line is at the same height in both", Math.abs(left - right) <= 1, true);
  await press(before[30], 0);
  await enter();
  await write("тук беше по-добре");
  // The program writes the names in the order of the letters.
  const sorted = (one) => Object.fromEntries(Object.entries(one).sort(([a], [b]) => (a < b ? -1 : 1)));
  check("a line on the left is one of the last commit", sorted(kept().at(-1)), sorted({ number: 3, project: 1, path: "src/cart.ts", side: "old", from: 31, lines: [before[30]], before: before[29], after: before[31], removed: true, text: "тук беше по-добре", sent: null }));
  await w.picture("2-two-texts");
  await w.picture("2-two-texts-dark", true);
  await w.size();
  await w.until(`document.querySelectorAll("[data-both] .cm-content").length===1`);

  console.log("They stay");
  await show(".npmrc");
  await press("//example.invalid/:_authToken=MADE-UP");
  await enter();
  await w.until(`document.activeElement===document.querySelector(${q(FIELD)})`);
  await w.type("махни го");
  // No file is open, so there is no editor to go to: the place is closed by its own button.
  await w.click("[data-do=changes]");
  await goes(".changes");
  await w.click("[data-do=changes]");
  await show(".npmrc");
  check("what was being written is there after the place was left", await w.js(`document.querySelector(${q(FIELD)})?.value`), "махни го");
  await w.click("[data-do=save-note]");
  await goes(FIELD);
  await w.click(`[data-tab="2"] .name`);
  await w.click(`[data-tab="1"] .name`);
  await closeAll();
  check("nothing of it is in the project or in Git", whole(one), untouched);
  w = await start();
  await w.click(`[data-tab="1"] .name`);
  if (!(await has("[data-do=notes]"))) await w.click("[data-do=changes]");
  await appears("[data-do=notes]");
  check("after the next start all four are here", await words("[data-do=notes]"), "Бележки: 4");

  console.log("The file is changed meanwhile");
  writeFileSync(cart, `нов ред отгоре\n${now.toSpliced(9, 1, "const title = \"Количка\";").join("\n")}\n`);
  await w.click("[data-do=refresh]");
  await show("src/cart.ts");
  await appears("[data-loose]");
  check("one whose words are gone stands over the text and says so", await w.js(`[...document.querySelectorAll("[data-loose] [data-where]")].map(e=>[e.dataset.where,e.innerText])`), [["changed", "Файлът е променен след бележката. Тези думи вече не са на това място."]]);
  check("and is on no line", await w.js(`[...document.querySelectorAll("[data-both] [data-note-of] .text")].some(e=>e.innerText.includes("на български"))`), false);
  await w.picture("3-changed");
  await w.picture("3-changed-dark", true);

  console.log("Sent together");
  await w.click("[data-do=notes]");
  await w.until(`document.querySelectorAll(".changes [data-notes] [data-note-of]").length===4`);
  await w.picture("4-list");
  await w.picture("4-list-dark", true);
  check("with no session there is nobody to send to", await (async () => {
    await w.click("[data-do=send-notes]");
    await appears("dialog [data-note=nobody]");
    await w.click("dialog [data-do=cancel]");
    return has("dialog");
  })(), false);
  await w.click("article [data-do=start]");
  await w.until(`document.querySelector("article [data-do=end]") && ${screen}.some(r=>r.startsWith("[events:"))`);
  const typed = async (line) => {
    await w.js(`document.querySelector("article .terminal textarea").focus()`);
    await w.line(line);
  };
  // One that is typed and not saved, and a press while the session ends its turn: then Git is asked twice at once.
  if (await has("[data-notes]")) await w.click("[data-do=notes]");
  await show("src/cart.ts");
  await press("ред номер 5");
  await enter();
  await w.until(`document.activeElement===document.querySelector(${q(FIELD)})`);
  await w.type("и това");
  await typed("work");
  await w.click("[data-do=notes]");
  await appears("[data-do=send-notes]");
  check("one that is not saved is not on the disk", kept().length, 4);
  await typed("done");
  await w.click("[data-do=send-notes]");
  await appears("dialog [data-do=hand]");
  check("the press is not lost when a turn ends, and what was typed is saved by it", kept().map(({ text }) => text).at(-1), "и това");
  const length = received().length;
  check("the session that runs is offered", await w.js(`document.querySelector("dialog input[name=recipient]:checked")?.value`), `${session}`);
  check("a file that holds keys is named before the press", (await words("dialog [data-note=keys]")).includes(".npmrc"));
  const shown = await w.js(`document.querySelector("dialog pre[data-is=text]")?.textContent ?? document.querySelector("dialog textarea").value`);
  check("the whole text is seen: each file, line, its words and the note", ["Бележки към промените в проекта: 5", "Бележка: и това", "Файл: .npmrc", "Махнато от последния commit: редове 10–11", "> ред номер 10\n> ред номер 11", "Тези думи вече не са на това място.", "Бележка: този текст да е на български"].filter((part) => !shown.includes(part)), []);
  await w.picture("5-send");
  await w.picture("5-send-dark", true);
  await w.click("dialog [data-do=hand]");
  await goes("dialog");
  for (let i = 0; i < 60 && received().length === length; i++) await sleep(50);
  await sleep(400);
  const came = received().slice(length);
  check("the session has it as one paste, and nobody pressed Enter", [came.includes("Бележки към промените в проекта: 5"), came.endsWith("\u001b[201~")], [true, true]);
  check("they are marked as sent", kept().map(({ sent }) => !!sent?.to), [true, true, true, true, true]);
  if (!(await has("[data-notes]"))) await w.click("[data-do=notes]");
  await appears("[data-do=remove-sent]");
  check("and there is nothing more to send", await has("[data-do=send-notes]"), false);
  await w.picture("6-sent");
  await w.click("[data-do=remove-sent]");
  await w.until(`!document.querySelector(".changes [data-notes] [data-note-of]")`);
  check("one press takes them all away", kept(), []);
  check("the list says how a note is made", await words(".changes [data-notes] .none"), "Още няма бележки. Отвори файл, избери ред и натисни Enter.");
  await esc();
  await goes("[data-notes]");

  console.log("A file of the notes that does not open");
  await closeAll();
  writeFileSync(join(data, "change-notes.json"), "[{");
  w = await start();
  await w.click(`[data-tab="1"] .name`);
  if (!(await has(".changes"))) await w.click("[data-do=changes]");
  await w.click("[data-do=notes]");
  await appears("[data-do=aside-notes]");
  check("it is said, and the file is as it was", [(await words("[data-notes] .bad")).includes("е повреден"), readFileSync(join(data, "change-notes.json"), "utf8")], [true, "[{"]);
  await w.click("[data-do=aside-notes]");
  await goes("[data-do=aside-notes]");
  check("one press puts it aside whole", readFileSync(join(data, "change-notes.damaged-1.json"), "utf8"), "[{");
  await w.close();
});
