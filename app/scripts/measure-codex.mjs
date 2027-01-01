// Two conversations with the stand-in of Codex in one project: `node scripts/measure-codex.mjs`.
// How long from a press on a tab to its conversation on the screen, how an answer of 200 KB is
// drawn while it comes, and the processor at rest with that answer open. Three times each.
// TRIAL_PROGRAM names another build, which needs the present desk-codex-stand-in.exe beside it.
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { family, middleOf, open, place, prepare, sleep, trial } from "./window.mjs";

const REST = 30_000;
const READY = `document.querySelector(".panel[data-ready=true]")`;
const LETTERS = `(document.querySelector(".panel .list")?.textContent.length??0)`;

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
  for (let run = 1; run <= 3; run++) {
    const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
    if (run === 1) await w.click(`[data-tab="1"] .name`);
    const say = async (line) => {
      await w.until(READY);
      await w.click(".panel .write textarea");
      await w.type(line);
      await w.key("Enter", "Enter", 13);
    };
    const ids = [];
    for (const account of ["codex-personal", "codex-work"]) {
      ids.push(await w.make(account, "conversation"));
      await w.click("article [data-do=start]");
      await say(`знак ${ids.at(-1)}.`);
      await w.until(`document.querySelector(".panel .answer")`);
      await say("formats");
      await w.until(`${LETTERS}>1000 && ${READY}`);
    }
    const shown = await w.js(`(async()=>{
      const ids=${JSON.stringify(ids)}, all=[];
      for(let i=0;i<60;i++){
        const id=ids[i%2], t=performance.now(); document.querySelector('[data-at="session-'+id+'"] [role=tab]').click();
        while(!(${READY}&&${LETTERS}>1000&&document.querySelector(".panel .list").textContent.includes("знак "+id+"."))) await new Promise(r=>setTimeout(r));
        await new Promise(r=>requestAnimationFrame(()=>setTimeout(r)));
        all.push(performance.now()-t); await new Promise(r=>setTimeout(r,50));
      } return all})()`);
    await w.js(`(()=>{window.busy=[];window.before=${LETTERS};window.whole=null;new PerformanceObserver(l=>busy.push(...l.getEntries().map(e=>e.duration))).observe({type:"longtask"});
      const list=document.querySelector(".panel .list");document.querySelector(".panel .write textarea").addEventListener("keydown",()=>{const t=performance.now();
        const look=()=>${LETTERS}-before>60000&&${READY}?setTimeout(()=>window.whole=performance.now()-t):requestAnimationFrame(look);look()},{once:true})})()`);
    await w.click(".panel .write textarea");
    await w.js(`(()=>{const e=document.querySelector(".panel .write textarea");e.value="big";e.dispatchEvent(new Event("input",{bubbles:true}))})()`);
    await w.key("Enter", "Enter", 13);
    await w.until("window.whole");
    await sleep(500);
    const [whole, busy, letters] = await w.js(`[whole, Math.max(0,...busy), ${LETTERS}-before]`);
    const mine = family(w.pid).filter((p) => /^(project-desk|msedgewebview2)\.exe$/.test(p.name)).map((p) => p.id);
    await sleep(15_000);
    const [at, before] = [Date.now(), used(mine)];
    await sleep(REST);
    const rest = ((used(mine) - before) / (Date.now() - at)) * 100;
    console.log(`${run}. press on a tab, to its conversation: ${middleOf(shown)}`);
    console.log(`   200 KB in 40 parts, ${letters} letters:   all on the screen after ${Math.round(whole)} ms, the longest time the page did nothing else ${Math.round(busy)} ms`);
    console.log(`   at rest with it open:                ${rest.toFixed(2)} % of one core`);
    for (const id of ids) {
      await w.choose(id);
      await w.menu("ask");
      await w.click(".ask [data-do=remove]");
      await w.until(`!document.querySelector('[data-session="${id}"]')`);
    }
    await w.close();
  }
});
