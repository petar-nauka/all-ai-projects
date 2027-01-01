// The look of the conversation in the built trial window: `npm run trial:look`. In each of the
// four themes the panel has the colours of `project-desk/theme`, and a change of the theme loses
// nothing and answers nothing. With a folder as an argument the pictures are kept there.
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { colours, THEMES, valueOf } from "../../terminal/scripts/colours.mjs";
import { open, sleep } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
let failed = 0;
function check(what, seen, expected = true) {
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

let w;
let tab = 0;
const appears = (selector) => w.until(`document.querySelector(${JSON.stringify(selector)})`);
const text = (selector) => w.js(`document.querySelector(${JSON.stringify(selector)})?.innerText`);
const draft = () => w.js(`document.querySelector(".write textarea").value`);
const press = async (name) => {
  await w.until(`document.querySelector("[data-do=${name}]")?.disabled===false`);
  await w.click(`[data-do=${name}]`);
};
/** A conversation of this kind, with a line said in it. */
async function begin(play, line) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await appears(".panel[data-ready=true]");
  if (!line) return;
  await w.click(".write textarea");
  await w.type(line);
  await w.key("Enter", "Enter", 13);
}
/** What the panel answered to the requests of this conversation. */
function answers(n) {
  const plays = join(w.place, "plays");
  const record = readFileSync(join(plays, readdirSync(plays)[0], `${n}`, "record.jsonl"), "utf8");
  return record.split("\n").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7))).filter((m) => !m.method && m.result).map((m) => m.result);
}

const PANEL = [
  [".panel", "backgroundColor", "card"],
  [".panel", "color", "text"],
  [".panel header", "borderBottomColor", "line"],
  [".person", "backgroundColor", "chosen"],
  [".person", "color", "on-chosen"],
  [".write textarea", "backgroundColor", "field"],
  [".write textarea", "color", "on-field"],
  [".write textarea", "borderTopColor", "field-line"],
  [".write textarea::placeholder", "color", "field-hint"],
  // The forms of the buttons are looked at by `forms.mjs`; here only their colours at rest.
  ["[data-do=end]", "color", "text"],
];
const CARD = [
  [".card", "backgroundColor", "float"],
  [".card", "borderTopColor", "accent"],
  [".waits", "backgroundColor", "button"],
  [".waits", "color", "on-button"],
  [".card pre", "backgroundColor", "editor"],
];
const REQUEST = [
  ...CARD,
  ["[data-do=accept]", "backgroundColor", "button"],
  ["[data-do=accept]", "color", "on-button"],
  ["[data-do=decline]", "color", "text"],
  ["[data-do=cancel]", "color", "text"],
  [".card .soft", "color", "soft"],
];

try {
  w = await open(pictures);
  let c = colours(w, check);
  await c.early("the first start");
  check("it starts as Modern, and as Windows is", await c.chosen(), ["modern", "system", "none"]);
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });

  console.log("A request that waits, in the four themes");
  await begin("command", "изчисти старите снимки");
  await appears("[data-request]");
  await w.until(`document.querySelector("[data-do=accept]").disabled===false`);
  await w.click(".write textarea");
  await w.type("недовършен ред ѝ");
  // The mouse is where it is over nothing.
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
  const state = async () => [await text("[data-request]"), await text(".list"), await draft(), await w.js("document.activeElement.tagName"), answers(1).length];
  const before = await state();
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await c.have("the conversation and the request", look, theme, [...PANEL, ...REQUEST]);
    // The select of the switch took no keyboard: the script changed it, not a person.
    check(`${look}, ${theme}: the request, the half line and the keyboard are as they were, nothing is answered`, await state(), before);
    check(`${look}, ${theme}: the command has an edge of its own`, await w.js(`(()=>{const i=document.createElement("i");document.body.append(i);i.style.color="${valueOf(look, theme, "float-line")}";const c=getComputedStyle(i).color;i.remove();return getComputedStyle(document.querySelector(".card pre")).boxShadow===c+" 0px 0px 0px 1px inset"})()`));
    await w.picture(`codex-${look}-${theme}`);
  }

  console.log("The buttons under the mouse");
  const over = (selector) =>
    w.js(`(()=>{const b=document.querySelector("${selector}").getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`)
      .then(([x, y]) => w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y }));
  await over("[data-do=accept]");
  await c.have("Разреши", "2026", "dark", [["[data-do=accept]", "backgroundColor", "button-hover"]]);
  await over("[data-do=decline]");
  await c.have("Откажи", "2026", "dark", [["[data-do=decline]", "backgroundColor", "hover"], ["[data-do=accept]", "backgroundColor", "button"]]);

  console.log("As Windows is");
  await c.choose("modern", "system");
  for (const mode of ["dark", "light"]) {
    await c.windows(mode);
    await c.have("Windows changes by itself", "modern", mode, [...PANEL.slice(0, 2), ...CARD]);
  }
  await c.windows();
  check("still nothing is answered", await state(), before);
  await press("accept");
  await w.until(`document.querySelector(".list").innerText.includes("Готово, направих го.")`);
  check("Разреши then allows it, once", answers(1), [{ decision: "accept" }]);
  check("the half line stays", await draft(), "недовършен ред ѝ");

  console.log("An answer, and the choices under the line");
  await begin("answer", "подреди");
  await w.until(`document.querySelector(".answer[data-over=true] .under")`, 30_000);
  await press("model");
  await appears("[data-model]");
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
  const said = await text(".answer .page");
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await c.have("the answer", look, theme, [
      [".answer", "color", "text"],
      [".answer [data-link]", "color", "accent"],
      [".answer .code", "backgroundColor", "page"],
      [".answer .code", "borderTopColor", "line"],
      [".answer .bar", "color", "soft"],
      [".answer li code", "backgroundColor", "page"],
      [".answer td", "borderTopColor", "line"],
      [".answer blockquote", "borderLeftColor", "line"],
      [".answer blockquote", "color", "soft"],
      ["[data-is=by]", "color", "soft"],
    ]);
    await c.have("the choices", look, theme, [
      [".menu", "backgroundColor", "float"],
      [".menu", "borderTopColor", "float-line"],
      [".menu small", "color", "soft"],
      ["[data-model=stand-in]", "borderTopColor", "accent"],
      ["[data-do=model]", "backgroundColor", "chosen"],
      ["[data-do=say]", "backgroundColor", "button-quiet"],
      [".rules", "color", "soft"],
    ]);
    check(`${look}, ${theme}: the answer and the open list are as they were`, [(await text(".answer .page")) === said, await w.js(`!!document.querySelector("[data-model]")`)], [true, true]);
    await w.picture(`codex-answer-${look}-${theme}`);
  }
  await w.key("Escape", "Escape", 27);
  await sleep(200);
  await w.js(`document.querySelector(".answer li code").scrollIntoView({block:"center"})`);
  await sleep(200);
  await c.letters("code in an answer", ".answer li code");

  console.log("The name of a file in the line");
  await begin("more");
  await w.click(".write textarea");
  await w.type("виж @списък");
  await appears(`[data-menu=files][data-letters="списък"] [data-file]`);
  await w.key("Enter", "Enter", 13);
  await appears(".marks mark");
  /** The letters of the line and its ground, both under the layer that colours the name. */
  const contrast = () =>
    w.js(`(()=>{const c=document.createElement("canvas").getContext("2d",{willReadFrequently:true});
      const rgba=v=>{c.clearRect(0,0,1,1);c.fillStyle=v;c.fillRect(0,0,1,1);const d=[...c.getImageData(0,0,1,1).data];return [d[0],d[1],d[2],d[3]/255]};
      const light=v=>{const [r,g,b]=v.map(x=>(x/=255)<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
      const line=getComputedStyle(document.querySelector(".write textarea")),layer=rgba(getComputedStyle(document.querySelector(".marks mark")).backgroundColor);
      const [x,y]=[line.color,line.backgroundColor].map(v=>light(rgba(v).slice(0,3).map((one,n)=>layer[n]*layer[3]+one*(1-layer[3]))));
      return Math.floor((Math.max(x,y)+.05)/(Math.min(x,y)+.05)*100)/100})()`);
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    const at = await contrast();
    check(`${look}, ${theme}: it can be read, at ${at} to 1`, at >= 4.5);
    await w.picture(`codex-file-name-${look}-${theme}`);
  }

  console.log("Changes of files, a question and a warning");
  await begin("files", "поправи");
  await appears("[data-request] .plus");
  await c.letters("a changed file in a request", "[data-request] pre");
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await c.have("the changes", look, theme, [...CARD, [".plus", "color", "good"], [".minus", "color", "bad"]]);
  }
  await w.picture("codex-changes");
  await begin("question", "направи");
  await appears("[data-question]");
  await w.click('input[value="Зелен"]');
  await w.click("[data-question] input[type=text]");
  await w.type("бележки");
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await c.have("the question", look, theme, [
      ...CARD.slice(0, 4),
      ["[data-question] fieldset", "borderTopColor", "float-line"],
      ["[data-question] input[type=text]", "backgroundColor", "field"],
      ["[data-question] input[type=text]", "color", "on-field"],
      ["[data-question] input[type=text]", "borderTopColor", "field-line"],
      ["[data-do=reply]", "backgroundColor", "button"],
    ]);
    check(`${look}, ${theme}: what is chosen and typed stays`, await w.js(`[document.querySelector('input[value="Зелен"]').checked,document.querySelector("[data-question] input[type=text]").value]`), [true, "бележки"]);
  }
  await w.picture("codex-question");
  await press("end");
  await c.have("the warning before an end", "2026", "dark", [["[role=alertdialog]", "backgroundColor", "float"], ["[data-do=end-yes]", "color", "bad"], ["[data-do=end-yes]", "borderTopColor", "bad"], ["[data-do=end-no]", "color", "text"]]);
  await press("end-no");
  check("no error on the page", w.problems, []);

  console.log("The next start");
  const { place } = w;
  await w.close(false, true);
  w = await open(pictures, place);
  tab = 0;
  c = colours(w, check);
  await c.early("the next start");
  check("the choice is kept", await c.chosen(), ["2026", "dark", "dark"]);
  await w.js(`localStorage.setItem("desk-trial-look",JSON.stringify({look:"today",theme:"light"}))`);
  await w.close(false, true);

  console.log("With no colours file");
  w = await open(pictures, place);
  await begin("command", "изчисти старите снимки");
  await appears("[data-request]");
  await w.until(`document.querySelector("[data-do=accept]").disabled===false`);
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
  await sleep(200);
  check("no new name is there", await w.js(`["button","float","field","editor"].map(n=>getComputedStyle(document.documentElement).getPropertyValue("--"+n))`), ["", "", "", ""]);
  const of = (selector, property) => w.js(`getComputedStyle(document.querySelector("${selector}")).${property}`);
  check("the request is as before, and its buttons have only their words", [await of(".card", "backgroundColor"), await of(".card pre", "backgroundColor"), await of("[data-do=accept]", "backgroundColor"), await of("[data-do=accept]", "color"), await of("[data-do=decline]", "backgroundColor"), await of("[data-do=decline]", "borderTopColor")],
    ["rgba(0, 0, 0, 0)", "rgb(244, 245, 247)", "rgba(0, 0, 0, 0)", "rgb(27, 31, 36)", "rgba(0, 0, 0, 0)", "rgba(0, 0, 0, 0)"]);
  await w.picture("codex-no-colours");
  check("no error on the page", w.problems, []);
  await w.close();
} catch (e) {
  failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
console.log(failed ? `${failed} failed` : "all passed");
process.exit(failed ? 1 : 0);
