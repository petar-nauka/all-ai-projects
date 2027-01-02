// The contrast of every text that is on the page now, against the ground that is seen behind
// it, in the four combinations of look and theme. The terminal and the editor are left out: the
// panels measure them. Used by trial-look.mjs, and by every trial when TRIAL_CONTRAST names a
// folder: then each of its pictures is measured too.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const theme = join(import.meta.dirname, "../../theme");
const FILES = Object.fromEntries(["modern", "2026"].map((c) => [c, readFileSync(join(theme, `colours-${c}.css`), "utf8")]));
export const FOUR = ["modern", "2026"].flatMap((colours) => ["light", "dark"].map((mode) => [colours, mode]));
export const LEAST = 4.5;

/** The seven looks of 2027: each stands behind „Облик“ with a file of colours and one of forms. */
export const SEVEN = ["islands", "thin-line", "warm-paper", "project", "glass", "console", "colour-islands"];

/** What is drawn by a panel and not by the window. */
export const PANELS = ".xterm, .place, .question, .talk section, section.overview, .tasks, .editor > *, .tree > *, .mark, .numbers, .changes, section.projects, section.sessions";

const MEASURE = `(()=>{
  const dot=new OffscreenCanvas(1,1).getContext("2d",{willReadFrequently:true});
  const rgba=(c)=>{dot.clearRect(0,0,1,1);dot.fillStyle=c;dot.fillRect(0,0,1,1);const [r,g,b,a]=dot.getImageData(0,0,1,1).data;return [r,g,b,a/255]};
  const over=([r,g,b,a],[x,y,z])=>[r*a+x*(1-a),g*a+y*(1-a),b*a+z*(1-a)];
  const light=(c)=>{const [r,g,b]=c.map(x=>x/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
  const seen=new Map();
  const add=(e,pseudo,words)=>{
    let part=1; const layers=[];
    for(let n=e;n;n=n.parentElement){const s=getComputedStyle(n);part*=Number(s.opacity);const c=rgba(s.backgroundColor);layers.push(c);if(c[3]===1)break}
    const ground=layers.reverse().reduce((under,c)=>over(c,under),[255,255,255]);
    const s=getComputedStyle(e,pseudo), own=rgba(s.color); own[3]*=part;
    const [a,b]=[light(over(own,ground)),light(ground)].sort((x,y)=>y-x);
    const pale=!!e.closest(":disabled,[aria-disabled=true],label:has(:disabled),fieldset:disabled");
    const panel=!!e.closest(${JSON.stringify(PANELS)});
    const name=(n)=>n.localName+[...n.classList].filter(c=>!c.startsWith("s-")&&!c.startsWith("svelte-")).map(c=>"."+c).join("")+["do","what","new"].filter(k=>n.dataset?.[k]).map(k=>"["+k+"="+n.dataset[k]+"]").join("");
    const where=[e.parentElement?.closest("nav,.sessions-row,dialog,.box,.step,.line,header,footer,section,form,li,[popover]"),e].filter(Boolean).map(name).join(" ")+(pseudo??"");
    const one={where,words:words.trim().slice(0,30),ratio:Math.floor((a+.05)/(b+.05)*100)/100,pale,panel};
    const was=seen.get(where+pale); if(!was||was.ratio>one.ratio) seen.set(where+pale,one);
  };
  const visible=(e)=>e.checkVisibility({visibilityProperty:true,opacityProperty:true})&&e.getClientRects().length;
  for(const e of document.querySelectorAll("body *")){
    if(e.closest(".xterm,.cm-editor,svg,datalist,option,iframe")) continue;
    const words=[...e.childNodes].filter(n=>n.nodeType===3).map(n=>n.data).join(" ").trim();
    if(words&&visible(e)) add(e,null,words);
    if(e.matches("input:not([type=radio],[type=checkbox]),textarea")&&visible(e)) e.value?add(e,null,e.value):e.placeholder&&add(e,"::placeholder",e.placeholder);
    if(e.matches("select")&&visible(e)) add(e,null,e.selectedOptions[0]?.text??"");
  }
  return [...seen.values()]})()`;

/** All texts by name of their place, each with its contrast in the four. */
const found = new Map();

/** Puts each of the four on the page, without the program knowing, looks, and puts back what was
 * there. */
export async function inFour({ js }, look) {
  await js(`(()=>{const s=document.querySelector("style[data-colours]");window.__was=[s.textContent,document.documentElement.dataset.theme]})()`);
  for (const [colours, mode] of FOUR) {
    await js(`(async()=>{document.querySelector("style[data-colours]").textContent=${JSON.stringify(FILES[colours])};document.documentElement.dataset.theme="${mode}";await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))})()`);
    await look(colours, mode);
  }
  await js(`(()=>{const [css,mode]=window.__was;document.querySelector("style[data-colours]").textContent=css;if(mode)document.documentElement.dataset.theme=mode;else delete document.documentElement.dataset.theme})()`);
}

/** Answers with what is too weak: of the window, and of the panels. */
export async function measureFour({ js }) {
  const weak = [];
  await inFour({ js }, async (colours, mode) => {
    for (const one of await js(MEASURE)) {
      const key = `${one.where}${one.pale ? " (cannot be pressed)" : ""}`;
      const all = found.get(key) ?? { words: one.words, panel: one.panel, pale: one.pale };
      const name = `${colours} ${mode}`;
      all[name] = Math.min(all[name] ?? 99, one.ratio);
      found.set(key, all);
      if (one.ratio < LEAST && !one.pale) weak.push({ ...one, name });
    }
  });
  const told = (all) => all.map((o) => `${o.name}: ${o.where} „${o.words}“ ${o.ratio}`);
  return { window: told(weak.filter((o) => !o.panel)), panels: told(weak.filter((o) => o.panel)) };
}

/** The same for the one look that is on the page now, whichever it is. */
export async function measureHere({ js }, name) {
  const all = (await js(MEASURE)).filter((one) => !one.pale);
  const told = (some) => some.filter((o) => o.ratio < LEAST).map((o) => `${name}: ${o.where} „${o.words}“ ${o.ratio}`);
  return { texts: all.length, least: Math.min(...all.map((o) => o.ratio)), window: told(all.filter((o) => !o.panel)), panels: told(all.filter((o) => o.panel)) };
}

/** What was measured until now, for the table of the report. */
export function keepMeasured(folder, name) {
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, `${name}.json`), JSON.stringify(Object.fromEntries(found), null, 1));
}
