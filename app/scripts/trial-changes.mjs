// What is changed in a project, a failed end of Claude Code, and the title of the window:
// `npm run trial:changes`. The repositories are made up, and Git answers without the settings of
// this computer. What the window asks of it goes through a stand-in (git.rs of the test client),
// which writes each question down and lets the real Git answer. The agent programs are stand-ins.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, unlinkSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, check, family, front, open, pictureOfBar, place, prepare, screen, sleep, text, titleOf, trial } from "./window.mjs";
import { NAME } from "../../words/both.ts";

const [CTRL, CTRL_SHIFT] = [2, 10];
const q = JSON.stringify;
const LIST = ".changes [role=listbox]";
const file = (path) => `[data-change="${path}"]`;
const docInFront = `document.querySelector(".tab[data-doc].front")?.dataset.doc`;
const FAILED = "Грешка: Claude Code спря неочаквано";
/** What only reads. `config` does so with these words alone. */
const READS = ["cat-file", "config --get-regexp", "rev-parse", "status"];

/** Every file of a folder with `.git`: its bytes and its time. */
const whole = (folder) =>
  readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile())
    .map((e) => join(e.parentPath, e.name))
    .sort()
    .map((f) => `${f} ${statSync(f).mtimeMs} ${createHash("sha1").update(readFileSync(f)).digest("hex")}`);

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const [one, two, bare] = [1, 2, 3].map((n) => join(folders, `Проект ${n}`));
  const realGit = execFileSync("where.exe", ["git"], { encoding: "utf8" }).trim().split(/\r?\n/)[0];
  const own = { GIT_CONFIG_GLOBAL: join(place, "празни настройки"), GIT_CONFIG_NOSYSTEM: "1" };
  writeFileSync(own.GIT_CONFIG_GLOBAL, "");
  const git = (folder, ...what) =>
    execFileSync(realGit, ["-C", folder, "-c", "user.name=Проба", "-c", "user.email=proba@example.invalid", ...what], { env: { ...process.env, ...own }, encoding: "utf8" });
  // The same path in two projects, with other words in each.
  const page = (whose, title) => `<script>\n  let име = "${whose}";\n</script>\n\n<h1>${title}</h1>\n<p>Снимките са подредени по години.</p>\n`;
  for (const [folder, whose] of [[one, "първият"], [two, "вторият"]]) {
    mkdirSync(join(folder, "src"), { recursive: true });
    writeFileSync(join(folder, "src/Начало.svelte"), page(whose, "Здравей"));
    writeFileSync(join(folder, "бележка.md"), "# Бележка\n\nПърви ред\n");
    writeFileSync(join(folder, "стар списък.txt"), "едно\nдве\n");
    git(folder, "init", "-q", "-b", "главен");
    git(folder, "add", "-A");
    git(folder, "commit", "-q", "-m", "Начало");
    writeFileSync(join(folder, "src/Начало.svelte"), page(whose, `Добре дошъл в ${whose === "първият" ? "първия" : "втория"} проект`));
  }
  // The same text with another time: a Git that may write would put the new time in its index.
  for (const folder of [one, two]) utimesSync(join(folder, "бележка.md"), 1_700_000_000, 1_700_000_000);
  unlinkSync(join(one, "стар списък.txt"));
  writeFileSync(join(one, "нов план.md"), "# План\n\nНов файл\n");
  mkdirSync(bare, { recursive: true });
  writeFileSync(join(bare, "ред.md"), "без хранилище\n");
  prepare(data, folders, programs);
  // This one takes „Стоп“ as Claude Code does, and writes down every byte that it gets. The other
  // ends at it.
  const got = join(data, "profiles/claude-work/received.txt");
  writeFileSync(got, "");
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "git.exe"));

  const paper = join(place, "питано от Git.txt");
  /** The questions to Git: the folder, and what was asked. */
  const asked = () => {
    const lines = existsSync(paper) ? readFileSync(paper, "utf8").split("\n").filter(Boolean) : [];
    return lines.map((l) => JSON.parse(l)).map((said) => {
      const at = said.indexOf("-C");
      return at < 0 ? ["", said] : [said[at + 1], said.slice(at + 2)];
    });
  };
  /** How many times the list of a project was asked for. */
  const looks = (folder) => asked().filter(([of, what]) => of === folder && what[0] === "status").length;

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const variables = { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, ...own, TRIAL_REAL_GIT: realGit, TRIAL_GIT_ASKED: paper };
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const go = (n) => w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  const still = () => w.until(`document.querySelector(".changes[data-changes=still]") && (document.querySelector("[data-change]") || document.querySelector(".changes [data-state]"))`);
  // By the headings of the place: a card of „Чакат те“ has a kind too.
  const changed = () => w.js(`[...document.querySelectorAll("h3[data-kind]")].map(h=>[h.dataset.kind,...[...h.parentElement.querySelectorAll("[data-change]")].map(e=>e.dataset.change)])`);
  const pressed = () => w.js(`document.querySelector("[data-do=changes]").ariaPressed`);
  const titleOfPlace = () => w.js(`document.querySelector(".places > section:nth-of-type(3)")?.ariaLabel??null`);
  const sides = () => w.js(`[...document.querySelectorAll("[data-both] .cm-content")].map(e=>e.innerText)`);
  /** Of the comparison: whether its place is under 640 points, how many texts are drawn, and in the
   * one text the lines that are gone and those that came. */
  const asOne = () => w.js(`(b=>[b.offsetWidth<640,b.querySelectorAll(".cm-content").length,...[".cm-deletedChunk .cm-deletedLine",".cm-changedLine"].map(s=>[...b.querySelectorAll(s)].map(e=>e.innerText))])(document.querySelector("[data-both]"))`);
  const inList = `document.activeElement===document.querySelector(${q(LIST)})`;
  const typing = `!!document.activeElement?.closest("article .terminal")`;
  const markOf = (id) => `(m=>m&&[m.querySelector("span").innerText,m.dataset.class])(document.querySelector('[data-session="${id}"] [data-mark="${id}"]'))`;
  const says = (id, what) => w.until(`${markOf(id)}?.[0]===${q(what)}`);
  const claude = async (account) => {
    const id = await w.make(account);
    await w.click("article [data-do=start]");
    await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
    await w.until(typing);
    return id;
  };
  const again = async () => {
    await w.click("article .line [data-do=start]");
    await w.until(`document.querySelector("article [data-do=end]") && ${screen}.some(r=>r.startsWith("[events:"))`);
    await w.until(typing);
  };
  /** „Спри процеса“. It asks first when the program has started another one. */
  const end = async () => {
    await w.click("article [data-do=end]");
    await w.until(`document.querySelector("article [data-do=start], article .question [data-do=yes]")`);
    if (await has("article .question [data-do=yes]")) await w.click("article .question [data-do=yes]");
    await appears("article [data-do=start]");
  };
  const typed = async (line) => {
    await w.js(`document.querySelector("article .terminal textarea").focus()`);
    await w.line(line);
  };
  const chord = (letter, modifiers = CTRL_SHIFT) => w.key(`Key${letter}`, letter, letter.charCodeAt(0), modifiers);
  /** One question more than before, and no second one. */
  const asksOnce = async (what, folder, before) => {
    for (let i = 0; i < 100 && looks(folder) === before; i++) await sleep(50);
    await sleep(700);
    await still();
    check(what, looks(folder) - before, 1);
  };
  const asksNothing = async (what, before) => {
    await sleep(900);
    check(what, asked().length - before, 0);
  };
  const said = async (what, expected) => {
    let now;
    for (let i = 0; i < 20 && (now = titleOf(w.pid)) !== expected; i++) await sleep(150);
    check(what, now, expected);
  };

  w = await open(data, variables);
  const untouched = [one, two].map((f) => whole(join(f, ".git")));
  check("nobody waits: the window has its name alone", titleOf(w.pid), NAME);

  console.log("Before the place is opened");
  await go(1);
  const first = await claude("claude-work");
  await typed("open");
  await typed("work");
  await says(first, "Работи");
  await typed("done");
  await says(first, "Готово");
  await sleep(700);
  check("Git is not asked by a start, a project and a turn that ends", asked().length, 0);
  check("the button says that the place is closed", await pressed(), "false");

  console.log("With the mouse");
  await w.click("[data-do=changes]");
  await still();
  check("one question, about this project alone", [looks(one), asked().filter(([of]) => of !== one && of !== "").length], [1, 0]);
  check("the files that differ, by kind", await changed(), [["changed", "src/Начало.svelte"], ["deleted", "стар списък.txt"], ["new", "нов план.md"]]);
  check("the place says what it is, and the button that it is open", [await titleOfPlace(), await pressed()], ["Промени", "true"]);
  await w.picture("1-changes");
  await w.picture("1-changes-dark", true);
  await w.click(file("src/Начало.svelte"));
  await appears("[data-both] .cm-content");
  // Of a window 1280 wide the texts get about 360 points, and under 640 the panel draws one.
  const changedLines = [true, 1, ["<h1>Здравей</h1>"], ["<h1>Добре дошъл в първия проект</h1>"]];
  check("a press shows one text, with the old line above the new one", await asOne(), changedLines);
  await w.picture("2-comparison");
  await w.picture("2-comparison-dark", true);
  await w.size(1100, 700);
  await w.picture("2-comparison-narrow");
  check("in a narrow window nothing goes out of it", await w.js("document.documentElement.scrollWidth<=innerWidth"));
  await w.size(2160, 1000);
  await w.until(`document.querySelectorAll("[data-both] .cm-content").length===2`);
  const both = await sides();
  check("with room for two, the old text and the new one stand beside each other", [both[0].includes("<h1>Здравей</h1>"), both[1].includes("първия проект")], [true, true]);
  await w.picture("2-comparison-wide");
  await w.size();
  await w.until(`document.querySelectorAll("[data-both] .cm-content").length===1`);
  check("and in the window as it was, one again", await asOne(), changedLines);
  check("a deleted file has nothing to open", await (async () => {
    await w.click(file("стар списък.txt"));
    await w.until(`document.querySelector("[data-chosen]")?.textContent==="стар списък.txt" && document.querySelector("[data-note]")`);
    return has(".changes [data-do=open]");
  })(), false);

  console.log("Into the editor");
  await w.click(file("src/Начало.svelte"));
  await appears(".changes [data-do=open]");
  await w.click(".changes [data-do=open]");
  await w.until(`${docInFront}==="src/Начало.svelte" && document.querySelector(".editor .cm-content")`);
  check("the file is in the editor of the same project, with its text", [await titleOfPlace(), (await w.js(`document.querySelector(".editor .cm-content").innerText`)).includes("първия проект")], ["Редактор", true]);
  let before = asked().length;
  await typed("work");
  await says(first, "Работи");
  await typed("done");
  await says(first, "Готово");
  await asksNothing("a turn that ends while the editor stands there asks nothing", before);

  console.log("With the keyboard");
  const had = readFileSync(got, "utf8");
  let seen = looks(one);
  await chord("D");
  await w.until(inList);
  await asksOnce("Ctrl+Shift+D from the terminal opens it, with the keyboard in the list, and asks once", one, seen);
  check("the terminal got nothing of the key", readFileSync(got, "utf8") === had);
  check("beside it stands the way back to the editor", await w.js(`[...document.querySelectorAll(".which button")].map(b=>[b.innerText,b.ariaPressed])`), [["Редактор", "false"], ["Промени", "true"]]);
  await w.key("ArrowDown", "ArrowDown", 40);
  await w.key("ArrowUp", "ArrowUp", 38);
  await w.key("Enter", "Enter", 13);
  await appears("[data-both] .cm-content");
  check("Enter shows the file in which the arrows are", await words("[data-chosen]"), "src/Начало.svelte");
  await w.key("Escape", "Escape", 27);
  check("Esc closes the comparison and nothing else", [await has("[data-chosen]"), await has(".changes"), await w.js(inList)], [false, true, true]);
  await chord("D");
  await w.until(typing);
  check("the same key puts it away and goes back to the session", [await has(".changes"), await pressed(), await titleOfPlace()], [false, "false", "Редактор"]);

  console.log("Asked again");
  await w.click("[data-do=changes]");
  await still();
  seen = looks(one);
  before = asked().length;
  await typed("work");
  await says(first, "Работи");
  await asksNothing("a turn that begins asks nothing", before);
  writeFileSync(join(one, "бележка.md"), "# Бележка\n\nПърви ред\nРед от сесията\n");
  await typed("done");
  await asksOnce("a turn that ends asks once", one, seen);
  check("and the file that the session wrote is in the list", (await changed())[0], ["changed", "src/Начало.svelte", "бележка.md"]);
  seen = looks(one);
  await typed("work");
  await says(first, "Работи");
  await typed("fail");
  await asksOnce("so does a turn that fails", one, seen);
  await w.click(file("src/Начало.svelte"));
  await appears("[data-both] .cm-content");
  seen = looks(one);
  const codex = await w.make("codex-work", "conversation");
  await w.click("article [data-do=start]");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  await sleep(700);
  check("a new session and its start ask nothing and leave the comparison open", [looks(one) - seen, await words("[data-chosen]")], [0, "src/Начало.svelte"]);
  seen = looks(one);
  await w.click(".panel .write textarea");
  await w.type("parts");
  await w.key("Enter", "Enter", 13);
  await w.until(`${markOf(codex)}?.[1]==="over"`);
  await asksOnce("so does a turn of Codex", one, seen);
  await w.choose(first);
  await w.click("[data-show=editor]");
  await appears(".editor .cm-content");
  await w.js(`document.querySelector(".editor .cm-content").focus()`);
  await w.key("End", "End", 35, CTRL);
  await w.type("Ред от редактора");
  before = asked().length;
  await chord("S", CTRL);
  await w.until(`document.querySelector("[data-record]")?.dataset.record==="saved"`);
  await asksNothing("a file saved in the editor asks nothing: the place is not seen", before);
  await w.js(`document.querySelector(".editor .cm-content").focus()`);
  await w.type(" и още един");
  await w.until(`document.querySelector("[data-record]")?.dataset.record==="unsaved"`);
  await w.click("[data-do=changes]");
  await still();
  await sleep(500);
  seen = looks(one);
  await chord("S", CTRL);
  await asksOnce("a file saved while the place is seen asks once", one, seen);
  await w.click(file("src/Начало.svelte"));
  await w.until(`[...document.querySelectorAll("[data-both] .cm-changedLine")].some(e=>e.innerText.includes("Ред от редактора и още един"))`);
  check("the comparison has what was saved", true);

  console.log("Not seen");
  await typed("after 3 done");
  await w.click(".places > section:nth-of-type(3) [data-do=fold]");
  before = asked().length;
  await says(first, "Готово");
  await asksNothing("folded: the end of a turn asks nothing", before);
  check("and the button says that it is not seen", await pressed(), "false");
  seen = looks(one);
  await w.click(".places > section:nth-of-type(3) [data-unfold]");
  await asksOnce("unfolded: it asks once", one, seen);
  await typed("work");
  await says(first, "Работи");
  await typed("after 3 done");
  await go(2);
  before = asked().length;
  await w.until(`!document.querySelector('[data-tab="1"] [data-works="1"]')`);
  await asksNothing("another project is in front: the end of a turn asks nothing", before);
  await go(1);
  await still();
  // The page says that it is hidden: a window that is put away is on no desktop here.
  await w.js(`Object.defineProperty(document,"hidden",{configurable:true,get:()=>window.away===true});window.away=true`);
  await typed("work");
  await says(first, "Работи");
  before = asked().length;
  await typed("done");
  await says(first, "Готово");
  await asksNothing("a hidden page (said by the trial): the end of a turn asks nothing", before);
  seen = looks(one);
  await w.js(`window.away=false;document.dispatchEvent(new Event("visibilitychange"))`);
  await asksOnce("it is seen again: one question", one, seen);

  console.log("Ctrl+K, and another project");
  const choose = async (what) => {
    await chord("K", CTRL);
    await w.until(`document.activeElement?.matches("dialog[open] input")`);
    await w.type(what);
    await w.until(`document.activeElement.value===${q(what)}`);
    await sleep(150);
    return w.js(`[...document.querySelectorAll("#found [data-found]")].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
  };
  await go(2);
  check("the changes of the project in front come first, before what „Помощ“ has", (await choose("промени")).slice(0, 3), ["Промени в проекта Проект 2 · спрямо последния commit", "Промени в проекта Проект 1 · спрямо последния commit", "Промени в проекта Проект 3 · спрямо последния commit"]);
  await w.picture("3-quick");
  seen = looks(one);
  await w.key("Enter", "Enter", 13);
  await still();
  await w.until(inList);
  check("Enter opens them, with the keyboard in the list, and asks about that project alone", [await changed(), looks(two), looks(one) - seen], [[["changed", "src/Начало.svelte"]], 1, 0]);
  await w.key("ArrowDown", "ArrowDown", 40);
  await w.key("Enter", "Enter", 13);
  await appears(".changes [data-do=open]");
  await w.click(".changes [data-do=open]");
  await w.until(`${docInFront}==="src/Начало.svelte" && document.querySelector(".editor .cm-content")`);
  check("the same path opens the file of this project", (await w.js(`document.querySelector(".editor .cm-content").innerText`)).includes("втория проект"));
  check("the name of a project alone finds the project first", (await choose("Проект 3"))[0].startsWith("Проект 3"));
  await w.key("Escape", "Escape", 27);
  await choose("промени проект 1");
  await w.key("Enter", "Enter", 13);
  await w.until(`${front}?.trim()!=="Проект 2" || document.querySelector(".changes")`);
  await still();
  check("from one project to the changes of another", (await w.js(front)).trim(), "Проект 1");
  await go(0);
  await choose("промени проект 3");
  await w.key("Enter", "Enter", 13);
  await appears(".changes [data-state]");
  check("from the overview, to a project with no repository: it says so", [await w.js(`document.querySelector(".changes [data-state]").dataset.state`), (await w.js(front)).trim()], ["noRepository", "Проект 3"]);
  await w.picture("4-no-repository");

  console.log("Only reading");
  const kinds = [...new Set(asked().map(([, what]) => (what[0] === "config" ? `config ${what.find((w) => w === "--get-regexp") ?? "?"}` : what[0])))].sort();
  console.log(`     ${asked().length} questions to Git: ${kinds.join(", ")}`);
  check("nothing but reading was asked of Git", kinds.filter((k) => !READS.includes(k)), []);
  check("not a byte and not a time in the two repositories is different", [one, two].map((f, i) => q(whole(join(f, ".git"))) === q(untouched[i])), [true, true]);

  console.log("An end that is a failure, and one that is not");
  await go(1);
  await w.choose(first);
  await typed("work");
  await says(first, "Работи");
  await typed("exit 3");
  await says(first, FAILED);
  check("it fell while it worked: failed on the tab", await w.js(markOf(first)), [FAILED, "failed"]);
  check("the project counts nobody at work, and has the colour of a failure", await w.js(`(e=>[!!e.querySelector("[data-works]"),e.dataset.colour])(document.querySelector('[data-tab="1"]'))`), [false, "failed"]);
  const ended = await claude("claude-personal");
  await typed("work");
  await says(ended, "Работи");
  await typed("exit 0");
  await says(ended, "Приключила");
  await still();
  await w.picture("5-failed-beside-ended");
  await w.picture("5-failed-beside-ended-dark", true);
  const inOverview = (part) =>
    w.js(`(h=>h?[...h.nextElementSibling.querySelectorAll("[data-row]")].map(r=>[r.dataset.row,r.querySelector(".state").innerText]):[])(document.querySelector("h3[data-part=${part}]"))`);
  await go(0);
  await appears("h3[data-part=failed]");
  check("in the overview it is among the failed, with the cause, and the ended one is not", await inOverview("failed"), [[`s${first}`, FAILED]]);
  check("the number over the list counts it", /\b1\b/.test(await words("[data-group=failed]")));
  await w.picture("6-overview");
  await w.picture("6-overview-dark", true);
  await go(1);
  await w.choose(first);
  check("the line over its terminal says the same", (await words("article .line")).includes("спря неочаквано"));
  await again();
  await w.until(`${markOf(first)}?.[1]!=="failed"`);
  check("started again it is no failure any more", (await w.js(markOf(first)))[1], "not-known");
  await typed("open");
  await typed("work");
  await says(first, "Работи");
  const victims = family(w.pid).filter((p) => p.name === "claude.exe");
  check("one stand-in runs", victims.length, 1);
  execFileSync("taskkill", ["/F", "/PID", `${victims[0].id}`], { stdio: "ignore" });
  await says(first, FAILED);
  check("ended from outside while it worked: failed too", true);
  await again();
  await typed("work");
  await says(first, "Работи");
  await w.click("article [data-do=interrupt]");
  await says(first, "Спряна от теб");
  check("„Стоп“ while it works is no failure", (await w.js(markOf(first)))[1], "over");
  await typed("work");
  await says(first, "Работи");
  await end();
  await sleep(600);
  const spared = await w.js(markOf(first));
  check("„Спри процеса“ while it works is no failure", [spared[0], spared[1]], ["Приключила", "closed"]);
  await w.choose(ended);
  await again();
  await typed("work");
  await says(ended, "Работи");
  await w.click("article [data-do=interrupt]");
  await appears("article [data-do=start]");
  await sleep(600);
  check("nor is it when „Стоп“ ends the program", await w.js(markOf(ended)), ["Приключила", "closed"]);
  await w.choose(first);
  await again();
  await typed("work");
  await says(first, "Работи");
  await w.menu("close");
  await w.click(".ask [data-do=yes]");
  await goes(`.sessions-row [data-session='${first}']`);
  await sleep(600);
  await go(0);
  check("nor is a tab that was closed while it worked", await inOverview("failed"), []);
  await go(1);
  await w.click("[data-do=closed]");
  await w.click(`[data-session='${first}'] [data-do=reopen]`);
  await appears(`.sessions-row [data-session='${first}']`);
  await sleep(600);
  check("also when it is brought back", (await w.js(markOf(first)))?.[1] !== "failed");
  await w.menu("close");
  await goes(`.sessions-row [data-session='${first}']`);

  console.log("Who waits, in the title");
  await go(1);
  const asks = await claude("claude-work");
  await typed("open");
  await typed("work");
  await says(asks, "Работи");
  await sleep(500);
  await said("one that only works is not counted", NAME);
  await typed("ask");
  await w.until(`${markOf(asks)}?.[1]==="waits"`);
  await said("one that waits", `Чакат те: 1 · ${NAME}`);
  await go(2);
  const other = await claude("claude-work");
  await typed("work");
  await typed("question");
  await w.until(`${markOf(other)}?.[1]==="waits"`);
  await said("two in two projects, and no word of what they ask", `Чакат те: 2 · ${NAME}`);
  pictureOfBar(w.pid, "7-title");
  await w.picture("7-two-wait");
  const width = await w.js(`(()=>{const c=document.createElement("canvas").getContext("2d");c.font='12px "Segoe UI Variable Text","Segoe UI"';return Math.round(c.measureText("Чакат те: 2 · ${NAME}").width)})()`);
  console.log(`     the title is ${width} px wide in the letters of the taskbar, at 100%`);
  await typed("answer");
  await w.until(`${markOf(other)}?.[1]!=="waits"`);
  await said("one is answered", `Чакат те: 1 · ${NAME}`);
  await go(1);
  await w.choose(asks);
  await typed("answer");
  await w.until(`${markOf(asks)}?.[1]!=="waits"`);
  await said("nobody waits any more", NAME);

  console.log("After a restart");
  // It stands open since the turns that were asked about.
  await still();
  await w.cross();
  await appears("dialog[aria-labelledby=closing]");
  // The window may be gone before the press is answered.
  await w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  before = looks(one);
  w = await open(data, variables);
  await still();
  check("the place is open as it was left, and asks once", [await titleOfPlace(), looks(one) - before], ["Промени", 1]);
  check("what worked when the window was closed is no failure", (await w.js(markOf(asks)))[1] !== "failed");
  check("and nobody waits in the title", titleOf(w.pid), NAME);

  console.log("A conversation that Claude Code has no more");
  writeFileSync(join(data, "profiles/claude-work/no-conversation.txt"), "");
  await w.choose(asks);
  await appears("[data-what=earlier] .xterm-rows");
  const kept = () => w.js(`${screen}.some(r=>r.includes("<ask "))`);
  check("what it showed before the closing is here", await kept());
  await w.click("article form [data-do=start]");
  await appears("article .line [data-do=fresh-ask]");
  check("„Нов разговор“ is offered at once, beside „Пусни отново“", await w.js(`[...document.querySelectorAll("article .line [data-do]")].map(b=>b.innerText.trim()).filter(Boolean)`), ["Нов разговор", "Пусни отново"]);
  await w.until(`document.querySelector("article .terminal").innerText.includes("No conversation found")`);
  await w.until(`${screen}.some(r=>r.includes("<ask "))`);
  check("the text from before is still here, and the session says that it failed", [await kept(), await w.js(markOf(asks))], [true, [FAILED, "failed"]]);
  await w.picture("8-no-conversation");
  await w.picture("8-no-conversation-dark", true);
  await w.click("article .line [data-do=fresh-ask]");
  await appears(".ask [data-do=yes]");
  check("it asks first: the text goes", (await words(".ask")).includes("показаното тук се изтрива"));
  await w.click(".ask [data-do=yes]");
  await w.until(`document.querySelector("article form [data-do=start]")?.disabled===false`);
  await w.click("article form [data-do=start]");
  await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
  await typed("open");
  await says(asks, "Отворена");
  check("a new conversation runs, and nothing of a new one is offered", await has("article .line [data-do=fresh-ask]"), false);
  await typed("exit 0");
  await says(asks, "Приключила");
  await w.close();
});
