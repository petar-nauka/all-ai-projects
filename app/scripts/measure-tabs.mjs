// Ten sessions in one project, each with a stand-in that runs: `node scripts/measure-tabs.mjs`.
// How long from a press on a tab to its terminal on the screen, from a press on a sign to the
// new tab, how long a start takes, and the processor at rest. Three times each. TRIAL_PROGRAM
// names another build.
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { family, middleOf, open, place, prepare, screen, sleep, trial } from "./window.mjs";

const TAB = ".sessions-row .tab:not([data-place]) [role=tab]";
const REST = 30_000;

/** Milliseconds of processor time of these processes until now. */
function used(ids) {
  const ask = `(Get-Process -Id ${ids.join(",")} -ErrorAction SilentlyContinue | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum`;
  return Number(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", ask], { encoding: "utf8" }).trim().replace(",", "."));
}

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  mkdirSync(join(folders, "Магазин"), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await start();
  await w.click(`[data-tab="1"] .name`);
  for (let n = 0; n < 10; n++) await w.make("claude-work");
  await w.close();
  for (let run = 1; run <= 3; run++) {
    const starts = [];
    for (let n = 0; n < 5; n++) {
      w = await start();
      starts.push(w.usable);
      if (n < 4) await w.close();
    }
    // Each terminal is known by the number of its conversation.
    const marks = [];
    for (let n = 0; n < 10; n++) {
      await w.js(`document.querySelectorAll(${JSON.stringify(TAB)})[${n}].click()`);
      await w.until(`document.querySelector("article [data-do=start]")?.disabled===false`);
      await w.click("article [data-do=start]");
      await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
      marks.push(await w.js(`${screen}.find(r=>/^\\[--(session-id|resume)/.test(r))`));
    }
    const shown = await w.js(`(async()=>{
      const marks=${JSON.stringify(marks)}, all=[];
      for(let i=0;i<100;i++){
        const n=(i*3+3)%10, t=performance.now(); document.querySelectorAll(${JSON.stringify(TAB)})[n].click();
        while(!document.querySelector(".xterm-rows")?.textContent.replaceAll("\\u00a0"," ").includes(marks[n])) await new Promise(r=>setTimeout(r));
        await new Promise(r=>requestAnimationFrame(()=>setTimeout(r)));
        all.push(performance.now()-t); await new Promise(r=>setTimeout(r,50));
      } return all})()`);
    const made = [];
    for (let n = 0; n < 20; n++) {
      made.push(await w.js(`(async()=>{const t=performance.now(); document.querySelector("[data-new=claude-code]").click();
        while(document.querySelector("article [data-do=start]")?.disabled!==false) await new Promise(r=>setTimeout(r));
        await new Promise(r=>requestAnimationFrame(()=>setTimeout(r))); return performance.now()-t})()`));
      await w.menu("ask");
      await w.click(".ask [data-do=remove]");
      await w.until(`document.querySelectorAll(${JSON.stringify(TAB)}).length===10`);
      await w.js(`document.querySelectorAll(${JSON.stringify(TAB)})[0].click()`);
      await w.until(`document.querySelector(".xterm-rows")`);
    }
    const mine = family(w.pid).filter((p) => /^(project-desk|msedgewebview2)\.exe$/.test(p.name)).map((p) => p.id);
    // What the presses left to do is not rest.
    await sleep(20_000);
    const [at, before] = [Date.now(), used(mine)];
    await sleep(REST);
    const rest = ((used(mine) - before) / (Date.now() - at)) * 100;
    console.log(`${run}. press on a tab, to its terminal:  ${middleOf(shown)}`);
    console.log(`   press on a sign, to the new tab:   ${middleOf(made)}`);
    console.log(`   start of the window:               ${middleOf(starts)}`);
    console.log(`   at rest:                           ${rest.toFixed(2)} % of one core`);
    w.stop();
    await w.gone();
  }
});
