// A message at an hour: `npm run trial:hour`, some fifteen minutes, since the clock is the true one. Claude Code and Codex are stand-ins, and nothing
// goes to a model. What the program in a terminal got stands in `received.txt`, byte by byte: from it
// is read that a question got no Enter and no text, and that no message went twice. The last line of a text,
// `then after 3 done`, tells the stand-in how its turn goes on, so that nobody types meanwhile.
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, check, desktop, onScreen, open, place, prepare, sleep, standing, startAgain, text, trial } from "./window.mjs";

const q = JSON.stringify;
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];
const START = "article [data-do=start]";
const TEXT = "Продължи оттам";
/** In seconds: longer than until the next full minute. */
const LASTS = 90;
const LONG = `Дълъг ход\nthen after ${LASTS} done`;
const BOX = "dialog[data-what=hour]";
const LINE = "[data-what=message-hour]";
const CTRL_SHIFT = 10;
const MINUTE = 60_000;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  mkdirSync(join(folders, "Проект 1"), { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, STAND_IN));
  copyFileSync(join(built, STAND_IN), join(programs, PLAYS));
  const home = (account) => join(data, "profiles", account);
  for (const account of ["claude-personal", "codex-work"]) writeFileSync(join(home(account), "received.txt"), "");
  writeFileSync(join(home("claude-work"), "stand-in.txt"), "started commands remembers");
  const got = (account = "claude-personal") => readFileSync(join(home(account), "received.txt"), "utf8");
  /** What it got since then, with the marks of a paste written out and the answers of the terminal left out. */
  const since = (had, account) =>
    got(account).slice(had).replaceAll("\x1b[200~", "<").replaceAll("\x1b[201~", ">").replace(/\x1b\[[\d;?]*[A-Za-z]/g, "").replaceAll("\r", "⏎");
  const said = () => {
    const file = join(home("claude-work"), "record.jsonl");
    if (!existsSync(file)) return [];
    const all = readFileSync(file, "utf8");
    return all.slice(0, all.lastIndexOf("\n") + 1).split("\n").filter(Boolean).map((l) => JSON.parse(l)).filter((m) => m.type === "user").map((m) => m.message.content);
  };

  writeFileSync(join(data, "messages.json"), JSON.stringify([{ name: "Дълъг", text: LONG, sends: true }]));
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const begin = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await begin();
  const has = (s) => w.js(`!!document.querySelector(${q(s)})`);
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const goes = (s) => w.until(`!document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const press = async (s) => {
    await w.until(`document.querySelector(${q(s)})?.disabled===false`);
    await w.click(s);
  };
  const mark = (id, what) => appears(`.sessions-row [data-session="${id}"] [data-mark][data-class="${what}"]`);
  const start = async (id) => {
    await press(START);
    await w.until(`${standing(id)}.startsWith("пусната")`);
  };

  const kept = () => JSON.parse(readFileSync(join(data, "messages-hours.json"), "utf8"));
  const two = (n) => `${n}`.padStart(2, "0");
  /** The next full minute that is at least `from` away, as he would write it. */
  const inSome = (from) => {
    const at = new Date(Math.ceil((Date.now() + from) / MINUTE) * MINUTE);
    return { at: at.getTime(), hour: `${two(at.getHours())}:${two(at.getMinutes())}` };
  };
  /** The key of the list, and Shift let go after it as a hand does. */
  const theKey = async () => {
    await w.key("KeyG", "G", 71, CTRL_SHIFT);
    await w.send("Input.dispatchKeyEvent", { type: "keyUp", key: "Shift", code: "ShiftLeft", windowsVirtualKeyCode: 16 });
  };
  const set = async (id, from, what = TEXT) => {
    await w.choose(id);
    await theKey();
    await press("dialog[data-what=messages] [data-do=at-hour]");
    await appears(BOX);
    const then = inSome(from);
    await w.js(`(()=>{const put=(s,v)=>{const e=document.querySelector(${q(BOX)}+" "+s);e.value=v;e.dispatchEvent(new Event("input",{bubbles:true}))};put("textarea",${q(what)});put("input[type=time]",${q(then.hour)})})()`);
    await sleep(100);
    await press(`${BOX} [data-do=save]`);
    await goes(BOX);
    await appears(LINE);
    return then;
  };
  /** Until some seconds after it. */
  const past = async ({ at }, more = 12_000) => sleep(Math.max(0, at + more - Date.now()));

  await w.click('[data-tab="1"] .name');
  // After one turn it is known that its field is empty.
  const turn = async (id) => {
    await w.line("work");
    await mark(id, "works");
    await w.line("done");
    await mark(id, "over");
    await w.line("clear");
    await mark(id, "open");
  };
  const make = async (account) => {
    const id = await w.make(account, "terminal");
    await start(id);
    await w.until(`document.querySelector(".xterm-rows")?.innerText.includes("[takes a paste]")`);
    await w.line("open");
    if (account.startsWith("claude")) {
      await mark(id, "open");
      await turn(id);
    }
    return id;
  };
  const one = await make("claude-personal");

  console.log("At its hour");
  let had = got().length;
  const then = await set(one, 6.5 * MINUTE);
  check("on the disk before the hour, once", kept().map(({ session, text, at }) => [session, text, at]), [[one, TEXT, then.at]]);
  check("the line over it says when and what it needs", [new RegExp(`^(В|На \\d+ \\p{L}+ в) ${then.hour} ще се изпрати: ${TEXT}`, "u").test(await words(LINE)), await has(`${LINE} small`)], [true, true]);
  await w.picture("1-waits");
  // The longest that a clock of the page was late: after five minutes the browser may slow it to once in a minute.
  await w.js(`(()=>{window.late=0;let was=performance.now();setInterval(()=>{const now=performance.now();window.late=Math.max(window.late,now-was);was=now},1000);return true})()`);
  await sleep(1000);
  if (onScreen("the window is put away meanwhile")) {
    desktop(w.pid, "Minimize");
    await w.until(`document.visibilityState==="hidden"`);
  }
  await past(then, -5000);
  check("not before the hour", since(had), "");
  await past(then);
  check("at the hour, once, with one Enter", since(had), `<${TEXT}>⏎`);
  check("and it is gone from the disk", kept(), []);
  console.log(`     the clock of the page itself was late by up to ${Math.round((await w.js("window.late")) / 1000)} s`);
  // A second start brings the window back.
  await startAgain(data);
  await w.until(`document.visibilityState==="visible"`);
  await w.line("clear");

  console.log("In the middle of a turn");
  await w.click('[data-tab="1"] .name');
  await w.choose(one);
  await mark(one, "open");
  await theKey();
  await w.until(`document.querySelector("dialog[data-what=messages] [aria-selected=true]")?.dataset.how==="send"`);
  await w.key("Enter", "Enter", 13);
  await mark(one, "works");
  const over = Date.now() + LASTS * 1000;
  had = got().length;
  const middle = await set(one, 1000);
  await past(middle, 8000);
  // The turn of the stand-in lasts longer than until the next full minute.
  await appears(`${LINE}[data-turn=true]`);
  check("its hour has come, and nothing goes into the turn", [since(had), kept()[0].turn], ["", true]);
  await w.picture("1-turn");
  // A look for the end of the line gives up after some 25 seconds, and the turn can last longer.
  await sleep(Math.max(0, over - Date.now()));
  await goes(LINE);
  await sleep(1000);
  check("after the end of the turn it went once", since(had), `<${TEXT}>⏎`);
  check("and it is gone from the disk", kept(), []);
  await w.line("clear");

  console.log("A session that asks at the hour, and one that he has typed in");
  await w.click('[data-tab="1"] .name');
  const two_ = await make("claude-personal");
  await w.choose(one);
  await mark(one, "open");
  await w.line("work");
  await mark(one, "works");
  await w.line("ask");
  await mark(one, "waits");
  had = got().length;
  const asked = await set(one, 30_000);
  await set(two_, 30_000);
  await w.click(".xterm-screen");
  await w.type("половин");
  await past(asked);
  await appears(`${LINE}[data-why=doubt]`);
  check("his half a line stays his, and the question gets nothing", since(had), "половин");
  await w.choose(one);
  await appears(`${LINE}[data-why=asks]`);
  await w.picture("2-asks");
  await w.line("answer");
  await mark(one, "works");
  await sleep(3000);
  check("also when he has answered it does not go by itself", since(had).includes(TEXT), false);
  await press("[data-do=hour-drop]");
  await goes(LINE);
  await w.choose(two_);
  await press("[data-do=hour-drop]");
  await goes(LINE);

  console.log("Codex in a terminal has none");
  await make("codex-work");
  await theKey();
  await appears("dialog[data-what=messages]");
  check("it cannot be pressed, and says why", await w.js(`(b=>[b.disabled,b.title.length>0])(document.querySelector("dialog[data-what=messages] [data-do=at-hour]"))`), [true, true]);
  await w.key("Escape", "Escape", 27);

  console.log("A restart before the hour, and one over it");
  const later = await set(one, 20 * MINUTE);
  w.cross();
  await appears("dialog[aria-labelledby=closing] [data-what=hours]");
  await w.picture("3-closing");
  void w.click("dialog[aria-labelledby=closing] [data-do=close-all]").catch(() => {});
  await w.gone();
  w = await begin();
  await w.click('[data-tab="1"] .name');
  await w.choose(one);
  await appears(LINE);
  check("before the hour it still waits", [await has(`${LINE}[data-why]`), kept().map((k) => k.at)], [false, [later.at]]);
  const near = await set(one, 30_000);
  w.cross();
  await appears("dialog[aria-labelledby=closing] [data-what=hours]");
  void w.click("dialog[aria-labelledby=closing] [data-do=close-all]").catch(() => {});
  await w.gone();
  had = got().length;
  await past(near, 2 * MINUTE + 5000);
  w = await begin();
  await w.click('[data-tab="1"] .name');
  await w.choose(one);
  await appears(`${LINE}[data-why=late]`);
  await sleep(2000);
  check("over the hour it asks and has not gone", since(had), "");
  await w.picture("4-late");
  await w.close();
});
