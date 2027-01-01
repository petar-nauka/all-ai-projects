// How the buttons of the terminal panel look, in the built trial window: `npm run trial:forms`.
// In every place of the panel each button is looked at in the three variants, in both looks, light
// and dark. With a folder as an argument the pictures are kept there. The clipboard is played by
// the page.
import { resolve } from "node:path";
import { forms } from "../../files/scripts/forms.mjs";
import { colours } from "./colours.mjs";
import { checks, until } from "./wait.mjs";
import { leftOver, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const all = checks();
const { check } = all;

let w;
let chosen;
const present = { js: (...a) => w.js(...a), send: (...a) => w.send(...a) };
const choose = (look, theme) => chosen.choose(look, theme);
const looked = forms(present, check, choose, "section", { hush: "close" });
const outer = forms(present, check, choose, "#app > header", {});

const size = (width, height) => w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
const start = async (place) => {
  w = await open(pictures, place);
  console.log(`     the folder of this run: ${w.place}`);
  chosen = colours(w, () => {});
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await size(1100, 700);
};
const add = async (n, program) => {
  await w.js(`(()=>{const s=document.querySelector("#program");s.value="${program}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.line(n, "<ready>");
};
const say = async (n, text) => {
  await w.js(`${w.at(n, "textarea")}.focus()`);
  await w.type(text);
  await w.key("Enter", "Enter", 13);
};
const press = (n, name) => w.click(`[data-place="${n}"] [data-do=${name}]`);
const begin = async (n) => {
  await press(n, "start");
  await w.started(n);
  await w.line(n, "<ready>");
};
const appears = (n, inside) => w.until(`!!${w.at(n, inside)}`);
/** Each button of this place: its name, its kind, its tone, its words. */
const kinds = (n, inside) => w.js(`[...${w.at(n, inside)}.querySelectorAll("button")].map(b=>[b.dataset.do,b.dataset.control,b.dataset.tone??"",b.innerText.trim()].join(" ").replace(/ +/g," ").trim())`);
/** The page is given what a clipboard would give. */
const paste = (n, fill) =>
  w.js(`(()=>{const d=new DataTransfer();${fill};${w.at(n, "textarea")}.dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}))})()`);
const LINES = `d.setData("text/plain","echo едно\\r\\necho две\\r\\n")`;
const PICTURE = `d.items.add(new File([Uint8Array.from([137,80,78,71,13,10,26,10])],"image.png",{type:"image/png"}))`;
const cross = (n) => w.js(`(()=>{const b=${w.at(n, "[data-do=hush]")},r=b.getBoundingClientRect(),s=b.querySelector("[data-sign]");return [b.dataset.control,s?.dataset.sign??b.innerText.trim(),b.ariaLabel,b.title,r.width,r.height]})()`);

try {
  await start();
  console.log("A program that works");
  await check("the switch has the three variants and starts at the second", () => w.js(`[[...document.querySelector("#forms").options].map(o=>o.text),document.querySelector("#forms").value,document.documentElement.dataset.forms??"none"]`), [["1: с тънка линия", "2: само думи", "3: като във VS Code"], "plain", "none"]);
  await add(2, "helper");
  await w.click(`[data-panel="1"] [data-do=close]`);
  await check("two quiet buttons", () => kinds(2, "header"), ["interrupt quiet Стоп", "end quiet Спри процеса"]);
  await looked.place("the line above it", `[data-place="2"] header`);
  await outer.place("the head of the trial window");
  await size(230, 700);
  await check("in a narrow panel the buttons go under the words, and not out of the panel", () => w.js(`(()=>{const h=${w.at(2, "header")},b=h.getBoundingClientRect();return [b.height>40,[...h.querySelectorAll("button")].every(e=>{const r=e.getBoundingClientRect();return r.left>=b.left&&r.right<=b.right})]})()`), [true, true]);
  await looked.place("the line above it in a narrow panel", `[data-place="2"] header`);
  await size(1100, 700);
  await w.fits(2);

  console.log("The two questions");
  await paste(2, LINES);
  await appears(2, ".question");
  await check("before a paste: one main", () => kinds(2, ".question"), ["yes main Постави", "no quiet Откажи"]);
  await looked.place("the question before a paste", ".question");
  await w.picture("question-paste");
  await press(2, "no");
  await say(2, "child");
  await w.line(2, /^<child \d+>$/);
  await press(2, "end");
  await appears(2, ".question");
  await check("before a stop: one main, with danger", () => kinds(2, ".question"), ["yes main danger Спри всичко", "no quiet Откажи"]);
  await looked.place("the question before a stop", ".question");
  await w.picture("question-stop");
  await press(2, "yes");

  console.log("A program that has ended");
  await appears(2, "[data-stage=ended] [data-do=start]");
  await check("one main button", () => kinds(2, "header"), ["start main Пусни отново"]);
  await looked.place("the line above it", `[data-place="2"] header`);
  await begin(2);
  await say(2, "detached");
  await w.line(2, /^<child \d+>$/);
  await say(2, "exit 0");
  await appears(2, "[data-stage=ended] .soft");
  await check("with a program that it left behind", () => kinds(2, "header"), ["end quiet Спри процеса", "start main Пусни отново"]);
  await looked.place("the line above it, with a program left behind", `[data-place="2"] header`);
  await begin(2);

  console.log("A message with its cross");
  await paste(2, PICTURE);
  await appears(2, ".notice.refused");
  await check("the cross is a sign, 24 by 24, with its name and its hint", () => cross(2), ["sign", "close", "Скрий съобщението", "Скрий", 24, 24]);
  await looked.place("a refusal", ".notice");
  await press(2, "hush");
  await w.js("signs(false)");
  await paste(2, PICTURE);
  await appears(2, ".notice.refused");
  await check("a window that gives no sign: the cross stays as it was", () => cross(2), ["sign", "×", "Скрий съобщението", "Скрий", 24, 24]);
  await looked.place("a refusal without the sign", ".notice");
  await w.js("signs(true)");
  await w.until(w.at(2, "[data-do=hush] [data-sign]"));
  await press(2, "hush");
  await check("a press takes the message away, and the terminal has the keys", () => w.js(`[!${w.at(2, ".notice")},document.activeElement===${w.at(2, "textarea")}]`), [true, true]);
  await add(3, "paste-helper");
  // This message goes by itself after 8 seconds; to look at its button 12 times can take longer.
  await w.js(`(()=>{const real=window.setTimeout;window.setTimeout=(f,ms,...a)=>ms===8000?(window.held=true,0):real(f,ms,...a)})()`); // fixed: nothing waits here
  await paste(3, PICTURE);
  await appears(3, ".notice:not(.refused)");
  await looked.place("a picture that was taken", ".notice");
  await w.picture("message");
  await check("the message was held for this look", () => w.js(`[window.held,!!${w.at(3, ".notice")}]`), [true, true]);

  console.log("The question before an address is opened");
  await add(4, "links-helper");
  const words = `[...${w.at(4, ".xterm-rows")}.children].flatMap(r=>[...r.querySelectorAll("span")]).find(s=>s.innerText.includes("https://"))`;
  const mouse = async (type, more = {}) => {
    const [x, y] = await w.js(`(()=>{const s=${words},m=document.createRange(),n=s.innerText.indexOf("https://")+9;m.setStart(s.firstChild,n);m.setEnd(s.firstChild,n+1);const b=m.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
    await w.send("Input.dispatchMouseEvent", { type, x, y, modifiers: 2, ...more });
  };
  // The real mouse can be over the window and tell, without Ctrl, that it is elsewhere: so once more.
  await until("the mark on the address", async () => {
    await mouse("mouseMoved");
    return w.js(`!!${w.at(4, ".mark")}`);
  });
  await mouse("mousePressed", { button: "left", buttons: 1, clickCount: 1 });
  await mouse("mouseReleased", { button: "left", clickCount: 1 });
  await check("before an address is opened: three quiet", () => kinds(4, ".question"), ["no quiet Не я отваряй", "yes quiet Отвори в браузъра", "copy quiet Копирай адреса"]);
  await looked.place("the question before an address is opened", ".question");
  await w.picture("question-address");
  await press(4, "no");
  await w.click(`[data-panel="4"] [data-do=close]`);

  console.log("Without the head of the panel");
  await w.click(`[data-panel="2"] [data-do=head]`);
  await appears(2, "[data-own=end]");
  await outer.place("the line of the trial window", ".own");
  await w.click(`[data-place="2"] [data-own=end]`);
  await appears(2, ".question");
  await looked.place("the question before a stop", ".question");
  await press(2, "no");
  await w.click(`[data-panel="2"] [data-do=head]`);
  check("the page had no error", w.problems, []);

  console.log("The text from before the closing");
  const { place } = w;
  await w.close(false, true);
  await start(place);
  await appears(2, ".earlier");
  await check("one main button: it waits for a press", () => kinds(2, "header"), ["start main Пусни"]);
  await check("the line about the text has no button", () => kinds(2, ".earlier"), []);
  await looked.place("the line above it", `[data-place="2"] header`);
  await w.picture("earlier");
  check("the page had no error", w.problems, []);
} catch (e) {
  all.failed++;
  console.log(`FAIL ${e.stack}`);
}
await w?.close().catch((e) => check("the window closes", `${e}`));
await check("nothing is left of the windows", leftOver, []);
console.log(`the panel: ${looked.told()}`);
console.log(`the trial window: ${outer.told()}`);
process.exit(all.finish(31));
