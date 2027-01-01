// An idea is written down by one key and nothing under it hears it: `npm run trial:ideas`. The projects
// and their files are made here, also one that the user has had before; Claude Code is a stand-in.
//   node scripts/trial-ideas.mjs [folder for pictures]
import { appendFileSync, chmodSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { check, front, open, place, prepare, screen, sleep, text, trial } from "./window.mjs";
import { NAME } from "../../words/both.ts";

const q = JSON.stringify;
const CTRL_SHIFT = 10;
const FIELD = "dialog[data-ideas=new] textarea";
const OWN = "нови идеи.md";
// His own words, and no end of the last line.
const HIS = "\ufeffТук ще записвам идеите си.\r\n\r\n- да има тъмна тема\r\nи още нещо без край на реда";

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const [shop, magazine] = ["Магазин", "Списание"].map((n) => join(folders, n));
  for (const folder of [shop, magazine]) mkdirSync(folder, { recursive: true });
  writeFileSync(join(shop, OWN), HIS);
  prepare(data, folders, programs);
  writeFileSync(join(data, "profiles/claude-personal/received.txt"), "");
  const received = () => readFileSync(join(data, "profiles/claude-personal/received.txt"), "utf8");
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const kept = () => (existsSync(join(data, "ideas.json")) ? JSON.parse(readFileSync(join(data, "ideas.json"), "utf8")) : null);
  const inProgram = () => kept()?.ideas.map((idea) => idea.text) ?? [];
  const his = () => readFileSync(join(shop, OWN), "utf8");
  let w = await start();

  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const said = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  /** With a Bulgarian letter, as with his keyboard. */
  const press = () => w.key("KeyI", "и", 73, CTRL_SHIFT);
  const enter = () => w.key("Enter", "Enter", 13);
  const escape = () => w.key("Escape", "Escape", 27);
  const write = async (words) => {
    await press();
    await appears(FIELD);
    await w.type(words);
    await enter();
    await goes(FIELD);
  };
  const page = async () => {
    if (await has(".ideas")) return;
    await w.click("#tab-overview");
    await w.click("#ideas");
    await appears(".ideas");
  };
  /** The page takes no press before the last one is done, also in the file. */
  const done = () => w.until(`document.querySelector(".ideas:not([aria-busy=true])")`);
  const group = (id) => `.ideas [data-group="${id}"]`;
  const rows = (id) => w.js(`[...document.querySelectorAll(${q(`${group(id)} .text`)})].map(e=>e.innerText)`);
  const becomes = async (what, expression, expected = true) => {
    await w.until(`JSON.stringify(${expression})===${q(q(expected))}`).catch(() => {});
    check(what, await w.js(expression), expected);
  };
  const rowsOf = (id) => `[...document.querySelectorAll(${q(`${group(id)} .text`)})].map(e=>e.innerText)`;
  const project = async (n) => {
    if (await has(`[data-tab="${n}"]`)) await w.click(`[data-tab="${n}"] .name`);
    else {
      await w.click("#tab-overview");
      await w.click(`li[data-project="${n}"] .open`);
    }
    await appears(".row[data-path]");
  };
  /** Its session still works, so the window asks. */
  const closeAll = async () => {
    w.cross();
    await appears("dialog[aria-labelledby=closing]");
    await w.click("[data-do=close-all]").catch(() => {});
    await w.gone();
  };
  const stands = `document.activeElement===document.querySelector(".terminal textarea")`;

  console.log("Over a terminal");
  await project(1);
  await w.make("claude-personal");
  await w.click("article [data-do=start]");
  await w.until(`${screen}.some(l=>l.startsWith("[takes a paste]"))`);
  await w.until(stands);
  // After the last line that it says by itself.
  const before = [await w.js(screen), received()];
  await press();
  await appears(FIELD);
  check("the key opens the field, for the project in front, with the keyboard in it", [await w.js(`document.activeElement===document.querySelector(${q(FIELD)})`), await w.js(`document.querySelector("dialog[data-ideas=new] select").selectedOptions[0].text`)], [true, "Магазин"]);
  await w.type("бутонът за износ");
  await w.key("Enter", "Enter", 13, 8);
  await w.type("да помни папката");
  check("Shift+Enter makes a new line", await w.js(`document.querySelector(${q(FIELD)}).value`), "бутонът за износ\nда помни папката");
  await w.picture("1-field");
  await w.picture("1-field-dark", true);
  await enter();
  await goes(FIELD);
  check("Enter keeps it, and says for which project", await said("[data-ideas=told]"), "Идеята е запазена за „Магазин“.");
  await w.picture("2-told");
  check("it is in the data of the program", inProgram(), ["бутонът за износ\nда помни папката"]);
  await w.until(stands);
  check("the terminal has the keyboard again, and has heard nothing", [await w.js(screen), received()], before);
  check("his file is as it was", his(), HIS);

  console.log("Escape loses nothing");
  await press();
  await appears(FIELD);
  await w.type("половин ид");
  await escape();
  await goes(FIELD);
  await press();
  await appears(FIELD);
  check("it is there at the next opening", await w.js(`document.querySelector(${q(FIELD)}).value`), "половин ид");
  await press();
  await goes(FIELD);
  check("the same key puts it away too; it is no idea yet", inProgram().length, 1);
  await closeAll();
  w = await start();
  await press();
  await appears(FIELD);
  check("and after a restart", await w.js(`document.querySelector(${q(FIELD)}).value`), "половин ид");
  await w.type("ея");
  await enter();
  await goes(FIELD);
  check("then Enter keeps it", inProgram().at(-1), "половин идея");
  await press();
  await appears(FIELD);
  check("and the field is empty", await w.js(`document.querySelector(${q(FIELD)}).value`), "");
  await enter();
  await appears("dialog[data-ideas=new] [role=alert]");
  check("an empty one is not kept", inProgram().length, 2);
  await escape();
  await goes(FIELD);

  console.log("The page, and a file of the project");
  await page();
  await becomes("both are there, the newest first", rowsOf(1), ["половин идея", "бутонът за износ\nда помни папката"]);
  check("and it says where they are", (await said(`${group(1)} .head`)).includes(`Пазят се само в ${NAME}.`));
  await w.picture("3-page");
  await w.click(`${group(1)} [data-do=to-file]`);
  await appears("dialog[data-ideas=file]");
  await w.picture("4-file");
  await w.js(`(f=>{f.focus();f.select()})(document.querySelector("dialog[data-ideas=file] [data-field=name]"))`);
  await w.type(OWN);
  await w.click("dialog[data-ideas=file] [data-do=keep-there]");
  await appears("dialog[data-ideas=file] [role=alert]");
  check("a new file replaces none", [(await said("dialog[data-ideas=file] [role=alert]")).startsWith("Вече има файл с това име."), his()], [true, HIS]);
  // The dialog of Windows cannot be reached from here; the name that it would give is given in its place.
  await w.js(`(()=>{const now=window.fetch;window.fetch=async(to,...more)=>String(to).includes("choose_ideas_file")?new Response(${q(q(OWN))},{headers:{"Tauri-Response":"ok","Content-Type":"application/json"}}):now(to,...more)})()`);
  await w.click("dialog[data-ideas=file] [data-do=choose]");
  await w.until(`document.querySelector("dialog[data-ideas=file]").innerText.includes(${q(OWN)})`);
  await w.click("dialog[data-ideas=file] [data-do=keep-there]");
  await goes("dialog[data-ideas=file]");
  const after = his();
  check("every sign of his file is there, and the ideas come after them", [after.startsWith(`${HIS}\r\n- `), after.slice(HIS.length).replace(/\d{4}-\d\d-\d\d \d\d:\d\d/g, "AT")], [true, "\r\n- AT · бутонът за износ\r\n  да помни папката\r\n- AT · половин идея\r\n"]);
  check("they left the program", inProgram(), []);
  await becomes("the page reads them from the file, and says that it has another text", `[${rowsOf(1)}.length,!!document.querySelector(${q(`${group(1)} [data-what=other]`)})]`, [2, true]);
  await w.picture("5-in-file");

  console.log("Somebody else writes there");
  await project(1);
  await press();
  await appears(FIELD);
  await w.type("докато пиша");
  appendFileSync(join(shop, OWN), "дописано отвън\r\n");
  await enter();
  await goes(FIELD);
  await w.until(`true`);
  for (let i = 0; i < 100 && inProgram().length; i++) await sleep(50);
  check("what was written meanwhile stays, and the idea is after it", /дописано отвън\r\n- [\d-]+ [\d:]+ · докато пиша\r\n$/.test(his()));

  console.log("What the file does not take waits");
  await w.click(`.row[data-path="${OWN}"]`);
  await w.until(`document.querySelector("footer [data-record]")?.dataset.record==="saved"`);
  await w.js(`document.querySelector(".cm-content").focus()`);
  await w.key("End", "End", 35, 2);
  await w.type("незаписано");
  await w.until(`document.querySelector("footer [data-record]")?.dataset.record==="unsaved"`);
  const open_ = his();
  await write("чака редактора");
  await w.until(`document.querySelector("[data-ideas=told]")?.innerText.includes("не влезе")`);
  check("nothing is written under the open editor, and it says why", [his(), await said("[data-ideas=told]")], [open_, "Идеята е запазена за „Магазин“. 1 идея не влезе във файла: файлът е отворен тук с незаписани промени. Виж идеите"]);
  await w.picture("6-waits");
  await w.click("[data-ideas=told] [data-do=see]");
  await appears(`${group(1)} [data-what=waits]`);
  await w.picture("7-waits-page");
  check("it is among the others", (await rows(1)).includes("чака редактора"));
  await w.click(`${group(1)} [data-do=again]`);
  await done();
  await sleep(400);
  check("again: still not", [his(), inProgram()], [open_, ["чака редактора"]]);
  await project(1);
  await w.key("KeyS", "с", 83, 2);
  await w.until(`document.querySelector("footer [data-record]")?.dataset.record==="saved"`);
  chmodSync(join(shop, OWN), 0o444);
  await page();
  await w.click(`${group(1)} [data-do=again]`);
  await w.until(`document.querySelector(${q(`${group(1)} [data-what=waits]`)})?.innerText.includes("няма право")`);
  check("a file that may not be written keeps it here too", inProgram(), ["чака редактора"]);
  await done();
  chmodSync(join(shop, OWN), 0o666);
  await w.click(`${group(1)} [data-do=again]`);
  await goes(`${group(1)} [data-what=waits]`);
  check("and then it goes in, once", [his().match(/чака редактора/g).length, inProgram()], [1, []]);

  console.log("The buttons of an idea");
  const first = `${group(1)} li:first-child`;
  await done();
  const [top] = await rows(1);
  const whole = his();
  await w.click(`${first} [data-do=remove]`);
  await appears("[data-what=removed]");
  check("„Махни“ takes one out of the file, and nothing else", [his().includes(top), his().length < whole.length, his().startsWith(HIS)], [false, true, true]);
  await done();
  await w.click("[data-do=undo]");
  // In the file, and not only on the page: until then the program holds the file against others.
  await becomes("„Върни“ brings it back", `[...document.querySelectorAll(${q(`${group(1)} [data-idea=file] .text`)})].some(e=>e.innerText===${q(top)})`);
  await done();
  writeFileSync(join(shop, OWN), his().replace("половин идея", "половин идея, сменена отвън"));
  const old = await w.js(`[...document.querySelectorAll(${q(`${group(1)} li`)})].findIndex(e=>e.querySelector(".text")?.innerText==="половин идея")+1`);
  await w.click(`${group(1)} li:nth-child(${old}) [data-do=remove]`);
  await appears(`${group(1)} li [role=alert]`);
  check("one that was changed outside is not touched", [await said(`${group(1)} li [role=alert]`), his().includes("половин идея, сменена отвън")], ["Тази идея вече е променена във файла. Махни я там.", true]);
  await w.click(`${first} [data-do=session]`);
  await appears(`${first} [role=alert]`);
  check("without a session that runs it says so", await said(`${first} [role=alert]`), "В „Магазин“ няма пусната сесия, която да я вземе.");
  await w.click(`${first} [data-do=task]`);
  await w.until(`document.querySelector(".tasks")`);
  await w.until(`[...document.querySelectorAll(".tasks textarea, .tasks input")].some(e=>e.value===${q(top)})`);
  check("„Направи задача…“ puts it in a proposal of its project", await w.js(front), "Магазин");
  await w.picture("8-task");

  console.log("To a session, which is not sent anything");
  await w.click("article [data-do=start], article [data-do=resume], article [data-do=continue]").catch(() => {});
  await w.until(`${screen}.some(l=>l.startsWith("[takes a paste]"))`);
  writeFileSync(join(data, "profiles/claude-personal/received.txt"), "");
  await page();
  await appears(`${first} [data-do=session]`);
  const [given] = await rows(1);
  await w.click(`${first} [data-do=session]`);
  await appears("[role=menu] button");
  await w.picture("9-sessions");
  await w.click("[role=menu] button");
  await w.until(stands);
  for (let i = 0; i < 100 && !received(); i++) await sleep(50);
  check("the text is in its field, as a paste without Enter", received(), `\x1b[200~${given.replaceAll("\n", "\r")}\x1b[201~`);
  check("its project is in front", await w.js(front), "Магазин");
  await page();
  check("the page says where it went, and not that it was sent", (await said(`${first} [data-what=given]`)).startsWith("Беше сложена в полето на „Сесия 1“."));

  console.log("Without a project, and a project that is taken off the list");
  await w.click(".ideas [data-do=new]");
  await appears(FIELD);
  await w.type("за никой");
  await enter();
  await goes(FIELD);
  await becomes("from the page it is for no project", rowsOf("none"), ["за никой"]);
  await w.click(`${group("none")} [data-do=move]`);
  await w.click(`[role=menu] [data-menu="2"]`);
  await becomes("and goes to one", `[${rowsOf(2)},document.querySelector(${q(group("none"))})===null]`, [["за никой"], true]);
  await w.click("#tab-overview");
  await w.click(`li[data-project="2"] [data-do=ask]`);
  await w.click(`li[data-project="2"] [data-do=remove]`);
  await goes(`li[data-project="2"]`);
  await page();
  await becomes("of a project that is gone they stay, for none", rowsOf("none"), ["за никой"]);
  await w.size(720, 520);
  await w.picture("10-smallest");
  check("in the smallest window nothing goes out of it", await w.js(`document.documentElement.scrollWidth`), 720);
  await w.size();

  console.log("A damaged record");
  await closeAll();
  writeFileSync(join(data, "ideas.json"), "{\"form\":1,\"ide");
  w = await start();
  await press();
  await appears(FIELD);
  await w.type("нова");
  await enter();
  await appears("dialog[data-ideas=new] [role=alert]");
  check("the field says so, keeps the text, and nothing is written over it", [await w.js(`document.querySelector(${q(FIELD)}).value`), readFileSync(join(data, "ideas.json"), "utf8")], ["нова", "{\"form\":1,\"ide"]);
  await escape();
  await page();
  await w.picture("11-damaged");
  await w.click("[data-do=aside]");
  await goes("[data-do=aside]");
  check("put aside, whole", readFileSync(join(data, "ideas.damaged-1.json"), "utf8"), "{\"form\":1,\"ide");
  await w.close();
});
