// What is typed after „Пусни“ and before the program can hear it: `npm run trial:early`. It reaches the
// program as a paste, once and in its order, and no Enter of it answers a question there; it goes to no
// other session; and when nothing can be sent it stays, with words about it. Claude Code is a stand-in: with
// `received.txt` in the folder of its account it understands a paste and writes down what it gets.
// The clipboard of Windows is not touched: window.mjs cuts it off.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, check, open, place, prepare, screen, sleep, standing, trial } from "./window.mjs";

const q = JSON.stringify;
const START = "article [data-do=start]";
const FIELD = "article [data-what=early] textarea";
const LATE = Number(process.env.TRIAL_LATE ?? 0);

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  mkdirSync(join(folders, "Проект 1"), { recursive: true });
  writeFileSync(join(folders, "Проект 1", "бележка.md"), "Ред\n");
  prepare(data, folders, programs);
  const home = (account) => join(data, "profiles", account);
  const record = join(home("claude-work"), "received.txt");
  writeFileSync(record, "");
  const got = () => readFileSync(record, "utf8").replace(/\x1b\[[\d;?<>]*[A-Zcnuy]/g, "");
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const begin = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await begin();
  /** At once: `w.js` would wait for the late answers, and nobody who types does. */
  const now = async (expression) => (await w.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true })).result?.value;
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const where = `(e=>!e||e===document.body?"nowhere":e.closest("[data-what=early]")?"the field":e.closest(".xterm")?"the terminal":e.closest(".cm-editor")?"the editor":e.tagName)(document.activeElement)`;
  const letters = async (text, each = 25) => {
    for (const letter of text) {
      const k = letter === "\n" ? { key: "Enter", code: "Enter", windowsVirtualKeyCode: 13 } : { key: letter, code: "KeyZ", windowsVirtualKeyCode: 90 };
      await w.send("Input.dispatchKeyEvent", { type: "keyDown", text: letter === "\n" ? "\r" : letter, ...k });
      await w.send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
      await sleep(each);
    }
  };
  /** The press alone, with no wait after it. */
  const press = async () => {
    await w.until(`document.querySelector(${q(START)})?.disabled===false`);
    const [x, y] = await w.js(`(e=>{e.scrollIntoView({block:"nearest"});const b=e.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})(document.querySelector(${q(START)}))`);
    for (const type of ["mousePressed", "mouseReleased"])
      await w.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: type === "mousePressed" ? 1 : 0, clickCount: 1 });
  };
  /** Only the answer about the account comes later, so that what is tried is certainly before the start. */
  const holds = () => now(`(()=>{const f=window.fetch;window.held=0;window.fetch=async(to,...m)=>{const r=await f(to,...m);if(decodeURIComponent(String(to?.url??to)).endsWith("/check_account"))await new Promise(r=>setTimeout(r,window.held));return r}})()`);
  await holds();
  const hold = (ms) => now(`window.held=${ms}`);
  /** What the program has got since `had`, when `text` is in it or it is too late for that. */
  const hears = async (had, text) => {
    for (const end = Date.now() + 8000 + 4 * LATE; Date.now() < end && !got().slice(had).includes(text); ) await sleep(50);
    await sleep(300 + LATE);
    return got().slice(had);
  };
  const running = (id) => w.until(`${standing(id)}.startsWith("пусната")`);
  const stop = async (id) => {
    await w.choose(id);
    await w.click("article [data-do=end]");
    await w.click(".question [data-do=yes]");
    await w.until(`${standing(id)}==="спряна оттук"||${standing(id)}.startsWith("спряна оттук")`);
  };

  await w.click(`[data-tab="1"] .name`);
  console.log("An ordinary start");
  let had = got().length;
  const one = await w.make("claude-work");
  // How long after its first letter the field is seen, and when it goes.
  await now(`(()=>{window.shown=[];let first=0,seen=false;addEventListener("input",(e)=>{if(e.target.closest("[data-what=early]"))first||=performance.now()},true);
    new MutationObserver(()=>{const is=!!document.querySelector("[data-what=early][data-seen=true]");if(is!==seen){seen=is;window.shown.push([is?"seen":"gone",Math.round(performance.now()-first)])}}).observe(document.body,{subtree:true,childList:true,attributes:true})})()`);
  await press();
  await running(one);
  await goes(FIELD);
  check("nothing typed: the keyboard is in the terminal", await w.js(where), "the terminal");
  check("  and no field was seen", await now("window.shown"), []);
  await letters("exit");
  check("what is typed now goes to the program letter by letter", await hears(had, "exit"), "exit");
  await stop(one);

  const two = await w.make("claude-work");
  had = got().length;
  await press();
  await letters("аз съм");
  check("a few letters arrive, as one paste and with no Enter", await hears(had, "\x1b[201~"), "\x1b[200~аз съм\x1b[201~");
  // A start on a busy computer may take longer than that; then it is right that he sees his text.
  check("  and no field was seen before 0.7 s", (await now("window.shown")).filter(([is, ms]) => is === "seen" && ms < 690), []);
  await goes(FIELD);
  check("  the keyboard is in the terminal", await w.js(where), "the terminal");

  console.log("Enter, Backspace and a paste");
  const three = await w.make("claude-work");
  had = got().length;
  await hold(4000);
  await press();
  await letters("\nедин\n1\nдваж");
  await w.key("Backspace", "Backspace", 8);
  await w.send("Input.insertText", { text: " и поставен" });
  await letters("\n\n");
  await sleep(700);
  check("it is seen when it waits longer", await now(`document.querySelector("[data-what=early]").dataset.seen`), "true");
  await w.picture("1-waits");
  await w.picture("2-waits-dark", true);
  check("no Enter reaches the program outside the paste", await hears(had, "\x1b[201~"), "\x1b[200~един\r1\rдва и поставен\x1b[201~");
  check("  and the program was sent nothing", (await w.js(`${screen}.join(" ")`)).includes("[изпратено]"), false);
  await stop(three);

  console.log("Another tab, and the editor");
  const four = await w.make("claude-work");
  await w.make("claude-work");
  await w.choose(four);
  had = got().length;
  await hold(1500);
  await press();
  await letters("за четвъртата");
  await w.send("Runtime.evaluate", { expression: `document.querySelector('[data-at="session-${four + 1}"] [role=tab]').click()` });
  await sleep(200);
  check("the session beside it has no such field", await now(`document.querySelector(${q(FIELD)})?.value??"none"`), "none");
  await hold(0);
  await press();
  await running(four + 1);
  await sleep(1500);
  check("  and its program gets nothing of it", got().slice(had), "");
  await w.choose(four);
  check("back there it goes to the one that it was typed for", await hears(had, "\x1b[201~"), "\x1b[200~за четвъртата\x1b[201~");
  await w.click('[data-path="бележка.md"]');
  await w.until(`document.querySelector(".cm-content")`);
  const five = await w.make("claude-work");
  had = got().length;
  await hold(1500);
  await press();
  await w.click(".cm-content");
  await letters("във файла");
  await running(five);
  await sleep(500 + LATE);
  check("who writes in a file goes on there", [await w.js(where), (await w.js(`document.querySelector(".cm-content").innerText`)).includes("във файла"), got().slice(had)], ["the editor", true, ""]);

  console.log("A program that never says that it understands a paste");
  await hold(0);
  const six = await w.make("claude-personal");
  await press();
  await letters("echo не");
  await running(six);
  await w.until(`document.querySelector("[data-what=early] p")?.innerText.includes("още не приема")`);
  check("the text stays, and it is said", await w.js(`document.querySelector(${q(FIELD)}).value`), "echo не");
  check("  the program got none of it", (await w.js(`${screen}.join(" ")`)).includes("echo"), false);
  await w.picture("3-not-understood");
  // The question of the terminal stands at its foot too.
  await w.click("article [data-do=end]");
  /** The buttons of the question and of the text whose middle is out of sight or under something else. */
  const under = `(()=>[...document.querySelectorAll("article .question button, article [data-what=early] button")].filter(b=>{const r=b.getBoundingClientRect(),o=document.elementFromPoint(r.x+r.width/2,r.y+r.height/2);return !o||!b.contains(o)}).map(b=>b.innerText))()`;
  for (const [width, height] of [[1280, 820], [720, 520]]) {
    await w.size(width, height);
    check(`${width} wide: no button of the question about stopping and of the text lies under the other`, [await w.js(`document.querySelectorAll("article .question button").length`), await w.js(under)], [2, []]);
    await w.picture(`3-asked-${width}`);
  }
  await w.size();
  await w.click("article .question [data-do=no]");
  await w.click("[data-do=early-copy]");
  check("„Копирай“ gives it whole", await w.js("window.copied"), "echo не");
  await w.click("[data-do=early-drop]");
  await goes(FIELD);
  await w.line("echo после");
  await w.until(`${screen}.includes("<после>")`);
  check("„Махни“ takes it away, and the keyboard is in the terminal", await w.js(where), "the terminal");
  await stop(six);

  console.log("Over the old text, and a start that fails");
  await stop(two);
  const leave = async () => {
    w.cross();
    await w.until(`document.querySelector("[data-do=close-all]")`);
    void w.click("[data-do=close-all]").catch(() => {});
    await w.gone();
  };
  await leave();
  w = await begin();
  await holds();
  await w.click(`[data-tab="1"] .name`);
  await w.choose(three);
  await w.until(`document.querySelector("article .earlier .xterm-screen")`);
  had = got().length;
  await hold(1500);
  await press();
  await w.click("article .earlier .xterm-screen");
  check("a press in the old text leaves the keyboard in the field", await now(where), "the field");
  await letters("отгоре");
  check("  and the program gets it", await hears(had, "\x1b[201~"), "\x1b[200~отгоре\x1b[201~");
  await stop(three);

  await hold(0);
  const forgot = join(home("claude-work"), "no-conversation.txt");
  writeFileSync(forgot, "");
  await w.choose(two);
  had = got().length;
  await press();
  await letters("пази ме");
  await w.until(`document.querySelector("[data-what=early] p")?.innerText.includes("не е пусната")`);
  check("the program ended at once: the text stays, and it is said", await w.js(`document.querySelector(${q(FIELD)}).value`), "пази ме");
  check("  and it went nowhere", got().slice(had), "");
  await w.picture("4-failed");
  rmSync(forgot);
  if (existsSync(forgot)) unlinkSync(forgot);
  await press();
  check("the next start of this session takes it", await hears(had, "\x1b[201~"), "\x1b[200~пази ме\x1b[201~");
  await stop(two);

  execFileSync(join(built, "desk-test-client.exe"), ["--log-in", "ana"], { env: { ...process.env, CLAUDE_CONFIG_DIR: home("claude-work") }, stdio: "ignore" });
  await w.choose(four);
  had = got().length;
  await press();
  await letters("чий е");
  await w.until(`document.querySelector("article [data-account]")`);
  await w.until(`document.querySelector("[data-what=early] p")?.innerText.includes("не е пусната")`);
  check("another account is logged in: nothing starts, and the text stays", [await w.js(`document.querySelector(${q(FIELD)}).value`), got().slice(had)], ["чий е", ""]);
  await w.picture("5-other-account");
  if (await now(`!!document.querySelector("dialog[open]")`)) check("no box is open", false);
  w.cross();
  await sleep(600);
  if (await now(`!!document.querySelector("[data-do=close-all]")`)) void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
});
