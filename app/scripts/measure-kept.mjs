// A project with five sessions that have long texts from before the closing, three of Claude Code
// in a terminal and two conversations with Codex: `node scripts/measure-kept.mjs`. How long the
// window takes to start with the overview in front and with the project in front, how long from a
// press on the project to its page and to the text in it, and from a press on each other tab to
// its text. Ten starts of each kind. It works with a build that keeps nothing too, by
// TRIAL_PROGRAM: there only the page is waited for. The stand-ins come from the folder of
// CLIENTS, when it is given, so that both builds are measured with the same ones. FORM_10 gives the data the form that a build
// from before this one opens.
import { copyFileSync, mkdirSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { BEFORE_12, family, middleOf, open, place, prepare, screen, sleep, trial } from "./window.mjs";

const ROWS = 5000;
const TURNS = 20;
const STARTS = 10;
const BEFORE = `document.querySelector("article [data-do=start], article [data-do=go-on]")?.disabled===false`;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  prepare(data, folders, programs);
  if (process.env.CLIENTS) for (const name of ["claude", "codex"]) copyFileSync(join(process.env.CLIENTS, "desk-test-client.exe"), join(programs, `${name}.exe`));
  if (process.env.FORM_10) {
    const db = new DatabaseSync(join(data, "project-desk.sqlite"));
    db.exec(`${BEFORE_12} DROP TABLE left_as; DROP TABLE keeping; PRAGMA user_version = 10`);
    db.close();
  }
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await start();
  await w.click(`[data-tab="1"] .name`);
  const ready = () => w.until(`document.querySelector(".panel[data-ready=true]")`);
  for (let n = 0; n < 2; n++) {
    await w.make("codex-work", "conversation");
    await w.click("article [data-do=start]");
    await ready();
    for (let i = 1; i <= TURNS; i++) {
      await w.click(".panel .write textarea");
      await w.type("formats");
      await w.key("Enter", "Enter", 13);
      await w.until(`document.querySelectorAll(".answer[data-over=true] .under").length>=${i}`);
      await ready();
    }
  }
  for (let n = 0; n < 3; n++) {
    await w.make("claude-work");
    await w.click("article [data-do=start]");
    await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
    await w.line(`rows ${ROWS}`);
    await w.until(`${screen}.includes("<rows ${ROWS}>")`);
  }
  await sleep(1000);
  const end = async (project) => {
    if (project) await w.click(`[data-tab="1"] .name`);
    else await w.click("#tab-overview");
    await sleep(300);
    if (family(w.pid).some((p) => /^(claude|codex)\.exe$/.test(p.name))) {
      w.cross();
      await w.until(`document.querySelector("dialog[aria-labelledby=closing]")`);
      void w.click("dialog [data-do=close-all]").catch(() => {});
      await w.gone();
    } else await w.close();
  };
  await end(false);
  const keeps = readdirSync(data).includes("kept");
  if (keeps) {
    const files = readdirSync(join(data, "kept"), { recursive: true }).filter((f) => f.endsWith(".kept"));
    console.log(`kept: ${files.map((f) => `${Math.round(statSync(join(data, "kept", f)).size / 1024)} KB`).join(", ")}`);
  }
  const ROW = `document.querySelector(".xterm-rows")?.textContent.replaceAll("\\u00a0"," ").includes("<rows ${ROWS}>")`;
  const LIST = `document.querySelectorAll(".panel .list .answer").length>1`;
  /** From a press to the page, and to the text, each with the picture on the screen. */
  const pressed = (selector, text) =>
    w.js(`(async()=>{const drawn=()=>new Promise(r=>requestAnimationFrame(()=>setTimeout(r))), t=performance.now(); let page=0, text=0;
      document.querySelector(${JSON.stringify(selector)}).click(); await new Promise(r=>setTimeout(r));
      while(!page||!text){
        if(!page&&${BEFORE}){await drawn();page=performance.now()-t}
        if(!text&&(${keeps ? text : "true"})){await drawn();text=performance.now()-t}
        await new Promise(r=>setTimeout(r)); if(performance.now()-t>10000)throw new Error("nothing after 10 s: "+${JSON.stringify(selector)})
      } return [page,text]})()`);
  const all = { overview: [], project: [], page: [], text: [], terminal: [], talk: [], front: [] };
  for (let n = 0; n < STARTS; n++) {
    w = await start();
    all.overview.push(w.usable);
    await sleep(1000);
    const [page, text] = await pressed(`[data-tab="1"] .name`, ROW);
    all.page.push(page);
    all.text.push(text);
    for (const [id, what, of] of [[4, ROW, "terminal"], [1, LIST, "talk"], [3, ROW, "terminal"], [2, LIST, "talk"], [5, ROW, "terminal"]]) {
      await sleep(300);
      const [, one] = await pressed(`[data-at="session-${id}"] [role=tab]`, what);
      // The one in front was drawn already.
      if (id !== 5) all[of].push(one);
    }
    await end(true);
    const at = Date.now();
    w = await start();
    all.project.push(w.usable);
    await w.js(`(async()=>{while(!(${BEFORE})||!(${keeps ? ROW : "true"}))await new Promise(r=>setTimeout(r));await new Promise(r=>requestAnimationFrame(()=>setTimeout(r)))})()`);
    all.front.push(Date.now() - at);
    await end(false);
  }
  const says = [
    ["start, the overview in front", "overview"], ["start, the project in front", "project"], ["  and its text on the screen", "front"],
    ["press on the project, to its page", "page"], ["  to the text of its terminal", "text"],
    ["press on another terminal, the first time", "terminal"], ["press on a conversation, the first time", "talk"],
  ];
  for (const [what, name] of says) console.log(`${what.padEnd(42)} ${middleOf(all[name])}`);
});
