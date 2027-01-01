// Three times each, in the built trial window: `npm run measure:changes`. A review with two
// hundred findings from its arrival in the page to the list on the screen, how long Git is asked
// for the choice, and the processor at rest with that list. Only when nothing else works. The
// findings come at once, as Codex 0.180.0 gives them, so the last is also the first.
import { execFileSync } from "node:child_process";
import { family, left, open, sleep } from "./window.mjs";

const TIMES = 3;
const middle = (all) => [...all].sort((a, b) => a - b)[Math.floor(all.length / 2)];
const line = (what, all, unit, digits = 0) =>
  console.log(`${what}: ${all.map((n) => n.toFixed(digits)).join(", ")} ${unit}; median ${middle(all).toFixed(digits)}, peak ${Math.max(...all).toFixed(digits)}`);

const w = await open();
await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
function used() {
  const ids = family(w.pid).filter((p) => !p.name.includes("stand-in")).map((p) => p.id);
  const text = `$t=0; Get-CimInstance Win32_Process | Where-Object { @(${ids}) -contains $_.ProcessId } | ForEach-Object { $t += $_.KernelModeTime + $_.UserModeTime }; $t`;
  return Number(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", text], { encoding: "utf8" })) / 1e7;
}

// When the page last began to take something from the Rust side, and how long it was busy.
await w.js(`(()=>{window.taken=0;const old=window.fetch;window.fetch=(...a)=>{taken=performance.now();return old(...a)};
  window.long=[];new PerformanceObserver(l=>long.push(...l.getEntries().map(e=>e.duration))).observe({type:"longtask"});
  window.painted=(selector)=>new Promise(r=>{const see=new MutationObserver(()=>{if(!document.querySelector(selector))return;see.disconnect();
    const from=taken;requestAnimationFrame(()=>{const c=new MessageChannel();c.port1.onmessage=()=>r(performance.now()-from);c.port2.postMessage(0)})});
    see.observe(document.querySelector(".panel"),{childList:true,subtree:true})})})()`);
const [asked, shown, busy] = [[], [], []];
for (let i = 1; i <= TIMES; i++) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="review-heap";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.until(`document.querySelector('[data-tab="${i}"].front')&&document.querySelector(".panel[data-ready=true]")`);
  await sleep(1000);
  await w.click("[data-do=more]");
  asked.push(await w.js(`(async()=>{const at=performance.now();const there=painted("[data-do=review-yes]");document.querySelector("[data-do=review]").click();await there;return performance.now()-at})()`));
  await w.js(`long.length=0;void(window.time=painted(".findings"))`);
  await w.click("[data-do=review-yes]");
  shown.push(await w.js("time"));
  await sleep(500);
  busy.push(await w.js("Math.max(0,...long)"));
}
console.log(`${await w.js(`document.querySelectorAll("[data-finding]").length`)} findings on the page`);
line("from the press on „Прегледай промените…“ to the choice on the screen, with Git", asked, "ms");
line("from the findings in the page to the list on the screen", shown, "ms");
line("the longest time in which the page did nothing else", busy, "ms");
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
await rest("at rest with that list on the page, the cursor in the line");
await w.js("document.activeElement.blur()");
await rest("the same with the cursor nowhere");
const all = family(w.pid);
await w.close();
console.log((await left(all)).length ? "something was left" : "nothing is left");
