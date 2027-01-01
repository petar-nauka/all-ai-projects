// What a formatted answer costs in the built trial window, three times each: `npm run measure`.
// The processor is counted by Windows, over the window with its WebView2 and without the
// stand-in; 100% is one core. Nothing else heavy should run meanwhile.
import { execFileSync } from "node:child_process";
import { family, left, open, sleep } from "./window.mjs";

const TIMES = 3;
const middle = (all) => [...all].sort((a, b) => a - b)[Math.floor(all.length / 2)];
const line = (what, all, unit, digits = 0) =>
  console.log(`${what}: ${all.map((n) => n.toFixed(digits)).join(", ")} ${unit}; median ${middle(all).toFixed(digits)}, peak ${Math.max(...all).toFixed(digits)}`);

let w;
let tab = 0;
/** Seconds of the processor that the window has used until now. */
function used() {
  const ids = family(w.pid).filter((p) => !p.name.includes("stand-in")).map((p) => p.id);
  const text = `$t=0; Get-CimInstance Win32_Process | Where-Object { @(${ids}) -contains $_.ProcessId } | ForEach-Object { $t += $_.KernelModeTime + $_.UserModeTime }; $t`;
  return Number(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", text], { encoding: "utf8" })) / 1e7;
}
async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  tab++;
  await w.until(`document.querySelector('[data-tab="${tab}"].front')&&document.querySelector(".panel[data-ready=true]")`);
  await w.click(".write textarea");
  await w.insert("а");
}
const OVER = `document.querySelector(".answer[data-over=true] .under")`;

w = await open();
await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
// When the page last began to take something from the Rust side, and how long it was busy.
await w.js(`(()=>{window.taken=0;const old=window.fetch;window.fetch=(...a)=>{taken=performance.now();return old(...a)};
  window.long=[];new PerformanceObserver(l=>long.push(...l.getEntries().map(e=>e.duration))).observe({type:"longtask"})})()`);

const [last, busy, first] = [[], [], []];
for (let i = 0; i < TIMES; i++) {
  await begin("big");
  await w.js(`(()=>{long.length=0;window.done=new Promise(r=>{const list=document.querySelector(".list");const from=performance.now();let seen=0;
    const look=()=>{if(!seen&&list.querySelector(".answer h1"))seen=performance.now()-from;
      if(${OVER}){const began=taken;requestAnimationFrame(()=>{const c=new MessageChannel();c.port1.onmessage=()=>r([performance.now()-began,seen]);c.port2.postMessage(0)})}else requestAnimationFrame(look)};look()})})()`);
  await w.key("Enter", "Enter", 13);
  const [whole, seen] = await w.js("done");
  await sleep(300);
  last.push(whole);
  first.push(seen);
  busy.push(await w.js("Math.max(0,...long)"));
}
const [letters, blocks] = await w.js(`[document.querySelector(".answer .page").textContent.length,document.querySelector(".answer .page").children.length]`);
console.log(`200 KB: ${letters} letters on the page in ${blocks} blocks`);
line("from its last part to the screen", last, "ms");
line("the longest time in which the page did nothing else", busy, "ms");
line("from Enter to the first heading on the screen", first, "ms");
const rest = async (what) => {
  await sleep(3000);
  const all = [];
  for (let i = 0; i < TIMES; i++) {
    const [from, at] = [used(), Date.now()];
    await sleep(20_000);
    all.push(((used() - from) / ((Date.now() - at) / 1000)) * 100);
  }
  line(what, all, "% of a core", 2);
};
await rest("at rest with that answer on the page, the cursor in the line");
await w.js("document.activeElement.blur()");
await rest("the same with the cursor nowhere");
await begin("formats");
await rest("at rest with nothing said, the cursor in the line");

const [share, length, stops] = [[], [], []];
for (let i = 0; i < TIMES; i++) {
  await begin("many");
  await w.js("long.length=0");
  const [from, at] = [used(), Date.now()];
  await w.key("Enter", "Enter", 13);
  await w.until(OVER, 120_000);
  const seconds = (Date.now() - at) / 1000;
  share.push(((used() - from) / seconds) * 100);
  length.push(seconds);
  stops.push(await w.js("Math.max(0,...long)"));
}
line("2,000 parts, how long they came", length, "s", 1);
line("the processor meanwhile", share, "% of a core", 1);
line("the longest time in which the page did nothing else", stops, "ms");
const all = family(w.pid);
await w.close();
console.log((await left(all)).length ? "something was left" : "nothing is left");
