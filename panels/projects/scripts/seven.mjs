// The seven looks of 2027 on the list and on what stands above it: what each of them shows that the
// two older ones do not, that it is read, and that nothing runs out at the widths of the left panel.
// Pictures of the same: looks.mjs.
import { contrast, SEVEN_THEMES, wear } from "../../files/scripts/looks.mjs";
import { colours, THEMES } from "../../terminal/scripts/colours.mjs";
import { AROUND, PANELS } from "./looks.mjs";
import { sleep } from "./window.mjs";

/** What the drawing of each has for itself. The rest is the same in all seven. */
const OWN = {
  islands: { mark: true, state: "soft", card: true, numbers: "solid" },
  "thin-line": { mark: true, state: "soft", card: false, numbers: "solid" },
  "warm-paper": { mark: true, state: "soft", card: false, heading: "Sitka Text", numbers: "solid" },
  project: { chip: true, state: "own", card: false },
  glass: { state: "soft", card: true, through: true },
  console: { state: "own", card: true, capitals: true, numbers: "solid" },
  "colour-islands": { mark: true, chip: true, state: "soft", card: true, numbers: "solid" },
};
const INSIDE = ".above, .projects";
/** The left panel is 240 points wide until he drags it, and two looks leave 8 of them free beside it. */
const USUAL = 232;

/** Letters that fill the chip of a project. */
const WIDE = [..."МЩШЮЖФДЦQW8"];

/** The sign of a card as it is drawn, point by point: the least contrast of its ink against what
 * lies under it, which is the chip of the project and no parent of the sign; and how many points of
 * the letter on that chip it covers. Nothing where the look draws no such sign. */
export async function signOn(w, line, letter) {
  const card = `.above [data-line="${line}"]`;
  const clip = await w.js(`(()=>{const card=document.querySelector('${card}'),chip=card.querySelector(".chip"),sign=card.querySelector(".sign");
    if(!sign.checkVisibility()) return null;
    ${letter ? `chip.dataset.letter="${letter}";` : ""}
    card.scrollIntoView({block:"nearest"});
    const all=[sign,...chip?.checkVisibility()?[chip]:[]].map(e=>e.getBoundingClientRect()),x=Math.min(...all.map(b=>b.left))-3,y=Math.min(...all.map(b=>b.top))-3;
    return {x,y,width:Math.max(...all.map(b=>b.right))+3-x,height:Math.max(...all.map(b=>b.bottom))+3-y,scale:4}})()`);
  if (!clip) return null;
  const shot = async (css) => {
    await w.js(`(()=>{let e=document.querySelector("style[data-shot]");if(!e){e=document.createElement("style");e.dataset.shot="";document.head.append(e)}e.textContent=${JSON.stringify(css)};return new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))})()`);
    return (await w.send("Page.captureScreenshot", { clip })).data;
  };
  const ink = (what, colour) => `.above ${what}::before{color:${colour}!important}`;
  const no = ".above .sign{visibility:hidden!important}";
  // Red and then green: what follows is the ink itself, whatever colours the look has. So a white ring
  // over a white letter is found too.
  const shots = [];
  for (const css of [ink(".sign", "#0000"), ink(".sign", "#f00"), ink(".sign", "#0f0"), no + ink(".chip", "#f00"), no + ink(".chip", "#0f0"), ink(".chip", "#f00")]) shots.push(await shot(css));
  await shot("");
  return w.js(`(async()=>{
    const points=async s=>{const i=await createImageBitmap(new Blob([Uint8Array.from(atob(s),c=>c.charCodeAt(0))])),c=new OffscreenCanvas(i.width,i.height).getContext("2d");c.drawImage(i,0,0);return c.getImageData(0,0,i.width,i.height).data};
    const [under,red,green,redLetter,greenLetter,withSign]=await Promise.all(${JSON.stringify(shots)}.map(points));
    const pen=new OffscreenCanvas(1,1).getContext("2d");pen.fillStyle=getComputedStyle(document.querySelector('${card} .sign'),"::before").color;pen.fillRect(0,0,1,1);
    const own=pen.getImageData(0,0,1,1).data;
    const light=(d,i)=>{const [r,g,b]=[d[i],d[i+1],d[i+2]].map(x=>x/255<=.04045?x/255/12.92:((x/255+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
    const drawn=(r,g,i)=>r[i]>240&&r[i+1]<15&&g[i]<15&&g[i+1]>240;
    let least=99,cut=0,seen=0;
    for(let i=0;i<under.length;i+=4){
      if(drawn(red,green,i)){seen++;const a=light(own,0),b=light(under,i);least=Math.min(least,(Math.max(a,b)+.05)/(Math.min(a,b)+.05))}
      if(drawn(redLetter,greenLetter,i)&&(withSign[i]<240||withSign[i+1]>15)) cut++;
    }
    return {least:Math.round(least*100)/100,cut,seen}})()`);
}

/** The bar for scrolling of each list that has one, point by point against the same place without it:
 * how much of it is neither the ground of the list nor read at 3 against that ground. */
export async function barsOf(w) {
  const shot = async (css, clip) => {
    await w.js(`(()=>{let e=document.querySelector("style[data-shot]");if(!e){e=document.createElement("style");e.dataset.shot="";document.head.append(e)}e.textContent=${JSON.stringify(css)};return new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))})()`);
    return clip && (await w.send("Page.captureScreenshot", { clip: { ...clip, scale: 2 } })).data;
  };
  const found = {};
  for (const list of [".projects .list", ".above ul.top", ".above ul:not(.top)"]) {
    const clip = await w.js(`(()=>{const e=document.querySelector('${list}');if(!e||e.scrollHeight<=e.clientHeight)return null;const b=e.getBoundingClientRect(),bar=e.offsetWidth-e.clientWidth;return bar>4&&b.height>40?{x:b.right-bar,y:b.top,width:bar,height:b.height}:null})()`);
    if (!clip) continue;
    const bar = await shot(`${list}>*{visibility:hidden!important}`, clip);
    const ground = await shot(`${list}>*{visibility:hidden!important}${list}{overflow:hidden!important}`, clip);
    await shot("");
    found[list] = await w.js(`(async()=>{
      const points=async s=>{const i=await createImageBitmap(new Blob([Uint8Array.from(atob(s),c=>c.charCodeAt(0))])),c=new OffscreenCanvas(i.width,i.height).getContext("2d");c.drawImage(i,0,0);return c.getImageData(0,0,i.width,i.height).data};
      const [bar,ground]=await Promise.all(${JSON.stringify([bar, ground])}.map(points));
      const light=(d,i)=>{const [r,g,b]=[d[i],d[i+1],d[i+2]].map(x=>x/255<=.04045?x/255/12.92:((x/255+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
      let read=0,other=0;
      for(let i=0;i<bar.length;i+=4){
        if([0,1,2].every(k=>Math.abs(bar[i+k]-ground[i+k])<=4)) continue;
        const a=light(bar,i),b=light(ground,i);
        if((Math.max(a,b)+.05)/(Math.min(a,b)+.05)>=3) read++; else other++;
      }
      return [read,other].map(n=>Math.round(n/bar.length*400))})()`);
  }
  return found;
}

export async function sevenLooks(w, check, { set, fresh }) {
  const { js } = w;
  const works = (open) => js(`(()=>{const e=document.querySelector('.above [data-line="works"]');if(e&&e.ariaExpanded!=="${open}")e.click();return new Promise(r=>setTimeout(r,80))})()`);
  const words = () => js(`[...document.querySelectorAll(".above *, .projects *")].flatMap(e=>[...e.childNodes].filter(n=>n.nodeType===3&&n.data.trim()).map(n=>n.data.trim())).join("|").replace(/\\d\\d:\\d\\d/g,"")`);
  const facts = () =>
    js(`(()=>{
      const all=s=>[...document.querySelectorAll(s)], seen=e=>!!e&&e.checkVisibility(), one=s=>document.querySelector(s);
      const pen=Object.assign(document.createElement("canvas"),{width:1,height:1}).getContext("2d",{willReadFrequently:true});
      const alpha=c=>{pen.clearRect(0,0,1,1);pen.fillStyle=c;pen.fillRect(0,0,1,1);return pen.getImageData(0,0,1,1).data[3]/255};
      const card=one('.above [data-kind="waits"]'), style=getComputedStyle, drawn=(e,p)=>{const s=style(e,p);return s.display!=="none"&&!["none","normal"].includes(s.content)};
      const title=one(".title"), state=card.querySelector(".state"), waits=one(".row [data-waits]");
      return {
        glass:seen(one(".field .glass")),
        head:seen(one(".above .head"))&&drawn(one(".above .head"),"::before"),
        many:drawn(title,"::after"),
        sessions:all(".row[data-project]").every(r=>seen(r.querySelector(".sessions"))),
        chips:all(".row[data-project]").map(r=>seen(r.querySelector(".chip"))).concat(all(".above li").map(r=>seen(r.querySelector(".chip")))),
        marks:all(".above li").map(r=>seen(r.querySelector(".sign"))),
        card:alpha(style(card).backgroundColor),
        heading:style(title).fontFamily.split(",")[0].replaceAll('"',""), capitals:style(title).textTransform==="uppercase",
        state:style(state).color===style(card.querySelector(".account")).color?"soft":"own",
        numbers:alpha(style(waits).backgroundColor)===1?"solid":"none"}})()`);
  /** Everything that sticks out of its row, or a name with no room left. */
  const out = () =>
    js(`(()=>{const at=e=>e.getBoundingClientRect(),faults=[];
      for(const row of document.querySelectorAll(".projects .row, .above li button, .above .works, .above .head")){
        const r=at(row);
        for(const e of row.querySelectorAll("*")){ if(!e.checkVisibility()||e.closest("svg")) continue;
          const b=at(e); if(b.width&&(b.right>r.right+.5||b.left<r.left-.5)) faults.push(e.className.replace(/svelte-\\w+/,"").trim()+" out of "+(row.dataset.row??row.dataset.line??row.className)); }
        const name=row.querySelector(".name,.project"); if(name&&at(name).width<30) faults.push("no room for "+name.textContent);
      }
      for(const list of document.querySelectorAll(".projects .list, .above ul")) if(list.scrollWidth>list.clientWidth) faults.push("moves sideways");
      return faults.slice(0,4)})()`);

  await w.send("Emulation.setDeviceMetricsOverride", { width: 640, height: 960, deviceScaleFactor: 1, mobile: false });
  await set("above", "sessions");
  await set("width", 260);
  await fresh(5);
  // Of each kind that stands above the list: one that waits, one that failed, one that ended, one that
  // works, and one that ended before the last start of the program.
  await js("sessions.become(4,'failed'),sessions.become(8,'over'),sessions.become(9,'over',{kept:true}),new Promise(r=>setTimeout(r,80))");
  await works(true);
  const c = colours(w, check);
  let said;
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    said ??= await words();
    const f = await facts();
    check(`${look}, ${theme}: nothing of the seven is drawn`, [f.glass, f.head, f.many, f.sessions, f.chips.some(Boolean), f.marks.some(Boolean), f.card, f.numbers], [false, false, false, false, false, false, 0, "none"]);
  }
  for (const [look, theme] of SEVEN_THEMES) {
    await wear(w, look, theme, { panels: PANELS, around: AROUND });
    const { mark = false, chip = false, state, card, heading, capitals = false, numbers = "none", through } = OWN[look];
    const f = await facts();
    check(`${look}, ${theme}: „Чакат те“ with its number, the sign in the field, how many are in a part and in a project`, [f.head, f.glass, f.many, f.sessions], [true, true, true, true]);
    const grounded = through ? f.card > 0 && f.card < 1 : card ? f.card === 1 : f.card === 0;
    check(`${look}, ${theme}: what is its own`, [f.chips.every((x) => x === chip), f.marks.every((x) => x === mark), f.state, grounded, heading ? f.heading === heading : f.heading !== "Sitka Text", f.capitals, f.numbers], [true, true, state, true, true, capitals, numbers]);
    check(`${look}, ${theme}: not one word is another`, (await words()) === said);
    const low = [];
    const read = async (what) => {
      const [text, signs, seen] = await js(contrast(INSIDE, ".sign, .glass"));
      if (text[0] < 4.5 || signs[0] < 3 || seen < 20) low.push([what, text, signs, seen]);
      return text[0];
    };
    const over = (selector) => js(`(()=>{const e=document.querySelector('${selector}');e.scrollIntoView({block:"nearest"});const b=e.getBoundingClientRect();return [b.x+60,b.y+13]})()`);
    let least = await read("at rest");
    for (const at of [...["waits", "failed", "over", "works"].map((kind) => `.above [data-kind="${kind}"]`), ".row.front", ".row[data-project]:not(.front)"]) {
      await w.mouse(...(await over(at)));
      least = Math.min(least, await read(`the mouse on ${at}`));
    }
    await w.mouse(630, 5);
    const signs = {};
    for (const [line, what] of [[2, "waits"], [4, "failed"], [8, "over"], [9, "from before the start"]]) {
      const drawn = await signOn(w, line);
      if (!!drawn !== mark || (drawn && (drawn.least < 3 || drawn.cut || drawn.seen < 50))) signs[what] = drawn;
    }
    if (mark && chip)
      for (const letter of WIDE) {
        const drawn = await signOn(w, 9, letter);
        if (drawn.cut) signs[letter] = drawn.cut;
      }
    check(`${look}, ${theme}: the sign of each card is read at 3 over what lies under it, and covers nothing of the letter of the project`, signs, {});
    check(`${look}, ${theme}: read at 4.5 and the signs at 3, also under the mouse (the lowest ${least})`, low, []);
    const faults = {};
    for (const width of [180, USUAL, 260, 420]) {
      await set("width", width);
      await sleep(40);
      const found = await out();
      if (width === USUAL && !(await facts()).sessions) found.push("how many sessions a project has is not seen");
      if (found.length) faults[width] = found;
    }
    await set("width", 260);
    // So low that the sessions and the projects are both moved, each with a bar of its own.
    await w.send("Emulation.setDeviceMetricsOverride", { width: 640, height: 480, deviceScaleFactor: 1, mobile: false });
    await sleep(60);
    const bars = await barsOf(w);
    await w.send("Emulation.setDeviceMetricsOverride", { width: 640, height: 960, deviceScaleFactor: 1, mobile: false });
    const wrong = Object.entries(bars).filter(([, [read, other]]) => read < 5 || other > 5);
    check(`${look}, ${theme}: the bars for scrolling lie on the ground of the list and are read at 3`, [Object.keys(bars), wrong], [[".projects .list", ".above ul.top"], []]);
    check(`${look}, ${theme}: nothing goes out at 180, ${USUAL}, 260 and 420 points, and at ${USUAL} each project says how many sessions it has`, faults, {});
  }
  await wear(w, null, "system", { panels: [] });
  await c.choose("modern", "light");
  await works(false);
  await w.send("Emulation.clearDeviceMetricsOverride");
}
