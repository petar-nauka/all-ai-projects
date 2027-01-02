// The question before the window or the tab of a project closes: its buttons stand still from the
// first frame on, whatever comes late, and a disk that does not answer holds no window:
// `npm run trial:question`. The folders are made here and the agent programs are stand-ins. A slow
// disk is an answer that this trial holds back on its way to the Rust side.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { began, check, family, open, place, prepare, screen, sleep, text, trial } from "./window.mjs";
import { NAME } from "../../words/both.ts";

const q = JSON.stringify;
const CTRL = 2;
const NOTES = "бележки.md";
const question = "dialog[aria-labelledby=closing]";
const record = `document.querySelector("footer [data-record]")?.dataset.record`;
const docInFront = `document.querySelector(".tab[data-doc].front")?.dataset.doc`;
const RUNS = `${began} && ${screen}.some(r=>r.includes("[takes a paste]"))`;
/** What the question asks the Rust side: is a proposal kept, and is the draft on the disk. */
const ASKS = ["desk-tasks|unapproved", "write_draft"];
const LOST = "Няма чернова и без запис ще се загуби: „.env“.";

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of [1, 2]) {
    mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
    writeFileSync(join(folders, `Проект ${n}`, NOTES), "Първи ред.\n");
  }
  writeFileSync(join(folders, "Проект 1", ".env"), "KEY=измислен\n");
  prepare(data, folders, programs);
  writeFileSync(join(data, "profiles/claude-work/received.txt"), "");
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const start = async (width = 1200, height = 800) => {
    w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
    await w.size(width, height);
    // Every answer that is held goes on after its time; and each frame with a question is written down.
    await w.js(`(()=>{const now=window.fetch, held=window.held={};
      window.fetch=async(to,...more)=>{
        const name=Object.keys(held).find(n=>decodeURIComponent(String(to)).includes(n));
        if(name&&held[name]) await new Promise(r=>setTimeout(r,held[name]));
        return now(to,...more)};
      window.frames_=[]; let asked=0;
      window.addEventListener("desk-closing",()=>asked=performance.now(),true);
      // Without the one pixel by which a pressed button goes down itself.
      const look=()=>{const d=document.querySelector(${q(question)}),at=d?.getBoundingClientRect();
        if(d?.open) window.frames_.push({at:Math.round(performance.now()-asked),
          buttons:[...d.querySelectorAll(".actions button")].map(b=>b.dataset.do+" "+Math.round(at.x+b.offsetLeft)+","+Math.round(at.y+b.offsetTop)).join("; "),
          says:d.querySelector(".says").innerText.replace(/\\s+/g," ").trim()});
        requestAnimationFrame(look)};
      look()})()`);
  };
  const hold = (ms, names = ASKS) => w.js(`Object.assign(window.held,${q(Object.fromEntries(names.map((n) => [n, ms])))})`);
  const project = async (n) => {
    if (!(await has(`[data-tab="${n}"]`))) {
      await w.click("#tab-overview");
      await w.click(`li[data-project="${n}"] .open`);
    } else await w.click(`[data-tab="${n}"] .name`);
    await w.until(`document.querySelector(".row[data-path]")`);
  };
  const openFile = async (path) => {
    await w.until(`document.querySelector('[data-path="${path}"]')`);
    await w.click(`[data-path="${path}"]`);
    await w.until(`${docInFront}===${q(path)} && ${record} && ${record}!=="waiting"`);
  };
  const add = async (what) => {
    await w.js(`document.querySelector(".cm-content").focus()`);
    await w.key("End", "End", 35, CTRL);
    await w.type(what);
    await w.until(`${record}==="unsaved"`);
  };
  /** Opens the question, waits until it has said all, and answers with its frames. The drafts of a
   * project are written one after another, and one can be on its way already: how many answers are
   * held in a row is not known here. `about` stands in its heading: another question can be there. */
  const ask = async (how, about = NAME) => {
    await w.js("window.frames_.length=0");
    await how();
    await w.until("window.frames_.length");
    await w.until(`document.querySelector("#closing")?.innerText.includes(${q(about)}) && !document.querySelector(${q(`${question} [data-what=late]`)})`);
    // A button that moved after the last word would be seen too.
    await sleep(300);
    return w.js("window.frames_");
  };
  const places = (frames) => [...new Set(frames.map((f) => f.buttons))];
  const stay = async () => {
    await w.click(`${question} [data-do=stay]`);
    await w.until(`!document.querySelector(${q(question)})`);
  };
  const inSight = (selector) =>
    w.js(`(()=>{const e=document.querySelector(${q(`${question} ${selector}`)})?.getBoundingClientRect(),s=document.querySelector(${q(`${question} .says`)}).getBoundingClientRect();return !!e&&e.top>=s.top-1&&e.bottom<=s.bottom+1})()`);
  const cross = () => w.cross();
  const drafts = () => {
    const folder = join(data, "drafts/project-1");
    return existsSync(folder) ? readdirSync(folder).map((f) => readFileSync(join(folder, f), "utf8")).join("\n") : "";
  };

  await start();
  await project(2);
  const kept = { text: "Каталог", read: null, key: null, changed: true, drafts: null };
  await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-tasks|keep_unapproved",{project:2,what:${q(kept)}})`);
  await project(1);
  await w.make("claude-work", "terminal");
  await w.click("article [data-do=start]");
  await w.until(RUNS);
  await openFile(".env");

  console.log("The cross after the first letters in .env: nobody knows yet that it gets no draft");
  await hold(3000);
  await add("ТАЙНА=1");
  const early = await ask(cross);
  check("the buttons have one place", places(early), [early[0].buttons]);
  check("what would be lost comes late, and is in sight", [early[0].says.includes(LOST), early.at(-1).says.includes(LOST), await inSight("[data-what=no-draft]")], [false, true, true]);
  await stay();
  await openFile(NOTES);

  for (const [width, height] of [[1200, 800], [720, 520]]) {
    await w.size(width, height);
    for (const ms of [0, 100, 1000]) {
      console.log(`The cross at ${width} by ${height}, the answers held back by ${ms} ms`);
      await hold(ms);
      // At once: its draft is still to be written.
      await add(` дума ${ms}`);
      const frames = await ask(cross);
      check("the buttons have one place, from the first frame to the last", places(frames), [frames[0].buttons]);
      check("the question comes at once, a slow disk or not", frames[0].at <= 400 ? "at once" : `after ${frames[0].at} ms`, "at once");
      const last = frames.at(-1).says;
      check("in the end it says all: the proposal, what stays as a draft, what would be lost", ["1 предложение за задачи не е одобрено: в „Проект 2“", "написаното остава като чернова", LOST].filter((s) => !last.includes(s)), []);
      check("and no longer that it looks", last.includes("Проверявам"), false);
      if (ms === 1000) {
        check("before that it says that it still looks, and names what it knows already", ["Проверявам какво още не е запазено", LOST].filter((s) => !frames[0].says.includes(s)), []);
        check("what would be lost is in sight", await inSight("[data-what=no-draft]"));
      } else check("it is not shown before it knows all, but for the limit of 150 ms", frames[0].says === last || frames[0].at >= 150);
      if (ms === 1000) await w.picture(`1-late-${width}`);
      if (ms === 1000) await w.picture(`1-late-${width}-dark`, true);
      await stay();
    }
  }
  await w.size(1200, 800);

  console.log("The tab of a project, and the cross over its question");
  await hold(1000);
  await add(" таб");
  let frames = await ask(() => w.click(`[data-tab="1"] .close`), "Проект 1");
  check("its buttons have one place too", places(frames), [frames[0].buttons]);
  check("it names the project, and no proposal of another", [await words("#closing"), await has(`${question} [data-what=proposals]`)], ["Да се затвори ли „Проект 1“?", false]);
  await hold(0);
  await ask(cross);
  check("the cross asks for the whole window, with the proposal of the other project", [await words("#closing"), (await words(`${question} [data-what=proposals]`))?.includes("„Проект 2“")], [`Да се затвори ли ${NAME}?`, true]);
  await stay();

  console.log("The only program ends while the question is on the page");
  const ofIt = () => family(w.pid).filter((p) => /^claude\.exe$/i.test(p.name));
  frames = await ask(cross);
  for (const p of ofIt()) process.kill(p.id);
  await w.until(`!document.querySelector(${q(`${question} [data-what=programs]`)})`);
  await sleep(500);
  check("the line of the program is gone, and every button is where it was", [places(await w.js("window.frames_")), (await w.js("window.frames_")).at(-1).says.includes("Пусната е")], [[frames[0].buttons], false]);
  await w.picture("2-ended");
  await stay();

  console.log("A disk that does not answer, and the window closes");
  await hold(60_000, ["write_draft"]);
  await add(" последно");
  await w.js("window.frames_.length=0");
  await w.cross();
  await w.until(`document.querySelector(${q(`${question} [data-do=close-all]`)})`);
  let at = Date.now();
  await w.click(`${question} [data-do=close-all]`);
  await w.until(`document.querySelector(${q(`${question} [role=alert]`)})`);
  const after = Date.now() - at;
  check("after its limit it says that not all was kept, and does not close", [after < 6500 ? "in time" : `after ${after} ms`, (await words(`${question} [role=alert]`)).includes("Натисни пак")], ["in time", true]);
  frames = await w.js("window.frames_");
  check("the line is in sight, and moved no button", [await inSight("[role=alert]"), places(frames)], [true, [frames[0].buttons]]);
  await w.picture("3-not-kept");
  at = Date.now();
  void w.click(`${question} [data-do=close-all]`).catch(() => {});
  await w.gone();
  check("the second press closes it", Date.now() - at < 9000);
  check("the draft of before is still on the disk", drafts().includes("дума 1000"));

  console.log("The conversations do not answer, and the last line of a terminal is kept all the same");
  writeFileSync(join(data, "profiles/codex-work/stand-in.txt"), "record started");
  await start();
  await project(1);
  const talk = await w.make("codex-work", "conversation");
  await w.click("article [data-do=start]");
  await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
  if (await has("[data-is=trust]")) await w.click("[data-do=trust-yes]");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  await w.choose(1);
  await w.click("article [data-do=start]");
  await w.until(RUNS);
  await w.click(".xterm-screen");
  await w.line("последен-ред-58");
  await w.until(`${screen}.some(r=>r.includes("последен-ред-58"))`);
  await hold(60_000, ["desk-conversation|standing"]);
  await w.cross();
  await w.until(`document.querySelector(${q(`${question} [data-do=close-all]`)})`);
  at = Date.now();
  void w.click(`${question} [data-do=close-all]`).catch(() => {});
  await w.gone();
  check("it closes at the first press, in its time", Date.now() - at < 9000);
  await start();
  await project(1);
  await w.choose(1);
  await w.until(`document.querySelector("article .earlier")`);
  check("the last line of the terminal is here", await w.js(`${screen}.some(r=>r.includes("последен-ред-58"))`));

  console.log("Nothing to be asked, a conversation at rest that does not answer");
  await w.choose(talk);
  await w.until(`document.querySelector("article [data-do=start]") || document.querySelector(".panel[data-ready=true]")`);
  if (await has("article [data-do=start]")) await w.click("article [data-do=start]");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  await openFile(NOTES);
  if ((await w.js(record)) !== "saved") await w.key("KeyS", "s", 83, CTRL);
  await w.until(`${record}==="saved"`);
  await hold(60_000, ["desk-conversation|standing"]);
  at = Date.now();
  await w.close();
  check("it closes by itself, within the six seconds of closing.rs", Date.now() - at < 9000);
});
