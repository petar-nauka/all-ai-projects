// The processor that the window takes at rest with ten sessions open, five of Claude Code in
// terminals and five conversations with Codex, all played by stand-ins:
// `node scripts/measure-rest.mjs`. TRIAL_PROGRAM names another build to compare with.
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { family, middleOf, open, place, prepare, screen, sleep, trial } from "./window.mjs";

const SPAN = 30_000;

/** Milliseconds of processor time of these processes until now. */
function used(ids) {
  const ask = `(Get-Process -Id ${ids.join(",")} -ErrorAction SilentlyContinue | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum`;
  return Number(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", ask], { encoding: "utf8" }).trim().replace(",", "."));
}

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  for (const [tab, account] of [[1, "claude-work"], [2, "codex-work"]]) {
    await w.click(`[data-tab="${tab}"] .name`);
    for (let i = 0; i < 5; i++) {
      await w.make(account);
      await w.click("article [data-do=start]");
      await w.until(tab === 1 ? `${screen}.some(r=>r.startsWith("[updates off"))` : `document.querySelector(".panel[data-ready=true]")`);
    }
  }
  const all = family(w.pid);
  const agents = all.filter((p) => /^(claude|codex|desk-codex-stand-in)\.exe$/.test(p.name));
  // Not the agents and their consoles: the same in every build.
  const mine = all.filter((p) => /^(project-desk|msedgewebview2)\.exe$/.test(p.name)).map((p) => p.id);
  console.log(`${agents.length} processes of the sessions, ${mine.length} of the window`);
  for (const where of ["in front", "minimized"]) {
    if (where === "minimized") (await import("./window.mjs")).desktop(w.pid, "Minimize");
    await sleep(5000);
    const shares = [];
    for (let i = 0; i < 3; i++) {
      const [at, before] = [Date.now(), used(mine)];
      await sleep(SPAN);
      const after = used(mine);
      shares.push(((after - before) / (Date.now() - at)) * 100);
    }
    console.log(`${where}: ${shares.map((s) => s.toFixed(2)).join(", ")} % of one core; ${middleOf(shares.map((s) => s * 100)).replaceAll(" ms", "")} (hundredths of a percent)`);
  }
});
