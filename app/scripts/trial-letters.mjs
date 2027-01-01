// A conversation with an answer and a card that waits, and two files open beside it: the letters of each
// keep the coloured edges by which Windows sharpens them, in the nine looks and both themes. A part of the
// page with a `position` or a height of its own takes them from what is drawn after it, far from it too, and
// which part does it depends on what stands in the page; so the scene is this one, in which it was met.
//   node scripts/trial-letters.mjs    TRIAL_LETTERS=modern,thin-line: only these looks
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { SEVEN } from "./contrast.mjs";
import { check, family, left, open, place, prepare, sleep, trial } from "./window.mjs";

const q = JSON.stringify;
const EDITOR = `.places > [aria-label="Редактор"]`;
const PLACES = [".panel .card", ".panel .write", ".editor .tabs", ".cm-content", ".editor > footer"];
/** What is not drawn takes no edges; neither does a part that has no place of its own. */
const TRIED = [`article .panel,article .panel *{visibility:hidden!important}`, `${EDITOR},${EDITOR} *{visibility:hidden!important}`, `${EDITOR},${EDITOR}>header,.editor,.editor .tabs{position:static!important;z-index:auto!important}`];

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const shop = join(folders, "Магазин");
  mkdirSync(shop, { recursive: true });
  writeFileSync(join(shop, "README.md"), "# Кошница\n\nТук се смятат цените.\n\nВторо изречение за буквите.\n");
  writeFileSync(join(shop, "package.json"), "{}\n");
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  await w.size(1920, 1080);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
  };
  await w.click("nav [data-tab] .name");
  await w.make("codex-work", "conversation");
  await w.until(`document.querySelector("article [data-do=start]")?.disabled===false`);
  await w.click("article [data-do=start]");
  await appears(".panel[data-ready=true] textarea");
  await say("formats");
  await appears(".answer[data-over=true] .under");
  await appears(".panel[data-ready=true] textarea");
  await say("ask-files");
  await appears(".panel .card");
  for (const file of ["package.json", "README.md"]) {
    await appears(`[data-path="${file}"]`);
    await w.click(`[data-path="${file}"]`);
    await w.until(`document.querySelector(".tab.front[data-doc]")?.dataset.doc===${q(file)}`);
  }
  await w.until(`document.querySelector(".cm-content")?.innerText.includes("смятат")`);

  const count = async (selector) => {
    const [x, y, width, height] = await w.js(`(b=>[b.x,b.y,b.width,b.height])(document.querySelector(${q(selector)}).getBoundingClientRect())`);
    const { data } = await w.send("Page.captureScreenshot", { clip: { x, y, width, height, scale: 1 } });
    return w.js(`(async()=>{const i=await createImageBitmap(new Blob([Uint8Array.from(atob("${data}"),c=>c.charCodeAt(0))])),c=new OffscreenCanvas(i.width,i.height).getContext("2d");c.drawImage(i,0,0);const d=c.getImageData(0,0,i.width,i.height).data;let n=0;for(let k=0;k<d.length;k+=4){const r=d[k]-d[k+1],b=d[k+2]-d[k+1];if(Math.abs(r)>25&&Math.abs(b)>25&&r*b<0)n++}return n})()`);
  };
  /** The points with coloured edges in each place, while this style is in the page. */
  const counts = async (css) => {
    await w.js(`(async()=>{let s=document.querySelector("#tried");if(!s){s=document.createElement("style");s.id="tried";document.head.append(s)}s.textContent=${q(css)};await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))})()`);
    await sleep(120);
    const all = [];
    for (const one of PLACES) all.push(await count(one));
    return all;
  };
  const opened = `document.querySelector("#look-choice")?.matches(":popover-open")`;
  const choose = async (what, value) => {
    if (!(await w.js(opened))) await w.click("[data-do=look]");
    await w.until(opened);
    await w.click(`#look-choice input[name=${what}][value="${value}"]`);
    await w.until(`document.querySelector('#look-choice input[name=${what}][value="${value}"]').checked`);
  };
  for (const look of process.env.TRIAL_LETTERS?.split(",") ?? ["modern", "2026", ...SEVEN])
    for (const theme of ["light", "dark"]) {
      await choose("theme", theme);
      await choose("colours", look);
      await w.key("Escape", "Escape", 27);
      await w.until(`!${opened}`);
      await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1079 });
      await w.js(`document.activeElement.blur()`);
      await sleep(150);
      const now = await counts("");
      const most = [...now];
      for (const css of TRIED) (await counts(css)).forEach((n, at) => (most[at] = Math.max(most[at], n)));
      await counts("");
      check(`${look}, ${theme}: a conversation and the editor beside it take no coloured edges from each other`, PLACES.flatMap((one, at) => (now[at] < most[at] * 0.95 ? [[one, now[at], most[at]]] : [])), []);
      check(`${look}, ${theme}: and there are such edges in the text of the file`, now[3] > 100 || most[3] > 100);
      console.log(`     ${now.join(", ")}`);
    }
  const all = family(w.pid);
  process.kill(w.pid);
  await w.gone();
  check("nothing of the window is left", await left(all, 60_000), []);
});
