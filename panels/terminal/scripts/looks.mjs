// The terminal in the seven looks of 2027, in the built trial window: `npm run trial:looks`. In each
// look and theme the letters, the rows and the space are those of its file, the program is told the
// new size, the frames are whole, and what is written can be read. With a folder as an argument the
// pictures are kept there; after it a look can be named, for that one alone.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { contrast, givenBy, SEVEN_THEMES, wear } from "../../files/scripts/looks.mjs";
import { colours, least, THEMES } from "./colours.mjs";
import { checks, steady } from "./wait.mjs";
import { leftOver, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const only = process.argv[3];
const looks = SEVEN_THEMES.filter(([look]) => !only || look === only);
const all = checks();
const { check } = all;
let w;

/** What the window says around a terminal with the forms of the look: the line above a session, and
 * the place in which the session is. */
const AROUND = `main{padding:8px;gap:max(8px,var(--f-between))}
  main>div{border-radius:var(--f-half-corner);corner-shape:var(--f-curve);overflow:hidden;background:var(--f-half-ground)}
  .own.own{min-height:var(--f-head);padding:var(--f-head-pad);border-bottom:var(--f-head-line);font:var(--f-head-letters);background:var(--card);color:var(--text)}`;

/** A made-up session as Claude Code draws one: the words are those of the drawings of the looks. */
const [dim, blue, green, cyan, red, yellow, magenta, bold, end] = [90, 34, 32, 36, 31, 33, 35, 1, 0].map((n) => `\x1b[${n}m`);
const inside = (text, more = "") => `│ ${more}${text}${more && end}${" ".repeat(41 - text.length)}│`;
const done = `\x1b[42;97m МИНА ${end}`;
const DAY = [
  `╭${"─".repeat(42)}╮`,
  inside("Сесия „кошница“, акаунт: личен", bold),
  inside("работната папка: Магазин", dim),
  `╰${"─".repeat(42)}╯`,
  "",
  `${bold}> добави доставка до адрес в кошницата${end}`,
  "",
  `${blue}●${end} Промених ${cyan}src/cart/delivery.ts${end}`,
  `${dim}  └${end} ${green}+31${end} ${red}−4${end}`,
  "",
  `${green}●${end} Готово. Доставката се добавя след`,
  "  отстъпката, а не преди нея.",
  "",
  `${blue}●${end} npm test -- cart`,
  `  ${done} tests/cart.test.ts`,
  `  ${done} tests/discount.test.ts`,
  "",
  `  ${green}✓ 42 теста минаха${end}`,
  `  ${yellow}⚠ 1 пропуснат${end} ${dim}delivery.test.ts:87${end}`,
  "",
  `${magenta}✳ Чета src/cart/rules.json…${end} ${dim}38 сек${end}`,
  "",
].join("\r\n");

const add = async (n, program) => {
  await w.js(`(()=>{const s=document.querySelector("#program");s.value="${program}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.until(`!!${w.at(n, ".xterm-rows")}`);
};
/** What a look gives in its file, as a number of points; the space as [top, right, bottom, left]. */
const given = (look) => {
  const css = givenBy("terminal", look);
  const of = (name) => new RegExp(`--f-terminal-${name}:\\s*([^;]+);`).exec(css)?.[1];
  const sides = (text = "0") => ((a, b = a, c = a, d = b) => [a, b, c, d])(...text.split(" ").map(parseFloat));
  return { letters: parseFloat(of("letters")), row: parseFloat(of("row")), pad: sides(of("pad")), set: sides(of("set")), bar: parseFloat(of("bar-space")) };
};
/** The same as it is drawn: the letters, a row, and how far the rows are from the edges of the place. */
const drawn = (n) =>
  w.js(`(()=>{const at=s=>${w.at(n, "")}.querySelector(s),box=s=>at(s).getBoundingClientRect(),round=x=>Math.round(x*100)/100;
    const rows=at(".xterm-rows"),screen=box(".xterm-screen"),place=box(".place"),room=at(".panel-place").getBoundingClientRect();
    return {letters:parseFloat(getComputedStyle(rows).fontSize),row:round(screen.height/rows.children.length),
      left:round(screen.x-place.x),top:round(screen.y-place.y),set:[place.y-room.y,room.right-place.right,room.bottom-place.bottom,place.x-room.x].map(round),
      line:getComputedStyle(at(".place")).boxShadow,corner:getComputedStyle(at(".place")).borderTopLeftRadius}})()`);
/** The bar for scrolling: how wide it is drawn, and how wide it can be taken with the mouse. */
const bar = (n) =>
  w.js(`(()=>{const e=${w.at(n, ".scrollbar.vertical > .slider")},s=getComputedStyle(e),wide=e.getBoundingClientRect().width;
    return {drawn:s.backgroundClip==="content-box"?wide-parseFloat(s.paddingLeft)-parseFloat(s.paddingRight):wide,taken:wide}})()`);
/** From the upper end of the frame to its lower one, every row of points has something of its left
 * line: the picture of the page is asked, for the letters alone do not say what is drawn. */
const whole = async (n) => {
  const clip = await w.js(`(()=>{const rows=[...${w.at(n, ".xterm-rows")}.children],first=rows.findLastIndex(r=>r.innerText.startsWith("╭")),last=rows.findLastIndex(r=>r.innerText.startsWith("╰"));
    if(first<0||last-first!==3)return null;const a=rows[first].getBoundingClientRect(),b=rows[last].getBoundingClientRect(),wide=a.height*.45;
    return {x:a.x,y:a.y+a.height*.6,width:wide,height:b.y+b.height*.4-a.y-a.height*.6,scale:1}})()`);
  if (!clip) return "no frame on the screen";
  const { data } = await w.send("Page.captureScreenshot", { clip });
  return w.js(`(async()=>{const bytes=Uint8Array.from(atob("${data}"),c=>c.charCodeAt(0)),bits=await createImageBitmap(new Blob([bytes],{type:"image/png"})),pen=new OffscreenCanvas(bits.width,bits.height).getContext("2d");pen.drawImage(bits,0,0);
    const {data}=pen.getImageData(0,0,bits.width,bits.height),strong=[];
    for(let y=0;y<bits.height;y++){let most=0;for(let x=0;x<bits.width;x++){const at=4*(y*bits.width+x);most=Math.max(most,...[0,1,2].map(i=>Math.abs(data[at+i]-data[i])))}strong.push(most)}
    const top=Math.max(...strong),gaps=strong.filter(s=>s<top/2).length;return top>40&&!gaps||{gaps,of:strong.length,top}})()`);
};
let question = 0;
/** Columns and rows, as PowerShell knows them now. */
const told = async (n) => {
  await w.js(`${w.at(n, "textarea")}.focus()`);
  await w.type(`"wide=$($Host.UI.RawUI.WindowSize.Width) rows=$($Host.UI.RawUI.WindowSize.Height) $(${++question})"`);
  await w.key("Enter", "Enter", 13);
  return (await w.line(n, new RegExp(`^wide=\\d+ rows=\\d+ ${question}$`))).match(/\d+/g).slice(0, 2).map(Number);
};
/** Columns and rows, as they are drawn. */
const shown = (n) =>
  w.js(`(()=>{const rows=${w.at(n, ".xterm-rows")},screen=${w.at(n, ".xterm-screen")}.getBoundingClientRect(),pen=new OffscreenCanvas(1,1).getContext("2d");pen.font=getComputedStyle(rows).fontSize+' "Cascadia Mono", Consolas, monospace';
    return [Math.round(screen.width/pen.measureText("W").width),rows.children.length]})()`);
/** The day again, on a clean screen. */
const day = async (n) => {
  await w.js(`${w.at(n, "textarea")}.focus()`);
  await w.type("cls; [Console]::OutputEncoding=[Text.Encoding]::UTF8; gc -raw -enc utf8 day.txt");
  await w.key("Enter", "Enter", 13);
  await w.line(n, /^✳ Чета/);
  await w.idle(n);
};
/** With Ctrl over this text of a terminal: the letters that stand under the line of the mark, as they are drawn. */
const under = async (n, text) => {
  const at = await w.js(`(()=>{for(const row of ${w.at(n, ".xterm-rows")}.children)for(const span of row.querySelectorAll("span")){const i=span.textContent.indexOf(${JSON.stringify(text)});if(i<0)continue;
    const m=document.createRange();m.setStart(span.firstChild,i+1);m.setEnd(span.firstChild,i+2);const b=m.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]}})()`);
  if (!at) return "not on the screen";
  // The real mouse can lie over the window: only the one of this script is heard.
  await w.js(`window.mine=${JSON.stringify(at)}`);
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: at[0], y: at[1] - 1, modifiers: 2 });
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: at[0], y: at[1], modifiers: 2 });
  await w.calm();
  return w.js(`(()=>{const marks=[...${w.at(n, "")}.querySelectorAll(".mark")];if(!marks.length)return "no mark";
    return marks.map(k=>{const b=k.getBoundingClientRect(),row=[...${w.at(n, ".xterm-rows")}.children].find(r=>{const c=r.getBoundingClientRect();return Math.abs(c.y-b.y)<1&&Math.abs(c.height-b.height)<1});if(!row)return "between two rows";
      let t="";for(const s of row.querySelectorAll("span"))for(let i=0;i<s.textContent.length;i++){const m=document.createRange();m.setStart(s.firstChild,i);m.setEnd(s.firstChild,i+1);const c=m.getBoundingClientRect(),x=c.x+c.width/2;if(x>b.left&&x<b.right)t+=s.textContent[i]}return t}).join("")})()`);
};
const ADDRESS = "https://пример.example/път";
/** What stands over the rows, one after the other: every word of it is measured. */
const readable = (what, selector) => check(`${what}: contrast of 4.5 or more`, async () => { const [low, which] = await words(selector); return low >= 4.5 && low < 99 || [low, which]; });
const words = async (selector) => (await w.js(contrast(selector)))[0];

try {
  const place = mkdtempSync(join(tmpdir(), "desk-terminal-trial-"));
  mkdirSync(join(place, "work"), { recursive: true });
  writeFileSync(join(place, "work", "day.txt"), DAY);
  w = await open(pictures, place);
  const c = colours(w, check);
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  const size = (ratio = 1, width = 1900) => w.send("Emulation.setDeviceMetricsOverride", { width, height: 860, deviceScaleFactor: ratio, mobile: false });
  await size();
  await w.js(`navigator.clipboard.writeText=async()=>{}`);
  await w.js(`for(const t of ["mousemove","mouseover","mouseout","mouseenter","mouseleave"])window.addEventListener(t,e=>{if(window.mine&&(Math.abs(e.clientX-window.mine[0])>2||Math.abs(e.clientY-window.mine[1])>2))e.stopImmediatePropagation()},true)`);
  await add(2, "colours-helper");
  await add(3, "links-helper");
  await add(4, "helper");
  for (const n of [2, 3, 4]) await w.line(n, "<ready>");
  await w.js(`${w.at(4, "textarea")}.focus()`);
  await w.type("echo Щъркел");
  await w.key("Enter", "Enter", 13);
  await w.line(4, "<Щъркел>");
  for (const n of [1, 2, 3, 4]) await w.click(`[data-panel="${n}"] [data-do=head]`);
  // Another program at the same place: the text from before stays, with a line about it.
  await w.js(`(()=>{const s=document.querySelector('[data-panel="4"] [data-do=program]');s.value="paste-helper";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.until(`!!${w.at(4, ".earlier")}`);
  await w.idle(1);
  await day(1);
  for (const n of [1, 2, 3, 4]) await w.fits(n);
  const plain = async () => [await drawn(1), await drawn(2), await shown(1), await bar(3), await w.rows(2)];
  await c.choose("modern", "light");
  const before = await steady("both terminals", plain);

  for (const [look, theme] of looks) {
    console.log(`${look}, ${theme}`);
    await wear(w, look, theme, { panels: ["terminal"], around: AROUND });
    const want = given(look);
    for (const n of [1, 2, 3, 4]) await w.fits(n);
    await check("the letters and the rows are those of the look", async () => { const d = await drawn(1); return [d.letters, d.row]; }, [want.letters, want.row]);
    await check("the space around the rows", async () => { const d = await drawn(1); return [d.top, d.left, d.set]; }, [want.pad[0], want.pad[3], want.set]);
    await check("the screen has its ground", () => w.js(`(()=>{const p=document.createElement("i");p.style.color="var(--term-page)";document.body.append(p);const is=getComputedStyle(p).color;p.remove();return getComputedStyle(${w.at(1, ".place")}).backgroundColor===is})()`), true);
    await check("the bar for scrolling is thin, and is taken as easily as before", () => bar(3), { drawn: 14 - 2 * want.bar, taken: 14 });
    if (theme === "light") {
      const now = await told(1);
      await check("the program knows how many columns and rows there are", () => shown(1), now);
      console.log(`     ${now.join(" by ")}; without a look ${before[2].join(" by ")}`);
      await day(1);
    }
    await check("the frame that a program draws is whole", () => whole(1), true);
    await check("every letter in the 16 colours has a contrast of 4.5 or more", async () => { const is = await least(w, 2); return is >= 4.5 || is; });
    if (pictures) await w.picture(`terminal-${look}-${theme}`);

    await w.click(`[data-place="2"] [data-own=end]`);
    await w.until(`!!${w.at(2, ".question")}`);
    await readable("the words of a question", `[data-place="2"] .question`);
    await check("the question has the corners of what floats in this look", () => w.js(`(()=>{const p=document.createElement("i");p.style.borderRadius="var(--f-float-corner)";document.body.append(p);const is=getComputedStyle(p).borderTopLeftRadius;p.remove();return getComputedStyle(${w.at(2, ".question")}).borderTopLeftRadius===is})()`), true);
    await readable("the line about the text from before", `[data-place="4"] .earlier`);

    await check("with Ctrl the line lies under the address, to the letter", () => under(3, ADDRESS), ADDRESS);
    await readable("the words beside it", `[data-place="3"] .hint`);
    if (pictures) await w.picture(`over-${look}-${theme}`);
    await w.click(`[data-place="2"] [data-do=no]`);
    await w.until(`!${w.at(2, ".question")}`);
    await under(3, ADDRESS);
    const [x, y] = await w.js("window.mine");
    for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: type === "mousePressed" ? 1 : 0, clickCount: 1, modifiers: 2 });
    await w.until(`!!${w.at(3, ".question")}`);
    await readable("the question about the address", `[data-place="3"] .question`);
    if (pictures) await w.picture(`address-${look}-${theme}`);
    await w.js("window.mine=null");
    await w.click(`[data-place="3"] [data-do=copy]`);
    await w.until(`!!${w.at(3, ".notice")}`);
    await readable("a message", `[data-place="3"] .notice`);
    if (pictures) await w.picture(`message-${look}-${theme}`);
    await w.click(`[data-place="3"] [data-do=hush]`);
    await w.until(`!${w.at(3, ".notice")}`);
  }

  console.log("Another size of Windows");
  const last = looks.at(-1)[0];
  const row = given(last).row;
  for (const ratio of [1.25, 1.5, 2]) {
    await size(ratio);
    await w.fits(1);
    await check(`at ${ratio * 100} % a row is as high as the look says, to a point of the screen`, async () => { const is = (await drawn(1)).row; return Math.abs(is - row) <= 1 / ratio || is; });
    await check(`at ${ratio * 100} % the frame is whole`, () => whole(1), true);
  }
  await size();
  await w.fits(1);
  await check("and as before", async () => (await drawn(1)).row, row);

  console.log("The thin bar, taken at its empty edge");
  const top = () => w.rows(3).then((rows) => rows[0]);
  const low = await top();
  const slider = await w.js(`(()=>{const b=${w.at(3, ".scrollbar.vertical > .slider")}.getBoundingClientRect();return [b.x+1,b.y+b.height/2]})()`);
  const pull = async (from, to) => {
    await w.js("window.mine=null");
    await w.mouse("mousePressed", slider[0], from);
    await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: slider[0], y: to, button: "left", buttons: 1 });
    await w.mouse("mouseReleased", slider[0], to);
  };
  await pull(slider[1], slider[1] - 200);
  await check("pulled up, it shows what is above", async () => (await top()) !== low);
  await pull(slider[1] - 60, slider[1] + 300);
  await check("and pulled down, the end again", top, low);

  console.log("Hidden while the look changes");
  await w.js("window.mine=null");
  await w.click(`[data-panel="2"] [data-do=show]`);
  await wear(w, null, "light", { panels: [] });
  await w.click(`[data-panel="2"] [data-do=show]`);
  await w.until(`!!${w.at(2, ".xterm-rows")}`);
  for (const n of [1, 2, 3, 4]) await w.fits(n);
  await check("Modern has its own letters, rows and space again, and nothing on the screen is lost", plain, before);
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await check(`${look}, ${theme}: as without the seven`, async () => (await plain()).slice(0, 4), before.slice(0, 4));
  }
  check("no error on the page", w.problems, []);
  await w.close();
} catch (e) {
  all.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
await check("nothing is left of the window", leftOver, []);
process.exit(all.finish(looks.length * 13 + looks.length / 2 + 16));
