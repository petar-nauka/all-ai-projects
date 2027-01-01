// What the person is about to press stays where it is, and a request is read before it is answered.
// `npm run trial:still`. The place of the buttons is written down at every frame, from the first one
// on which they are there, and it may have one value only. The window is real; Claude Code is played by the
// stand-in. With a folder as an argument the pictures of the window are kept there.
import { resolve } from "node:path";
import { counter, hands } from "./hands.mjs";
import { family, left, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const { count, check } = counter();
const q = JSON.stringify;
const LONG = "не сега, първо ми покажи какво стои в него и защо трябва да се сменя, а после ще реша дали да го запишеш, и как да се казва";

let w;
try {
  w = await open(pictures);
  let h = hands(w);
  const box = (selector) => w.js(`(()=>{const r=document.querySelector(${q(selector)})?.getBoundingClientRect();return r&&{top:Math.round(r.top),bottom:Math.round(r.bottom),left:Math.round(r.left),right:Math.round(r.right)}})()`);
  /** Writes down where these stand at each frame, until `written` is asked for: each new place once. */
  const watch = (selectors) => w.js(`(()=>{const seen=window.seenPlaces=[];window.watches=true;(function look(){if(!window.watches)return;
    const at=${q(selectors)}.map(s=>{const e=document.querySelector(s);if(!e)return null;const r=e.getBoundingClientRect();return [Math.round(r.left),Math.round(r.top)]});
    if(!at.includes(null)&&JSON.stringify(seen.at(-1))!==JSON.stringify(at))seen.push(at);requestAnimationFrame(look)})()})()`);
  const written = () => w.js(`(async()=>{await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));window.watches=false;return window.seenPlaces})()`);
  const size = async (width, height) => {
    await w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 0, mobile: false });
    await w.until(`innerWidth===${width}`);
  };
  const theme = (which) => w.js(`document.documentElement.style.colorScheme=${q(which)}`);
  const beside = (a, b) => a.top < b.bottom && b.top < a.bottom;

  /** The words stand after what is asked and with the button that they go with, and nothing moves by them. */
  async function words(card, asked, button, buttons, name) {
    const [read, field, press, whole] = [await box(asked), await box("[data-do=words]"), await box(button), await box(card)];
    check(`${name}: what is asked is read first, and the words stand after it`, [field.top >= read.bottom, field.bottom <= whole.bottom && field.top >= whole.top], [true, true]);
    check(`${name}: they stand beside the button that they go with`, beside(field, press), true);
    await watch(buttons);
    await w.click("[data-do=words]");
    await w.insert(LONG);
    await w.key("KeyZ", "z", 90);
    await w.click(".write textarea");
    check(`${name}: nothing moves when they are used`, (await written()).length, 1);
    check(`${name}: and they are there`, await w.js(`document.querySelector("[data-do=words]").value`), LONG);
  }

  console.log("The words with a refusal");
  await size(900, 800);
  const allow = await h.begin("allow", "запиши файла");
  await h.able("[data-do=accept]");
  const three = ["accept", "decline", "cancel"].map((name) => `[data-request] [data-do=${name}]`);
  await words("[data-request]", "[data-request] .raw", three[1], three, "a request");
  for (const how of ["light", "dark"]) {
    await theme(how);
    await w.picture(`still-1-request-${how}`);
  }
  await theme("");
  // As wide as the half of a window, and lower than its parts.
  for (const [width, height] of [[560, 800], [420, 700], [900, 420]]) {
    await size(width, height);
    await w.js(`document.querySelector("[data-do=words]").value="",document.querySelector("[data-do=words]").dispatchEvent(new Event("input",{bubbles:true}))`);
    const at = `${width} by ${height}`;
    // In a low panel the whole request, which was said in words already, is after the buttons.
    check(`${at}: the words stand after what is asked`, (await box("[data-do=words]")).top >= (await box("[data-request] > .raw")).top || (await box("[data-do=words]")).top >= (await box("[data-request] pre")).bottom, true);
    await watch(three);
    await w.click("[data-do=words]");
    await w.insert(LONG);
    check(`${at}: nothing moves when they are used`, (await written()).length, 1);
    const all = [await box("[data-do=words]"), ...(await Promise.all(three.map(box)))];
    check(`${at}: everything is in sight`, all.map((one) => one.top >= 0 && one.bottom <= height && one.left >= 0 && one.right <= width), all.map(() => true));
    check(`${at}: nothing lies over anything`, all.some((a, n) => all.some((b, m) => n < m && beside(a, b) && a.left < b.right && b.left < a.right)), false);
    await w.picture(`still-2-request-${width}-${height}`);
  }
  await size(900, 800);
  await h.press("decline");
  await h.last(allow, "done");
  check("„Откажи“ gives Claude the words", h.answers(allow)[0].response.message, LONG);

  await h.begin("question", "питай ме");
  await h.appears("[data-question]");
  await words("[data-question]", "[data-question] fieldset:last-of-type", "[data-do=refuse-question]", ["[data-do=reply]", "[data-do=refuse-question]"], "a question");
  await w.js(`document.querySelectorAll("[data-question] fieldset").forEach(f=>f.querySelector("input").click())`);
  await h.able("[data-do=reply]");
  await w.click("[data-do=words]");
  await w.key("Enter", "Enter", 13);
  check("Enter in the words answers nothing, also when every question has its answer", await h.has("[data-question]"), true);
  for (const how of ["light", "dark"]) {
    await theme(how);
    await w.picture(`still-3-question-${how}`);
  }
  await theme("");
  await h.begin("odd", "нещо ново");
  await h.appears("[data-do=cannot]");
  check("one that has no answer here: its button stands after what is asked", (await box("[data-do=cannot]")).top >= (await box(".dock .card details")).bottom, true);
  await w.picture("still-4-cannot");

  console.log("The question of „Спри процеса“");
  const yes = ["[data-do=end-yes]", "[data-do=end-no]"];
  const has = (text) => w.js(`document.querySelector("[role=alertdialog]")?.innerText.includes(${q(text)})`);
  const steady = await h.begin("steady", "работи");
  await h.reads("още");
  // So narrow that each sentence of the question takes a line of its own.
  await size(520, 800);
  await watch(yes);
  await h.press("end");
  await h.appears(yes[0]);
  check("it says that the turn ends too", await has("Текущият ход се прекъсва"));
  await w.picture("still-5-turn");
  await h.last(steady, "done");
  await w.until(`document.querySelector(".panel[data-turn=none]")`);
  check("and says it no more when the turn is over", await has("Текущият ход се прекъсва"), false);
  check("nothing moved by that", (await written()).length, 1);
  await h.press("end-no");
  await h.goes(yes[0]);

  await h.go(allow);
  await h.say("пак");
  await w.js(`document.querySelector("[data-do=end]").click()`);
  await watch(yes);
  await h.appears("[data-request]");
  check("a request that came meanwhile is told in it", await has("Без отговор остават искания: 1."));
  check("nothing moved by that either", (await written()).length, 1);
  await h.press("end-no");
  await h.able("[data-do=decline]");
  await h.press("decline");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);

  await h.draw("дълга.png", "image/png", 8200, 8);
  await h.paste("дълга.png");
  await h.appears(".pictures li");
  await watch(yes);
  await h.press("end");
  await h.appears(yes[0]);
  await h.press("say");
  await h.appears(".panel [role=alert]");
  check("something that went wrong meanwhile is said, in sight", [(await h.text(".panel [role=alert]")).includes("8000"), await w.js(`document.querySelector(".panel [role=alert]").checkVisibility()`)], [true, true]);
  check("and it does not move the question", (await written()).length, 1);
  await w.picture("still-6-trouble");
  await h.press("detach");
  await h.press("end-no");
  await size(900, 800);

  console.log("The same right after „Продължи“");
  const everyone = family(w.pid);
  const { place } = w;
  check("no error on the page", w.problems, []);
  await w.close(false, true);
  check("nothing of the window is left", await left(everyone), []);
  const tabs = h.keys;
  for (const own of [false, true]) {
    const name = own ? "with the line of the window" : "with the line of the panel";
    w = await open(pictures, place, { DESK_CLAUDE_TRIAL_FRESH: "" });
    h = hands(w);
    for (const [n, key] of tabs) h.keys.set(n, key);
    await size(900, 800);
    if (own) await w.js(`document.querySelector("#own").checked||document.querySelector("#own").click()`);
    await h.go(steady);
    if (own) await w.js(`document.querySelector("[data-own=details]").click()`);
    await h.appears("[data-do=go-on]");
    const end = own ? "[data-own=end]" : "[data-do=end]";
    // The page itself presses, as soon as the button is there: no hand is quicker.
    const seen = await w.js(`(async()=>{const from=()=>!!document.querySelector(".panel [data-is=from]");const seen=[];let asked=false,was=false;
      document.querySelector("[data-do=go-on]").click();
      for(const at=performance.now();performance.now()-at<3000;){await new Promise(requestAnimationFrame);const b=document.querySelector(${q(end)});
        if(!asked&&b){b.click();asked=true}const e=document.querySelector("[data-do=end-yes]");if(!e)continue;was||=from();
        const y=Math.round(e.getBoundingClientRect().top);if(seen.at(-1)!==y)seen.push(y)}return {seen,was,is:from()}})()`);
    console.log(`     ${name}: ${seen.seen.map((y) => `${y} px`).join(", ")}`);
    check(`${name}: the line about the earlier conversation went while the question stood there`, [seen.was, seen.is], [true, false]);
    check(`${name}: and the question did not move`, seen.seen.length, 1);
    await w.picture(`still-7-${own ? "own" : "panel"}`);
    await h.press("end-no");
    check("no error on the page", w.problems, []);
    const rest = family(w.pid);
    await w.close(false, !own);
    check("nothing of the window is left", await left(rest), []);
  }
} catch (e) {
  count.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
console.log(count.failed ? `${count.failed} of ${count.all} failed` : `all ${count.all} passed`);
process.exit(count.failed ? 1 : 0);
