// What the overview costs with ten projects and thirty sessions, in the built trial window:
// `npm run measure`. Three rounds: from the press on „Общ преглед“ to the list on the screen, and
// from one event to its mark on the screen, both seen from the page.
import { cpus } from "node:os";
import { family, left, open, sleep } from "./window.mjs";

const ROUNDS = 3;
const TIMES = 20;
const middle = (all) => [...all].sort((a, b) => a - b)[Math.floor(all.length / 2)];
const line = (all) => `median ${middle(all).toFixed(0)}, peak ${Math.max(...all).toFixed(0)}`;
const busyNow = () => cpus().reduce((n, { times }) => [n[0] + times.idle, n[1] + times.idle + times.user + times.sys + times.irq], [0, 0]);

/** Ends after the frame in which `there` became true was given to the screen. */
const DRAWN = `const drawn=there=>new Promise(done=>{const look=()=>there()?requestAnimationFrame(()=>{const c=new MessageChannel();c.port1.onmessage=()=>done();c.port2.postMessage(0)}):requestAnimationFrame(look);look()});
  const rest=()=>new Promise(r=>setTimeout(r,100));const all=[];`;
const OPENED = `(async()=>{${DRAWN}for(let i=0;i<${TIMES};i++){document.querySelector('[data-tab="3"]').click();await drawn(()=>document.querySelector("[data-open]"));await rest();
  const from=performance.now();document.querySelector("[data-tab=overview]").click();
  await drawn(()=>document.querySelector('[data-row="s12"]')&&document.querySelector('[data-project="10"]'));all.push(performance.now()-from);await rest()}return all})()`;
const CHANGED = `(async()=>{${DRAWN}const count=()=>+document.querySelector("[data-group=waits] b").innerText;
  for(let i=0;i<${TIMES};i++){const was=count(),from=performance.now();void window.__TAURI_INTERNALS__.invoke("event",{name:i%2?"answer":"ask"});
  await drawn(()=>count()!==was);all.push(performance.now()-from);await rest()}return all})()`;

const from = busyNow();
for (let round = 1; round <= ROUNDS; round++) {
  const w = await open();
  await w.until(`document.querySelector("[data-group=waits]")`);
  // Only the overview: the part beside it is not what is measured.
  await w.js(`document.querySelector("[data-do=left]").click()`);
  await w.js(`document.querySelector("[data-event=four]").click()`);
  await w.until(`document.querySelector('[data-row="s12"]')&&document.querySelector('[data-project="10"]')`);
  await sleep(2000);
  console.log(`${round}: from the press to the list on the screen, ms: ${line(await w.js(OPENED))}`);
  console.log(`   from an event to its mark on the screen, ms: ${line(await w.js(CHANGED))}`);
  const processes = family(w.pid);
  await w.close();
  if ((await left(processes)).length) console.log("   something was left running");
}
const to = busyNow();
console.log(`The processor meanwhile, everything on the computer: ${Math.round((1 - (to[0] - from[0]) / (to[1] - from[1])) * 100)}%`);
