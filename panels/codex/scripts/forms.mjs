// How the buttons of the conversation look and what the three signs say, in the built trial
// window: `npm run trial:forms`. In every place of the panel each button is looked at in the three
// variants, in both looks, light and dark. With a folder as an argument the pictures are kept
// there. Codex is played by the stand-in, and the clipboard of Windows is not touched.
import { resolve } from "node:path";
import { colours } from "../../terminal/scripts/colours.mjs";
import { FORMS, forms } from "../../files/scripts/forms.mjs";
import { SIGNS } from "./signs.mjs";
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
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
const enter = () => w.key("Enter", "Enter", 13);
const escape = () => w.key("Escape", "Escape", 27);
const size = (width, height) => w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
const press = async (name) => {
  await w.until(`document.querySelector("[data-do=${name}]")?.disabled===false`);
  await w.click(`[data-do=${name}]`);
};
async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
}
async function say(words) {
  await appears(".panel[data-ready=true]");
  await w.click(".write textarea");
  await w.insert(words);
  await enter();
}
const idle = () => w.until(`document.querySelector(".person")&&document.querySelector(".panel[data-turn=none]")`, 30_000);
/** A made-up picture, drawn by the page and given to the line as a paste gives it. */
const paste = () =>
  w.js(`(async()=>{const c=document.createElement("canvas");c.width=640;c.height=360;const x=c.getContext("2d");x.fillStyle="#eef2f8";x.fillRect(0,0,640,360);x.fillStyle="#2b5fc1";x.fillRect(0,0,640,40);
    const b=await new Promise(r=>c.toBlob(r));const d=new DataTransfer();d.items.add(new File([b],"image.png",{type:"image/png"}));
    document.querySelector(".write textarea").dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}))})()`);
/** The page gets the event of a copy, and Windows nothing. */
const COPIES = `document.execCommand=()=>{const e=new ClipboardEvent("copy",{clipboardData:new DataTransfer(),bubbles:true,cancelable:true});document.body.dispatchEvent(e);return true}`;
const sign = (name) => w.js(`(()=>{const e=document.querySelector("[data-do=${name}]");return [e.dataset.control,e.querySelector("[data-sign]")?.dataset.sign,e.innerText.trim(),!!e.title&&!!e.ariaLabel]})()`);
const rows = () => w.js(`[...document.querySelectorAll("[data-row]")].every(e=>{const s=getComputedStyle(e),b=e.getBoundingClientRect();return !e.dataset.control&&b.height>=24&&b.width>=24&&s.backgroundColor!=="rgb(239, 239, 239)"&&s.borderTopStyle==="solid"})`);

const present = { js: (...a) => w.js(...a), send: (...a) => w.send(...a) };
let chosen;
const looked = forms(present, check, (look, theme) => chosen.choose(look, theme), ".write", SIGNS);
const outer = forms(present, check, (look, theme) => chosen.choose(look, theme), "header", { close: "close" });

try {
  w = await open(pictures);
  chosen = colours(w, () => {});
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await size(1000, 800);
  await w.js(COPIES);

  console.log("The switch, and the three signs");
  check("the switch has the three variants and starts at the second", await w.js(`[[...document.querySelector("#forms").options].map(o=>o.text),document.querySelector("#forms").value,document.documentElement.dataset.forms??"none"]`), [["1: с тънка линия", "2: само думи", "3: като във VS Code"], "plain", "none"]);
  await begin("answer");
  await appears(".panel[data-ready=true]");
  await looked.place("the empty field");
  await looked.place("the head", ".panel header");
  await outer.place("the head of the trial window", "#app > header");
  await say("подреди снимките");
  await appears(".answer[data-over=true] .under");
  await idle();
  check("„Още“ is a sign with a name", await sign("more"), ["sign", "menu", "", true]);
  check("„Копирай“ under an answer too", await sign("copy"), ["sign", "copy", "", true]);
  check("the one over a code keeps its words", await w.js(`(()=>{const e=document.querySelector(".bar button");return [e.dataset.control,e.innerText]})()`), ["quiet", "Копирай"]);
  const stands = () => w.js(`JSON.stringify([...document.querySelectorAll(".under button,.under [data-is=by]")].map(e=>{const b=e.getBoundingClientRect();return [b.x,b.y]}))`);
  await w.js(`document.querySelector(".under").scrollIntoView({block:"center"})`);
  const before = await stands();
  await press("copy");
  check("what was copied is said beside it, and nothing moves", [await text("[data-is=copied]"), await w.js(`document.querySelector("[data-is=copied]").getBoundingClientRect().height>15`), (await stands()) === before], ["Копирано", true, true]);
  await w.picture("copied");
  await sleep(1700);
  check("only for a moment", await text("[data-is=copied]"), "");
  await looked.place("under an answer", ".answer .under");
  await looked.place("over a code", ".answer .page");
  await w.click(".write textarea");
  await w.insert("виж тези две");
  await looked.place("the field with text");
  await paste();
  await w.until(`document.querySelectorAll(".pictures li").length===1`);
  await paste();
  await w.until(`document.querySelectorAll(".pictures li").length===2`);
  check("the cross of a picture is a sign", await sign("detach"), ["sign", "close", "", true]);
  check("24 by 24", await w.js(`(()=>{const b=document.querySelector("[data-do=detach]").getBoundingClientRect();return [b.width,b.height]})()`), [24, 24]);
  await looked.place("the field with pictures");
  for (const [n, form] of FORMS.entries()) {
    await looked.set(form);
    await w.picture(`variant-${n + 1}`);
  }
  await looked.set("plain");
  await press("enlarge");
  await appears("dialog[open]");
  await looked.place("a picture shown large");
  await escape();
  await goes("dialog");

  console.log("A window that gives no signs");
  await w.js(`desk.signs(false)`);
  await sleep(100);
  check("the three keep their words", await w.js(`["more","detach","copy"].map(n=>{const e=document.querySelector("[data-do="+n+"]");return [e.dataset.control,e.innerText.trim()]})`), [["quiet", "Още ▾"], ["sign", "✕"], ["quiet", "Копирай"]]);
  await looked.place("the field without signs");
  await looked.place("under an answer without signs", ".answer .under");
  await w.js(`desk.signs(true)`);
  await appears("[data-do=more] [data-sign]");

  console.log("The menus under the field");
  for (const [name, inside] of [["model", "[data-model]"], ["effort", "[data-effort]"], ["more", "[data-do=compact]"]]) {
    await press(name);
    await appears(inside);
    check(`${name}: its button shows that it is open, and the rows are no controls`, [await w.js(`(()=>{const s=getComputedStyle(document.querySelector("[data-do=${name}]"));return s.boxShadow!=="none"})()`), await rows()], [true, true]);
    await looked.place(`the menu „${name}“`);
    await escape();
  }
  await press("more");
  await press("compact");
  await looked.place("the question before a shorter conversation", ".menu");
  await escape();
  await begin("lists");
  await appears(".panel[data-ready=true]");
  await press("model");
  await appears("[data-do=ask-again]");
  await looked.place("a list that did not come", ".menu");
  await escape();

  console.log("While Codex works");
  await begin("by-words");
  await say("wait");
  await appears(".panel[data-turn=works]");
  await looked.place("the field while Codex works");
  await w.insert("и това");
  await looked.place("the field with an addition");
  await w.picture("works");
  await press("stop");
  await idle();

  console.log("Requests and questions");
  for (const [play, card] of [["command", "[data-request]"], ["question", "[data-question]"], ["form", ".dock .card"]]) {
    await begin(play);
    await say("направи го");
    await appears(card);
    if (play === "command") await w.until(`document.querySelector("[data-do=accept]").disabled===false`);
    await looked.place(`${play}: the card`, ".dock .card");
    await w.picture(`card-${play}`);
    if (play !== "command") continue;
    await size(900, 400);
    await sleep(200);
    await looked.place("a request in a low window", ".dock .card");
    await looked.place("its field", ".write");
    await size(1000, 800);
  }
  await begin("bad");
  await say("покажи");
  await appears(".answer[data-over=true] [data-link]");
  const link = (page) => w.js(`(()=>{const e=[...document.querySelectorAll(".answer [data-link]")].find(e=>/^https?:/.test(e.dataset.link)===${page});e?.click();return !!e})()`);
  if (await link(true)) {
    await appears("[data-link-asks=open]");
    await looked.place("a link", ".dock .card");
    await w.picture("card-link");
    await press("link-no");
  }
  check("there was a link that is refused", await link(false));
  await appears("[data-link-asks=refused]");
  await looked.place("a link that is refused", ".dock .card");
  await press("link-no");

  console.log("A review");
  await begin("review");
  await appears(".panel[data-ready=true]");
  await press("more");
  await press("review");
  await appears("[data-do=review-yes]");
  for (const what of ["changes", "commit", "branch"]) {
    await w.click(`[data-what=${what}]`);
    check(`${what}: it alone is chosen, and seen so`, await w.js(`[...document.querySelectorAll("[data-what]")].filter(e=>e.ariaPressed==="true"&&getComputedStyle(e).boxShadow!=="none").map(e=>e.dataset.what)`), [what]);
    await looked.place(`the menu of a review: ${what}`, ".menu");
  }
  await w.picture("review-menu");
  await w.click("[data-what=changes]");
  await press("review-yes");
  await appears("[data-finding]");
  await idle();
  await looked.place("its findings", ".findings");
  await w.picture("findings");

  console.log("The earlier conversations");
  const asksNothing = `document.querySelector("[data-is=past-rows][aria-busy=false]")`;
  await begin("past-words");
  await say("wait");
  await appears(".panel[data-turn=works]");
  await press("past");
  await w.until(asksNothing);
  await looked.place("the button in the head", ".panel header");
  await looked.place("the list", "[data-is=past]");
  check("the closing is a sign with a name, and the rows are no controls", [await sign("past-close"), await rows()], [["sign", "close", "", true], true]);
  await w.js(`document.querySelector("[data-do=past-more]").scrollIntoView({block:"end"})`);
  await looked.place("the end of the list", "[data-is=past-rows]");
  await w.click("[data-past=old-2]");
  await appears("[data-is=past-asks]");
  await looked.place("the question of the list", "[data-is=past-asks]");
  check("its first answer has the colour, the second the tone of danger", await w.js(`[...document.querySelectorAll("[data-is=past-asks] button")].map(b=>[b.dataset.do,b.dataset.control,b.dataset.tone??""])`), [["past-stay", "main", ""], ["past-leave", "quiet", "danger"]]);
  await w.js(`desk.signs(false)`);
  await sleep(100);
  check("without signs the closing keeps its words", await w.js(`(()=>{const e=document.querySelector("[data-do=past-close]");return [e.dataset.control,e.innerText.trim()]})()`), ["quiet", "Затвори"]);
  await w.js(`desk.signs(true)`);
  await escape();
  await escape();
  await goes("[data-is=past]");
  await begin("past-old");
  await appears(".panel[data-ready=true]");
  await press("past");
  await appears("[data-do=past-again]");
  await looked.place("a list that Codex does not give", "[data-is=past]");
  await escape();

  console.log("The account, the end of the process, a conversation from before");
  await begin("account");
  await say("направи го");
  await appears("[data-do=seen]");
  await looked.place("the account is another", ".dock .card");
  await w.picture("card-account");
  await w.click(`[data-tab="1"] [data-do=front]`);
  await press("end");
  await appears("[data-do=end-yes]");
  await looked.place("the question before the end of the process", "[role=alertdialog]");
  check("only what cannot be taken back has the tone of danger", await w.js(`[...document.querySelectorAll("[data-tone]")].map(b=>[b.dataset.do,b.dataset.tone,b.dataset.control])`), [["end-yes", "danger", "main"]]);
  await w.picture("card-end");
  await press("end-yes");
  await appears("[data-do=start]");
  await looked.place("the process is stopped: the head", ".panel header");
  await looked.place("the process is stopped: the field");
  await w.click("#own");
  await appears("[data-own=start]");
  await outer.place("the line of the trial window", ".own");
  await w.click("#own");
  check("the page had no error", w.problems, []);

  const { place } = w;
  await w.close(false, true);
  w = await open(pictures, place, { DESK_CODEX_TRIAL_FRESH: "" });
  chosen = colours(w, () => {});
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await size(1000, 800);
  await w.click(`[data-tab="1"] [data-do=front]`);
  await appears("[data-do=go-on]");
  await looked.place("a conversation from before the closing", ".before");
  await looked.place("its field");
  await w.picture("earlier");
  check("there was a mouse over nothing", await has("[data-control]:hover"), false);
  check("the page had no error", w.problems, []);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
} finally {
  if (w) {
    const these = family(w.pid);
    await w.close();
    check("nothing is left of the window", await left(these), []);
  }
}
console.log(`the panel: ${looked.told()}`);
console.log(`the trial window: ${outer.told()}`);
console.log(`${checks - failed} of ${checks} checks passed`);
process.exit(failed ? 1 : 0);
