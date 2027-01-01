// Ten projects, and thirty sessions in the first of them, each with a stand-in that runs:
// `node scripts/measure-review.mjs`. How long from a press on a tab to its terminal on the
// screen, how long to the first screen with the ten projects, and the processor at rest. Three
// times each. It works with the build of 18:14 too, by TRIAL_PROGRAM, for the numbers before.
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { family, middleOf, open, place, prepare, screen, sleep, trial } from "./window.mjs";

const TAB = ".sessions-row .tab:not([data-place]) [role=tab]";
const SESSIONS = 30;
const REST = 30_000;

/** Milliseconds of processor time of these processes until now. */
function used(ids) {
  const ask = `(Get-Process -Id ${ids.join(",")} -ErrorAction SilentlyContinue | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum`;
  return Number(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", ask], { encoding: "utf8" }).trim().replace(",", "."));
}

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (let n = 1; n <= 10; n++) mkdirSync(join(folders, `Проект ${String(n).padStart(2, "0")} с име`), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await start();
  await w.close();
  for (let run = 1; run <= 3; run++) {
    const starts = [];
    for (let n = 0; n < 7; n++) {
      w = await start();
      starts.push(w.usable);
      await w.close();
    }
    console.log(`${run}. start, to the first screen with ten projects: ${middleOf(starts)}`);
  }
  w = await start();
  await w.click(`[data-tab="1"] .name`);
  // Each terminal is known by the number of its conversation.
  const marks = [];
  for (let n = 0; n < SESSIONS; n++) {
    await w.make("claude-work");
    await w.click("article [data-do=start]");
    await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
    marks.push(await w.js(`${screen}.find(r=>/^\\[--session-id/.test(r))`));
  }
  const mine = family(w.pid).filter((p) => /^(project-desk|msedgewebview2)\.exe$/.test(p.name)).map((p) => p.id);
  for (let run = 1; run <= 3; run++) {
    const shown = await w.js(`(async()=>{
      const marks=${JSON.stringify(marks)}, all=[];
      for(let i=0;i<100;i++){
        const n=(i*7+3)%${SESSIONS}, t=performance.now(); document.querySelectorAll(${JSON.stringify(TAB)})[n].click();
        while(!document.querySelector(".xterm-rows")?.textContent.replaceAll("\\u00a0"," ").includes(marks[n])) await new Promise(r=>setTimeout(r));
        await new Promise(r=>requestAnimationFrame(()=>setTimeout(r)));
        all.push(performance.now()-t); await new Promise(r=>setTimeout(r,50));
      } return all})()`);
    console.log(`${run}. press on a tab among thirty, to its terminal: ${middleOf(shown)}`);
  }
  // What the presses left to do is not rest.
  await sleep(20_000);
  const rest = [];
  for (let run = 1; run <= 3; run++) {
    const [at, before] = [Date.now(), used(mine)];
    await sleep(REST);
    rest.push(((used(mine) - before) / (Date.now() - at)) * 100);
  }
  const order = [...rest].sort((a, b) => a - b);
  console.log(`   at rest, thirty that run: ${rest.map((r) => r.toFixed(2)).join(", ")} % of one core; median ${order[1].toFixed(2)}, peak ${order[2].toFixed(2)}`);
});
