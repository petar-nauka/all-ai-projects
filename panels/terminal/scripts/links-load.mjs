// What the search for links costs: the processor time of the whole trial window at rest, while the
// mouse moves, and during 12 seconds with a thousand lines a second, each with an address and a path.
// `node scripts/links-load.mjs`; DESK_TERMINAL_TRIAL names another build to compare with.
import { execFileSync } from "node:child_process";
import { family } from "./programs.mjs";
import { pause } from "./wait.mjs";
import { open } from "./window.mjs";

const w = await open();
console.log(`the folder of this run: ${w.place}`);
await w.js(`(()=>{const s=document.querySelector("#program");s.value="paste-helper";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
await w.click("#add");
await w.line(2, "<ready>");
await w.click(`[data-panel="1"] [data-do=close]`);
await pause(5000, "the start is over: rest is measured");
const ids = family(w.pid).map((p) => p.id);
const used = () => +execFileSync("powershell.exe", ["-NoProfile", "-Command", `(Get-Process -Id ${ids} -ErrorAction SilentlyContinue | % { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum.ToString([cultureinfo]::InvariantCulture)`], { encoding: "utf8" });
const [x, y] = await w.js(`(()=>{const b=${w.at(2, ".screen")}.getBoundingClientRect();return [b.x+90,b.y+b.height/2]})()`);
const move = (dx, dy, modifiers = 0) => w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x + dx, y: y + dy, modifiers });
const told = {};
async function measure(name, what) {
  const [before, from] = [used(), Date.now()];
  await what();
  // The question itself takes time in which the window rests.
  told[name] = `${Math.round(used() - before)} ms in ${((Date.now() - from) / 1000).toFixed(1)} s`;
}
const flood = async () => {
  await w.js(`${w.at(2, "textarea")}.focus()`);
  await w.type("f");
  await w.line(2, "<flood over>");
  await w.type("\r");
};
const wander = async () => {
  for (let i = 0; i < 300; i++) {
    await move((i * 7) % 300, ((i * 5) % 160) - 80);
    await pause(20, "the pace of the mouse");
  }
};
await move(0, 0);
await measure("at rest, the mouse over it", () => pause(10_000, "the time that is measured"));
await measure("long output, the mouse over it", flood);
await w.js(`${w.at(2, "textarea")}.focus()`);
await w.key("KeyC", "c", 67, 2);
await w.until(`!!${w.at(2, "[data-stage=ended]")}`);
await measure("300 moves of the mouse without Ctrl", wander);
await w.click(`[data-place="2"] [data-do=start]`);
await w.started(2);
await w.line(2, "<ready>");
await move(1, 1, 2);
ids.push(...family(w.pid).map((p) => p.id).filter((id) => !ids.includes(id)));
await measure("long output with Ctrl held over it", flood);
await w.close();
console.log(JSON.stringify(told, null, 2));
