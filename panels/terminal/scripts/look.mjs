// The look of the terminal in the built trial window: `npm run trial:look`. In each of the four
// themes the panel and the terminal have the colours of `project-desk/theme`, and a change of
// the theme loses nothing. With a folder as an argument the pictures are kept there.
import { resolve } from "node:path";
import { colours, least, THEMES } from "./colours.mjs";
import { checks, steady } from "./wait.mjs";
import { leftOver, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const all = checks();
const { check } = all;

const COLOURS = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];
const ALL = [...COLOURS, ...COLOURS.map((c) => `bright-${c}`)];
let w;
/** The next start has one new panel, and not those of this one, which would wait for a press. */
const fresh = () => w.js(`localStorage.removeItem("desk-trial-panels")`);
const add = async (n, program) => {
  await w.js(`(()=>{const s=document.querySelector("#program");s.value="${program}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.line(n, "<ready>");
};
/** The pale text, in the colour of the letters and in the 16 colours, and the bright white, as
 * they are seen: a colour with see-through parts is mixed with its ground first. */
const hard = (n) =>
  w.js(`(()=>{
    const dot=new OffscreenCanvas(1,1).getContext("2d",{willReadFrequently:true});
    const rgb=c=>{dot.clearRect(0,0,1,1);dot.fillStyle=c;dot.fillRect(0,0,1,1);const [r,g,b,a]=dot.getImageData(0,0,1,1).data;return [r,g,b,a/255]};
    const page=rgb(getComputedStyle(${w.at(n, ".place")}).backgroundColor);
    const light=c=>{const [r,g,b]=c.map(x=>x/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
    const seen=e=>{const [r,g,b,part]=rgb(getComputedStyle(e).webkitTextFillColor),c=[r,g,b].map((x,i)=>x*part+page[i]*(1-part)),x=light(c),y=light(page);return Math.round((Math.max(x,y)+.05)/(Math.min(x,y)+.05)*10)/10};
    const all=[...${w.at(n, ".xterm-rows")}.querySelectorAll("span")].filter(e=>e.innerText.trim());
    const pale=all.filter(e=>e.classList.contains("xterm-dim"));
    return {text:seen(${w.at(n, ".xterm-rows")}), pale:seen(pale[0]), colours:pale.slice(1).map(seen), white:seen(all.find(e=>/ярко.бяло/.test(e.innerText)))}})()`);
const parts = (n, ground = "term-page") => [
  [`[data-place="${n}"] header`, "backgroundColor", "card"],
  [`[data-place="${n}"] header`, "color", "text"],
  [`[data-place="${n}"] [data-do=end]`, "color", "text"],
  [`[data-place="${n}"] .stage::before`, "backgroundColor", "good"],
  ...(ground ? [[`[data-place="${n}"] .place`, "backgroundColor", ground]] : []),
];

try {
  w = await open(pictures);
  let c = colours(w, check);
  await c.early("the first start");
  await check("it starts as Modern, and as Windows is", c.chosen, ["modern", "system", "none"]);
  await add(2, "helper");
  await add(3, "colours-helper");
  await w.click(`[data-panel="1"] [data-do=close]`);
  await w.js(`${w.at(2, "textarea")}.focus()`);
  await w.type("echo Щъркел");
  await w.key("Enter", "Enter", 13);
  await w.line(2, "<Щъркел>");
  await w.type("echo недовършено");
  await w.line(2, "echo недовършено");
  const screens = async () => [await w.rows(2), await w.rows(3), await w.stage(2), await w.stage(3)];
  for (const n of [2, 3]) await w.fits(n);
  const before = await steady("both screens", screens);
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });

  console.log("The letters");
  await c.letters("the terminal", `[data-place="2"] .xterm-rows`);

  console.log("The four themes");
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await c.have("the panel", look, theme, parts(3));
    await c.have("the terminal", look, theme, [
      [`[data-place="3"] .xterm-rows`, "color", "term-text"],
      ...ALL.map((name, i) => [`[data-place="3"] .xterm-bg-${i}`, "backgroundColor", `term-${name}`]),
      [`[data-place="2"] .xterm-cursor`, "backgroundColor", "term-cursor"],
      [`[data-place="2"] .xterm-cursor`, "color", "term-on-cursor"],
    ]);
    const enough = async () => {
      const contrast = await least(w, 3);
      return contrast >= 4.5 || contrast;
    };
    await check(`${look}, ${theme}: every letter has a contrast of 4.5 or more`, enough);
    let text, pale, sixteen, white;
    const read = async () => {
      ({ text, pale, colours: sixteen, white } = await hard(3));
      return [sixteen.length, Math.min(pale, ...sixteen) >= 4.5, pale < text];
    };
    await check(`${look}, ${theme}: the pale text is read, also in colours, and is paler than the rest`, read, [16, true, true]);
    console.log(`     contrast: the letters ${text}, the pale text ${pale}, pale in the 16 colours ${Math.min(...sixteen)} to ${Math.max(...sixteen)}, the bright white ${white}`);
    check(`${look}, ${theme}: the bright white is as strong as the letters, or stronger`, white >= text || [white, text]);
    await check(`${look}, ${theme}: both screens are as they were`, screens, before);
    await w.picture(`terminal-${look}-${theme}`);
  }
  console.log("A question over the terminal");
  await w.click(`[data-place="3"] [data-do=end]`);
  await w.until(`document.querySelector(".question")`);
  await c.have("the question", "2026", "dark", [[".question", "backgroundColor", "float"], [".question", "borderTopColor", "float-line"], [".question [data-do=yes]", "color", "bad"], [".question [data-do=yes]", "borderTopColor", "bad"]]);
  await w.click(`[data-place="3"] [data-do=no]`);

  console.log("A terminal that stays dark");
  await c.choose("modern", "light");
  await c.set("dark-terminal", "e.checked=true");
  await c.have("its head is dark with it", "modern", "dark", parts(3, null));
  await c.have("the window around it", "modern", "light", [["header", "backgroundColor", "bar"]]);
  await w.click(`[data-place="3"] [data-do=end]`);
  await w.until(`document.querySelector(".question")`);
  await c.have("and a question over it", "modern", "dark", [[".question", "backgroundColor", "float"], [".question", "color", "text"]]);
  await w.click(`[data-place="3"] [data-do=no]`);
  await c.have("the terminal", "modern", "dark", [[`[data-place="3"] .place`, "backgroundColor", "term-page"], [`[data-place="3"] .xterm-rows`, "color", "term-text"]]);
  await w.picture("terminal-stays-dark");
  await c.set("dark-terminal", "e.checked=false");
  await c.have("and light again", "modern", "light", parts(3));

  console.log("As Windows is");
  await c.choose("modern", "system");
  for (const mode of ["dark", "light"]) {
    await c.windows(mode);
    await c.have("Windows changes by itself", "modern", mode, [...parts(3), [`[data-place="3"] .xterm-rows`, "color", "term-text"]]);
  }
  await c.windows();

  console.log("A panel that is hidden while the theme changes");
  await w.click(`[data-panel="3"] [data-do=show]`);
  await c.choose("2026", "dark");
  await w.click(`[data-panel="3"] [data-do=show]`);
  await w.until(`!!document.querySelector('[data-place="3"] .xterm-rows')`);
  await c.have("it comes back in the new one", "2026", "dark", [...parts(3), [`[data-place="3"] .xterm-rows`, "color", "term-text"], [`[data-place="3"] .xterm-bg-2`, "backgroundColor", "term-green"]]);
  await check("with its screen", () => w.rows(3), before[1]);

  console.log("What was typed, and the cursor");
  await w.js(`${w.at(2, "textarea")}.focus()`);
  await w.key("Enter", "Enter", 13);
  await w.line(2, "<недовършено>");
  check("the half line was still there, and the program took it", true);
  await check("the cursor stands still", () => w.js(`getComputedStyle(${w.at(2, ".xterm-cursor")}).animationName`), "none");
  check("no error on the page", w.problems, []);

  console.log("The next start");
  const { place } = w;
  await fresh();
  await w.close(false, true);
  w = await open(pictures, place);
  c = colours(w, check);
  await c.early("the next start");
  await check("the choice is kept", c.chosen, ["2026", "dark", "dark"]);
  await w.until(`!!${w.at(1, ".xterm-rows")}`);
  await c.have("from the start", "2026", "dark", [[`[data-place="1"] .place`, "backgroundColor", "term-page"], ["header", "backgroundColor", "bar"]]);
  await w.js(`localStorage.setItem("desk-trial-look",JSON.stringify({look:"today",theme:"light"}))`);
  await fresh();
  await w.close(false, true);

  console.log("With no colours file");
  w = await open(pictures, place);
  await w.until(`document.querySelector('[data-place="1"] [data-do=end]')`);
  await check("no new name is there", () => w.js(`["button","float","term-page","editor"].map(n=>getComputedStyle(document.documentElement).getPropertyValue("--"+n))`), ["", "", "", ""]);
  const of = (selector, property) => w.js(`getComputedStyle(document.querySelector('[data-place="1"] ${selector}')).${property}`);
  await check("the terminal is black, as before", async () => [await of(".place", "backgroundColor"), await of(".xterm-rows", "color")], ["rgb(12, 12, 12)", "rgb(255, 255, 255)"]);
  await check("its head is dark with it, in the colours it had for a dark window", async () => [await of("header", "backgroundColor"), await of("[data-do=end]", "backgroundColor"), await of("[data-do=end]", "color")], ["rgb(32, 36, 42)", "rgba(0, 0, 0, 0)", "rgb(231, 234, 238)"]);
  await w.picture("terminal-no-colours");
  check("no error on the page", w.problems, []);
  await w.close();
} catch (e) {
  all.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
await check("nothing is left of the window", leftOver, []);
process.exit(all.finish(48));
