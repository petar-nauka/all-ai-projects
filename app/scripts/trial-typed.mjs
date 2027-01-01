// What is typed in the window stays out of the files of WebView2: `npm run trial:typed`. In
// each kind of field a made-up word of its own is typed, the window is closed, and the words
// are looked for in the whole folder of the data. TRIAL_PROGRAM names a build without
// `general_autofill_enabled(false)`, on which this trial has to fail.
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { check, open, place, prepare, sleep, trial } from "./window.mjs";

const q = JSON.stringify;
/** By the field; where the word may be afterwards, among the files of the program itself. */
const WORDS = {
  "the name of a project": ["глухарче17", ["project-desk.sqlite", "notices.txt"]],
  "the group of a project": ["папратка23", ["project-desk.sqlite"]],
  "the name of a session": ["минзухар31", ["project-desk.sqlite", "tasks.sqlite", "notices.txt"]],
  "the line to Codex, not sent": ["кокиче47", ["kept/conversations/project-1/codex-session-1.line"]],
  "the search in the files": ["синчец53", []],
  "the quick choice of a project": ["лопен61", []],
  "the request to the lead session": ["равнец73", []],
  "a proposal": ["невен79", ["tasks.sqlite"]],
  "the goal of a draft": ["здравец83", ["tasks.sqlite"]],
  "a note for a new attempt": ["чубрица97", ["tasks.sqlite"]],
  "a proof": ["мащерка03", ["tasks.sqlite"]],
  "the question of a table that is not laid": ["кимион41", ["tables/page-1.json"]],
  "the text typed before a program is there": ["жълтурче43", []],
};
const word = (what) => WORDS[what][0];

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  mkdirSync(join(folders, "Проект 1"), { recursive: true });
  writeFileSync(join(folders, "Проект 1", "бележка.md"), "Ред\n");
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const enter = () => w.key("Enter", "Enter", 13);
  /** Letter by letter, as by hand: the memory for forms does not count what is put there. */
  const letters = async (text) => {
    for (const letter of text) {
      const k = { key: letter, code: "KeyZ", windowsVirtualKeyCode: 90 };
      await w.send("Input.dispatchKeyEvent", { type: "keyDown", text: letter, ...k });
      await w.send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
    }
    await sleep(60);
  };
  const type = async (selector, what) => {
    await appears(selector);
    await w.js(`document.querySelector(${q(selector)}).focus()`);
    await w.key("KeyA", "a", 65, 2);
    await letters(word(what));
  };
  const add = async (account) => {
    await w.make(account);
  };

  await w.click("#tab-overview");
  await w.click("li[data-project='1'] [data-do=change]");
  await type("li[data-project='1'] [name=name]", "the name of a project");
  await type("li[data-project='1'] [name=group]", "the group of a project");
  await w.click("li[data-project='1'] form [data-control=main]");
  await goes("li[data-project='1'] form");
  await w.key("KeyK", "k", 75, 2);
  await type("dialog input", "the quick choice of a project");
  await w.key("Escape", "Escape", 27);
  await w.click("[data-tab='1'] .name");
  await add("codex-work");
  await w.menu("rename");
  await type("[name=session-name]", "the name of a session");
  await enter();
  await goes("[name=session-name]");
  await w.menu("lead");
  await press("article [data-do=start]");
  await appears(".panel[data-ready=true]");
  await type(".panel .write textarea", "the line to Codex, not sent");
  await w.key("KeyF", "f", 70, 10);
  await type("[data-inside]", "the search in the files");
  await enter();
  await sleep(400);
  await w.click("[data-do=tasks]");
  await press("[data-do=request]");
  await type("[data-field=request]", "the request to the lead session");
  await press("[data-do=request-cancel]");
  await press("[data-view=create]");
  await type("[data-field=proposal]", "a proposal");
  await press("[data-do=read]");
  await appears("[data-is=wrong]");
  await w.js(`document.querySelector("[data-field=proposal]").focus()`);
  await w.key("KeyA", "a", 65, 2);
  await w.type("=== ЗАДАЧИ ===\nЗадача: Проба\nЦел: нещо\nРезултат: нещо\nПриемане: да\n=== КРАЙ ===");
  await press("[data-do=read]");
  await appears("[data-draft='0']");
  await type("[data-draft='0'] [data-field=goal]", "the goal of a draft");
  await w.js(`(()=>{const e=document.querySelector("[data-draft='0'] [data-field=session]");e.value=[...e.options][1].value;e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await press("[data-do=approve]");
  await appears("[data-task-open='1']");
  await press("[data-do=stop]");
  await press("[data-do=stop-now]");
  await press("[data-do=again]");
  await type("[data-field=note]", "a note for a new attempt");
  await press("[data-do=cancel]");
  await press("[data-do=again]");
  await press("[data-do=again-now]");
  // The line of Codex is not empty, so the text of the task joins it there.
  await press("[data-do=hand-over]");
  await press("[data-do=give]");
  await goes("[data-is=text]");
  await w.click(".panel .write textarea");
  await w.key("KeyA", "a", 65, 2);
  await letters("ехо");
  await enter();
  await press("[data-do=result]");
  await appears("[data-field=text]");
  await w.js(`document.querySelector("[data-field=text]").focus()`);
  await letters("готово");
  await type("[data-field=proof]", "a proof");
  await press("[data-do=save]");
  await appears("[data-do=accept]");
  await type(".panel .write textarea", "the line to Codex, not sent");
  await w.click(".wide [data-do=table]");
  await press(".tables [data-do=new]");
  await type("[data-field=question]", "the question of a table that is not laid");
  await w.picture("typed");
  // This stand-in does not say that it understands a paste: so the text stays in its field.
  await add("claude-work");
  await press("article [data-do=start]");
  await letters(word("the text typed before a program is there"));
  await appears("[data-what=early][data-seen=true]");
  // One that runs would make the closing ask.
  await press("article [data-do=end]");
  await press(".question [data-do=yes]");
  await w.until(`document.querySelector("[data-what=early] p")?.innerText.includes("не е пусната")`);
  await w.close();
  await sleep(3000);

  const files = readdirSync(data, { recursive: true, withFileTypes: true }).filter((f) => f.isFile()).map((f) => join(f.parentPath, f.name));
  const all = [];
  let closed = 0;
  for (const file of files)
    try {
      all.push([relative(data, file).split(sep).join("/"), readFileSync(file)]);
    } catch {
      closed++;
    }
  console.log(`     ${all.length} files, ${closed} could not be read`);
  check("every file was read", closed, 0);
  for (const [what, [made, own]] of Object.entries(WORDS)) {
    const found = all.filter(([, bytes]) => ["utf8", "utf16le"].some((how) => bytes.includes(Buffer.from(made, how)))).map(([name]) => name);
    const mine = (name) => own.some((one) => name === one || name === `${one}-wal`);
    check(`${what}: only where the program itself keeps it`, [found.filter((name) => !mine(name)), !own.length || found.some(mine)], [[], true]);
  }
});
