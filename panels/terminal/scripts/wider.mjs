// A terminal that gets wider and narrower: `npm run trial:wider`. Numbered lines are written into it
// and the real window is dragged; every number must be there once and in order. PowerShell is the
// real one, the agent is a stand-in. With `measure` it only measures the change of a full terminal
// and the use of a core after it; another argument is a folder for pictures.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { family } from "./programs.mjs";
import { checks, pause, steady, until } from "./wait.mjs";
import { leftOver, open } from "./window.mjs";

const measures = process.argv.includes("measure");
const folder = process.argv.slice(2).find((a) => a !== "measure");
const pictures = folder && resolve(folder);
const all = checks();
const { check } = all;

const w = await open(pictures);
console.log(`     the folder of this run: ${w.place}`);
const text = (n) => `${w.at(n, ".xterm-rows")}?.innerText`;
const last = async (n) => (await w.js(`window.lastLines("trial-${n}",20000)`)).split("\r\n");
const say = async (n, line) => {
  await w.js(`${w.at(n, "textarea")}.focus()`);
  await w.type(line);
  await w.key("Enter", "Enter", 13);
};
/** Until the screen has not changed for a while: a change of size has no other end that can be seen. */
const still = (n, quiet = 350) => steady(`the screen of panel ${n}`, () => w.js(text(n)), quiet);
async function size(n, width, height = 700) {
  await w.drag([[width, height]]);
  await w.fits(n);
  await still(n);
}
/** What became of the lines `<word>1 …` to `<word><count> …`. */
function numbers(lines, word, count) {
  const found = lines.map((l) => new RegExp(`^${word}(\\d+)( |$)`).exec(l)?.[1]).filter(Boolean).map(Number);
  const times = (i) => found.filter((m) => m === i).length;
  const all = Array.from({ length: count }, (_, i) => i + 1);
  return { lost: all.filter((i) => !times(i)), twice: all.filter((i) => times(i) > 1), inOrder: found.every((m, i) => !i || m >= found[i - 1]) };
}
const WHOLE = { lost: [], twice: [], inOrder: true };
const add = async (n, program) => {
  await w.js(`(()=>{const s=document.querySelector("#program");s.value=${JSON.stringify(program)};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.started(n);
};
const hide = (n) => w.click(`[data-panel="${n}"] [data-do=show]`);

async function trials() {
  await size(1, 700);
  console.log("80 numbered lines, the last ten of them wrapped");
  await say(1, `1..80 | % { if ($_ -gt 70) { "n$_ " + ('x' * 100) } else { "n$_ " } }`);
  await w.until(`/n80 x+/.test(${text(1)})`);
  await still(1);
  for (const width of [1300, 700, 1300, 700]) {
    await size(1, width);
    await check(`at ${width} points every number is there once, in order`, async () => numbers(await last(1), "n", 80), WHOLE);
  }
  await w.picture("wider-1-back");

  console.log("Bulgarian text, lines longer than three widths, colours, other heights");
  await say(1, `cls; 1..60 | % { $c = [char]27 + '[3' + ($_ % 6 + 1) + 'm'; "б$_ " + $c + ('Щъркелът ѝ каза ' * (($_ % 4) * ($_ % 5))) + [char]27 + '[0m край' }`);
  await w.until(`/б60 /.test(${text(1)})`);
  await still(1);
  const written = (await last(1)).filter((l) => /^б\d+ /.test(l));
  for (const [width, height] of [[1300], [900], [560], [1300, 480], [700, 800], [1100, 600], [700]]) await size(1, width, height);
  await check("after seven sizes every number is there once, in order", async () => numbers(await last(1), "б", 60), WHOLE);
  // A line that stood across the upper edge of the screen is broken there: its letters are all there.
  const joined = (all) => all.join("").replaceAll(" ", "");
  await check("with all of its text", async () => joined(await last(1)).includes(joined(written)));
  const looks = () => w.js(`[...${w.at(1, ".xterm-rows")}.children].flatMap(r=>[...r.children]).filter(s=>s.innerText.includes("Щъркелът")).map(s=>getComputedStyle(s).color)`);
  await check("and with its colours", async () => new Set(await looks()).size > 1);

  console.log("The size changes while the program writes");
  await say(1, `cls; 1..120 | % { "w$_ " + ('ю' * ($_ % 7 * 25)); Start-Sleep -Milliseconds 25 }`);
  await w.until(`/w5 /.test(${text(1)})`);
  for (const width of [1300, 800, 1200, 600, 1300, 700]) {
    await w.drag([[width, 700]]);
    await pause(100, "the pace at which the size changes while lines are written");
  }
  await w.until(`/w120 /.test(${text(1)})`);
  await w.fits(1);
  await still(1);
  await check("every number is there once, in order", async () => numbers(await last(1), "w", 120), WHOLE);

  console.log("One who reads above stays where they read");
  await w.js(`${w.at(1, "textarea")}.focus()`);
  for (let i = 0; i < 3; i++) await w.key("PageUp", "PageUp", 33, 8);
  await still(1);
  // The first row that is seen is the rest of a wrapped line: it goes when the terminal gets wider.
  const [x, y] = await w.js(`(()=>{const b=${w.at(1, ".xterm-screen")}.getBoundingClientRect();return [b.x+50,b.y+50]})()`);
  for (let i = 0; i < 20 && !/^ю/.test((await w.rows(1))[0]); i++) {
    await w.send("Input.dispatchMouseEvent", { type: "mouseWheel", x, y, deltaX: 0, deltaY: -20 });
    await still(1, 200);
  }
  await check("the first row is the rest of a line", async () => /^ю/.test((await w.rows(1))[0]));
  // Every seventh line is its number alone, and its last space is not on the screen.
  const top = async () => Number(/^w(\d+)( |$)/m.exec(await w.js(text(1)))?.[1]);
  const line = (await top()) - 1;
  const seen = [];
  for (const width of [1200, 700, 1300]) {
    await size(1, width);
    await until("the same first line", top, (n) => n === line).catch(() => {}); // the check below says what it is
    seen.push(await top());
  }
  check("after three sizes that line is still the first", seen, [line, line, line]);
  await w.key("End", "End", 35, 10);

  console.log("The text that is kept");
  await w.js(`keepTerminals()`);
  const kept = readFileSync(join(w.place, "kept", "terminal-trial-1.kept"), "utf8").split("\n").slice(1).map((l) => l.replace(/\x1b\[[\d;]*m/g, ""));
  check("holds each line once", numbers(kept, "w", 120), WHOLE);

  console.log("A program that draws as an agent does: lines, and a box drawn again in place");
  await hide(1);
  await add(2, "agent-helper");
  await size(2, 700);
  const cursor = () =>
    w.js(`(()=>{const rows=[...${w.at(2, ".xterm-rows")}.children];const y=rows.findIndex(r=>r.querySelector(".xterm-cursor"));
      if(y<0)return null;const c=rows[y].querySelector(".xterm-cursor").getBoundingClientRect();return {row:rows[y].innerText.replaceAll("\\u00a0"," ").trimEnd(),first:rows[0].innerText.replaceAll("\\u00a0"," ").trimEnd(),y,x:Math.round((c.left-rows[y].getBoundingClientRect().left)/c.width)}})()`);
  const boxes = async () => (await last(2)).filter((l) => l.startsWith("> поле")).length;
  await w.js(`${w.at(2, "textarea")}.focus()`);
  for (let i = 0; i < 6; i++) await w.key("Enter", "Enter", 13);
  await w.until(`/n60 /.test(${text(2)})`);
  await still(2);
  for (const [width, height] of [[1300], [700], [1200, 560], [640, 760], [1300]]) await size(2, width, height);
  await check("every line is there once, in order", async () => numbers(await last(2), "n", 60), WHOLE);
  await check("there is one box, and it is the last thing", async () => [await boxes(), (await last(2)).at(-1)], [1, "  състояние"]);
  await check("the cursor stands where the program put it", async () => [(await cursor())?.row, (await cursor())?.x], ["  състояние", 11]);

  console.log("The same program on the other screen of the terminal");
  await w.js(`${w.at(2, "textarea")}.focus()`);
  await w.type("w");
  await w.until(`/цял екран/.test(${text(2)})`);
  for (const [width, height] of [[700], [1200, 560], [900, 760], [1000]]) await size(2, width, height);
  const drawn = async () => {
    const rows = await w.rows(2);
    const [, , high] = /цял екран (\d+)x(\d+)/.exec(rows[0]) ?? [];
    return [rows.length === Number(high) || [rows.length, high], rows.at(-1), rows.filter(Boolean).length];
  };
  await check("it is drawn once, from the first row to the last", drawn, [true, "най-долу", 2]);
  await check("the cursor stands where the program put it", async () => [(await cursor())?.y, (await cursor())?.x], [2, 4]);
  await w.picture("wider-2-whole");
  // Back at the width it had. At another one the console of Windows leaves its own cursor in a wrong
  // row (see the README), and what the program draws after that goes over other lines.
  await size(2, 1300);
  const back = async () => {
    await w.js(`${w.at(2, "textarea")}.focus()`);
    await w.type("b");
    await w.until(`/състояние/.test(${text(2)})`);
    await still(2);
  };
  await back();
  await size(2, 800);
  await check("back from it, and after one more size, every line is there once, in order", async () => numbers(await last(2), "n", 60), WHOLE);
  await w.type("w");
  await w.until(`/цял екран/.test(${text(2)})`);
  await size(2, 1200);
  await back();
  await check("the same right after a return at another width", async () => numbers(await last(2), "n", 60), WHOLE);
  await check("nothing of the other screen is among them", async () => (await last(2)).some((l) => /цял екран|най-долу/.test(l)), false);

  console.log("A program that takes everything away after a change of size and writes it again");
  await w.js(`${w.at(2, "textarea")}.focus()`);
  await w.type("c");
  for (const width of [700, 1200, 800]) await size(2, width);
  await check("every line is there once, in order", async () => numbers(await last(2), "n", 60), WHOLE);
  await check("there is one box", boxes, 1);
  check("nothing went wrong on the page", w.problems, []);
}

const three = (list) => {
  const s = [...list].sort((a, b) => a - b);
  return `median ${s[Math.floor(s.length / 2)].toFixed(1)}, peak ${s.at(-1).toFixed(1)}`;
};

async function measure() {
  await size(1, 700);
  await say(1, `1..10000 | % { "n$_ " + ('ю' * ($_ % 5 * 25)) }`);
  await w.until(`/n10000/.test(${text(1)})`, () => w.js(text(1)));
  await still(1);
  console.log(`     10,000 lines were written; the terminal holds ${(await last(1)).length} of them`);
  // From the size of the page to the last change on the screen, and how long the page did not answer.
  await w.js(`(()=>{window.m={};const place=${w.at(1, ".xterm-rows")};
    new PerformanceObserver(l=>{for(const e of l.getEntries())m.long=Math.max(m.long??0,e.duration)}).observe({type:"longtask"});
    addEventListener("resize",()=>m.from??=performance.now());
    new MutationObserver(()=>m.to=performance.now()).observe(place,{childList:true,subtree:true,characterData:true,attributes:true})})()`);
  const [whole, stuck] = [[], []];
  for (const width of [1300, 700, 1300, 700, 1300, 700]) {
    await w.js("for(const k in m)delete m[k]");
    await size(1, width);
    const m = await w.js("({...window.m})");
    whole.push(m.to - m.from);
    stuck.push(m.long ?? 0);
  }
  console.log(`     from the size of the window to the last change on the screen, ms: ${three(whole)}   (${whole.map(Math.round).join(", ")})`);
  console.log(`     the longest time in which the page does not answer, ms: ${three(stuck)}   (${stuck.map(Math.round).join(", ")})`);
  const ids = family(w.pid).map((p) => p.id);
  const used = () =>
    Number(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", `(Get-Process -Id ${ids} -ErrorAction SilentlyContinue | % { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum`], { encoding: "utf8" }).trim().replace(",", "."));
  // The text is kept once in 20 seconds after something was written: that is over then.
  await pause(23_000, "the last keeping is over: rest is measured");
  const rest = [];
  for (let i = 0; i < 3; i++) {
    const [from, begun] = [used(), Date.now()];
    await pause(5000, "the time that is measured");
    rest.push(((used() - from) / (Date.now() - begun)) * 100);
  }
  console.log(`     at rest after it, % of one core: ${three(rest)}`);
}

try {
  await w.idle(1);
  await (measures ? measure() : trials());
} catch (e) {
  all.failed++;
  console.log(`FAIL ${e.message}`);
} finally {
  await w.close();
}
await check("nothing is left of the window", leftOver, []);
process.exitCode = all.finish(measures ? undefined : 23);
