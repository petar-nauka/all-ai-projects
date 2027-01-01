// One text to several sessions: `npm run trial:several`. Claude Code and Codex are stand-ins, and nothing
// goes to a model. What the program in a terminal got stands in `received.txt`, byte by byte: from it
// is read that a question got no Enter and no text, and that no message went twice. The last line of a text,
// `then after 3 done`, tells the stand-in how its turn goes on, so that nobody types meanwhile.
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, check, open, place, prepare, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];
const START = "article [data-do=start]";
const TEXT = "Запиши докъде си\nthen after 3 done";
const BOX = "dialog[data-what=several]";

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

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const begin = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const w = await begin();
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

  /** Each row by its session: its tick, whether it can be given, and its words. */
  const rows = () =>
    w.js(`Object.fromEntries([...document.querySelectorAll(${q(`${BOX} li`)})].map(l=>[l.dataset.session,l.dataset.step??(i=>[i.checked,!i.disabled])(l.querySelector("input"))]))`);
  const step = (id, what) => appears(`${BOX} li[data-session="${id}"][data-step=${what}]`);

  await w.click('[data-tab="1"] .name');
  const make = async (account, way = "terminal") => {
    const id = await w.make(account, way);
    if (way === "terminal") {
      await start(id);
      await w.until(`document.querySelector(".xterm-rows")?.innerText.includes("[takes a paste]")`);
      return id;
    }
    await press(START);
    await appears("[data-is=trust]");
    await press("[data-do=trust-yes]");
    await appears(".panel[data-ready=true]");
    return id;
  };
  // After one turn it is known that its field is empty.
  const turn = async (id) => {
    await w.line("work");
    await mark(id, "works");
    await w.line("done");
    await mark(id, "over");
    await w.line("clear");
    await mark(id, "open");
  };
  const fresh = await make("claude-personal");
  await w.line("open");
  await mark(fresh, "open");
  const rests = await make("claude-personal");
  await w.line("open");
  await mark(rests, "open");
  await turn(rests);
  const asks = await make("claude-personal");
  await w.line("open");
  await mark(asks, "open");
  await w.line("work");
  await mark(asks, "works");
  await w.line("ask");
  await mark(asks, "waits");
  const codex = await make("codex-work");
  const talk = await make("claude-work", "conversation");
  const off = await w.make("claude-personal", "terminal");

  console.log("To whom");
  await w.click("#tab-overview");
  // Ctrl+Shift+G, the list of the ready messages.
  await w.key("KeyG", "G", 71, 10);
  await press("dialog[data-what=messages] [data-do=to-several]");
  await appears(BOX);
  check("ticked is what takes it by itself, and not one that was just started; what waits for him can have no tick; one that does not run is not there", await rows(), { [fresh]: [false, true], [rests]: [true, true], [asks]: [false, false], [codex]: [false, true], [talk]: [true, true] });
  check("the one that does not run", off in (await rows()), false);
  await w.js(`(t=>{t.value=${q(TEXT)};t.dispatchEvent(new Event("input",{bubbles:true}))})(document.querySelector(${q(`${BOX} textarea`)}))`);
  await w.click(`${BOX} li[data-session="${codex}"] input`);
  await sleep(300);
  const [had, hadCodex] = [got().length, got("codex-work").length];
  check("nothing goes before the press", [since(had), said()], ["", []]);
  await w.picture("1-to-whom");

  console.log("How far each has come");
  await press(`${BOX} [data-do=send]`);
  await step(rests, "works");
  await step(codex, "put");
  await w.picture("2-on-the-way");
  await step(rests, "done");
  await step(talk, "done");
  await sleep(500);
  const text_ = `<${TEXT.replaceAll("\n", "⏎")}>`;
  check("the terminal at rest got it once with one Enter, and the one that asks got nothing", since(had), `${text_}⏎`);
  check("Codex got it without an Enter, the conversation once", [since(hadCodex, "codex-work"), said()], [text_, [TEXT]]);
  check("the count", await words(`${BOX} [data-what=count]`), "2 от 3 са готови.");
  await w.picture("3-done");
  await press(`${BOX} [data-do=close]`);
  await goes(BOX);
  check("the line stays in the overview", (await words("[data-what=several-line] p"))?.startsWith("Съобщение до 3 сесии:"));
  await press("[data-do=several-off]");
  await goes("[data-what=several-line]");

  console.log("Two that work are held at the same time");
  await w.click('[data-tab="1"] .name');
  await w.choose(asks);
  await w.line("answer");
  await mark(asks, "works");
  await w.choose(rests);
  await w.line("work");
  await mark(rests, "works");
  await w.click("#tab-overview");
  // Ctrl+Shift+G, the list of the ready messages.
  await w.key("KeyG", "G", 71, 10);
  await press("dialog[data-what=messages] [data-do=to-several]");
  await w.click(`${BOX} li[data-session="${talk}"] input`);
  await press(`${BOX} [data-do=send]`);
  await step(rests, "waiting");
  await step(asks, "waiting");
  const kept = JSON.parse(readFileSync(join(data, "messages-waiting.json"), "utf8"));
  check("both stand on the disk", kept.map((one) => one.session).sort(), [rests, asks].sort());
  await press(`${BOX} [data-do=close]`);
  await w.click('[data-tab="1"] .name');
  // Typed by hand, so its field is not surely empty: that one asks. The other fails.
  await w.choose(rests);
  // It was in front already, so nothing gave it the keyboard.
  await w.click(".xterm-screen");
  await w.line("done");
  await mark(rests, "over");
  await w.choose(asks);
  await w.line("fail");
  await w.click("#tab-overview");
  await press("[data-do=several-look]");
  await step(rests, "not");
  await step(asks, "not");
  await w.picture("4-not-taken");
  // The programs still run, so the closing asks.
  w.cross();
  const closing = "dialog[aria-labelledby=closing] [data-do=close-all]";
  await appears(closing);
  void w.click(closing).catch(() => {});
  await w.gone();
});
