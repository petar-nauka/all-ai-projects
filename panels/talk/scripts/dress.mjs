// A look of `project-desk/theme` put on a page that has the conversation, whole, and what is measured
// in it then: for `looks.mjs` here, and for the trial windows of the panels that have a conversation.
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const theme = resolve(import.meta.dirname, "../../../theme");
const read = (...path) => readFileSync(join(theme, ...path), "utf8");

export const TWO = ["modern", "2026"];
export const SEVEN = ["islands", "thin-line", "warm-paper", "project", "glass", "console", "colour-islands"];
export const BOTH = ["light", "dark"];

/** What the window has beside the files of a look: of project-desk/app, src/app.css and SessionView.svelte. */
const WINDOW = `
  * { box-sizing: border-box; }
  button, input, select { font: inherit; }
  [data-control][data-control] { font-family: var(--f-control-family, inherit); }
  :focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }
  #app { font: var(--f-half-letters); }`;

/** All the files of a look, in the order of the window: FORMS.md, "The panels". */
export const filesOf = (look) =>
  [WINDOW, read("looks/forms.css"), ...TWO.includes(look) ? [read(`colours-${look}.css`)] : [read(`looks/colours-${look}.css`), read(`looks/forms-${look}.css`), read(`looks/panels/talk/${look}.css`)]].join("\n");

/** Puts a look on the page. `colour` is that of the project in front, 1 to 10. */
export async function dress(w, look, mode, colour = 1) {
  await w.js(`(async()=>{
    const root=document.documentElement;
    let own=document.querySelector("style[data-colours]");
    if(!own){own=document.createElement("style");own.dataset.colours="";document.head.append(own)}
    own.textContent=${JSON.stringify(filesOf(look))};
    root.dataset.theme="${mode}";root.dataset.projectColour="${colour}";
    await document.fonts.ready;
    await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
  })()`);
}

/** The contrast of every word on the page with the ground that is seen behind it, and of the marks that a
 * look draws. A ground of one colour drawn as a picture counts as a colour. What cannot be pressed is
 * left out, and so is what is only heard. */
const MEASURE = (inside) => `(()=>{
  const dot=new OffscreenCanvas(1,1).getContext("2d",{willReadFrequently:true});
  const rgba=(c)=>{dot.clearRect(0,0,1,1);dot.fillStyle=c;dot.fillRect(0,0,1,1);const [r,g,b,a]=dot.getImageData(0,0,1,1).data;return [r,g,b,a/255]};
  const over=([r,g,b,a],[x,y,z])=>[r*a+x*(1-a),g*a+y*(1-a),b*a+z*(1-a)];
  const light=(c)=>{const [r,g,b]=c.map(x=>x/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
  const flat=/^linear-gradient\\((rgba?\\([^)]*\\)|color\\([^)]*\\)), \\1\\)$/;
  const groundOf=(e,pseudo)=>{
    const layers=[];
    const lay=(s)=>{const one=flat.exec(s.backgroundImage);if(one)layers.push(rgba(one[1]));const c=rgba(s.backgroundColor);layers.push(c);return c[3]===1};
    if(!(pseudo&&lay(getComputedStyle(e,pseudo)))) for(let n=e;n;n=n.parentElement) if(getComputedStyle(n).display!=="contents"&&lay(getComputedStyle(n))) break;
    return layers.reverse().reduce((under,c)=>over(c,under),[255,255,255]);
  };
  const ratio=(ink,ground)=>{const [a,b]=[light(over(rgba(ink),ground)),light(ground)].sort((x,y)=>y-x);return Math.floor((a+.05)/(b+.05)*100)/100};
  const all=[];
  const add=(e,pseudo,words)=>all.push([e.localName+[...e.classList].filter(c=>!c.startsWith("s")||c==="soft").map(c=>"."+c).join("")+(e.dataset.do?"["+e.dataset.do+"]":"")+(pseudo??""),words.trim().slice(0,30),ratio(getComputedStyle(e,pseudo).color,groundOf(e,pseudo))]);
  for(const e of document.querySelectorAll("${inside} *")){
    if(!e.checkVisibility({visibilityProperty:true,opacityProperty:true})||!e.getClientRects().length||e.closest(":disabled,.marks")) continue;
    const words=[...e.childNodes].filter(n=>n.nodeType===3).map(n=>n.data).join(" ").trim();
    if(words) add(e,null,words);
    if(e.localName==="textarea") add(e,e.value?null:"::placeholder",e.value||e.placeholder);
    if(e.localName==="li"&&getComputedStyle(e).display==="list-item") add(e,"::marker","•");
    for(const pseudo of ["::before","::after"]){
      const s=getComputedStyle(e,pseudo);
      if(s.content!=="none"&&s.content!=="normal"&&s.display!=="none"&&s.clipPath==="none"&&/[^"]/.test(s.content.replace(/ \\/ .*/,""))) add(e,pseudo,s.content);
    }
  }
  return all})()`;
export const contrasts = (w, inside = "#app") => w.js(MEASURE(inside));

/** The words of the panel that stand less than 8 points from its edge, and the buttons nearer than 4.
 * Of a line that a box cuts, only what is seen counts: with „…“ it ends where the words of the box do. */
export const nearEdge = (w) =>
  w.js(`(()=>{
    const panel=document.querySelector(".panel"),left=panel.getBoundingClientRect().x,right=left+panel.clientWidth;
    const seen=(e,{x,right:end})=>{
      for(let n=e;n!==panel;n=n.parentElement){
        const s=getComputedStyle(n);
        if(!["hidden","clip"].includes(s.overflowX)) continue;
        const own=n.getBoundingClientRect();
        x=Math.max(x,own.x);end=Math.min(end,own.right-(s.textOverflow==="ellipsis"?parseFloat(s.paddingRight)+parseFloat(s.borderRightWidth):0));
      }
      return {x,right:end,width:end-x};
    };
    const words=(e)=>[...e.childNodes].filter(n=>n.nodeType===3&&n.data.trim()).flatMap(n=>{const r=document.createRange();r.selectNodeContents(n);return [...r.getClientRects()].map(b=>[8,seen(e,b)])});
    return [...panel.querySelectorAll("*")]
      .filter(e=>e.checkVisibility()&&!e.closest(".marks,pre")&&getComputedStyle(e).clipPath==="none")
      .flatMap(e=>[...(e.localName==="button"?[[4,e.getBoundingClientRect()]]:[]),...words(e)]
        .filter(([least,b])=>b.width>1&&(b.x-left<least||b.right>right-4))
        .map(([,b])=>e.localName+"."+e.className+" "+e.textContent.trim().slice(0,30)+" "+Math.round(b.x-left)+"-"+Math.round(b.right-left)))})()`);
