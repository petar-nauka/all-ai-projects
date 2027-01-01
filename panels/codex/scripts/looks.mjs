// The seven looks of 2027 in the built trial window: `npm run trial:looks`. What this panel draws
// itself beside the shared conversation: the findings of a review, the menu for one, the list of the
// earlier talks, the line of the limits; and the line under an answer in the half of a window. Every
// word can be read, nothing stands at the edge, and no change of the look loses anything. With a
// folder as an argument the pictures are kept there; with names of looks after it, only of them.
// Codex is played by the stand-in; no clipboard is touched.
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { BOTH, contrasts, dress, nearEdge, SEVEN, TWO } from "../../talk/scripts/dress.mjs";
import { family, left, open, sleep } from "./window.mjs";

const [folder, ...only] = process.argv.slice(2);
const pictures = folder && resolve(folder);
if (pictures) mkdirSync(pictures, { recursive: true });
const looks = only.length ? only : [...TWO, ...SEVEN];
const RECORD = ["thin-line", "console"];
let failed = 0;
let checks = 0;
function check(what, seen, expected = true) {
  checks++;
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

let w;
let tab = 0;
const q = JSON.stringify;
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const of = (selector, property) => w.js(`(e=>e?getComputedStyle(e)[${q(property)}]:"not on the page")(document.querySelector(${q(selector)}))`);
const box = (selector) => w.js(`(({x,y,width,height,right,bottom})=>({x,y,width,height,right,bottom}))(document.querySelector(${q(selector)}).getBoundingClientRect())`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
/** The rows of the trial window itself are for its maker: they are away while a picture is taken. */
const alone = (yes) => w.js(`(()=>{let s=document.querySelector("#alone");if(!s){s=document.createElement("style");s.id="alone";s.textContent="#app > :not(main){display:none!important}";document.head.append(s)}s.disabled=${!yes}})()`);
const size = (width, height) => w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
async function begin(play, line) {
  await alone(false);
  await size(1000, 900);
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await appears(".panel[data-ready=true]");
  await w.until(`!document.querySelector("[data-is=limits]")?.innerText.includes("чете се")`);
  if (line) await say(line);
}
async function say(line) {
  await w.click(".write textarea");
  await w.insert(line);
  await w.key("Enter", "Enter", 13);
}
const still = () => appears(".panel[data-turn=none]");

/** One state of the panel in each look and theme: read, measured and drawn. */
async function inEach(name, [width, height], more = async () => {}) {
  await alone(true);
  await size(width, height);
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
  await w.until(`![...document.querySelectorAll(".dock .card [data-do]")].some((b)=>b.disabled&&b.dataset.do!=="reply")`);
  const state = () => w.js(`[document.querySelector(".panel").textContent,document.querySelector(".write textarea").value,document.activeElement?.dataset.do??document.activeElement?.tagName]`);
  let before;
  for (const look of looks)
    for (const mode of BOTH) {
      await dress(w, look, mode);
      // The findings that are out of sight are not drawn, and have no words then.
      await w.js(`document.querySelectorAll("[data-finding],[data-is=other-form]").forEach(e=>e.style.contentVisibility="visible")`);
      await sleep(60);
      const weak = (await contrasts(w, ".panel")).filter(([where, , ratio]) => ratio < (/::(marker|before)$/.test(where) ? 3 : 4.5));
      // The two older looks are measured, and not judged: they stay as they are.
      if (!TWO.includes(look)) {
        const now = await state();
        before ??= now;
        const out = await w.js(`[...document.querySelectorAll(".panel :is(.card,.findings,.findings li,.past,.menu,.box,.box .row > *,.limits)")].filter(e=>e.getClientRects().length&&(b=>b.x<-0.5||b.right>innerWidth+0.5)(e.getBoundingClientRect())).map(e=>e.className||e.localName)`);
        check(`${name}, ${look}, ${mode}: read, not at the edge, nothing out of its place, nothing lost`, [weak, await nearEdge(w), out, now], [[], [], [], before]);
        await more(look, mode);
      }
      if (pictures) {
        const { data } = await w.send("Page.captureScreenshot", { format: "png" });
        writeFileSync(join(pictures, `${name}-${look}-${mode}.png`), Buffer.from(data, "base64"));
      }
    }
}
const corner = { islands: "11px", "colour-islands": "11px", "thin-line": "2px", console: "2px", glass: "4px" };

try {
  w = await open(pictures);
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });

  console.log("A request, with the line of the limits");
  await begin("command", "изчисти старите снимки");
  await appears("[data-request]");
  await inEach("request", [560, 760], async (look) => {
    const [limits, field] = [await box("[data-is=limits]"), await box(".write .box")];
    check(`${look}: the limits stand under the field, and begin inside it`, [limits.y >= field.bottom - 1, limits.x >= field.x, limits.right <= field.right], [true, true, true]);
  });

  console.log("The findings of a review");
  await begin("review");
  await w.click("[data-do=more]");
  await appears("[data-do=review]:not(:disabled)");
  await w.click("[data-do=review]");
  await w.until(`document.querySelector("[data-menu=review]")&&!document.querySelector("[data-menu=review] [role=status]")`);
  await inEach("review-menu", [560, 700]);
  await w.click("[data-what=branch]");
  await inEach("review-branches", [560, 700]);
  await w.click("[data-what=changes]");
  await w.click("[data-do=review-yes]");
  await appears("[data-is=review]");
  await still();
  await appears(".findings");
  await inEach("findings", [560, 1000], async (look, mode) => {
    if (mode === "dark") return;
    const [mine, found] = [await box(".person .text"), await box(".findings h3")];
    if (RECORD.includes(look)) {
      check(`${look}: a review is a row of the record: under your words, with a line below it and the name at the left`, [found.x === mine.x, await of(".findings", "borderBottomWidth"), await w.js(`(s=>[s.display,/^"Codex"/.test(s.content)])(getComputedStyle(document.querySelector(".findings"),"::after"))`)], [true, "1px", ["block", true]]);
    }
    if (corner[look]) check(`${look}: the corners of a finding`, await of(".findings li", "borderTopLeftRadius"), corner[look]);
  });

  console.log("The earlier talks");
  await begin("past-words");
  await say("подреди новите снимки");
  await w.until(`document.querySelectorAll(".person").length>0&&document.querySelector(".panel[data-turn=none]")`);
  await w.click("[data-do=past]");
  await appears("[data-is=past]");
  await w.until(`document.querySelector("[data-is=past-rows][aria-busy=false]")`);
  await inEach("past", [560, 700], async (look, mode) => {
    if (mode === "light" && corner[look]) check(`${look}: the corners of the field and of a row`, [await of("[data-is=past-find]", "borderTopLeftRadius"), await of("[data-past]", "borderTopLeftRadius")], [corner[look], corner[look]]);
  });
  await w.key("Escape", "Escape", 27);

  console.log("An answer in the half of a window, beside another session");
  // Long enough to be scrolled: the bar takes some of the room.
  await begin("answer", "подреди снимките");
  await appears(".answer .under [data-is=by]");
  await still();
  await inEach("half", [455, 700], async (look, mode) => {
    if (mode === "dark") return;
    const [exact, by] = [await box(".answer .under [data-do=exact]"), await box(".answer .under [data-is=by]")];
    const scrolled = await w.js(`(l=>l.scrollHeight>l.clientHeight&&l.offsetWidth-l.clientWidth>=10)(document.querySelector(".list"))`);
    check(`${look}: the line under the answer is one line, with who answered at its end`, [scrolled, by.y < exact.bottom - 4, by.x > exact.right], [true, true, true]);
  });

  console.log("Pictures, what is refused, a named file");
  await begin("given");
  const place = `trial-${tab}`;
  for (const path of ["снимки/Изгрев.png", "снимки/Изгрев 2.png"]) await w.js(`window.desk.addPicture(${q(place)},${q(path)}).then(()=>true)`);
  await w.js(`window.desk.nameFile(${q(place)},"бележки/списък.md").then(()=>true)`);
  await w.js(`(()=>{const d=new DataTransfer();d.items.add(new File([new Uint8Array([65])],"бележки.txt",{type:"text/plain"}));document.querySelector(".write textarea").dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}))})()`);
  await appears("[data-is=refused]");
  await inEach("pictures", [560, 520], async (look, mode) => {
    if (mode === "dark") return;
    const [refused, picture, field] = [await box("[data-is=refused] p"), await box(".pictures li"), await box(".write .box")];
    check(`${look}: what stands above the field begins inside it`, [refused.x >= field.x, picture.x >= field.x, refused.bottom <= field.y], [true, true, true]);
  });

  console.log("What a card says when Codex cannot be used, and a question with a field");
  await begin("question", "направи");
  await appears("[data-question]");
  await inEach("question", [560, 760]);
  await alone(false);
  await begin("crash");
  await say("направи");
  await appears(".card[data-problem]");
  await inEach("ended", [560, 420], async (look, mode) => {
    if (mode === "light") check(`${look}: a failure keeps its red frame`, [await of(".card[data-problem]", "borderTopWidth"), await of(".card[data-problem]", "borderLeftWidth"), await of(".card[data-problem]", "borderBottomWidth")], ["2px", "2px", "2px"]);
  });
  check("no error on the page", w.problems, []);
  const all = family(w.pid);
  await w.close();
  check("the window is closed, and nothing of it runs", await left(all), []);
} catch (e) {
  failed++;
  console.error("FAIL", e.message);
  await w?.close().catch(() => {});
}
console.log(failed ? `${failed} of ${checks} failed` : `all ${checks} passed`);
process.exit(failed ? 1 : 0);
