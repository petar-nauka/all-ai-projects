// The ready messages in the window: `npm run trial:messages`. Claude Code and Codex are stand-ins, and
// nothing goes to a model. What the program in a terminal got stands in `received.txt`, byte by byte: from it
// is read that a question got no Enter and no text, and that no message went twice. The last line of a text,
// `then after 3 done`, tells the stand-in how its turn goes on, so that nobody types meanwhile.
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, check, open, place, prepare, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];
const START = "article [data-do=start]";
const MENU = "dialog[data-what=messages]";
const WAITS = "[data-what=message-waits]";
const SAID = "[data-what=message-said]";
const [CTRL_SHIFT, SHIFT] = [10, 8];
const TEXTS = [
  ["Къс", "Текст къс"],
  ["Дълъг ход", "Текст дълъг\nthen after 6 done"],
  ["Пита", "Текст пита\nthen after 3 ask; after 6 answer; after 1 done"],
  ["Пада", "Текст пада\nthen after 5 fail"],
  ["Чакащ", "Текст чакащ\nthen after 1 done"],
  ["Команда", "!dir"],
  ["Само в полето", "Текст за полето", false],
].map(([name, text, sends = true]) => ({ name, text, sends }));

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
  const pasted = (name) => `<${TEXTS.find((t) => t.name === name).text.replaceAll("\n", "⏎")}>`;
  const said = () => {
    const file = join(home("claude-work"), "record.jsonl");
    if (!existsSync(file)) return [];
    const all = readFileSync(file, "utf8");
    return all.slice(0, all.lastIndexOf("\n") + 1).split("\n").filter(Boolean).map((l) => JSON.parse(l)).filter((m) => m.type === "user").map((m) => m.message.content);
  };
  const kept = (name) => JSON.parse(readFileSync(join(data, `${name}.json`), "utf8"));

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
  /** The key of the list, and Shift let go after it as a hand does. */
  const theKey = async () => {
    await w.key("KeyG", "G", 71, CTRL_SHIFT);
    await w.send("Input.dispatchKeyEvent", { type: "keyUp", key: "Shift", code: "ShiftLeft", windowsVirtualKeyCode: 16 });
  };
  const menu = async () => {
    await theKey();
    await appears(MENU);
  };
  const enter = (modifiers = 0) => w.key("Enter", "Enter", 13, modifiers);
  const how = () => w.js(`document.querySelector(${q(`${MENU} [aria-selected=true]`)})?.dataset.how`);
  /** Opens the list, types a name, tells what the row says, and presses. */
  const choose = async (name, modifiers = 0) => {
    await menu();
    await w.type(name);
    const says = await how();
    await enter(modifiers);
    return says;
  };
  const INSIDE = `!!document.activeElement?.closest(".xterm")`;
  const start = async (id) => {
    await press(START);
    await w.until(`${standing(id)}.startsWith("пусната")`);
  };

  console.log("The page");
  await w.click("#tab-overview");
  await w.page("#messages");
  check("before the first change there is one text", [await w.js(`document.querySelectorAll(".messages [data-message]").length`), existsSync(join(data, "messages.json"))], [1, false]);
  await w.picture("1-page");
  await press(".messages [data-do=add]");
  await press(".messages [data-do=save]");
  check("without a name it says so", (await words(".messages [role=alert]")) !== undefined);
  await w.js(`document.querySelector(".messages [data-field=name]").focus()`);
  await w.type(TEXTS[0].name);
  await w.click(".messages [data-field=text]");
  await w.type(TEXTS[0].text);
  await press(".messages [data-do=save]");
  await appears('.messages [data-message="1"]');
  await press('.messages [data-message="1"] [data-do=up]');
  await w.until(`document.querySelector('.messages [data-message="0"] b').innerText===${q(TEXTS[0].name)}`);
  await press('.messages [data-message="1"] [data-do=remove]');
  await press(".messages [data-do=remove-yes]");
  await goes('.messages [data-message="1"]');
  check("one is added, moved and removed, and stands on the disk", kept("messages").map(({ name, text, sends }) => ({ name, text, sends })), [TEXTS[0]]);
  await w.close();

  console.log("A file that does not open");
  writeFileSync(join(data, "messages.json"), "[{");
  w = await begin();
  await w.click("#tab-overview");
  await w.page("#messages");
  await appears(".messages [data-what=broken]");
  check("nothing can be changed", await w.js(`document.querySelector(".messages [data-do=add]").disabled`));
  await w.picture("2-damaged");
  await press(".messages [data-do=aside]");
  await goes(".messages [data-what=broken]");
  check("it stands aside as it was", readdirSync(data).filter((n) => n.startsWith("messages")).map((n) => [n, readFileSync(join(data, n), "utf8")]), [["messages.damaged-1.json", "[{"]]);
  await w.close();

  writeFileSync(join(data, "messages.json"), JSON.stringify(TEXTS));
  w = await begin();
  await w.click('[data-tab="1"] .name');
  console.log("No session, and one that does not run");
  await menu();
  check("without a session there is nothing to choose", await has(`${MENU} [role=option]`), false);
  await w.key("Escape", "Escape", 27);
  const one = await w.make("claude-personal", "terminal");
  await choose("Къс");
  check("a session that does not run takes none, and the list stays", [await how(), await has(MENU), got()], ["no", true, ""]);
  await w.key("Escape", "Escape", 27);

  console.log("Claude Code in a terminal");
  await start(one);
  await appears(".xterm-rows");
  await sleep(1500);
  let had = got().length;
  check("before its first word it is not known what it does: only the field", await choose("Къс"), "put");
  await appears(SAID);
  await sleep(500);
  check("the text and no Enter", since(had), pasted("Къс"));
  await enter();
  await mark(one, "works");
  await w.line("done");
  await mark(one, "over");
  had = got().length;
  check("he has typed since: only the field", await choose("Къс"), "put");
  await sleep(500);
  await enter();
  await mark(one, "works");
  await w.line("clear");
  await mark(one, "open");
  had = got().length;
  check("it rests and nobody has typed: it is sent", await choose("Дълъг ход"), "send");
  await mark(one, "works");
  check("the text with one Enter", since(had), `${pasted("Дълъг ход")}⏎`);
  check("the keyboard is in the terminal again", await w.js(INSIDE));
  await menu();
  await theKey();
  await goes(MENU);
  await w.until(INSIDE);
  check("the key once more puts the list away, and the keyboard is there too", true);

  console.log("In the middle of a turn");
  check("it is held", await choose("Чакащ"), "hold");
  await appears(WAITS);
  check("on the disk before it goes", kept("messages-waiting"), [{ session: one, text: TEXTS[4].text }]);
  check("one for a session", await choose("Къс"), "no");
  await w.key("Escape", "Escape", 27);
  await w.picture("3-held");
  await w.until(`!document.querySelector(${q(WAITS)})`);
  await sleep(4000);
  check("it went once, after the end of the turn", since(had), `${pasted("Дълъг ход")}⏎${pasted("Чакащ")}⏎`);
  check("nothing waits on the disk", kept("messages-waiting"), []);

  console.log("A permission while one is held");
  await mark(one, "over");
  had = got().length;
  check("sent after a turn that nobody touched", await choose("Пита"), "send");
  await mark(one, "works");
  await choose("Чакащ");
  await appears(WAITS);
  await mark(one, "waits");
  await sleep(1500);
  check("while it asks the message waits", [await has(WAITS), await has(`${WAITS}[data-why]`)], [true, false]);
  await menu();
  await w.type("Къс");
  check("while it asks nothing is taken", await how(), "no");
  await enter();
  await enter(SHIFT);
  check("not into the field either", await has(MENU));
  await w.picture("4-asks");
  await w.key("Escape", "Escape", 27);
  await mark(one, "works");
  // The stand-in reads nothing while it waits: what had come to the question is read right after it.
  check("the question got nothing", since(had), `${pasted("Пита")}⏎`);
  await w.until(`!document.querySelector(${q(WAITS)})`);
  await sleep(4000);
  check("after it the message went once", since(had), `${pasted("Пита")}⏎${pasted("Чакащ")}⏎`);

  console.log("Half a line, and a turn that fails");
  await mark(one, "over");
  had = got().length;
  await choose("Дълъг ход");
  await mark(one, "works");
  await choose("Чакащ");
  await appears(WAITS);
  await w.click(".xterm-screen");
  await w.type("половин");
  await appears(`${WAITS}[data-why=doubt]`);
  await sleep(1000);
  check("his half a line stays his", since(had), `${pasted("Дълъг ход")}⏎половин`);
  await press("[data-do=message-drop]");
  await goes(WAITS);
  await w.until(INSIDE);
  check("after „Махни“ the keyboard is in the terminal", true);
  // His line ends as a turn of its own, and the next begins with nothing typed.
  await w.line("clear");
  await sleep(500);
  await w.line("clear");
  await mark(one, "open");
  had = got().length;
  check("sent", await choose("Пада"), "send");
  await mark(one, "works");
  await choose("Чакащ");
  await appears(`${WAITS}[data-why=ended]`);
  await sleep(1000);
  check("after a failed turn it does not go by itself", since(had), `${pasted("Пада")}⏎`);
  await press("[data-do=message-now]");
  await appears(SAID);
  // The same line also says why a text was refused. Once the text was not there after 0.7 s, and nobody knew
  // whether it was refused or late: so the words are compared, and the time is printed.
  const [line, from, both] = [await words(SAID), performance.now(), `${pasted("Пада")}⏎${pasted("Чакащ")}`];
  check("after his press the line says that the text is in the field", line, "Текстът е в полето и не е изпратен. Натисни Enter, когато си готов.");
  while (since(had) !== both && performance.now() - from < 10_000) await sleep(20);
  console.log(`      ${since(had) === both ? "the text was there" : "NOT there"} ${Math.round(performance.now() - from)} ms after the line`);
  await sleep(700);
  check("a list may stand there now: his press puts it only in the field", since(had), both);
  await enter();
  await sleep(2500);
  await w.line("clear");
  await mark(one, "open");

  console.log("Ticks, Shift and a command");
  had = got().length;
  check("a command is only put", await choose("Команда"), "put");
  await sleep(500);
  check("no Enter after it", since(had), "<!dir>");
  await enter();
  await mark(one, "works");
  await w.line("clear");
  await mark(one, "open");
  had = got().length;
  check("without its tick only the field", await choose("Само в полето"), "put");
  await sleep(500);
  check("no Enter there", since(had), pasted("Само в полето"));
  await enter();
  await mark(one, "works");
  await w.line("clear");
  await mark(one, "open");
  had = got().length;
  await choose("Къс", SHIFT);
  await sleep(500);
  check("Shift+Enter only puts it", since(had), pasted("Къс"));
  await enter();
  await mark(one, "works");
  await w.line("clear");
  await mark(one, "open");

  console.log("Codex in a terminal, and a conversation");
  const two = await w.make("codex-work", "terminal");
  await start(two);
  await appears(".xterm-rows");
  await sleep(1500);
  had = got("codex-work").length;
  check("with Codex only the field", await choose("Къс"), "put");
  await sleep(500);
  check("no Enter to Codex", since(had, "codex-work"), pasted("Къс"));
  const three = await w.make("claude-work", "conversation");
  await press(START);
  await appears("[data-is=trust]");
  await press("[data-do=trust-yes]");
  await appears(".panel[data-ready=true]");
  await w.click(".panel .write textarea");
  await w.type("мой ред");
  check("in a conversation it is sent", await choose("Къс"), "send");
  await w.until(`document.querySelector(".panel[data-ready=true]") && !document.querySelector(".panel [data-do=stop]")`);
  check("once, and his line stays", [said(), await w.js(`document.querySelector(".panel .write textarea").value`)], [[TEXTS[0].text], "мой ред"]);

  console.log("The list stays with the session named in it");
  await w.choose(one);
  await menu();
  await w.type("Къс");
  const [first, third] = [got().length, said().length];
  await w.js(`window.head=document.querySelector(${q(`${MENU} h2`)}).innerText`);
  await w.js(`document.querySelector('[data-at="session-${three}"] [role=tab]').click()`);
  await sleep(300);
  check("the head has not changed", await w.js(`document.querySelector(${q(`${MENU} h2`)}).innerText===window.head`));
  await enter();
  await sleep(1500);
  check("it went to the first", [since(first).startsWith(pasted("Къс")), said().length], [true, third]);

  console.log("Closed while one waits");
  await w.choose(one);
  await w.line("clear");
  await mark(one, "open");
  await choose("Дълъг ход");
  await mark(one, "works");
  await choose("Чакащ");
  await appears(WAITS);
  had = got().length;
  w.cross();
  const closing = "dialog[aria-labelledby=closing] [data-do=close-all]";
  await Promise.race([appears(closing).then(() => w.click(closing)), sleep(8000)]).catch(() => {});
  await w.gone();
  w = await begin();
  await w.click('[data-tab="1"] .name');
  await w.choose(one);
  await appears(`${WAITS}[data-why=closed]`);
  await w.picture("5-after-closing");
  await sleep(2000);
  check("after the closing it asks and nothing has gone", since(had), "");
  await press("[data-do=message-drop]");
  await goes(WAITS);
  check("and is taken away from the disk", kept("messages-waiting"), []);
  await w.close();
});
