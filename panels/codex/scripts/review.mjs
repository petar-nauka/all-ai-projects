// What the review of the whole program asked of this page, in the built trial window:
// `npm run trial:review`. A failure is read once, what was decided is read in words, a request
// is whole in a small place, and red is for what needs the person. With a folder as an argument
// the pictures of the window are kept there.
import { resolve } from "node:path";
import { colours } from "../../terminal/scripts/colours.mjs";
import { family, left, open, sleep } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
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
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const all = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const ready = () => appears(".panel[data-ready=true]");
const press = async (name) => {
  await w.until(`document.querySelector("[data-do=${name}]")?.disabled===false`);
  await w.click(`[data-do=${name}]`);
};
async function begin(play, line) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await ready();
  if (line) await say(line);
}
async function say(line) {
  await w.click(".write textarea");
  await w.insert(line);
  await w.key("Enter", "Enter", 13);
}
/** Leaves the last conversation alone, so that the tabs take one row. */
async function only() {
  for (let n = 1; n < tab; n++) if (await has(`[data-tab="${n}"]`)) await w.click(`[data-tab="${n}"] [data-do=close]`);
}
const size = async (width, height) => {
  await w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  await sleep(300);
};
/** Light of a colour as it is on the screen, and the contrast of two of them. */
const CONTRAST = `(()=>{const c=document.createElement("canvas").getContext("2d",{willReadFrequently:true});
  const rgb=v=>{c.clearRect(0,0,1,1);c.fillStyle=v;c.fillRect(0,0,1,1);return [...c.getImageData(0,0,1,1).data]};
  const light=v=>{const [r,g,b]=rgb(v).map(x=>(x/=255)<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
  const under=e=>{for(;e;e=e.parentElement){const v=getComputedStyle(e).backgroundColor;if(rgb(v)[3]===255)return light(v)}return 1};
  window.contrast=(selector,part)=>{const e=document.querySelector(selector),a=light(getComputedStyle(e,part).color),b=under(e);return Math.round((Math.max(a,b)+.05)/(Math.min(a,b)+.05)*100)/100}})()`;
/** What of the request is not seen: above the head, under the line for writing, or in a box with a
 * scroll of its own. The whole of what Codex sent is not counted: its words are said above. */
const unseen = () =>
  w.js(`(()=>{const top=document.querySelector(".panel header")?.getBoundingClientRect().bottom??document.querySelector(".panel").getBoundingClientRect().top;
    const low=document.querySelector(".write").getBoundingClientRect().top;const card=document.querySelector(".dock .card");
    return [...card.querySelectorAll("h3,p,pre,button")].filter(e=>!e.closest(".raw")).filter(e=>{const b=e.getBoundingClientRect();return b.top<top-1||b.bottom>low+1||e.scrollHeight>e.clientHeight+2&&e.tagName==="PRE"}).map(e=>e.innerText.slice(0,40))})()`);
const boxes = () => w.js(`[...document.querySelectorAll(".panel .list,.panel .dock,.panel .card pre")].filter(e=>e.scrollHeight>e.clientHeight+2&&/auto|scroll/.test(getComputedStyle(e).overflowY)).length`);
const inSight = (selector) => w.js(`(()=>{const e=document.querySelector(${q(selector)}),b=e.getBoundingClientRect();return b.height>0&&[b.top+2,b.bottom-3].every(y=>e.contains(document.elementFromPoint(b.left+b.width/2,y)))})()`);

try {
  w = await open(pictures);
  await w.js(CONTRAST);

  console.log("A failure is read once");
  await begin("fail", "опитай");
  await ready();
  await w.until(`document.querySelector(".list").innerText.includes("Ходът завърши с грешка.")`);
  check("one line for one failure", await all(".list .did"), ["Ходът завърши с грешка. the limit is reached"]);
  await w.picture("failure");
  await begin("later", "опитай");
  await ready();
  await w.until(`document.querySelector(".list").innerText.includes("Ходът завърши с грешка.")`);
  check("two tries and the end, with an answer between: the words of Codex stand once", await all(".list .did"), ["the limit is reached", "Ходът завърши с грешка."]);

  console.log("What was decided, in words");
  await begin("permissions", "вземи");
  await press("decline");
  await ready();
  check("refused rights", await text(".list [data-state=declined]"), "Искане за разрешение, ти отказа: повече права до края на хода: достъп до мрежата; запис в: C:\\Друга папка");
  await begin("network", "вземи");
  await appears("[data-do=cancel]");
  check("the buttons of a request", [await text("[data-do=accept]"), await text("[data-do=decline]"), await text("[data-do=cancel]")], ["Разреши", "Откажи", "Спри хода"]);
  await press("cancel");
  await ready();
  check("a turn that was stopped at a request", [await text(".list [data-state=cancelled]"), await has(".list .bad")], ["Искане за разрешение, ти спря хода: достъп до мрежата: example.com", false]);
  await begin("files", "поправи");
  await press("accept");
  await ready();
  // The turn is over: what was allowed is in the line of its work.
  await press("work");
  check("allowed changes", await text(".list [data-state=accepted]"), "Искане за разрешение, ти разреши: промяна на файлове: C:\\Пробна папка\\бележки.md, C:\\Пробна папка\\стар.txt");
  await begin("question", "направи");
  await appears("[data-question]");
  await w.click('input[value="Зелен"]');
  await w.click("[data-question] input[type=text]");
  await w.insert("заглавие.md");
  await press("reply");
  await ready();
  const answered = await text(".list [data-state=answered]");
  check("a form is its questions with the answers", [answered.startsWith("Въпрос на Codex, ти отговори:"), answered.includes("? Зелен") || answered.includes("Зелен"), answered.includes("заглавие.md"), /[[\]="]|colour/.test(answered)], [true, true, true, false]);

  console.log("The words of the buttons");
  await begin("long", "разкажи");
  await appears("[data-do=stop]");
  check("the button that ends a turn", await text("[data-do=stop]"), "Спри хода");
  await press("stop");
  await ready();
  await begin("answer", "подреди");
  await appears("[data-do=exact]");
  check("the button under an answer says what comes", await text("[data-do=exact]"), "Покажи знаците на Markdown");
  await w.click("[data-do=exact]");
  check("and how to go back", await text("[data-do=exact]"), "Покажи оформено");
  await press("details");
  await press("end");
  await press("end-yes");
  await appears("[data-do=start]");
  check("a process that ended is said once in the details, with nothing beside it", [await text("[data-is=process]"), await has("[data-is=conversation]"), await has("[data-is=turn]")], ["Процес: спрян оттук", false, false]);
  await press("start");
  await ready();
  await press("details");

  console.log("The line under the field, and the hint in it");
  const rules = () => w.js(`(()=>{const e=document.querySelector("[data-is=rules]");return [e.innerText.replace(/\\s+/g," ").trim(),e.getClientRects().length,e.querySelector(".warn")===null]})()`);
  check("one line, and the usual state is not red", await rules(), ["Разрешава: ти ▾ · Файлове: само четене", 1, true]);
  check("what was asked is said on request", (await w.js(`document.querySelector("[data-is=rules]").title`)).includes("Поискано беше: запис в папката на проекта."));
  await begin("echo");
  await ready();
  await press("who");
  await w.click("[data-who=all]");
  await press("all-yes");
  await appears(".rules[data-who=all]");
  check("no limit on the files is red, and that nobody asks", await w.js(`(()=>{const e=[...document.querySelectorAll("[data-is=rules] .warn")];const usual=getComputedStyle(document.querySelector("[data-is=rules]")).color;return e.map(b=>[b.innerText,getComputedStyle(b).color!==usual])})()`), [["никой, всичко е позволено", true], ["без ограничения", true]]);
  await w.click(`[data-tab="${tab}"] [data-do=close]`);
  await begin("answer");
  for (const width of [480, 600, 760]) {
    await size(width, 700);
    check(`at ${width} it is one line and whole`, await w.js(`(()=>{const e=document.querySelector("[data-is=rules]");return [e.clientHeight<e.querySelector("b").getClientRects()[0].height*1.6,e.scrollWidth<=e.clientWidth]})()`), [true, true]);
  }
  await w.send("Emulation.clearDeviceMetricsOverride");
  const c = colours(w, check);
  for (const [look, theme] of [["modern", "light"], ["modern", "dark"], ["2026", "light"], ["2026", "dark"], ["today", "light"], ["today", "dark"]]) {
    await c.choose(look, theme);
    const now = await w.js(`contrast(".write textarea","::placeholder")`);
    check(`${look}, ${theme}: the hint is read, ${now} to 1`, now >= 4.5);
  }
  await c.choose("modern", "light");

  console.log("A small place");
  for (const [play, line] of [["command", "изчисти старото"], ["network", "вземи"], ["permissions", "вземи"]]) {
    await begin(play, line);
    await only();
    await size(480, 420);
    await appears("[data-request]");
    await w.until(`document.querySelector("[data-do=accept]").disabled===false`);
    await sleep(200);
    check(`${play}: the request is whole and all its buttons are in sight, with no box to scroll`, [await unseen(), await inSight("[data-do=accept]"), await inSight("[data-do=decline]"), await inSight("[data-do=cancel]"), await boxes()], [[], true, true, true, 0]);
    if (play === "command") {
      await w.picture("small-request");
      check("the whole of what Codex sent is after the buttons", await w.js(`document.querySelector("[data-request] .raw").getBoundingClientRect().top>=document.querySelector("[data-do=accept]").getBoundingClientRect().bottom`));
      check("the line for writing and the stop are there too", [await inSight(".write textarea"), await inSight("[data-do=stop]")], [true, true]);
      check("the account is whole; the model gives way", [await w.js(`(()=>{const e=document.querySelector("[data-is=account]");return [e.innerText,e.scrollWidth<=e.clientWidth]})()`), await w.js(`(()=>{const m=document.querySelector(".panel [data-is=model]"),n=m.parentElement;return m.offsetTop>=n.offsetTop+n.clientHeight-1})()`)], [["az@example.com", true], true]);
      await w.click(".write textarea");
      await w.insert("а");
      await appears("[data-do=add]:not(:disabled)");
      check("what is typed can still be added to the turn", await inSight("[data-do=add]"));
      await w.key("Backspace", "Backspace", 8);
      await w.js(`document.querySelector(".panel").scrollTop=0`);
      await sleep(100);
      check("the conversation is above, in the same scroll", await inSight(".person .text"));
      check("and the buttons stay in sight", await inSight("[data-do=accept]"));
    }
    await w.send("Emulation.clearDeviceMetricsOverride");
    await sleep(200);
  }
  await begin("files", "поправи");
  await only();
  await size(480, 300);
  await appears("[data-request]");
  await w.until(`document.querySelector("[data-do=accept]").disabled===false`);
  await sleep(200);
  check("a longer request in a still lower place: the buttons stay in sight, also at its beginning", [await inSight("[data-do=accept]"), await w.js(`(document.querySelector("[data-request] h3").scrollIntoView(),1)`), await sleep(100), await inSight("[data-do=accept]"), await inSight("[data-do=decline]")], [true, 1, null, true, true].map((v) => (v === null ? undefined : v)));
  await size(760, 640);
  check("with room again everything is back", [await w.js(`document.querySelector(".panel").dataset.tight`), await inSight("[data-do=model]"), await inSight("[data-is=rules]")], ["false", true, true]);
  await press("accept");
  await ready();
  await w.send("Emulation.clearDeviceMetricsOverride");
  await begin("answer");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 900, height: 600, deviceScaleFactor: 1, mobile: false });
  await sleep(200);
  check("with room for both the head has the account and the model", [await inSight("[data-is=account]"), await inSight(".panel [data-is=model]")], [true, true]);
  await w.send("Emulation.clearDeviceMetricsOverride");

  check("no error on the page", w.problems, []);
  const everything = family(w.pid);
  await w.close();
  check("nothing is left", await left(everything), []);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
  await w?.picture("failed").catch(() => {});
  await w?.close();
}
console.log(failed ? `${failed} failed of ${checks}` : `all ${checks} passed`);
process.exitCode = failed ? 1 : 0;
