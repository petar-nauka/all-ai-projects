// Pictures of the list and of what stands above it, in every look, from made-up projects and
// sessions. The states and the hour are the same at each run of one day, so that two builds can be
// compared point by point:
//   node scripts/looks.mjs <folder that exists> [older | seven | the name of a look]
// `DESK_PROJECTS_TRIAL_PROGRAM` is another build of the same window. The checks are in trial.mjs.
import { join, resolve } from "node:path";
import { colours, THEMES } from "../../terminal/scripts/colours.mjs";
import { pictureOf, SEVEN_THEMES, wear } from "../../files/scripts/looks.mjs";
import { open, sleep } from "./window.mjs";

export const PANELS = ["projects", "overview"];
/** What the window says around the list with the forms of the look. */
export const AROUND = "main{background:var(--page);padding:8px}aside{border:0;border-radius:var(--f-edge-list-corner);corner-shape:var(--f-curve);overflow:hidden;background:var(--side);color:var(--on-side)}";

export async function states(w, take) {
  const set = (what, value) => w.js(`(()=>{const e=document.querySelector('[data-do="${what}"]');e.value="${value}";for(const t of ["input","change"])e.dispatchEvent(new Event(t,{bubbles:true}));return new Promise(r=>setTimeout(r,80))})()`);
  const works = (open) => w.js(`(()=>{const e=document.querySelector('.above [data-line="works"]');if(e&&e.ariaExpanded!=="${open}")e.click();return new Promise(r=>setTimeout(r,80))})()`);
  const use = async (count) => {
    await w.js(`made.use(${count})`);
    await sleep(150);
  };
  const over = async (selector) => {
    const [x, y] = await w.js(`(()=>{const e=document.querySelector(${JSON.stringify(selector)});e.scrollIntoView({block:"nearest"});const b=e.getBoundingClientRect();return [b.x+60,b.y+13]})()`);
    await w.mouse(x, y);
  };
  // Noon of today: a row says the hour of what began today.
  await w.js(`Date.now=()=>new Date().setHours(12,0,0,0)`);
  await w.mouse(630, 5);
  await set("width", 260);
  await use(5);
  await take("five");
  await works(true);
  await take("five-open");
  await over('.above [data-line="5"]');
  await take("five-over-card");
  await w.mouse(630, 5);
  await works(false);
  // One that failed and one that ended, beside those that wait.
  await w.js("sessions.become(4,'failed'),sessions.become(8,'over'),new Promise(r=>setTimeout(r,80))");
  await take("ended");
  // The same after the program was closed and opened: what is remembered has no colour of its state.
  await w.js("sessions.become(8,'over',{kept:true}),sessions.become(4,'failed',{kept:true}),new Promise(r=>setTimeout(r,80))");
  await take("kept");
  await use(12);
  await take("twelve");
  await set("groups", "folded");
  await over('[data-row="group:Сайтове"]');
  await take("folded");
  await w.mouse(630, 5);
  await set("groups", "open");
  // As wide as it is until he drags it, with the bar for scrolling.
  await set("width", 232);
  await take("usual");
  await set("width", 180);
  await use(5);
  await take("narrow");
  await set("width", 260);
}

if (process.argv[1] === import.meta.filename) {
  const [folder, which = "all"] = [resolve(process.argv[2]), process.argv[3]];
  const w = await open();
  try {
    await w.send("Emulation.setDeviceMetricsOverride", { width: 640, height: 960, deviceScaleFactor: 1, mobile: false });
    const c = colours(w, () => {});
    if (["all", "older"].includes(which))
      for (const [look, theme] of THEMES) {
        await c.choose(look, theme);
        await states(w, (name) => pictureOf(w, join(folder, `${look}-${theme}-${name}.png`), "aside"));
      }
    for (const [look, theme] of SEVEN_THEMES.filter(([look]) => ["all", "seven", look].includes(which))) {
      await wear(w, look, theme, { panels: PANELS, around: AROUND });
      await states(w, (name) => pictureOf(w, join(folder, `${look}-${theme}-${name}.png`), "aside", 6));
    }
    if (w.problems.length) console.log(w.problems.join("\n"));
  } finally {
    await w.close();
  }
}
