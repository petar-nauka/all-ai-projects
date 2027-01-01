// `pasteInto` in the built trial window: `npm run trial:paste`. The program that gets the text
// writes every byte into a file, and the file is compared. The clipboard is not touched.
import { statSync } from "node:fs";
import { join, resolve } from "node:path";
import { pasted } from "./pasted.mjs";
import { checks, steady, until } from "./wait.mjs";
import { leftOver, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const all = checks();
const { check, after } = all;

const [BEGIN, END] = ["\x1b[200~", "\x1b[201~"];
let w;
try {
  w = await open(pictures);
  const choose = (program) =>
    w.js(`(()=>{const s=document.querySelector("#program");s.value=${JSON.stringify(program)};s.dispatchEvent(new Event("change",{bubbles:true}));return s.value})()`);
  const file = join(w.place, "work", "pasted.txt");
  const program = pasted(() => w, all, file, 2);
  /** A text as it goes into a program that understands a paste. */
  const whole = (text) => `${BEGIN}${text.replace(/\r?\n/g, "\r")}${END}`;
  const put = async (n, text) => {
    await w.js(`(()=>{const t=document.querySelector("#text");t.value=${JSON.stringify(text)};t.dispatchEvent(new Event("input",{bubbles:true}))})()`);
    const last = await w.js(`document.querySelector("#put").dataset.at ?? ""`);
    await w.click(`[data-panel="${n}"] [data-do=put]`);
    await w.until(`(document.querySelector("#put").dataset.at ?? "") !== ${JSON.stringify(last)}`);
    return w.js(`document.querySelector("#put").dataset.answer`);
  };
  const enter = () => w.key("Enter", "Enter", 13);

  console.log("A program that understands a paste");
  await check("it is on the list", () => choose("paste-helper"), "paste-helper");
  await w.click("#add");
  await w.line(2, "<ready>");
  const TEXT = "Щъркелът ѝ каза: „Ю“ № 5 — €\r\nвтори ред\n\tтрети, с емоджи 🙂\n";
  let said = await put(2, TEXT);
  check("the call says that it is pasted", said, "pasted");
  await program.gets("the text is whole, and no Enter after it", whole(TEXT));
  await w.picture("6-put");
  await w.js(`${w.at(2, "textarea")}.focus()`);
  await enter();
  await program.gets("an Enter by hand is seen as an Enter", "\r");
  for (const [what, mark] of [["ESC[201~", END], ["the same in one character", "\x9b201~"], ["one inside another", `\x1b[20${END}1~`]]) {
    said = await put(2, `преди${mark}\rзло\r`);
    check(`a text that carries the end mark, ${what}: pasted`, said, "pasted");
    await program.gets("and does not end the paste", `${BEGIN}преди${mark.replace(/[\x1b\x9b]/g, "")}\rзло\r${END}`);
  }
  const every = Array.from({ length: 0xa0 }, (_, i) => String.fromCharCode(i)).join("");
  await put(2, every);
  const kept = [...every].filter((c) => c === "\t" || c === "\r" || c === "\n" || (c >= " " && c <= "~")).join("");
  await program.gets("of the control characters only a tab and a new line go in", `${BEGIN}${kept.replaceAll("\n", "\r")}${END}`);
  const long = "Водородът е най-лекият химичен елемент. ѝ № 5\n".repeat(2500);
  const wanted = statSync(file).size + Buffer.byteLength(whole(long));
  const begun = Date.now();
  await put(2, long);
  await until("the size of the long text", () => statSync(file).size, (size) => size >= wanted);
  const took = Date.now() - begun;
  await program.gets("200 KB arrive whole", whole(long));
  console.log(`     ${Math.round(Buffer.byteLength(long) / 1024)} KB in about ${took} ms`);
  // It writes all of it on the screen before it reads another key.
  await w.line(2, `<pasted ${long.length}>`, { flows: true });

  await program.obeys("-", "<paste off>");
  said = await put(2, TEXT);
  check("when it stops understanding a paste, the call says so", said, "notUnderstood");
  await program.nothing("and nothing goes in");
  const pieces = () => w.js(`performance.getEntriesByType("resource").filter(e=>decodeURIComponent(e.name).endsWith("|processed")).length`);
  // It says so again a second after the key. The panel has to be hidden before: if not, once more.
  for (let before = -1, hidden = 0; before !== hidden; ) {
    if (before !== -1) {
      await w.click(`[data-panel="2"] [data-do=show]`);
      await w.line(2, /<paste on>$/);
      await program.obeys("-", "<paste off>");
    }
    before = await steady("the number of pieces", pieces);
    await program.type("+");
    await w.click(`[data-panel="2"] [data-do=show]`);
    await w.until(`!${w.at(2)}`);
    hidden = await pieces();
    await until("the key", program.now, (text) => text === "+");
    program.took("+");
  }
  // While it is not understood nothing goes in, as above, so the call can be made again.
  await check("said while the panel is hidden: it is heard", () => put(2, TEXT), "pasted");
  await program.gets("and the text goes in", whole(TEXT));
  await w.click(`[data-panel="2"] [data-do=show]`);
  await w.until(`!!${w.at(2, "textarea")}`);

  console.log("The last lines of a terminal, as text");
  const last = (n, count) => w.js(`window.lastLines("trial-${n}",${count})`);
  const wide = "дълъг ред, който не се побира на екрана и се пренася, ".repeat(9).trimEnd();
  const BLOCK = ["=== ЗАДАЧИ ===", ...Array.from({ length: 60 }, (_, i) => (i % 15 ? `ред ${i + 1}: ѝ, „кавички“ № 5` : `${i + 1}. ${wide}`)), "", "Празният ред горе остава.", "=== КРАЙ ==="];
  await put(2, BLOCK.join("\n"));
  await program.gets("the block goes in", whole(BLOCK.join("\n")));
  await w.js(`${w.at(2, "textarea")}.focus()`);
  await program.obeys("\r", "<Enter>");
  const lines = (await last(2, 200)).split("\r\n");
  const from = lines.lastIndexOf("| === ЗАДАЧИ ===");
  // The program writes a space on the empty line. The console of Windows leaves it out when it draws the
  // line at once, and sends it when it has drawn half of the line before.
  const taken = lines.slice(from, from + BLOCK.length).map((l) => (l === "| " ? "|" : l));
  await check("the block is longer than the screen", async () => (await w.rows(2)).some((r) => r.includes("=== ЗАДАЧИ")), false);
  check("all of it comes, and a wrapped line is one again", taken, BLOCK.map((l) => `| ${l}`.trimEnd()));
  check("no empty lines from under the text", lines.at(-1), "<Enter>");
  await check("as many lines as were asked for, the last ones", async () => (await last(2, 3)).split("\r\n"), lines.slice(-3));
  await check("fewer when there are no more", async () => (await last(3, 5000)) === "" && (await last(2, 5000)).split("\r\n").length < 5000);
  // The same rows, marked with the mouse and copied; the clipboard is played by the page.
  await w.js(`navigator.clipboard.writeText=async t=>{window.copied=t}`);
  const [x1, y1, x2, y2] = await w.js(`(()=>{const r=[...${w.at(2, ".xterm-rows")}.children],a=r[0].getBoundingClientRect(),e=r.findLast(r=>r.innerText.trim()).getBoundingClientRect();return [a.x+1,a.y+5,e.right-2,e.y+5]})()`);
  await w.mouse("mousePressed", x1, y1);
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x2, y: y2, button: "left", buttons: 1 });
  await w.mouse("mouseReleased", x2, y2);
  await w.key("KeyC", "c", 67, 2);
  const marked = await w.until(`window.copied`);
  await check("the same text that marking gives", async () => [marked.includes("=== КРАЙ ==="), (await last(2, 200)).endsWith(marked)], [true, true]);
  await w.click(`[data-panel="2"] [data-do=show]`);
  await w.until(`!${w.at(2)}`);
  await check("also while the panel is hidden", async () => (await last(2, 200)).split("\r\n"), lines);
  await w.click(`[data-panel="2"] [data-do=show]`);
  await w.until(`!!${w.at(2, "textarea")}`);
  await check("of a place with no terminal: nothing", () => last(77, 10), "");
  await program.nothing("and the program got nothing of all this");

  console.log("Programs that do not");
  await choose("helper");
  await w.click("#add");
  await w.line(3, "<ready>");
  const before = (await last(3, 100)).split("\r\n");
  said = await put(3, "exit 3\n");
  check("the call says so", said, "notUnderstood");
  await w.picture("7-not-understood");
  const echo = async () => {
    await w.js(`${w.at(3, "textarea")}.focus()`);
    await w.type("echo x");
    await enter();
    await w.line(3, "<x>");
  };
  await after("nothing goes in", echo, async () => (await last(3, 100)).split("\r\n"), [...before, "echo x", "<x>"]);
  await check("also not later", () => w.stage(3), "alive");
  // PowerShell keeps its history in the folder of the trial.
  await w.idle(1);
  const prompt = (await last(1, 100)).trimEnd();
  said = await put(1, "'x'");
  check("PowerShell 5.1: the call says so", said, "notUnderstood");
  // Where the prompt ends near the edge of the row, PowerShell fills the rest of it with spaces.
  const letter = async () => {
    await w.js(`${w.at(1, "textarea")}.focus()`);
    await w.type("y");
    await until("the letter at the prompt", () => last(1, 1), (line) => line.trimEnd().endsWith("y"));
  };
  await after("and nothing goes in", letter, async () => (await last(1, 100)).trimEnd(), `${prompt} y`);
  await w.js(`${w.at(3, "textarea")}.focus()`);
  await w.type("exit 0");
  await enter();
  await w.until(`!!${w.at(3, "[data-stage=ended]")}`);
  said = await put(3, TEXT);
  check("a program that has ended", said, "notRunning");
  check("no error on the page", w.problems, []);
  await w.close();
} catch (e) {
  all.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
await check("nothing is left of the window", leftOver, []);
process.exit(all.finish(34));
