// „Табло“ in the window: `npm run trial:board`. A made-up shop, one session of Claude Code that leads and one in a
// terminal; the programs are stand-ins. What the session is seen to write goes by one press, and the rest only by
// „Изпрати“. Nothing leaves this computer.
import { copyFileSync, existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { app, built, check, open, place, prepare, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];
const START = "article [data-do=start]", WHO = ".panel [data-do=who]";
const shop = JSON.parse(readFileSync(join(app, "../crates/desk-board/tests/form/shop.json"), "utf8"));
const two = (n) => `${n}`.padStart(2, "0");
const at = (d = new Date()) => `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())} ${two(d.getHours())}:${two(d.getMinutes())}`;
/** The choice stands first, and both are for today. */
const today = (change = {}) => ({ ...shop, updated: at(), tasks: [{ ...shop.tasks[1], when: "now", stale: undefined, ...change }, shop.tasks[0]] });

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const folder = join(folders, "Магазин"), file = join(folder, "tablo.json");
  mkdirSync(folder, { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, STAND_IN));
  copyFileSync(join(built, STAND_IN), join(programs, PLAYS));
  const home = join(data, "profiles", "claude-work");
  writeFileSync(join(home, "stand-in.txt"), "started commands remembers");
  // The rules for a session stand where the program looks for them.
  mkdirSync(join(data, "tools"), { recursive: true });
  for (const name of ["desk-secret.exe", "desk-board.exe"]) copyFileSync(join(built, name), join(data, "tools", name));
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const env = { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` };
  const w = await open(data, env);
  await w.size(1500, 950);

  const has = (s) => w.js(`!!document.querySelector(${q(s)})`);
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const goes = (s) => w.until(`!document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const press = async (s) => {
    // A text that has just come takes no answer for a second.
    await w.until(`(b=>b?.disabled===false&&b.ariaDisabled!=="true")(document.querySelector(${q(s)}))`);
    await w.click(s);
  };
  const B = ".board-place";
  const step = (is) => appears(`[data-going=${is}]`);
  /** How many answers from the board the session was sent: counted in what the stand-in wrote down, not on the page,
   * since it says each text back. */
  const came = () => {
    const record = join(home, "record.jsonl");
    if (!existsSync(record)) return 0;
    return readFileSync(record, "utf8").split("\n").filter((line) => line.includes('"user"') && line.includes("От таблото")).length;
  };
  /** The same when one is on its way: that it comes, and that no other comes after it. */
  const arrived = async () => {
    for (let left = 50, before = came(); left && came() === before; left--) await sleep(100);
    await sleep(1000);
    return came();
  };
  const invoke = (what, given) => w.js(`window.__TAURI_INTERNALS__.invoke(${q(what)},${q(given)})`);
  const put = (board) => writeFileSync(file, typeof board === "string" ? board : JSON.stringify(board, null, 1));
  let uses = 0;
  /** The session writes this file: on the disk, and as the tool that says so. */
  const writes = async (board) => {
    put(board);
    const id = `b${++uses}`;
    const use = { type: "assistant", parent_tool_use_id: null, message: { id: `m-${id}`, role: "assistant", model: "stand-in", content: [{ type: "tool_use", id, name: "Write", input: { file_path: file, content: "…" } }] } };
    const result = { type: "user", parent_tool_use_id: null, message: { role: "user", content: [{ type: "tool_result", tool_use_id: id, content: "ok" }] }, tool_use_result: { type: "update", filePath: file } };
    writeFileSync(join(home, "say.jsonl"), [use, result].map((line) => `${q(line)}\n`).join(""));
    await invoke("plugin:desk-claude-talk|say", { place: `session-${claude}`, text: "say" });
    await w.until(`window.__TAURI_INTERNALS__.invoke("board",{project:1,far:[]}).then(told=>told.ours)`);
  };
  /** From the list below: what stands large stays there, whatever the file says now. */
  const bring = async (words) => {
    const all = `[...document.querySelectorAll(${q(`${B} [data-do=bring]`)})]`;
    await w.until(`${all}.some(b=>b.innerText.includes(${q(words)}))`);
    await w.js(`${all}.find(b=>b.innerText.includes(${q(words)})).click()`);
    await title(words);
  };
  const title = (words) => w.until(`document.querySelector(${q(`${B} h3`)})?.innerText.includes(${q(words)})`);

  console.log("Off, and without a file");
  await w.click('[data-tab="1"] .name');
  await w.click(".wide [data-do=board]");
  await appears(`${B} [data-what=off]`);
  put(today());
  check("off, nothing of the file is read", await invoke("board", { project: 1, far: [] }), null);
  // Node 24.12.0 on Windows: rmSync leaves a path with Cyrillic letters where it is, without an error.
  unlinkSync(file);
  await press(`${B} [data-do=on]`);
  await appears(`${B} [data-what=none]`);

  const claude = Number(await w.make("claude-work", "conversation"));
  await press(START);
  await appears("[data-is=trust]");
  await press("[data-do=trust-yes]");
  await appears(".panel[data-ready=true]");
  const told = await invoke("told_at_start", { id: claude }).catch((e) => `no such command: ${e}`);
  check("a session that keeps the board is told of its rules", q(told).includes("desk-board help"));
  await press(`${B} [data-do=ask-board]`);
  await w.until(`document.querySelector(".panel .write textarea")?.value.includes("desk-board help")`);
  check("the request stands in the field, and nothing was sent", came(), 0);
  await w.js(`(e=>{e.value="";e.dispatchEvent(new Event("input",{bubbles:true}))})(document.querySelector(".panel .write textarea"))`);

  console.log("An answer by one press");
  await writes(today());
  await title("как да плащат");
  check("both are counted, in the row too", [await words(`${B} .count`), await words(".wide [data-do=board] .count")], ["1 от 2 за днес", "2"]);
  check("the whole text of each choice is before the eyes", await w.js(`[...document.querySelectorAll(${q(`${B} .pick .text`)})].map(e=>e.innerText.trim())`), ["Ще отиде: Пусни плащането с карта.", "Ще отиде: Остави само плащане при доставка."]);
  check("nothing is wider than its place", await w.js(`(e=>e.scrollWidth-e.clientWidth)(document.querySelector(${q(B)}))`), 0);
  await w.picture("1-board");
  await w.picture("1-board-dark", true);
  await press(`${B} [data-do=choose]`);
  await step("counts");
  await w.picture("2-counts");
  await press("[data-going=counts] [data-do=back]");
  await sleep(3500);
  check("„Върни“ sends nothing", [came(), await has("[data-going]")], [0, false]);
  const begun = Date.now();
  await press(`${B} [data-do=choose]`);
  await step("over");
  const took = Date.now() - begun;
  check("it goes after three seconds", took >= 3000 && took < 8000, true);
  await w.until(`document.querySelector(".panel .list")?.innerText.includes("Отговорът ми: Пусни плащането с карта.")`);
  check("once, and the next one comes up", [await arrived(), await words(`${B} h3`)], [1, "Прати списъка на фотографа"]);

  console.log("A double press");
  put(today({ title: "Избери хартия" }));
  await bring("хартия");
  await press(`${B} [data-do=choose]`);
  await step("asks");
  // The next one stands there now. This press was meant for the one before it.
  await w.js(`document.querySelector(${q(`${B} [data-do=done]`)}).click()`);
  await sleep(300);
  // The one that went before it still says for some seconds that it went.
  check("the second press answers nothing", [await w.js(`document.querySelectorAll("[data-going]:not([data-going=over])").length`), await words(`${B} h3`)], [1, "Прати списъка на фотографа"]);
  // Nor does „Изпрати“ take a press that comes with it.
  await w.js(`document.querySelector("[data-going] [data-do=send]").click()`);
  await sleep(1000);
  check("nor does „Изпрати“ at once", [came(), await has("[data-going=asks]")], [1, true]);
  await press("[data-going] [data-do=cancel]");
  await title("хартия");
  await goes("[data-going]");

  console.log("Only by „Изпрати“");
  // What he took back stands large again, and stays so with its new words.
  put(today({ title: "Избери цвят на кутията" }));
  await title("цвят на кутията");
  await press(`${B} [data-do=choose]`);
  await step("asks");
  await sleep(3500);
  check("a text that nobody was seen to write waits", [came(), (await words("[data-going]")).includes("не видя сесия")], [1, true]);
  await w.picture("3-unseen");
  await press("[data-going] [data-do=cancel]");
  await writes(today({ title: "Избери цвят на кутията" }));
  await press(WHO);
  await w.click('.panel [data-menu=who] [data-who="claude"]');
  await w.until(`document.querySelector('.panel [data-is=rules][data-who=claude]')`);
  await appears(".panel[data-ready=true]");
  await press(`${B} [data-do=choose]`);
  await step("asks");
  await sleep(3500);
  check("where Claude decides alone it waits too", came(), 1);
  await press("[data-going] [data-do=send]");
  await step("over");
  await w.until(`document.querySelector(".panel .list")?.innerText.includes("Ти попита: Избери цвят на кутията")`);
  check("and goes by that press", await arrived(), 2);

  console.log("Another text, and one that cannot be read");
  await writes(today({ title: "Избери име на чая" }));
  await bring("име на чая");
  await press(`${B} [data-do=choose]`);
  await step("asks");
  put(today({ title: "Избери име на магазина" }));
  await press("[data-going] [data-do=send]");
  await step("changed");
  check("an answer to the old text does not go", came(), 2);
  await press("[data-going] [data-do=cancel]");
  put("{ не е");
  await appears(`${B} [data-what=unreadable]`);
  check("the last one stays, and its buttons send nothing", await w.js(`[...document.querySelectorAll(${q(`${B} :is([data-do=choose],[data-do=own],[data-do=ask])`)})].map(b=>b.disabled).every(Boolean)`), true);
  await w.picture("4-unreadable");

  console.log("From outside, and keys");
  const letter = join(place, "писмо.txt");
  writeFileSync(letter, "Здравей, фотографе!");
  writeFileSync(join(place, "пароли.txt"), "made-up-secret-7");
  const only = (path) => ({ ...today(), tasks: [{ ...shop.tasks[0], copy: undefined, copy_from: { file: path } }] });
  put(only(letter));
  await w.until(`document.querySelector(${q(`${B} .ready`)})?.innerText.includes("Здравей, фотографе!")`);
  check("the text from outside says so", (await words(`${B} [data-what=outside]`)).startsWith("Текстът е от файл извън проекта: "));
  put(only("../../пароли.txt"));
  await appears(`${B} [data-what=no-text]`);
  check("a file with keys is named and not read", [(await words(`${B} [data-what=no-text]`)).includes("пароли.txt"), (await w.js("document.body.innerText")).includes("made-up-secret")], [true, false]);
  await w.picture("5-keys");

  console.log("Narrow, in „Общ преглед“, and after a new start");
  // Another question: the first one has its answer until the window ends.
  put(today({ title: "Избери опаковка" }));
  await bring("опаковка");
  await w.size(760, 900);
  check("in a narrow window nothing is wider than its place", await w.js(`(e=>e.scrollWidth-e.clientWidth)(document.querySelector(${q(B)}))`), 0);
  check("and the tab of the session is still seen beside the buttons", await w.js(`document.querySelector(".sessions-row .fits").getBoundingClientRect().width>=168`));
  await w.picture("6-narrow");
  await w.size(1500, 950);
  await w.click("#tab-overview");
  check("the row of the project says how many", await words('li[data-project="1"] [data-do=board]'), "2 за теб");
  await w.click('li[data-project="1"] [data-do=board]');
  await appears(B);
  await w.close();
  const again = await open(data, env);
  await again.until(`document.querySelector(".board-place article")`);
  check("it stands where it stood", await again.js(`document.querySelector(".board-place .count")?.innerText`), "1 от 2 за днес");
  await again.click(".board-place [data-do=off]");
  await again.until(`document.querySelector(".board-place [data-what=off]")`);
  check("turned off, the file stays", existsSync(file), true);
  await again.close();
});
