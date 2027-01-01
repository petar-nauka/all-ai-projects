// Three times each, in the built trial window: `npm run measure:more`. How long a list of files
// takes in a project of 10,000 files, and the processor at rest with the line of the limits on
// the screen. The processor is counted as in `measure.mjs`. With `--rest` only the second.
// The stand-in looks for the files itself, so this is not the speed of Codex.
import { execFileSync } from "node:child_process";
import { mkdirSync, rmdirSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { family, folder, left, open, sleep } from "./window.mjs";

const TIMES = 3;
const FOLDERS = 100;
const EACH = 100;
const middle = (all) => [...all].sort((a, b) => a - b)[Math.floor(all.length / 2)];
const line = (what, all, unit, digits = 0) =>
  console.log(`${what}: ${all.map((n) => n.toFixed(digits)).join(", ")} ${unit}; median ${middle(all).toFixed(digits)}, peak ${Math.max(...all).toFixed(digits)}`);

let w;
function used() {
  const ids = family(w.pid).filter((p) => !p.name.includes("stand-in")).map((p) => p.id);
  const text = `$t=0; Get-CimInstance Win32_Process | Where-Object { @(${ids}) -contains $_.ProcessId } | ForEach-Object { $t += $_.KernelModeTime + $_.UserModeTime }; $t`;
  return Number(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", text], { encoding: "utf8" })) / 1e7;
}
async function begin() {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="formats";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  await w.click(".write textarea");
  await sleep(3000);
}

async function files() {
  const project = folder("desk-codex-files-");
  const [folders, all] = [[], []];
  try {
    for (let f = 0; f < FOLDERS; f++) {
      folders.push(join(project, `part-${f}`));
      mkdirSync(folders.at(-1));
      for (let n = 0; n < EACH; n++) {
        const file = join(folders.at(-1), `note-${f * EACH + n}.md`);
        writeFileSync(file, "");
        all.push(file);
      }
    }
    w = await open(undefined, undefined, { DESK_CODEX_TRIAL_PROJECT: project });
    await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
    await begin();
    // From the key that writes the first letter after the sign to the picture with the list.
    await w.js(`window.shown=(letters)=>new Promise(r=>{let from=0;const l=document.querySelector(".write textarea");
      l.addEventListener("keydown",()=>from=performance.now(),{once:true,capture:true});
      const look=()=>{if(from&&document.querySelector('[data-menu=files][data-letters="'+letters+'"] [data-file]')){const c=new MessageChannel();c.port1.onmessage=()=>r(performance.now()-from);c.port2.postMessage(0)}else requestAnimationFrame(look)};look()})`);
    await w.js(`(()=>{const old=window.fetch;window.fetch=(...a)=>{const at=performance.now();const asked=old(...a);
      if(String(a[0]).includes("find_files"))asked.finally(()=>window.search=performance.now()-at);return asked}})()`);
    for (const letters of ["n", "9"]) {
      const [times, own] = [[], []];
      for (let i = 0; i < TIMES; i++) {
        await w.key("KeyA", "a", 65, 2);
        await w.key("Delete", "Delete", 46);
        await w.type("@");
        await sleep(500);
        await w.js(`void (window.time=shown("${letters}"))`);
        await w.type(letters);
        times.push(await w.js("time"));
        own.push(times.at(-1) - (await w.js("search")));
      }
      line(`10,000 files, from the letter „${letters}“ after @ to the list on the screen`, times, "ms");
      line("     without the search itself, which the stand-in made", own, "ms");
    }
    await shut();
  } finally {
    // Only what was made here, each by its name.
    all.forEach((file) => unlinkSync(file));
    [...folders, project].forEach((folder) => rmdirSync(folder));
  }
}

async function rest() {
  w = await open();
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await begin();
  const said = await w.js(`document.querySelector("[data-is=limits]")?.innerText ?? ""`);
  const measured = async (what) => {
    await sleep(3000);
    const all = [];
    for (let i = 0; i < TIMES; i++) {
      const [from, at] = [used(), Date.now()];
      await sleep(20_000);
      all.push(((used() - from) / ((Date.now() - at) / 1000)) * 100);
    }
    line(`at rest ${said ? "with" : "without"} the line of the limits, ${what}`, all, "% of a core", 2);
  };
  await measured("the cursor in the line");
  await w.js("document.activeElement.blur()");
  await measured("the cursor nowhere");
  await shut();
}

async function shut() {
  const all = family(w.pid);
  await w.close();
  console.log((await left(all)).length ? "something was left" : "nothing is left");
}

if (!process.argv.includes("--rest")) await files();
await rest();
