// The seven looks of 2027 in an open trial window. Their files are read from the disk at each call,
// so a look that was changed is tried without a new build. For this panel, the projects and the
// overview; `w` is what a script drives its window with.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const looks = join(import.meta.dirname, "../../../theme/looks");
export const SEVEN = ["islands", "thin-line", "warm-paper", "project", "glass", "console", "colour-islands"];
/** The two whose colours are those of the projects. */
export const COLOURED = ["project", "colour-islands"];
export const SEVEN_THEMES = SEVEN.flatMap((look) => ["light", "dark"].map((theme) => [look, theme]));

/** The names that this look gives this panel, by the block in which they stand. */
export function givenBy(panel, look) {
  const file = join(looks, "panels", panel, `${look}.css`);
  return existsSync(file) ? readFileSync(file, "utf8") : "";
}

/** A whole look in the order of the window: colours, forms, panels. What the window itself says with
 * the forms comes from `around`, for the trial window has another page around the panel. */
const sheet = (look, panels, around) =>
  [readFileSync(join(looks, "forms.css"), "utf8"), readFileSync(join(looks, `colours-${look}.css`), "utf8"), readFileSync(join(looks, `forms-${look}.css`), "utf8"), ...panels.map((panel) => givenBy(panel, look)), "body{font:var(--f-letters);background:var(--f-ground)}", around].join("\n");

/** Puts this look on; `null` takes it off, and the look of the switch is there again. `front` is the
 * colour of the project in front, from 1 to 10. */
export async function wear(w, look, theme, { panels, around = "", front = 1 }) {
  await w.js(`(()=>{
    let own=document.querySelector("style[data-seven]");
    if(!own) document.head.append(own=Object.assign(document.createElement("style"),{textContent:""})),own.dataset.seven="";
    own.textContent=${JSON.stringify(look === null ? "" : sheet(look, panels, around))};
    const of=document.documentElement;
    ${look !== null && front ? `of.dataset.projectColour="${front}"` : "delete of.dataset.projectColour"};
    const e=document.querySelector("#theme");e.value=${JSON.stringify(theme)};e.dispatchEvent(new Event("change",{bubbles:true}));
    return new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))})()`);
}

/** The least contrast of what is written, and of what is only a sign, among the seen things inside
 * `inside`: [[number, which] for words, the same for signs, how many were seen]. A see-through
 * colour is laid on what is under it, and `opacity` counts. Runs in the page. */
export const contrast = (inside, signs = "[data-sign]") => `(()=>{
  const pen=Object.assign(document.createElement("canvas"),{width:1,height:1}).getContext("2d",{willReadFrequently:true});
  const rgba=(c)=>{pen.clearRect(0,0,1,1);pen.fillStyle=c;pen.fillRect(0,0,1,1);const [r,g,b,a]=pen.getImageData(0,0,1,1).data;return [r,g,b,a/255]};
  const over=([r,g,b,a],[x,y,z])=>[r*a+x*(1-a),g*a+y*(1-a),b*a+z*(1-a),1];
  const ground=(e)=>{if(!e)return [255,255,255,1];const own=rgba(getComputedStyle(e).backgroundColor);return own[3]===1?own:over(own,ground(e.parentElement))};
  const light=(c)=>{const [r,g,b]=c.map(x=>x/255<=.04045?x/255/12.92:((x/255+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
  const ratio=(a,b)=>{const [x,y]=[light(a),light(b)];return (Math.max(x,y)+.05)/(Math.min(x,y)+.05)};
  const words=[99,""],marks=[99,""];let seen=0;
  for(const root of document.querySelectorAll(${JSON.stringify(inside)})) for(const e of [root,...root.querySelectorAll("*")]){
    if(!e.checkVisibility({opacityProperty:true,visibilityProperty:true})||e.disabled||e.closest("svg")) continue;
    const drawn=["::before","::after"].filter(p=>{const s=getComputedStyle(e,p);return s.display!=="none"&&/"[^"]*[^\\s"][^"]*"/.test(s.content.split(" / ")[0])});
    const own=[...e.childNodes].some(n=>n.nodeType===3&&n.data.trim()),sign=e.matches(${JSON.stringify(signs)});
    const field=e.matches("input")&&!e.value?["::placeholder"]:e.matches("input")?[null]:[];
    for(const pseudo of [...(own||sign?[null]:[]),...field,...drawn]){
      const s=getComputedStyle(e,pseudo);let o=1;for(let p=e;p;p=p.parentElement)o*=Number(getComputedStyle(p).opacity);
      const mine=rgba(pseudo?.startsWith("::p")?"transparent":s.backgroundColor),g=mine[3]===1?mine:over(mine,ground(pseudo?e:e.parentElement)),t=rgba(s.color),r=ratio(over([...t.slice(0,3),t[3]*o],g).slice(0,3),g.slice(0,3));seen++;
      const low=sign?marks:words;
      if(r<low[0]){low[0]=Math.round(r*100)/100;low[1]=(e.className+" "+(e.textContent.trim()||e.dataset.letter||e.dataset.sign||"")).trim().slice(0,50)}
    }}
  return [words,marks,seen]})()`;

/** A picture of this part of the page alone, as it is: `side` is how much of the page around it. */
export async function pictureOf(w, file, selector, side = 0) {
  const clip = await w.js(`(()=>{const b=document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect();return {x:Math.max(0,b.x-${side}),y:Math.max(0,b.y-${side}),width:b.width+${2 * side},height:b.height+${2 * side},scale:1}})()`);
  const { data } = await w.send("Page.captureScreenshot", { clip });
  writeFileSync(file, Buffer.from(data, "base64"));
}
