// What 500 earlier conversations cost, in the built trial window: `npm run measure:past`. Three
// windows, each with a list of 500 made-up conversations. The stand-in reads one file for the
// list, so this is what the panel costs and not the speed of Codex.
import { family, left, open, sleep } from "./window.mjs";

const TIMES = 3;
const HOW_MANY = 500;
const middle = (all) => [...all].sort((a, b) => a - b)[Math.floor(all.length / 2)];
const line = (what, all, unit, digits = 0) =>
  console.log(`${what}: ${all.map((n) => n.toFixed(digits)).join(", ")} ${unit}; median ${middle(all).toFixed(digits)}, peak ${Math.max(...all).toFixed(digits)}`);

let w;
/** Memory of its own, in MB: the page, and all processes of the window without Codex. */
async function memory() {
  await w.send("HeapProfiler.collectGarbage");
  await sleep(1500);
  const { usedSize } = await w.send("Runtime.getHeapUsage");
  const all = family(w.pid);
  const sum = (which) => all.filter(which).reduce((n, p) => n + p.own, 0);
  return { page: usedSize / 1024 / 1024, window: sum((p) => !p.name.includes("stand-in")), codex: sum((p) => p.name.includes("stand-in")) };
}
/** From what is done to the picture on the screen in which this is true. */
const shown = (done, truth) =>
  w.js(`new Promise(r=>{const from=performance.now();${done};const look=()=>{if(${truth}){const c=new MessageChannel();c.port1.onmessage=()=>r(performance.now()-from);c.port2.postMessage(0)}else requestAnimationFrame(look)};requestAnimationFrame(look)})`);
const PRESS = `document.querySelector("[data-do=past]").click()`;
const rows = (n) => `document.querySelectorAll("[data-past]").length>=${n}&&document.querySelector("[data-is=past-rows][aria-busy=false]")`;
const type = (word) => `(()=>{const e=document.querySelector("[data-is=past-find]");e.value="${word}";e.dispatchEvent(new Event("input",{bubbles:true}))})()`;

const all = { first: [], find: [], narrow: [], rest: [], page: [], pageFull: [], window: [], windowFull: [], after: [], reader: [] };
for (let i = 0; i < TIMES; i++) {
  w = await open();
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="past-many";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  await sleep(2000);
  const before = await memory();
  all.first.push(await shown(PRESS, rows(50)));
  // Every row has this word, so all parts are asked for and all rows are drawn.
  all.find.push(await shown(type("част"), rows(HOW_MANY)));
  const full = await memory();
  all.narrow.push(await shown(type("част 499"), `document.querySelectorAll("[data-past]").length===1`));
  await w.key("Escape", "Escape", 27);
  const after = await memory();
  await w.click("[data-do=end]");
  await w.until(`document.querySelector("[data-do=end-yes]")`);
  await w.click("[data-do=end-yes]");
  await w.until(`document.querySelector(".panel[data-stage=ended]")`);
  await sleep(1000);
  all.rest.push(await shown(PRESS, rows(50)));
  all.reader.push((await memory()).codex);
  all.page.push(before.page);
  all.pageFull.push(full.page);
  all.after.push(after.page);
  all.window.push(before.window);
  all.windowFull.push(full.window);
  const these = family(w.pid);
  await w.close();
  const still = await left(these);
  if (still.length) console.log("still running:", still);
}
line("from the press to the first 50 rows, with Codex running", all.first, "ms");
line("the same with Codex not started: its start is in it", all.rest, "ms");
line(`from a word to all ${HOW_MANY} rows, in ten parts`, all.find, "ms");
line(`from a letter to the one row among ${HOW_MANY}`, all.narrow, "ms");
line("memory of the page before the list", all.page, "MB", 1);
line(`with ${HOW_MANY} rows drawn`, all.pageFull, "MB", 1);
line("after the closing of the list", all.after, "MB", 1);
line("memory of the whole window without Codex, before", all.window, "MB");
line(`with ${HOW_MANY} rows drawn`, all.windowFull, "MB");
line("the stand-in that runs for the list alone", all.reader, "MB");
