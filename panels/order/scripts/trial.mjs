// Works in the built trial window as a person would, and measures. The tabs are made up and nothing
// is read from the disk. Leave the window alone meanwhile.
//   npm run trial -- [--no-times]
import { forms } from "../../files/scripts/forms.mjs";
import { colours, THEMES } from "../../terminal/scripts/colours.mjs";
import { closeToMouse, hand } from "./drag.mjs";
import { SIGNS } from "./signs.mjs";
import { family, left, open, sleep } from "./window.mjs";

let failed = 0;
let passed = 0;
function check(what, seen, expected = true) {
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  ok ? passed++ : failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}
const part = (name) => console.log(`\n${name}`);

const w = await open();
const { js, key } = w;
const { down, to, by, up, drag, spot } = hand(w);
const tab = (id) => `[data-tab="${id}"]`;
const step = (id) => `[data-step="${id}"]`;
const order = (n = 6) => js(`[...document.querySelectorAll("[data-tab]")].slice(0,${n}).map(e=>e.dataset.tab).join(" ")`);
const list = (n = 5) => js(`[...document.querySelectorAll("[data-step]")].slice(0,${n}).map(e=>e.dataset.step).join(" ")`);
const told = () => js(`made.told`);
const mark = () => js(`(()=>{const e=document.querySelector("[data-order-mark]");if(!e||e.hidden)return null;const b=e.getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2,b.width,b.height]})()`);
const inside = () => js(`document.documentElement.dataset.orderDrag ?? null`);
const heard = async () => (await sleep(120), js(`document.querySelector("[data-order-words]")?.textContent ?? null`));
const at = () => js(`document.activeElement.dataset.tab ?? document.activeElement.dataset.step ?? document.activeElement.tagName`);
const focus = (selector) => js(`document.querySelector('${selector}').focus()`);
const scrolled = (which) => js(`(()=>{const e=document.querySelector(".${which}");return Math.round(e.scrollLeft+e.scrollTop)})()`);
const box = (selector) => js(`(()=>{const b=document.querySelector('${selector}').getBoundingClientRect();return [b.left,b.top,b.right,b.bottom]})()`);
const fresh = async () => {
  await js(`made.again();document.activeElement.blur();for(const e of document.querySelectorAll(".tabs,.steps"))e.scrollTo(0,0)`);
  await sleep(60);
};
const near = (a, b, far = 2) => Math.abs(a - b) <= far;
const [CTRL_SHIFT, START] = [10, "overview t1 t2 t3 t4 t5"];
const arrow = (way, modifiers = CTRL_SHIFT) => key(`Arrow${way}`, `Arrow${way}`, { Left: 37, Up: 38, Right: 39, Down: 40 }[way], modifiers);

try {
  // Rarely the first drag of a new window did not take place. If it happens again, this says why.
  await js(`window.heard=[];for(const t of ["blur","pointercancel","lostpointercapture","gotpointercapture","pointerout","pointerdown","pointermove","pointerup"])addEventListener(t,e=>heard.length<60&&heard.push([t,e.isTrusted?"":"made",e.pointerId,e.buttons,Math.round(e.clientX),Math.round(e.clientY),e.target.className||e.target.tagName||"window",Math.round(performance.now())].join(" ")),true)`);
  await closeToMouse(w);
  await js(`window.clicks=0;document.querySelector(".tabs").addEventListener("click",()=>clicks++)`);
  part("A tab is dragged along the row");
  check("thirty tabs that do not fit", await js(`(()=>{const e=document.querySelector(".tabs");return [e.children.length,e.scrollWidth>e.clientWidth]})()`), [30, true]);
  await down(tab("t1"));
  await to(await spot(tab("t3"), 10));
  if ((await inside()) !== "in") console.log(`     no drag; the page heard:\n${(await js(`heard`)).join("\n")}`);
  const [, , rightOf3] = await box(tab("t3"));
  const [leftOf4] = await box(tab("t4"));
  const seen = await mark();
  check("the mark stands between the two it would land between", seen && near(seen[0], (rightOf3 + leftOf4) / 2) && seen[2] === 3 && seen[3] > 30, true);
  check("while it is dragged the order is as it was, and nobody was told", [await order(), await told()], [START, []]);
  check("the dragged one is seen as such, with what stands on it", await js(`[...document.querySelectorAll("[data-order-moves]")].map(e=>e.innerText.replace(/\\s+/g," ").trim())`), ["Пробен магазин"]);
  check("the mouse is that of a drag", await js(`getComputedStyle(document.querySelector(".tabs")).cursor`), "grabbing");
  await up();
  check("let go, it stands there, and the caller was told the place", [await order(), await told()], ["overview t2 t3 t1 t4 t5", ["премести „Пробен магазин“ на място 4"]]);
  check("nothing of the drag is left on the page", await js(`[!!document.querySelector("[data-order-mark],[data-order-moves]"),document.documentElement.hasAttribute("data-order-drag")]`), [false, false]);
  check("a reader of the screen is told the place", await heard(), "„Пробен магазин“: място 4 от 30");
  await w.click(tab("t3"));
  check("the first press after a drag is a press", (await told()).at(-1), "избери „Архив“");
  await drag(tab("t1"), await spot(tab("t2"), -10));
  check("and back to the left", await order(), START);
  await drag(tab("t2"), await spot(tab("t5"), 10));
  check("what stands on it goes with it", [await order(), await js(`document.querySelector('${tab("t2")} .mark').innerText`)], ["overview t1 t3 t4 t5 t2", "? 2"]);

  await fresh();
  const presses = await js(`clicks`);
  await down(tab("t3"));
  await by(12, 0);
  check("over its own place there is no mark", [await inside(), await mark()], ["in", null]);
  await up();
  check("and let go there nothing happens, not even a press", [await order(), await told()], [START, []]);
  check("the row itself hears no press either", (await js(`clicks`)) - presses, 0);
  await js(`made.slow=true`);
  await drag(tab("t1"), await spot(tab("t3"), 10));
  check("a window that is late: the order is the old one until it gives another", [await order(), (await told()).length], [START, 1]);
  await sleep(1700);
  check("and then the new one", await order(), "overview t2 t3 t1 t4 t5");
  await fresh();
  await js(`made.refuses=true;document.querySelector("[data-order-words]").textContent=""`);
  await drag(tab("t1"), await spot(tab("t3"), 10));
  check("a window that refuses: nothing moves and no new place is said", [await order(), (await told()).length, await heard()], [START, 1, ""]);

  part("Esc, and outside the row");
  await fresh();
  await down(tab("t1"));
  await to(await spot(tab("t4"), 10));
  check("there is a mark before Esc", !!(await mark()));
  await key("Escape", "Escape", 27);
  check("Esc ends the drag at once", [await mark(), await inside(), await order()], [null, null, START]);
  await by(30, 0);
  check("the mouse goes on with the button held: no other drag", await inside(), null);
  await up();
  check("let go after Esc: nothing is moved and nothing is pressed", [await order(), await told()], [START, []]);
  await w.click(tab("t1"));
  check("the next press is a press", await told(), ["избери „Пробен магазин“"]);
  await fresh();
  await down(tab("t1"));
  await by(20, 0);
  await key("Escape", "Escape", 27);
  await up();
  check("Esc over its own place: letting go does not choose it", await told(), []);
  await fresh();
  await down(tab("t1"));
  await to(await spot(tab("t4"), 10));
  await by(0, 150);
  check("below the row there is no mark, and the mouse says so", [await mark(), await inside(), await js(`getComputedStyle(document.body).cursor`)], [null, "out", "no-drop"]);
  await by(0, -150);
  check("back over the row the mark is there again", [!!(await mark()), await inside()], [true, "in"]);
  await by(0, 150);
  await up();
  check("let go below the row: all as it was", [await order(), await told()], [START, []]);
  await down(tab("t1"));
  await to(await spot(step("s3")));
  await up();
  check("let go over the list: an item does not leave its row", [await order(), await list(), await told()], [START, "s1 s2 s3 s4 s5", []]);
  await down(tab("t1"));
  await to(await spot(tab("t4"), 10));
  await js(`dispatchEvent(new Event("blur"))`);
  check("another window comes in front: the drag is over", [await inside(), await order()], [null, START]);
  await up();
  check("and letting go does nothing", await told(), []);
  await down(tab("t1"));
  await to(await spot(tab("t4"), 10));
  await js(`dispatchEvent(new Event("blur"))`);
  // Let go over the other window: this one hears only that the mouse is back with no button held.
  await w.mouse(...(await spot(tab("t2"))));
  await w.click(tab("t2"));
  check("let go over another window, the next press is a press", [await order(), await told()], [START, ["избери „Училищен сайт“"]]);
  await fresh();
  await down(tab("t1"));
  await to(await spot(tab("t4"), 10));
  const [px, py] = await spot(tab("t4"), 10);
  for (const [type, buttons] of [["mousePressed", 3], ["mouseReleased", 1]]) await w.send("Input.dispatchMouseEvent", { type, x: px, y: py, button: "right", buttons, clickCount: 1 });
  await sleep(80);
  check("the right button during a drag opens no menu, and the drag goes on", [await js(`!!document.querySelector("[data-menu]")`), await inside()], [false, "in"]);
  await key("Escape", "Escape", 27);
  await up();
  await fresh();
  await down(tab("t1"));
  await to(await spot(tab("t4"), 10));
  await js(`made.tabs=made.tabs.filter(e=>e.id!=="t1")`);
  await by(5, 0);
  await up();
  check("the dragged one is closed meanwhile: the drag is over", [await inside(), await order(4), await told()], [null, "overview t2 t3 t4", []]);

  part("A press is still a press");
  await fresh();
  await w.click(tab("t3"));
  check("a press chooses", await told(), ["избери „Архив“"]);
  for (const [dx, dy] of [[4, 2], [-5, 1], [2, 9]]) {
    await fresh();
    await down(tab("t3"));
    await by(dx, dy, 3);
    const during = await inside();
    await up();
    check(`a hand that goes ${dx} along and ${dy} across still presses`, [during, await told(), await order()], [null, ["избери „Архив“"], START]);
  }
  await fresh();
  await down(tab("t3"));
  await by(5, 0, 5);
  const before = await inside();
  await by(1, 0, 1);
  check("the drag begins at the sixth point", [before, await inside()], [null, "in"]);
  await key("Escape", "Escape", 27);
  await up();
  await fresh();
  await down(tab("t3"));
  await by(3, 0, 2);
  await up();
  await w.send("Input.dispatchMouseEvent", { type: "mousePressed", x: (await spot(tab("t3")))[0] + 3, y: (await spot(tab("t3")))[1], button: "left", buttons: 1, clickCount: 2 });
  await by(2, 0, 2);
  await up(2);
  check("a double press with a hand that is not still", await told(), ["избери „Архив“", "избери „Архив“", "двойно натискане върху „Архив“"]);
  await fresh();
  await w.click(tab("t3"), "right");
  check("the right button opens the menu", await js(`[...document.querySelectorAll("[data-menu]")].map(e=>e.innerText.replace(/\\s+/g," ").trim())`), ["Избери", "Премести наляво Ctrl+Shift+←", "Премести надясно Ctrl+Shift+→"]);
  await key("Escape", "Escape", 27);
  await fresh();
  await w.click(`${tab("t3")} button`);
  check("the cross closes", [await told(), await order(5)], [["затвори „Архив“"], "overview t1 t2 t4 t5"]);
  await fresh();
  await down(`${tab("t3")} button`);
  await by(4, 3, 3);
  await up();
  check("the cross closes also with a hand that is not still", await told(), ["затвори „Архив“"]);
  await fresh();
  await down(`${tab("t3")} button`);
  await to(await spot(tab("t5"), 10));
  check("the cross does not begin a drag", [await inside(), await mark()], [null, null]);
  await up();
  check("and nothing is closed or moved by it", [await order(), (await told()).filter((t) => !t.startsWith("избери"))], [START, []]);

  part("With the keyboard");
  await fresh();
  await focus(tab("t2"));
  await arrow("Right");
  check("Ctrl+Shift+→ is one place on, and the keyboard stays with the tab", [await order(), await at()], ["overview t1 t3 t2 t4 t5", "t2"]);
  check("the place is said in Bulgarian", await heard(), "„Училищен сайт“: място 4 от 30");
  await arrow("Left");
  await arrow("Left");
  check("Ctrl+Shift+← is one place back", [await order(), await at()], ["overview t2 t1 t3 t4 t5", "t2"]);
  const all = (await told()).length;
  await arrow("Left");
  check("it does not go before the one that stays", [await order(), (await told()).length === all, await heard()], ["overview t2 t1 t3 t4 t5", true, "„Училищен сайт“ остава на място 2 от 30"]);
  await arrow("Right", 0);
  check("an arrow alone still goes to the next one", [await at(), await order()], ["t1", "overview t2 t1 t3 t4 t5"]);
  await arrow("Down");
  await arrow("Right", 2);
  await arrow("Right", 8);
  check("no other keys move a tab", await order(), "overview t2 t1 t3 t4 t5");
  await fresh();
  await focus(tab("t9"));
  for (let i = 0; i < 6; i++) await arrow("Right");
  const [, , end] = await box(tab("t9"));
  check("moved out of sight, it is brought into sight", [(await order(17)).split(" ").indexOf("t9"), end <= (await js(`innerWidth`)) && (await scrolled("tabs")) > 0], [15, true]);
  await fresh();
  await focus(step("s1"));
  await arrow("Down");
  check("in the list that stands: Ctrl+Shift+↓", [await list(), await at(), await heard()], ["s2 s1 s3 s4 s5", "s1", "„Чернова“: място 2 от 14"]);
  await arrow("Up");
  check("and Ctrl+Shift+↑", [await list(), await at()], ["s1 s2 s3 s4 s5", "s1"]);
  await fresh();
  await w.click(tab("t3"), "right");
  await w.click(`[data-menu="back"]`);
  check("„Премести наляво“ from the menu", [await order(), await told()], ["overview t1 t3 t2 t4 t5", ["премести „Архив“ на място 3"]]);
  await fresh();
  await w.click(tab("t1"), "right");
  check("the menu does not offer what cannot be", await js(`[...document.querySelectorAll("[data-menu]")].map(e=>e.dataset.menu)`), ["choose", "on"]);
  await key("Escape", "Escape", 27);

  part("The row goes on by itself");
  await fresh();
  const [rowLeft, rowTop, rowRight] = await box(".tabs");
  await down(tab("t2"));
  await to([rowRight - 6, rowTop + 18]);
  await sleep(300);
  const some = await scrolled("tabs");
  for (const until = Date.now() + 20_000; Date.now() < until; await sleep(100)) if (await js(`(()=>{const e=document.querySelector(".tabs");return e.scrollLeft+e.clientWidth>e.scrollWidth-1})()`)) break;
  await sleep(200);
  const all30 = await js(`[...document.querySelectorAll("[data-tab]")].at(-1).getBoundingClientRect().right<=innerWidth`);
  const stop = await scrolled("tabs");
  await sleep(200);
  check("near the right end it goes on, and stops at the last tab", [some > 0, all30, (await scrolled("tabs")) === stop], [true, true, true]);
  await to(await spot(tab("t29"), 25));
  await up();
  check("so a tab goes to a place that was hidden", [(await order(30)).endsWith("t29 t2"), await told()], [true, ["премести „Училищен сайт“ на място 30"]]);
  await down(tab("t2"));
  await to([rowLeft + 6, rowTop + 18]);
  await w.until(`document.querySelector(".tabs").scrollLeft<1`, 20_000);
  check("and near the left end back to the first", !!(await mark()));
  await up();
  check("it lands after „Общ преглед“, not before", await order(), "overview t2 t1 t3 t4 t5");
  await down(tab("t3"));
  await to([rowRight - 6, rowTop + 18]);
  await sleep(150);
  await key("Escape", "Escape", 27);
  const stopped = await scrolled("tabs");
  await sleep(300);
  check("after Esc the row stands", (await scrolled("tabs")) === stopped);
  await up();
  await fresh();
  const [, listTop, , listBottom] = await box(".steps");
  await down(step("s2"));
  await to([(await spot(step("s2")))[0], listBottom - 5]);
  await w.until(`(()=>{const e=document.querySelector(".steps");return e.scrollTop+e.clientHeight>=e.scrollHeight-2})()`);
  await sleep(100);
  const standing = await mark();
  check("a list that stands goes on too, with a mark that lies", standing && standing[3] === 3 && standing[2] > 200 && standing[1] > listTop && standing[1] <= listBottom, true);
  await up();
  check("and its item is the last", (await list(14)).endsWith("s14 s2"));

  part("What stays");
  await fresh();
  await down(tab("overview"));
  await to(await spot(tab("t3"), 10));
  check("the fixed one is not taken", [await inside(), await mark()], [null, null]);
  await up();
  await fresh();
  await focus(tab("overview"));
  await arrow("Right");
  check("nor moved by the keys", [await order(), await told()], [START, []]);
  await down(tab("t3"));
  await to(await spot(tab("overview"), -20));
  const [, , afterFirst] = await box(tab("overview"));
  check("the mark stands after it and not before", near((await mark())?.[0], afterFirst + 1), true);
  await up();
  check("and there the tab lands", await order(), "overview t3 t1 t2 t4 t5");
  await w.click(tab("overview"));
  check("a press on it is a press", (await told()).at(-1), "избери „Общ преглед“");

  part("Nothing else happens");
  await fresh();
  const [x, y] = await spot(tab("t3"));
  for (const items of [[{ mimeType: "text/plain", data: "чужд текст" }], [{ mimeType: "text/uri-list", data: "https://example.com/" }]]) {
    const data = { items, dragOperationsMask: 19 };
    for (const [type, dx] of [["dragEnter", 0], ["dragOver", 20], ["dragOver", 60]]) await w.send("Input.dispatchDragEvent", { type, x: x + dx, y, data });
    check(`${items[0].mimeType} over the row: no mark`, [await mark(), await inside()], [null, null]);
    await w.send("Input.dispatchDragEvent", { type: "drop", x: x + 60, y, data });
    await sleep(100);
    check("and dropped there it is not taken", [await order(), await told()], [START, []]);
  }
  const finger = async () => {
    await w.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: x + 80, y }] });
    for (let i = 1; i <= 8; i++) await w.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: x + 80 - i * 15, y }] });
    const seen = [await inside(), await mark(), (await scrolled("tabs")) > 0];
    await w.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    // The row goes on for a moment after a finger.
    await sleep(1500);
    return [...seen, await order()];
  };
  check("a finger scrolls the row and moves no tab", await finger(), [null, null, true, START]);
  await fresh();
  await js(`document.querySelector(".tabs").style.touchAction="none"`);
  check("nor in a row that a finger cannot scroll", await finger(), [null, null, false, START]);
  await js(`document.querySelector(".tabs").style.touchAction=""`);
  await fresh();
  const pen = (type, px, buttons) => w.send("Input.dispatchMouseEvent", { type, x: px, y, button: type === "mouseMoved" && !buttons ? "none" : "left", buttons, clickCount: 1, pointerType: "pen" });
  await pen("mouseMoved", x, 0);
  await pen("mousePressed", x, 1);
  for (let i = 1; i <= 8; i++) await pen("mouseMoved", x - i * 20, 1);
  const penned = [await inside(), !!(await mark())];
  await pen("mouseReleased", x - 160, 0);
  await sleep(100);
  check("a pen drags as the mouse does", [...penned, (await order()) !== START], ["in", true, true]);

  part("Colours and buttons");
  await fresh();
  const look = colours(w, check);
  for (const [name, theme] of THEMES) {
    await look.choose(name, theme);
    await down(tab("t1"));
    await to(await spot(tab("t3"), 10));
    await look.have("the mark", name, theme, [["[data-order-mark]", "backgroundColor", "accent"]]);
    await key("Escape", "Escape", 27);
    await up();
  }
  const buttons = forms(w, check, look.choose, "#app", SIGNS, []);
  await buttons.place("the trial window");

  if (!process.argv.includes("--no-times")) {
    part("Times, in milliseconds: a step of the drag with the layout, then until the frame is drawn");
    const middle = (l) => [...l].sort((a, b) => a - b)[Math.floor(l.length / 2)];
    for (let round = 0; round < 3; round++) {
      await fresh();
      await down(tab("t1"));
      await by(20, 0);
      const steps = await js(`(async()=>{
        const row=document.querySelector(".tabs"),b=row.getBoundingClientRect(),all=[];
        const frame=()=>new Promise(r=>requestAnimationFrame(()=>{const c=new MessageChannel();c.port1.onmessage=()=>r();c.port2.postMessage(0)}));
        for(let i=0;i<60;i++){
          await frame();
          const t=performance.now();
          row.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,pointerType:"mouse",buttons:1,clientX:b.left+60+(b.width-120)*i/60,clientY:b.top+18}));
          row.getBoundingClientRect();
          const work=performance.now()-t;
          await frame();all.push([work,performance.now()-t]);
        }
        return all})()`);
      const during = await inside();
      await key("Escape", "Escape", 27);
      await up();
      console.log(`     ${steps.length} steps, ${during === "in" ? "in a drag" : "NOT IN A DRAG"}: ${[0, 1].map((n) => `${middle(steps.map((s) => s[n])).toFixed(2)} (${Math.max(...steps.map((s) => s[n])).toFixed(2)})`).join(" / ")}`);
    }
    part("The processor, seconds of it in five seconds, the window with all its processes");
    // WebView2 has work of its own in the first minutes after a start.
    const busy = () => family(w.pid).reduce((sum, p) => sum + p.busy, 0);
    const five = async (act) => {
      const [from, t] = [busy(), Date.now()];
      while (Date.now() - t < 5000) await act();
      const took = busy() - from;
      return ((took / (Date.now() - t)) * 5000).toFixed(2);
    };
    let calm;
    for (let i = 0; i < 40; i++) if (Number((calm = await five(() => sleep(500)))) < 0.1) break;
    console.log(`     at rest before the drags: ${calm}`);
    for (let round = 0; round < 3; round++) {
      await fresh();
      await down(tab("t1"));
      await by(20, 0);
      let way = 1;
      const drags = await five(() => by((way = -way) * -300, 0, 20));
      await key("Escape", "Escape", 27);
      await up();
      await w.mouse(400, 700);
      await sleep(3000);
      console.log(`     a drag there and back without a stop: ${drags}; at rest after it: ${await five(() => sleep(500))}`);
    }
  }
  check("no error on the page", w.problems, []);
} catch (why) {
  failed++;
  console.log(`FAIL the trial stopped: ${why.stack}`);
  console.log(w.problems.join("\n"));
} finally {
  const processes = family(w.pid);
  await w.close();
  check("nothing of the window is left running", (await left(processes)).map((p) => p.name), []);
}
console.log(`\n${passed} ok, ${failed} failed`);
process.exitCode = failed ? 1 : 0;
