// A review of the changes of a project, in the built trial window: `npm run trial:changes`. With a
// folder as an argument the pictures of the window are kept there. Codex is played by the
// stand-in; the repositories are made by the trial window, each in the folder of its scene, and
// Git only reads them here. The clipboard of Windows is not touched and no browser is opened.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { family, left, open, sleep } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
let failed = 0;
let checks = 0;
function check(what, seen, expected = true) {
  checks++;
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

let w;
let tab = 0;
const q = JSON.stringify;
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const all = (selector, what = `innerText.replace(/\\s+/g," ").trim()`) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.${what})`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
const enter = () => w.key("Enter", "Enter", 13);
const escape = () => w.key("Escape", "Escape", 27);
const down = () => w.key("ArrowDown", "ArrowDown", 40);
const size = (width, height) => w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
const quiet = () => appears(".panel[data-turn=none]");
/** Wholly in the window, and not under something else. */
const seen = (selector) =>
  w.js(`(()=>{const e=document.querySelector(${q(selector)});if(!e)return false;const b=e.getBoundingClientRect();const o=document.elementFromPoint(b.x+b.width/2,b.y+b.height/2);return b.top>=0&&b.bottom<=innerHeight&&(e===o||e.contains(o))})()`);

async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await appears(".panel[data-ready=true]");
}
async function menu() {
  await w.click("[data-do=more]");
  await appears("[data-do=review]:not(:disabled)");
  await w.click("[data-do=review]");
  await w.until(`document.querySelector("[data-menu=review]")&&!document.querySelector("[data-menu=review] [role=status]")`);
  await sleep(100);
}
/** The whole of it: the menu, the press and the end. */
async function review(play) {
  await begin(play);
  await menu();
  await w.click("[data-do=review-yes]");
  await quietAfter();
}
async function quietAfter() {
  await appears("[data-is=review]");
  await quiet();
  await sleep(150);
}
let start = 1;
const home = (n = tab) => {
  const plays = join(w.place, "plays");
  return join(plays, readdirSync(plays).sort((a, b) => statSync(join(plays, a)).birthtimeMs - statSync(join(plays, b)).birthtimeMs).at(start - 1), `${n}`);
};
const project = () => join(home(), "Моят проект");
const lines = () => readFileSync(join(home(), "record.jsonl"), "utf8").split("\n").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7)));
const asked = (method) => lines().filter((m) => m.method === method).map((m) => m.params);
const git = (...what) => execFileSync("git", ["--no-optional-locks", "-C", project(), ...what], { encoding: "utf8" }).trim();
/** Every file of the project, with what is in it and when it was written. */
function whole(folder = project()) {
  const sum = createHash("sha256");
  const walk = (place) => {
    for (const one of readdirSync(place, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
      const path = join(place, one.name);
      sum.update(path);
      if (one.isDirectory()) walk(path);
      else sum.update(readFileSync(path)).update(`${statSync(path).mtimeMs}`);
    }
  };
  walk(folder);
  return sum.digest("hex");
}
/** With `textContent`: what is not in sight is not drawn, and has no `innerText`. */
const places = () => all("[data-finding] .place", `textContent.replace(/\\s+/g," ").trim()`);

try {
  w = await open(pictures);
  await size(1000, 900);

  console.log("What can be reviewed");
  await begin("review");
  const before = whole();
  await menu();
  check("the changes that are not committed are chosen first", await all("[data-menu=review] [aria-pressed=true]"), ["Без commit"]);
  check("how many there are, as Git says", await text("[data-is=about]"), "Всичко, което още няма commit в клона „main“: променени файлове 4, нови 1.");
  check("what it costs and whom", await text("[data-is=cost]"), "Това е работа на модела stand-in. Брои се към абонамента на az@example.com, както един ход. Докато трае, Codex не пита за разрешения и не приема съобщения.");
  check("with a sandbox nothing is said against it", [await has("[data-is=cannot-read]"), await has("[data-is=maybe-cannot-read]")], [false, false]);
  check("the press is in sight", [await seen("[data-do=review-yes]"), await seen("[data-do=review-no]")], [true, true]);
  await w.picture("1-choice");
  await w.click("[data-what=commit]");
  check("a commit: nothing to press until one is chosen", await w.js(`document.querySelector("[data-do=review-yes]").disabled`));
  check("the last twenty, as Git names them", await all("[data-commit]", "dataset.commit"), git("log", "-n", "20", "--format=%h").split("\n"));
  check("and with their titles", (await all("[data-commit]"))[0].startsWith("Подреждане на снимките, стъпка 24"));
  check("the press stays in sight over the long list", await seen("[data-do=review-yes]"));
  await w.picture("2-commits");
  await w.click("[data-what=branch]");
  check("the other branches, and what they lack", (await all("[data-branch]")).sort(), ["опит/по-бързо Commit, които ги няма в него: 4", "стара-подредба Commit, които ги няма в него: 21", "същото само промените без commit"]);
  await w.picture("3-branches");
  await w.click(`[data-branch="стара-подредба"]`);
  check("one is chosen and marked", await all("[data-branch][aria-checked=true]", "dataset.branch"), ["стара-подредба"]);
  await w.click("[data-what=commit]");
  await w.click("[data-commit]");
  await w.click("[data-what=changes]");
  await sleep(300);
  check("back to the changes, and still nothing begins", [await has("[data-menu=review]"), await all("[data-what][aria-pressed=true]", "dataset.what")], [true, ["changes"]]);
  await escape();
  check("Esc closes it", await has("[data-menu]"), false);
  await menu();
  await w.click("[data-do=review-no]");
  check("„Не сега“ closes it", await has("[data-menu]"), false);
  await menu();
  await down();
  await enter();
  check("a key only chooses", [await has("[data-menu=review]"), await all("[data-what][aria-pressed=true]", "dataset.what")], [true, ["commit"]]);
  await escape();
  check("nothing was asked of Codex by any of this", [asked("review/start").length, asked("turn/start").length], [0, 0]);
  check("and Git has changed nothing in the project", whole(), before);

  console.log("Five findings in three files");
  await menu();
  await w.click("[data-do=review-yes]");
  await appears("[data-is=reviews]");
  check("while it goes on, what is reviewed", [await text("[data-is=review]"), await text("[data-is=reviews]")], ["Прегледай промените без commit", "Codex преглежда промените без commit…"]);
  await quietAfter();
  check("Codex was asked once, for the changes", asked("review/start").map((p) => p.target), [{ type: "uncommittedChanges" }]);
  check("it is a list", [await text(".findings h3"), await all("[data-finding] .grave"), await places()], [
    "Codex намери 5 забележки",
    ["P0, най-тежка", "P1, спешна", "P2, обикновена", "P3, дребна", "без степен"],
    ["скриптове/подреди.py, редове 14–16", "скриптове/подреди.py, ред 8", "скриптове/подреди.py, редове 3–5", "план за снимките.md, ред 1", "бележки/списък.md, редове 1–2"],
  ]);
  check("the words are formatted", [await has("[data-finding] .page strong"), await has("[data-finding] .page .code"), (await all("[data-finding] li")).length], [true, true, 2]);
  check("what Codex says twice stands once", await has("article.answer"), false);
  check("it is over", [await has("[data-is=reviews]"), await text("[data-do=say]")], [false, "Изпрати"]);
  check("it is read from its beginning", [await seen(".findings h3"), await w.js(`document.querySelector(".list").scrollTop>0`)], [true, true]);
  await w.click(`[data-finding="1"] [data-do=open-finding]`);
  check("a press gives the window the path and the line", await text("[data-is=opened]"), "Редакторът щеше да отвори скриптове/подреди.py на ред 8. Скрий");
  await w.js(`document.querySelector('[data-finding="4"] [data-do=open-finding]').focus()`);
  await enter();
  check("and from the keyboard", await text("[data-is=opened]"), "Редакторът щеше да отвори бележки/списък.md на ред 1. Скрий");
  await w.click("[data-is=opened] button");
  for (const [theme, name] of [["light", "4-findings-light"], ["dark", "5-findings-dark"]]) {
    await w.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: theme }] });
    await w.js(`document.querySelector(".list").scrollTop=0`);
    await sleep(300);
    await w.picture(name);
  }
  await w.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "light" }] });
  check("nothing is written into the project by the page", whole(), before);

  console.log("A commit and a branch");
  await menu();
  await w.click("[data-what=commit]");
  const third = git("log", "-n", "1", "--skip=2", "--format=%H");
  await w.click(`[data-commit="${git("log", "-n", "1", "--skip=2", "--format=%h")}"]`);
  await w.click("[data-do=review-yes]");
  await w.until(`document.querySelectorAll(".findings").length===2`);
  await quiet();
  await menu();
  await w.click("[data-what=branch]");
  await w.click(`[data-branch="опит/по-бързо"]`);
  await w.click("[data-do=review-yes]");
  await w.until(`document.querySelectorAll(".findings").length===3`);
  await quiet();
  check("Codex gets the names that Git gave", asked("review/start").slice(1).map((p) => p.target), [
    { sha: third, title: "Подреждане на снимките, стъпка 22", type: "commit" },
    { branch: "опит/по-бързо", type: "baseBranch" },
  ]);
  check("and the conversation says of what each was", await all("[data-is=review]"), ["Прегледай промените без commit", `Прегледай commit ${third.slice(0, 7)} „Подреждане на снимките, стъпка 22“`, "Прегледай разликата с клона „опит/по-бързо“"]);

  console.log("After a new start");
  const stood = [await all("[data-is=review]"), await all(".findings h3"), await places()];
  await w.click("[data-do=end]");
  await w.click("[data-do=end-yes]");
  await appears("[data-do=start]");
  await w.click("[data-do=start]");
  await appears(".panel[data-ready=true]");
  check("of the server they stand where they were", [await all("[data-is=review]"), await all(".findings h3"), await places()], stood);
  const returnTo = home();

  console.log("Nothing to review");
  await begin("review-nowhere");
  await menu();
  check("a folder with no repository is said, with nothing to press", [await text("[data-is=no-repository]"), await all("[data-menu] button")], ["Папката на проекта не е в хранилище на Git. Без него не се знае какво е променено и няма какво да се прегледа.", []]);
  await w.picture("6-no-repository");
  await escape();
  check("Esc closes that too", await has("[data-menu]"), false);
  await begin("review-same");
  await menu();
  check("nothing changed is said, and is no choice", [await text("[data-is=nothing-changed]"), await all("[data-what]", "dataset.what"), await w.js(`document.querySelector("[data-do=review-yes]").disabled`)], ["Няма промени без commit.", ["commit", "branch"], true]);
  await w.click("[data-what=branch]");
  check("a branch with no difference cannot be chosen", await w.js(`document.querySelector('[data-branch="същото"]').disabled`));
  await escape();

  console.log("Other ends");
  await review("review-none");
  check("nothing found is said plainly", [await text(".findings h3"), await has("[data-finding]")], ["Codex не намери нищо за отбелязване.", false]);
  await review("review-out");
  check("what leads out of the project is shown", (await places()).map((p) => p.replace(/^.*\\\.\./, "…\\..")), [
    "скриптове/подреди.py, редове 3–5",
    "C:\\Windows\\win.ini, ред 1 извън проекта, не се отваря оттук",
    "…\\..\\account.json, ред 1 извън проекта, не се отваря оттук",
    "\\\\nowhere.example\\share\\a.md, ред 1 извън проекта, не се отваря оттук",
    "изтрит.md, редове 7–9 в проекта няма такъв файл",
  ]);
  check("and only the one in it can be pressed", await all("[data-do=open-finding]", "textContent"), ["скриптове/подреди.py, редове 3–5"]);
  await w.click(`[data-finding="1"] [data-is=place]`);
  check("a press on another opens nothing", await has("[data-is=opened]"), false);
  await review("review-odd");
  check("a finding in another form is shown as it is", [await text(".findings h3"), (await text("[data-is=other-form]")).includes("Навсякъде липсват проверки")], ["Codex намери 1 забележка и още нещо в друга форма", true]);
  await review("review-words");
  check("words with no list are shown as words", [await text(".findings h3"), await text(".findings .page ol li:last-child")], ["Codex не даде списък, който този прозорец познава. Ето думите му:", "Годината в плана е грешна."]);
  await review("review-fails");
  check("a failure is said once", [await all(".list .bad"), await has(".findings")], [["Ходът завърши с грешка. the limit is reached"], false]);

  console.log("Without the sandbox");
  await begin("review-blind");
  await menu();
  check("what is lost is said before the press", await text("[data-is=cannot-read]"), "Защитата на Codex за Windows (sandbox) тук не е настроена. Без нея Codex може сам да откаже командите, с които чете промените. Ако натиснеш, ходът се брои, а прегледът може да е празен.");
  check("and the press is still possible and in sight", [await w.js(`document.querySelector("[data-do=review-yes]").disabled`), await seen("[data-do=review-yes]")], [false, true]);
  await w.picture("7-no-sandbox");
  await w.click("[data-do=review-yes]");
  await quietAfter();
  check("then it is not called a clean review", await text(".findings h3"), "Codex не изброи забележки, но и никоя негова команда не успя. Не се знае дали е прочел промените.");

  console.log("While Codex reviews");
  await begin("review-long");
  await w.click(".write textarea");
  await w.type("a");
  await w.js(`document.querySelector("#own").click()`);
  await menu();
  await w.click("[data-do=review-yes]");
  await appears(".panel[data-turn=works]");
  check("the line of the window says it too", await text("[data-own=state]"), "Преглежда");
  await w.click(".write textarea");
  await w.type("b");
  await enter();
  await sleep(300);
  check("a message is not taken and not lost", [await w.js(`document.querySelector(".write textarea").value`), asked("turn/steer").length, asked("turn/start").length], ["ab", 0, 0]);
  check("and it is said why", [await w.js(`document.querySelector("[data-do=add]").disabled`), await w.js(`document.querySelector("[data-do=add]").title`), await w.js(`document.querySelector(".write textarea").placeholder`)], [true, "Codex не приема съобщения, докато преглежда.", "Codex преглежда промените. Това ще го изпратиш след края."]);
  await w.click("[data-do=more]");
  check("a second review is not offered", [await w.js(`document.querySelector("[data-do=review]").disabled`), await text("[data-do=review] small")], [true, "Когато този ход свърши."]);
  await escape();
  await w.click("[data-do=stop]");
  await quiet();
  check("„Спри хода“ ends it", [await all(".list > p"), await has("[data-is=reviews]"), asked("turn/interrupt").length], [["Команда, изпълнена, код 0: git status --short", "Ходът е прекъснат. Прегледът не е довършен и от него няма забележки."], false, 1]);
  check("and what was typed can be sent", [await w.js(`document.querySelector(".write textarea").value`), await w.js(`document.querySelector("[data-do=say]").disabled`)], ["ab", false]);
  await w.js(`document.querySelector("#own").click()`);

  console.log("A small window");
  // The tabs of the trial window would take all of it.
  while (await has("[data-tab]")) await w.click("[data-tab] [data-do=close]");
  await size(480, 420);
  await begin("review-blind");
  await menu();
  await w.js(`document.querySelector("[data-what=commit]").scrollIntoView({block:"nearest"})`);
  check("the choices are reached", await seen("[data-what=commit]"));
  await w.js(`document.querySelector("[data-do=review-yes]").scrollIntoView({block:"nearest"})`);
  check("and the press", await seen("[data-do=review-yes]"));
  await w.picture("8-small");
  await w.click("[data-do=review-yes]");
  await quietAfter();
  check("what it ended with is in sight", await seen(".findings .page"));
  await size(1000, 900);

  console.log("After a sudden end");
  await review("review-crash");
  check("Codex stopped in the middle", await all(".list .bad"), ["Codex спря по средата на хода. Нищо не се изпраща повторно само."]);
  const broken = home();
  check("the page had no error", w.problems, []);
  // The whole window ends as in a crash, and another one returns to the two conversations.
  const first = family(w.pid);
  await w.close(true, true);
  check("nothing runs after it", await left(first), []);
  const { place } = w;
  for (const [folder, last] of [[returnTo, false], [broken, true]]) {
    w = await open(pictures, place, { DESK_CODEX_TRIAL_EARLIER: folder });
    [tab, start] = [0, start + 1];
    await size(1000, 900);
    await begin("review");
    if (last) check("a review that was broken off says so", [await all("[data-is=review]"), await all(".list > p")], [["Прегледай промените без commit"], ["Ходът е прекъснат. Прегледът не е довършен и от него няма забележки."]]);
    else {
      check("the findings stand where they were", [await all("[data-is=review]"), await all(".findings h3"), await places()], stood);
      await w.click(`[data-finding="3"] [data-do=open-finding]`);
      check("and still lead to their files", await text("[data-is=opened]"), "Редакторът щеше да отвори план за снимките.md на ред 1. Скрий");
    }
    check("the page had no error", w.problems, []);
    const these = family(w.pid);
    await w.close(false, !last);
    check("nothing runs after it", await left(these), []);
  }
  w = null;
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
} finally {
  await w?.close(true).catch(() => {});
}
console.log(`${checks - failed} of ${checks} checks passed`);
process.exit(failed ? 1 : 0);
