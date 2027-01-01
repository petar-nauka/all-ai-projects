// Opens the built trial window and works in it: `npm run trial`. Real programs, a real
// window; the debugging port is open only for these starts. With a folder as an argument
// the pictures of the window are kept there. The clipboard of the computer is not touched.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { family, left, named } from "./programs.mjs";
import { checks, pause, steady, until } from "./wait.mjs";
import { leftOver, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const all = checks();
const { check, after } = all;

let w;
const enter = () => w.key("Enter", "Enter", 13);
const say = async (text) => {
  await w.type(text);
  await enter();
};
/** An empty screen, and the prompt on it. */
const clear = async () => {
  await say("cls");
  await until("an empty screen", async () => (await w.rows(1)).join(""), (all) => /^PS .*work>$/.test(all));
};
/** What is typed at the prompt of PowerShell, and has come there. */
const typed = (text) => until(`${text} at the prompt`, () => w.js(`window.lastLines("trial-1",1)`), (line) => line.endsWith(`work> ${text}`));
const button = (n, name) => `[data-place="${n}"] [data-do=${name}]`;
const text = (n, inside) => w.js(`${w.at(n, inside)}?.innerText`);
const choose = (program) =>
  w.js(`(()=>{const s=document.querySelector("#program");s.value=${JSON.stringify(program)};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
/** A paste as the browser tells it, without the clipboard of the computer. */
const paste = (n, given) =>
  w.js(`(()=>{const d=new DataTransfer();d.setData("text/plain",${JSON.stringify(given)});
    ${w.at(n, "textarea")}.dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}))})()`);
const calls = (command) =>
  w.js(`performance.getEntriesByType("resource").filter(e=>decodeURIComponent(e.name).endsWith("|${command}")).length`);
/** What is there after a new start is not from the program before it. */
const again = async (press) => {
  await w.click(press);
  await w.started(2);
  await w.line(2, "<ready>");
};
const helpers = () => family(w.pid).filter((p) => p.name === "desk-pty-helper.exe");
const middle = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];

try {
  console.log("PowerShell in the first panel");
  w = await open(pictures);
  await check("it works in the folder of the trial window", async () => (await w.idle(1)).toLowerCase(), `ps ${w.place}\\work>`.toLowerCase());
  // The prompt holds the path of TEMP: with a long one a line that is typed would go on two rows.
  await say("function prompt{'PS work> '}");
  await until("the short prompt", () => w.idle(1), (line) => line === "PS work>");
  const SENTENCE = "Щъркелът ѝ каза: „Ю“ № 5 — €";
  await say(`Write-Output '${SENTENCE}'`);
  await w.line(1, SENTENCE);
  await check("a line in Bulgarian is typed and shown", async () => (await w.rows(1)).some((r) => r.endsWith(`Write-Output '${SENTENCE}'`)));
  await say("(Get-ChildItem Env:).Name -match '^(CLAUDE|ANTHROPIC|CODEX|OPENAI|OLLAMA)' | Measure-Object | % { \"agents=$($_.Count)\" }");
  await w.line(1, "agents=0");
  check("no variable of an agent is inside", true);
  await check("what is typed is kept in the folder of the trial window", () => readFileSync(join(w.place, "history.txt"), "utf8").includes(SENTENCE));
  await w.picture("1-powershell");

  let question = 0;
  /** Columns and rows, as PowerShell knows them now. */
  const size = async () => {
    await say(`"wide=$($Host.UI.RawUI.WindowSize.Width) rows=$($Host.UI.RawUI.WindowSize.Height) $(${++question})"`);
    return (await w.line(1, new RegExp(`^wide=\\d+ rows=\\d+ ${question}$`))).match(/\d+/g).slice(0, 2).map(Number);
  };
  const before = await size();
  const asked = await calls("resize");
  // How often the dragging paused, as the page saw it: on a busy computer it does so by itself.
  await w.js(`(()=>{let last;window.pauses=1;new ResizeObserver(()=>{const now=performance.now();if(now-last>=95)window.pauses++;last=now}).observe(${w.at(1, ".screen")})})()`);
  await w.drag(Array.from({ length: 15 }, (_, i) => [1100 - i * 20, 700 - i * 10]));
  await w.fits(1);
  await clear();
  let smaller;
  await check("a smaller window is a smaller console", async () => ((smaller = await size()), smaller[0] < before[0] && smaller[1] < before[1]));
  await check("the console has as many rows as the panel", async () => (smaller = await size())[1] === (await w.rows(1)).length);
  const [told, pauses] = [(await calls("resize")) - asked, await w.js("window.pauses")];
  console.log(`     from ${before.join("x")} to ${smaller.join("x")}; ${told} resizes told for 15 steps with ${pauses} pauses`);
  check("the bridge is told when the dragging pauses, not at each step", told <= pauses + 2 || [told, pauses]);
  await w.drag([[1100, 700]]);
  await w.fits(1);
  await until("the wider console", size, (now) => now[0] > smaller[0] && now[1] > smaller[1]);

  await say("'it ' + 'waits'; Start-Sleep 600");
  await w.line(1, "it waits");
  await w.click(button(1, "interrupt"));
  // What is typed before PowerShell has its prompt again can lose its first letters.
  await w.idle(1);
  await say("'after the stop'");
  await w.line(1, "after the stop");
  await check("Стоп ends a command that waits, and PowerShell goes on", () => w.stage(1), "alive");

  console.log("Copy and paste (the clipboard is played by the page)");
  await w.js(`navigator.clipboard.writeText=async t=>{window.copied=t}`);
  await w.js(`navigator.clipboard.readText=async()=>"'by the right button'"`);
  await clear();
  await say("'word'");
  await w.line(1, "word");
  const [x, y] = await w.js(
    `(()=>{const r=[...${w.at(1, ".xterm-rows")}.children].find(r=>r.innerText.trimEnd()==="word").getBoundingClientRect();return [r.x+12,r.y+r.height/2]})()`,
  );
  const select = async () => {
    for (const count of [1, 2]) {
      await w.mouse("mousePressed", x, y, "left", count);
      await w.mouse("mouseReleased", x, y, "left", count);
    }
  };
  for (const [what, ...key] of [
    ["Ctrl+C", "KeyC", "c", 67, 2],
    ["Ctrl+C on a Bulgarian layout", "KeyC", "ц", 67, 2],
    ["Ctrl+Shift+C", "KeyC", "C", 67, 10],
    ["Ctrl+Insert", "Insert", "Insert", 45, 2],
  ]) {
    await w.js(`window.copied=null`);
    await select();
    await w.key(...key);
    await check(`${what} copies what is selected`, () => w.js(`window.copied`), "word");
  }
  await w.js(`window.copied=null`);
  await select();
  await w.mouse("mousePressed", x, y, "right");
  await w.mouse("mouseReleased", x, y, "right");
  await check("the right button copies what is selected", () => w.js(`window.copied`), "word");
  await w.mouse("mousePressed", x, y, "right");
  await w.mouse("mouseReleased", x, y, "right");
  await typed("'by the right button'");
  await enter();
  await w.line(1, "by the right button");
  check("the right button pastes when nothing is selected", true);
  await w.type("half a line");
  await w.key("KeyC", "c", 67, 2);
  await w.idle(1);
  await say("'new line'");
  await w.line(1, "new line");
  check("Ctrl+C without a selection goes to the program", true);
  await w.idle(1);
  await paste(1, "'one line'\r\n");
  await typed("'one line'");
  // If it had been run, what is typed now would be a command of its own.
  const goesOn = async () => {
    await say("+' goes on'");
    await w.line(1, "one line goes on");
  };
  await after("one line is pasted without being run", goesOn, async () => (await w.rows(1)).includes("one line"), false);
  await paste(1, "'first'\r\n'second'\r\n");
  await check("two lines are asked about first", async () => (await text(1, ".question p")).startsWith("Поставяш 2 реда."));
  await w.picture("2-paste-question");
  await w.click(button(1, "no"));
  const next = async () => {
    await say("'the next'");
    await w.line(1, "the next");
  };
  await after("and after Откажи nothing is pasted", next, async () => (await w.rows(1)).some((r) => r.includes("first")), false);
  await paste(1, "'first'\r\n'second'\r\n");
  await w.click(button(1, "yes"));
  await w.line(1, "second");
  await check("after Постави both run", async () => (await w.rows(1)).includes("first"));

  console.log("Стоп and Спри процеса");
  await choose("helper");
  await w.idle(1);
  const room = `${w.at(1, ".xterm-screen")}.clientWidth`;
  const alone = await w.js(room);
  await w.click("#add");
  await w.line(2, "<ready>");
  const narrower = async () => {
    await w.until(`${room}<${alone}`);
    await w.drawn();
  };
  await after("the new size of the first panel shows no old selection", narrower, () => w.js(`${w.at(1, ".xterm-selection")}.children.length`), 0);
  await w.click(button(2, "interrupt"));
  await w.until(`!!${w.at(2, "[data-stage=ended]")}`);
  await check("Стоп ends a program that waits", () => text(2, ".stage"), "Спряна с Ctrl+C");
  await again(button(2, "start"));
  await check("it is started again", () => w.stage(2), "alive");
  await say("exit 7");
  await w.until(`!!${w.at(2, "[data-stage=ended]")}`);
  await check("its code is shown", () => text(2, ".stage"), "Приключи с код 7");
  await w.picture("3-ended");
  await again(button(2, "start"));
  await say("child");
  const child = Number((await w.line(2, /^<child \d+>$/)).match(/\d+/)[0]);
  let both = [];
  await check("a program and its child run", () => ((both = helpers()), [both.length, both.some((p) => p.id === child)]), [2, true]);
  await w.click(button(2, "end"));
  await check("the warning says what else ends", async () => (await text(2, ".question p")).includes("С нея спират и още 1 програма"));
  await w.picture("4-end-question");
  await w.click(button(2, "no"));
  const answers = async () => {
    await say("echo още");
    await w.line(2, "<още>");
  };
  await after("after Откажи both still run", answers, async () => (await left(both, 0)).length, 2);
  await w.click(button(2, "end"));
  await w.click(button(2, "yes"));
  await w.until(`!!${w.at(2, "[data-stage=ended]")}`);
  await check("Спри процеса ends the program and its child", async () => named(await left(both)), []);
  await check("and says so", () => text(2, ".stage"), "Спряна оттук");
  await again(button(2, "start"));
  await say("detached");
  /** The program that was started by the one in the panel, taken while that one runs: after its end
   * nothing leads from the window to it. */
  const started = async () => {
    const id = Number((await w.line(2, /^<child \d+>$/)).match(/\d+/)[0]);
    return until("the program in the list of Windows", () => helpers().filter((p) => p.id === id), (list) => list.length === 1);
  };
  const detached = await started();
  await say("exit 0");
  await w.until(`!!${w.at(2, "[data-stage=ended]")}`);
  await check("what is left after the end is named", async () => (await text(2, ".soft")).startsWith("Работи още 1 програма"));
  const stayed = (await left(detached, 0)).length;
  await w.click(button(2, "end"));
  await w.click(button(2, "yes"));
  await check("and can be ended", async () => [stayed, named(await left(detached))], [1, []]);
  // A program that joins the console while it closes holds it open, and nobody tells it to go.
  await again(button(2, "start"));
  await say("late 1");
  const late = await started();
  await say("exit 0");
  // It has joined: without this the console could have closed by itself.
  await w.line(2, /^<late 1>$/);
  await w.until(`!!${w.at(2, "[data-stage=ended]")}`);
  await check("the end is told while another program still holds the console", async () => [await text(2, ".stage"), (await left(late, 0)).length], ["Приключи с код 0", 1]);
  await check("and that one is named, with its button", async () => [(await text(2, ".soft")).startsWith("Работи още 1 програма"), !!(await w.js(`document.querySelector(${JSON.stringify(button(2, "end"))})?.innerText`))], [true, true]);
  await w.picture("3b-ended-with-one-left");
  // A start lasts, and the person may have gone to write somewhere else meanwhile.
  const field = `document.querySelector("#text")`;
  const had = await w.js(`${field}.value`);
  await w.click(button(2, "start"));
  await w.click("#text");
  await w.type("едно ");
  await w.started(2);
  await w.line(2, "<ready>");
  await check("a new start ends what was left", async () => named(await left(late)), []);
  await w.type("две");
  await check("what is typed in a text while a program starts stays there, and none of it goes to the program", async () => [(await w.js(`${field}.value`)).includes("едно две"), (await w.rows(2)).some((r) => /едно|две/.test(r))], [true, false]);
  await w.js(`(()=>{const t=${field};t.value=${JSON.stringify(had)};t.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await w.js(`${w.at(2, "textarea")}.focus()`);

  console.log("The panel without its head, under a line of the window");
  const own = (what) => `[data-place="2"] [data-own="${what}"]`;
  const owns = () => w.js(`[...document.querySelectorAll('[data-place="2"] .own button')].map(b=>b.dataset.own)`);
  const high = () => w.js(`${w.at(2, ".place")}.clientHeight`);
  await say("echo преди");
  await w.line(2, "<преди>");
  await w.fits(2);
  const [screenBefore, withHead] = [await steady("the screen", () => w.rows(2)), await high()];
  await w.click(`[data-panel="2"] [data-do=head]`);
  await check("the head is gone, with its buttons", () => w.js(`document.querySelectorAll('[data-place="2"] section > header, [data-place="2"] section [data-do]').length`), 0);
  await w.fits(2);
  await check("the program goes on and its screen is whole", async () => [await w.stage(2), (await w.rows(2)).filter(Boolean)], ["alive", screenBefore.filter(Boolean)]);
  await check("the window has what it needs for its buttons", owns, ["interrupt", "end"]);
  await w.picture("7-without-head");
  await w.click(own("end"));
  await after("the end is asked in the panel, and nothing has ended yet", () => w.until(`!!${w.at(2, ".question")}`), () => w.stage(2), "alive");
  await w.click(button(2, "no"));
  await after("after Откажи it still runs", answers, () => w.stage(2), "alive");
  await say("child");
  await w.line(2, /^<child \d+>$/);
  const run = await until("the program and its child", helpers, (run) => run.length === 2);
  await w.click(own("end"));
  await check("the question names what else ends", async () => (await text(2, ".question p")).includes("С нея спират и още 1 програма"));
  await w.click(button(2, "yes"));
  await w.until(`!!${w.at(2, "[data-stage=ended]")}`);
  await check("after Спри всичко the program and its child are gone", async () => [run.length, named(await left(run))], [2, []]);
  await check("now the window can start it again, and nothing else", owns, ["start"]);
  await again(own("start"));
  await check("and it runs", () => w.stage(2), "alive");
  await w.click(own("interrupt"));
  await w.until(`!!${w.at(2, "[data-stage=ended]")}`);
  await again(own("start"));
  check("Стоп of the window interrupts it", true);
  await w.click(`[data-panel="2"] [data-do=head]`);
  await check("with its head again it is as before", async () => [await text(2, ".stage"), await high()], ["Пусната", withHead]);

  console.log("Four panels");
  await w.click("#add");
  await w.line(3, "<ready>");
  await w.click("#add");
  await w.line(4, "<ready>");
  await check("a fifth is not offered", () => w.js(`document.querySelector("#add").disabled`));
  for (const n of [2, 3, 4]) {
    await w.js(`${w.at(n, "textarea")}.focus()`);
    await say(`echo panel${n}`);
  }
  for (const n of [2, 3, 4]) await w.line(n, `<panel${n}>`);
  const mixed = [];
  for (const n of [1, 2, 3, 4])
    for (const m of [2, 3, 4]) if (n !== m && (await w.rows(n)).join().includes(`panel${m}`)) mixed.push([n, m]);
  check("four at once do not mix", mixed, []);
  await w.picture("5-four");

  console.log("A panel that is not seen");
  await w.js(`(()=>{window.draws=0;
    new MutationObserver(l=>window.draws+=l.length).observe(${w.at(1, ".xterm-rows")},{childList:true,subtree:true,characterData:true,attributes:true})})()`);
  // PowerShell waits for a file first, so that all of it is written after the panel is hidden, and
  // makes one when it is over.
  const sign = (name) => join(w.place, "work", name);
  const flood = async (word) => {
    await say(`cls; while (!(Test-Path go-${word})) { Start-Sleep -Milliseconds 50 }; 1..5000 | % { "${word} line $_ of the flood" }; '${word} is over'; $null > over-${word}`);
    await until("the command to begin", async () => (await w.rows(1)).join(""), (all) => !all);
  };
  await w.js(`${w.at(1, "textarea")}.focus()`);
  await flood("seen");
  // How long a flood lasts depends on what else the computer does.
  const over = (word) => until(`the end of the flood “${word}”`, () => existsSync(sign(`over-${word}`)), Boolean, { signs: () => calls("processed") });
  writeFileSync(sign("go-seen"), "");
  await over("seen");
  await w.line(1, "seen is over");
  const seen = await w.js(`window.draws`);
  await w.idle(1);
  await flood("hidden");
  // Each time that its text is kept, every 20 seconds, a hidden terminal draws its screen once or more.
  await w.click(`[data-panel="1"] [data-do=keep]`);
  await w.click(`[data-panel="1"] [data-do=show]`);
  await w.until(`!${w.at(1)}`);
  await w.calm();
  const pieces = await calls("processed");
  await w.js(`window.draws=0`);
  writeFileSync(sign("go-hidden"), "");
  await over("hidden");
  const taken = (await steady("the number of pieces", () => calls("processed"), 1500)) - pieces;
  check("the output of a hidden panel is still taken", taken > 0);
  await after("it does not draw while it is hidden", w.calm, () => w.js(`window.draws`), 0);
  console.log(`     ${taken} pieces came; the same output in sight changed the page ${seen} times`);
  await w.click(`[data-panel="1"] [data-do=keep]`);
  await w.click(`[data-panel="1"] [data-do=show]`);
  await w.line(1, "hidden is over");
  await check("its program went on, and the screen is whole again", async () => (await w.rows(1)).includes("hidden line 5000 of the flood"));
  await w.js(`${w.at(3, "textarea")}.focus()`);

  console.log("What the page may not ask for");
  const ask = (command, given) =>
    w.js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(given)}).then(()=>"allowed",e=>String(e))`);
  const opening = (name) => ask("plugin:desk-terminal|open", { name, columns: 80, rows: 25, output: "__CHANNEL__:1" });
  await check("a program that is not on the list", () => opening("C:\\Windows\\System32\\cmd.exe"), "Тази програма не е в списъка.");
  await check("the shell of Tauri", async () => (await ask("plugin:shell|execute", { program: "cmd" })) !== "allowed");

  console.log("The end of the window");
  await say("child");
  await w.line(3, /^<child \d+>$/);
  const whole = family(w.pid);
  console.log(`     ${whole.length} processes: ${[...new Set(whole.map((p) => p.name))].join(", ")}`);
  check("no error on the page", w.problems, []);
  await w.close();
  await check("after it closes nothing of it runs", async () => named(await left(whole)), []);

  w = await open(pictures);
  await w.idle(1);
  const crash = family(w.pid);
  await w.close(true);
  await check("nor after a crash", async () => named(await left(crash)), []);

  console.log("Measured");
  w = await open(pictures);
  await w.idle(1);
  const memory = async (what) => {
    await pause(8000, "what is measured is the rest after the start");
    const list = family(w.pid);
    const window = list.filter((p) => /desk-terminal-trial|msedgewebview2/.test(p.name));
    const programs = list.filter((p) => !window.includes(p));
    const sum = (l, k) => l.reduce((s, p) => s + p[k], 0);
    for (const [name, l] of [["the window", window], ["the programs", programs]])
      console.log(`     ${what}, ${name}: ${l.length} processes, ${sum(l, "own")} MB of their own, ${sum(l, "set")} MB working set`);
  };
  await memory("one panel");
  const times = [];
  for (let n = 2; n <= 4; n++) {
    times.push(
      await w.js(`(async()=>{const t=performance.now();document.querySelector("#add").click();
        for(;;){await new Promise(r=>requestAnimationFrame(r));
          const s=${w.at(n, ".xterm-rows")};
          if(s&&/PS.*work>/.test(s.innerText.replace(/\\s/g,"")))return performance.now()-t}})()`),
    );
  }
  console.log(`     from the click to the prompt of PowerShell: ${times.map(Math.round).join(", ")} ms; median ${Math.round(middle(times))}, peak ${Math.round(Math.max(...times))}`);
  await memory("four panels");
  await w.close();
} catch (e) {
  all.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
await check("nothing is left of the windows", leftOver, []);
process.exit(all.finish(56));
