// The few steps of „Seen by“ with the keyboard of Windows and not with events of a script. It takes
// the keyboard for some seconds, so it stops, with nothing pressed, when somebody has used the
// computer in the last minutes, or when Windows does not give this window the keyboard by itself.
//   DESK_QUIET_SHOW=1 node scripts/real.mjs [seconds of rest, 180 when not said]
// Without DESK_QUIET_SHOW nothing is started: it is for an hour that the person at the computer names.
import { spawn } from "node:child_process";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { onScreen, open, sleep } from "./window.mjs";

if (!onScreen("all of the real keyboard")) process.exit(0);

const REST = Number(process.argv[2] ?? 180);
const helper = spawn("powershell.exe", ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", join(import.meta.dirname, "real.ps1")], { stdio: ["pipe", "pipe", "inherit"] });
const lines = createInterface({ input: helper.stdout })[Symbol.asyncIterator]();
const ask = async (order) => (helper.stdin.write(`${order}\n`), (await lines.next()).value);
const [CTRL, SHIFT, ALT, ESC, F4] = [17, 16, 18, 27, 115];
const letter = (l) => l.charCodeAt(0);

let w;
let failed = 0;
class Taken extends Error {}
const check = (what, now, expected) => {
  const ok = JSON.stringify(now) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}: ${JSON.stringify(now)}`);
};
try {
  const rest = Number(await ask("idle"));
  if (rest < REST) throw new Taken(`the computer was used ${rest} seconds ago, and ${REST} are asked for`);
  w = await open(undefined, { seen: true });
  await sleep(600);
  const [front, layout] = (await ask(`front ${w.pid}`)).split(" ");
  if (front !== "True") throw new Taken("Windows did not give the window the keyboard");
  console.log(`the layout of the window: ${layout} (0409 is English, 0402 is Bulgarian)`);
  const press = async (...keys) => {
    if ((await ask(`keys ${w.pid} ${keys.join(" ")}`)) !== "pressed") throw new Taken("another window has the keyboard now");
    await sleep(150);
  };
  const text = (selector) => w.js(`document.querySelector(${JSON.stringify(selector)})?.innerText ?? null`);
  const row = (what) => `[data-command="sessions.new"] ${what}`;
  await press(CTRL, SHIFT, letter("N"));
  check("Ctrl+Shift+N", await text("#heard"), "Нова сесия (Ctrl+Shift+N)");
  await w.click(row("[data-do=change]"));
  await press(CTRL, letter("C"));
  check("Ctrl+C is refused", (await text("[data-refused]"))?.slice(0, 14), "Ctrl+C не може");
  await press(ALT, F4);
  check("Alt+F4 while the page waits", (await text("[data-refused]"))?.slice(0, 14), "Alt+F4 не може");
  await press(CTRL, SHIFT, letter("G"));
  check("the new key", await text(row("[data-key]")), "Ctrl+Shift+G");
  await press(CTRL, SHIFT, letter("J"));
  await press(CTRL, SHIFT, letter("G"));
  check("Ctrl+Shift+G", await text("#heard"), "Нова сесия (Ctrl+Shift+G)");
  await press(CTRL, SHIFT, letter("J"));
  await press(CTRL, SHIFT, letter("N"));
  check("Ctrl+Shift+N says nothing", await text("#heard"), "Първото решение, което чака (Ctrl+Shift+J)");
  await w.click(row("[data-do=change]"));
  await press(ESC);
  check("Esc leaves it", await text(row("[data-key]")), "Ctrl+Shift+G");
} catch (why) {
  if (why instanceof Taken) console.log(`NOT TRIED: ${why.message}`);
  else console.log(`FAIL ${why.stack}`);
  failed ||= why instanceof Taken ? 0 : 1;
  process.exitCode = 2;
} finally {
  helper.stdin.end();
  await w?.close().catch(() => {});
}
if (failed) process.exitCode = 1;
