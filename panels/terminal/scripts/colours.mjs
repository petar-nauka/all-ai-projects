// The colours on the page against those in the files of `project-desk/theme`, for the scripts of
// the three trial windows. `w` is what they drive the window with, `check` what they count with.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { until } from "./wait.mjs";

const folder = join(import.meta.dirname, "../../../theme");
const NAMED = Object.fromEntries(
  ["modern", "2026"].map((look) => {
    const css = readFileSync(join(folder, `colours-${look}.css`), "utf8");
    const all = [...css.matchAll(/--([a-z-]+): light-dark\((#\w+), (#\w+)\)/g)].map(([, name, light, dark]) => [name, { light, dark }]);
    if (all.length !== 106) throw new Error(`colours-${look}.css has ${all.length} names`);
    return [look, Object.fromEntries(all)];
  }),
);

export const THEMES = ["modern", "2026"].flatMap((look) => ["light", "dark"].map((theme) => [look, theme]));
export const valueOf = (look, theme, name) => NAMED[look][name][theme];

/** The least contrast between a letter of a terminal and its ground, over all that is on the screen. */
export const least = (w, n) =>
  w.js(`(()=>{
    const rgb=(c)=>c.match(/[\\d.]+/g).map(Number), clear=(c)=>c==="transparent"||(rgb(c)[3]??1)===0;
    const light=(c)=>{const [r,g,b]=rgb(c).map(x=>x/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
    const page=getComputedStyle(${w.at(n, ".place")}).backgroundColor;
    return Math.min(...[...${w.at(n, ".xterm-rows")}.querySelectorAll("span")].filter(e=>e.innerText.trim()&&!e.classList.contains("xterm-dim")&&!e.classList.contains("xterm-cursor")).map(e=>{
      const s=getComputedStyle(e),a=light(s.color),b=light(clear(s.backgroundColor)?page:s.backgroundColor);
      return (Math.max(a,b)+.05)/(Math.min(a,b)+.05)}))})()`);

export function colours(w, check) {
  /** The page has drawn the change. A window whose script does not have `drawn` gets the pause it had. */
  const drawn = () => (w.drawn ? w.drawn() : w.js(`new Promise(r=>setTimeout(r,150))`)); // fixed: as those scripts have it
  const set = async (id, what) => {
    await w.js(`(()=>{const e=document.querySelector("#${id}");${what};e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
    await drawn();
  };
  const choose = async (look, theme) => {
    await set("look", `e.value="${look}"`);
    await set("theme", `e.value="${theme}"`);
  };
  /** A list of [selector, property, name]; every one gets the colour of its name, and that is
   * the one in the file. A selector may end with "::placeholder" or the like. */
  const have = async (what, look, theme, list) => {
    const wanted = list.map(([selector, property, name]) => [selector, property, name, valueOf(look, theme, name)]);
    let wrong;
    const read = async () => (wrong = await w.js(`(()=>{
      const probe=document.createElement("i");document.body.append(probe);
      const plain=(c)=>{probe.style.color=c;return getComputedStyle(probe).color};
      const wrong=[];
      for(const [selector,property,name,value] of ${JSON.stringify(wanted)}){
        const [,own,pseudo]=/^(.*?)(::[\\w-]+)?$/.exec(selector);
        const e=document.querySelector(own);
        const seen=e?getComputedStyle(e,pseudo)[property]:"not on the page";
        if(seen!==plain(value)) wrong.push([selector,property,name,plain(value),seen].join(" "));
      }
      probe.remove();return wrong})()`));
    await until(what, read, () => !wrong.length).catch((why) => (wrong ??= [why.message]));
    check(`${look}, ${theme}: ${what}, ${list.length} colours`, wrong, []);
  };
  /** The look was set before the page was drawn. */
  const early = async (what) => {
    await w.until(`performance.getEntriesByName("first-paint").length`);
    const before = await w.js(`performance.getEntriesByName("look")[0].startTime<performance.getEntriesByName("first-paint")[0].startTime`);
    check(`${what}: the look is chosen before the first paint`, before);
  };
  const chosen = () => w.js(`[document.querySelector("#look").value,document.querySelector("#theme").value,document.documentElement.dataset.theme??"none"]`);
  /** The mode of Windows, as the page is told of it. */
  const windows = async (value) => {
    await w.send("Emulation.setEmulatedMedia", { features: value ? [{ name: "prefers-color-scheme", value }] : [] });
    await drawn();
  };
  /** The Cyrillic letters in this place have their usual forms, as on a page that is not marked
   * as Bulgarian; and without the rule of `theme/letters.css` they would not have. The two
   * pictures of one place are compared, so nothing in it may move or blink. */
  const letters = async (what, selector) => {
    const drawn = async (lang, rule) => {
      const [x, y, width, height] = await w.js(`(async()=>{
        document.documentElement.lang="${lang}";document.documentElement.style.setProperty("--letters",${JSON.stringify(rule)});
        await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
        const e=document.querySelector(${JSON.stringify(selector)});
        if(!/[дптилжзйкцшщ]/.test(e.value??e.textContent)) throw new Error("no letter that has two forms");
        const b=e.getBoundingClientRect();return [b.x,b.y,b.width,b.height]})()`);
      return (await w.send("Page.captureScreenshot", { clip: { x, y, width, height, scale: 1 } })).data;
    };
    const now = await drawn("bg", "");
    const seen = [now === (await drawn("ru", "normal")), now === (await drawn("bg", "normal")), now === (await drawn("bg", ""))];
    check(`${what}: the letters have their usual forms, and by the rule`, seen, [true, false, true]);
  };
  return { set, choose, have, early, chosen, windows, letters };
}
