// The left edge measured, beside a build from before it: `node scripts/measure-left.mjs`.
// TRIAL_PROGRAM names the build; FORM=11 gives it the data that a build before the edge can open.
// Three rounds: the first screen with sixty projects, a press on a project until it is drawn, and
// the processor at rest with thirty sessions of stand-ins. ONLY=start,press,rest names some.
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { BEFORE_12, family, middleOf, open, place, prepare, screen, sleep, trial } from "./window.mjs";

const [ROUNDS, SPAN] = [3, 20_000];
const only = (process.env.ONLY ?? "start,press,rest").split(",");

/** Milliseconds of processor time of these processes until now. */
function used(ids) {
  const ask = `(Get-Process -Id ${ids.join(",")} -ErrorAction SilentlyContinue | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum`;
  return Number(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", ask], { encoding: "utf8" }).trim().replace(",", "."));
}

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (let n = 1; n <= 60; n++) mkdirSync(join(folders, `Проект ${String(n).padStart(2, "0")}`), { recursive: true });
  prepare(data, folders, programs);
  const db = new DatabaseSync(join(data, "project-desk.sqlite"));
  db.exec("UPDATE projects SET group_name = 'Група ' || (id % 8 + 1)");
  if (process.env.FORM === "11") db.exec(`PRAGMA wal_checkpoint(TRUNCATE); ${BEFORE_12} PRAGMA user_version = 11`);
  db.close();
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await start();
  const edge = await w.js(`!!document.querySelector("#edge")`);
  console.log(edge ? "with the left edge" : "without a left edge");

  if (only.includes("press")) {
    const presses = (names) => w.js(`(async()=>{const out=[];
      for(let i=0;i<60;i++){const e=document.querySelector(${JSON.stringify(names)}.replace("N",(i*7)%60+1));const t=performance.now();
        e.dispatchEvent(new MouseEvent("click",{bubbles:true,detail:1}));await new Promise(r=>requestAnimationFrame(()=>setTimeout(r)));
        if(!document.querySelector('[data-tab="'+((i*7)%60+1)+'"].front'))throw new Error("not in front");
        out.push(performance.now()-t);await new Promise(r=>setTimeout(r,500))}return out})()`);
    for (let i = 0; i < ROUNDS; i++) {
      console.log(`     a press on its tab, until the project is drawn: ${middleOf(await presses(`[data-tab="N"] .name`))}`);
      if (edge) console.log(`     a press on it in the left edge: ${middleOf(await presses(`#edge [data-part^="group:"] [data-project="N"]`))}`);
    }
  }
  await w.click("#tab-overview");
  await w.close();

  if (only.includes("start"))
    for (let i = 0; i < ROUNDS; i++) {
      const starts = [];
      for (let n = 0; n < 7; n++) {
        w = await start();
        starts.push(w.usable);
        await w.close();
      }
      console.log(`     from the start to a usable window, 60 projects: ${middleOf(starts)}`);
    }

  if (only.includes("rest")) {
    w = await start();
    for (let project = 1; project <= 10; project++) {
      await w.click(`[data-tab="${project}"] .name`);
      for (let i = 0; i < 3; i++) {
        await w.make("claude-work");
        await w.click("article [data-do=start]");
        await w.until(`${screen}.some(r=>r.startsWith("[updates off"))`);
        await w.line("work");
      }
    }
    const all = family(w.pid);
    // Not the agents and their consoles: the same in every build.
    const mine = all.filter((p) => /^(project-desk|msedgewebview2)\.exe$/.test(p.name)).map((p) => p.id);
    console.log(`     ${all.filter((p) => p.name === "claude.exe").length} sessions run and work, ${mine.length} processes of the window`);
    await sleep(5000);
    const shares = [];
    for (let i = 0; i < ROUNDS; i++) {
      const [at, before] = [Date.now(), used(mine)];
      await sleep(SPAN);
      shares.push(((used(mine) - before) / (Date.now() - at)) * 100);
    }
    console.log(`     at rest: ${shares.map((s) => s.toFixed(2)).join(", ")} % of one core`);
  }
});
