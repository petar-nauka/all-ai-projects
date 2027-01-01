// Ten projects, and thirty sessions in the first of them, each with a stand-in that runs:
// `node scripts/measure-look.mjs`. How long a change of the theme takes, from the moment the
// page hears of it to the new picture, a hundred times in each of three runs. It works with a
// build from before the choice too, by TRIAL_PROGRAM, run from the code of that build: there
// only the change that comes from Windows is measured, and it leaves the terminals black.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { middleOf, open, place, prepare, screen, sleep, trial } from "./window.mjs";

const SESSIONS = 30;
const RUNS = 3;
const CHANGES = 100;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (let n = 1; n <= 10; n++) mkdirSync(join(folders, `Проект ${String(n).padStart(2, "0")} с име`), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  await w.click(`[data-tab="1"] .name`);
  for (let n = 0; n < SESSIONS; n++) {
    await w.make("claude-work");
    await w.click("article [data-do=start]");
    await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
  }
  await sleep(5000);

  // The page is told as Windows would tell it; nothing of Windows is changed.
  const mode = (value) => w.send("Emulation.setEmulatedMedia", { features: value ? [{ name: "prefers-color-scheme", value }] : [] });
  await mode("light");
  await w.js(`(()=>{window.__all=[];matchMedia("(prefers-color-scheme: dark)").addEventListener("change",()=>{const t=performance.now();requestAnimationFrame(()=>setTimeout(()=>window.__all.push(performance.now()-t)))})})()`);
  for (let run = 1; run <= RUNS; run++) {
    await w.js(`window.__all.length=0`);
    for (let n = 0; n < CHANGES; n++) {
      await mode(n % 2 ? "light" : "dark");
      await w.until(`window.__all.length>${n}`);
    }
    console.log(`${run}. Windows changes between light and dark: ${middleOf(await w.js(`window.__all`))}`);
  }
  await mode();

  if (await w.js(`!!document.querySelector("#look-choice")`)) {
    for (const [what, ways] of [["theme", ["dark", "light"]], ["colours", ["2026", "modern"]]]) {
      for (let run = 1; run <= RUNS; run++) {
        const all = await w.js(`(async()=>{
          const all=[], ways=${JSON.stringify(ways)};
          for(let i=0;i<${CHANGES};i++){
            const e=document.querySelector('#look-choice input[name=${what}][value="'+ways[i%2]+'"]'), t=performance.now(); e.click();
            await new Promise(r=>requestAnimationFrame(()=>setTimeout(r)));
            all.push(performance.now()-t); await new Promise(r=>setTimeout(r,50));
          } return all})()`);
        console.log(`${run}. a press in the place for the choices, ${what}: ${middleOf(all)}`);
      }
    }
  }
});
