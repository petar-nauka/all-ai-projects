// „Край на деня“: `npm run trial:ending`. Four sessions run with stand-ins, and thirty more in ten projects only
// stand on the page. The last line of the text, `then writes <file>; done`, makes a stand-in really write a file
// and end its turn, so the record is seen the way of a real session: from the program to the disk to the page.
import { copyFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { built, check, open, place, prepare, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];
const START = "article [data-do=start]";
const RECORD = "ЗАПИС.md";
const [PROJECTS, EACH] = [10, 3];

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const names = Array.from({ length: PROJECTS }, (_, at) => `Проект ${String(at + 1).padStart(2, "0")}`);
  for (const name of names) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, STAND_IN));
  copyFileSync(join(built, STAND_IN), join(programs, PLAYS));
  for (const account of ["claude-personal", "codex-work"]) writeFileSync(join(data, "profiles", account, "received.txt"), "");
  writeFileSync(join(data, "profiles/claude-work/stand-in.txt"), "started commands remembers");
  const db = new DatabaseSync(join(data, "project-desk.sqlite"));
  const [today, days] = [Date.now() - 60_000, 86_400_000];
  const session = db.prepare("INSERT INTO sessions (project_id, program, profile, folder, name, used_at) VALUES (?, 'Claude Code', 'claude-personal', ?, ?, ?)");
  const worked = db.prepare("INSERT INTO records (session_id, began_at, worked_at) VALUES (?, ?, ?)");
  names.forEach((name, at) => {
    for (let n = 1; n <= EACH; n++) {
      const { lastInsertRowid: id } = session.run(at + 1, join(folders, name), `Стара ${n}`, today);
      worked.run(id, today - 1000, today);
    }
  });
  // Of yesterday one is there too, the last day with work before this one. One of long ago is not.
  const { lastInsertRowid: yesterday } = session.run(2, join(folders, names[1]), "Вчера", today - days);
  worked.run(yesterday, today - days, today - days);
  const { lastInsertRowid: old } = session.run(1, join(folders, names[0]), "Отдавна", today - 9 * days);
  worked.run(old, today - 9 * days, today - 9 * days);
  // He has closed one that worked today, and one that did not.
  const shut = (id) => (db.prepare("UPDATE sessions SET closed = 1 WHERE id = ?").run(id), id);
  const closedToday = shut(session.run(3, join(folders, names[2]), "Затворена днес", today).lastInsertRowid);
  worked.run(closedToday, today - 1000, today);
  worked.run(shut(session.run(3, join(folders, names[2]), "Затворена вчера", today - days).lastInsertRowid), today - days, today - days);
  db.close();

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const begin = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await begin();
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const press = async (s) => {
    await w.until(`document.querySelector(${q(s)})?.disabled===false`);
    await w.click(s);
  };
  const mark = (id, what) => appears(`.sessions-row [data-session="${id}"] [data-mark][data-class="${what}"]`);
  const row = (id) => `.ending li[data-session="${id}"]`;
  const is = (id, kind) => appears(`${row(id)}[data-kind=${kind}]`);
  /** Its kind, its tick, and whether it can be given. */
  const seen = (id) => w.js(`(l=>l&&[l.dataset.kind,l.querySelector("input").checked,!l.querySelector("input").disabled])(document.querySelector(${q(row(id))}))`);
  const toPage = async () => {
    await w.click("#tab-overview");
    await w.page("#day");
    await w.page("#ending");
    await appears(".ending [data-what=count]");
  };
  const closeAll = async () => {
    w.cross();
    const closing = "dialog[aria-labelledby=closing] [data-do=close-all]";
    await appears(closing);
    void w.click(closing).catch(() => {});
    await w.gone();
  };

  const make = async (account, way = "terminal") => {
    const id = await w.make(account, way);
    await press(START);
    if (way === "terminal") {
      await w.until(`${standing(id)}.startsWith("пусната")`);
      await w.until(`document.querySelector(".xterm-rows")?.innerText.includes("[takes a paste]")`);
      return id;
    }
    if (account.startsWith("claude")) {
      await appears("[data-is=trust]");
      await press("[data-do=trust-yes]");
    }
    await appears(".panel[data-ready=true]");
    return id;
  };
  await w.click('[data-tab="1"] .name');
  const terminal = await make("claude-personal");
  await w.line("open");
  await mark(terminal, "open");
  // After one turn it is known that its field is empty.
  for (const [word, now] of [["work", "works"], ["done", "over"], ["clear", "open"]]) {
    await w.line(word);
    await mark(terminal, now);
  }
  const codex = await make("codex-work");
  const talk = await make("claude-work", "conversation");
  const other = await make("codex-personal", "conversation");

  console.log("Who is there, before anything is sent");
  await toPage();
  await is(terminal, "none");
  check("the terminal has worked and gets a tick; the conversations have not worked; Codex in a terminal is not heard", [await seen(terminal), await seen(talk), await seen(other), await seen(codex)], [["none", true, true], ["idle", false, true], ["idle", false, true], ["deaf", false, true]]);
  const all = PROJECTS * EACH + 2 + 4;
  check("all of today and the one of yesterday, by project, and not the one of long ago nor the one that was closed yesterday", await w.js(`[document.querySelectorAll(".ending li").length,document.querySelectorAll(".ending [data-project]").length,[...document.querySelectorAll(".ending .who")].some(e=>/Отдавна|Затворена вчера/.test(e.textContent))]`), [all, PROJECTS, false]);
  check("the count", await words(".ending [data-what=count]"), `0 от ${all} сесии са със запис.`);
  const folds = `[...document.querySelectorAll(".ending [data-what=off]")]`;
  check("those that do not run are one line at the end of their project, folded", await w.js(`${folds}.slice(0,3).map(d=>[d.querySelector("summary").innerText,d.open,!d.nextElementSibling])`), [["Не са пуснати: 3", false, true], ["Не са пуснати: 4", false, true], ["Не са пуснати: 4", false, true]]);
  check("those that can be asked are in sight without it", await w.js(`[...document.querySelectorAll(".ending li")].filter(l=>l.checkVisibility({contentVisibilityAuto:true})).length`), 4);
  await w.picture("0-folded");
  await w.js(`${folds}.forEach(d=>d.open=true)`);
  check("a closed one is there, with no way to a tab that it has not", [await words(`${row(closedToday)} .what`), await w.js(`document.querySelectorAll(${q(`${row(closedToday)} button`)}).length`)], ["Затворена е и не може да бъде питана.", 0]);
  const inSight = `(b=>{const r=b.getBoundingClientRect();return r.top>=0&&r.bottom<=innerHeight&&document.elementFromPoint(r.left+r.width/2,r.top+r.height/2)===b})(document.querySelector(".ending [data-do=send]"))`;
  const list = `document.querySelector(".ending .all")`;
  check("the list is longer than its place, and the button is in sight at both its ends", [await w.js(`${list}.scrollHeight>${list}.clientHeight`), await w.js(inSight), await w.js(`(${list}.scrollTop=1e6,${inSight})`)], [true, true, true]);
  await w.js(`${list}.scrollTop=0`);
  await w.js(`${folds}.forEach(d=>d.open=false)`);
  await w.picture("1-before");

  console.log("Three are asked, and their records are seen");
  await w.js(`document.querySelector(".ending footer details").open=true`);
  await w.js(`(t=>{t.value=${q(`Запиши докъде си\nthen writes ${RECORD}; done`)};t.dispatchEvent(new Event("input",{bubbles:true}))})(document.querySelector(".ending textarea"))`);
  await w.click(`${row(talk)} input`);
  await w.click(`${row(other)} input`);
  await press(".ending [data-do=send]");
  await is(terminal, "found");
  await is(talk, "found");
  await is(other, "found");
  const found = new RegExp(`^Записът е намерен: ${RECORD}, \\d\\d:\\d\\d\\.$`);
  check("each names its file and the hour", [found.test(await words(`${row(terminal)} .what`)), found.test(await words(`${row(talk)} .what`)), found.test(await words(`${row(other)} .what`))], [true, true, true]);
  check("they are not asked again by themselves", [await seen(terminal), await seen(talk), await seen(other)], [["found", false, true], ["found", false, true], ["found", false, true]]);
  check("nothing is ticked, so nothing can be sent", await w.js(`document.querySelector(".ending [data-do=send]").disabled`));
  await w.js(`document.querySelector(".ending footer details").open=false`);
  await w.picture("2-found");
  const counted = `3 от ${all} сесии са със запис.`;
  check("the count", await words(".ending [data-what=count]"), counted);

  console.log("By the keyboard, and from the overview");
  await w.js(`document.querySelector(${q(`${row(terminal)} [data-do=open-record]`)}).focus()`);
  await w.key("Enter", "Enter", 13);
  await w.until(`[...document.querySelectorAll("[role=tab]")].some(t=>t.innerText.includes(${q(RECORD)}))`);
  check("Enter on „Отвори записа“ opens the file in its project", await w.js(`document.querySelector('[data-tab="1"] [role=tab]')?.getAttribute("aria-selected")??document.querySelector('[data-tab="1"]')?.getAttribute("aria-selected")`), "true");
  await w.picture("3-the-record");
  await w.click("#tab-overview");
  check("the line in the overview counts the same", await words("[data-what=ending-line] p"), `Край на деня: ${counted}`);
  await w.picture("4-overview");
  await w.js(`document.querySelector("[data-do=ending-look]").focus()`);
  await w.key("Enter", "Enter", 13);
  await appears(".ending [data-what=count]");

  console.log("Work after the record");
  await w.click('[data-tab="1"] .name');
  await w.choose(terminal);
  await w.click(".xterm-screen");
  await w.line("work");
  await mark(terminal, "works");
  await w.line("done");
  await mark(terminal, "over");
  // „done“ was typed while it worked, so its field may hold a text: no tick by itself until it is seen empty.
  await w.line("clear");
  await mark(terminal, "open");
  await toPage();
  await is(terminal, "later");
  check("the record is said to be older, and there is a tick again", [(await words(`${row(terminal)} .what`)).includes("след него е работила"), (await seen(terminal))[1]], [true, true]);
  // The two parts of „Денят“, and the way back past both.
  await press(".ending [data-part-of=day]");
  await appears(".day [data-what=record]");
  check("the first part, with the keyboard on its press", await w.js(`[document.activeElement?.dataset.partOf,document.activeElement?.ariaPressed]`), ["day", "true"]);
  await press(".day #ending");
  await appears(".ending [data-what=count]");
  await w.click(".ending [data-do=back]");
  check("back leads past both parts", await w.js(`!document.querySelector(".ending, .day")&&!!document.querySelector("#day")`));
  await toPage();
  await closeAll();

  console.log("After a new start of the program");
  w = await begin();
  await toPage();
  await is(terminal, "off");
  check("one that does not run keeps its last record in sight, and cannot be asked", [(await words(`${row(terminal)} .what`)).startsWith("Не е пусната и не може да бъде питана. Последният ѝ запис е от"), (await seen(terminal))[2]], [true, false]);
  check("its project is open, because its record is of today; the others stay folded", await w.js(`${folds}.map(d=>d.open)`), [true, ...Array(PROJECTS - 1).fill(false)]);
  await sleep(300);
  await w.picture("5-new-start");
  w.cross();
  await w.gone();
});
