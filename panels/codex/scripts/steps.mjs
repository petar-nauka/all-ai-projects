// The work of a turn in one line, the message that waits for its end and a passage quoted in the
// next one, in the built trial window: `npm run trial:steps`. With a folder as an argument the
// pictures of the window are kept there. Codex is played by the stand-in, and the clipboard of
// Windows is not touched.
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { colours } from "../../terminal/scripts/colours.mjs";
import { family, left, open, sleep } from "./window.mjs";
import { NAME } from "../../../words/both.ts";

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
const appears = (selector, patience) => w.until(`document.querySelector(${q(selector)})`, patience);
const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
const enter = (modifiers) => w.key("Enter", "Enter", 13, modifiers);
const draft = () => w.js(`document.querySelector(".write textarea").value`);
const quietly = () => w.until(`document.querySelector(".panel").dataset.turn==="none"`, 90_000);
const works = () => appears(".panel[data-turn=works]");
const press = async (name) => {
  await w.until(`document.querySelector("[data-do=${name}]")?.disabled===false`);
  await w.click(`[data-do=${name}]`);
};
/** What stands above the line of writing. */
const standing = () => text("[data-is=queue] [role=status]");
const waits = (words) => w.until(`document.querySelector("[data-is=queue] [role=status]")?.innerText.includes(${q(words)})`, 60_000);
const empty = () => w.until(`document.querySelector(".panel")&&!document.querySelector("[data-is=queue] li")`, 60_000);

async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await appears(".panel[data-ready=true]");
  await w.click(".write textarea");
}
async function say(line) {
  await w.click(".write textarea");
  await w.insert(line);
  await enter();
}
async function queue(line) {
  await w.click(".write textarea");
  await w.insert(line);
  await press("queue");
  await appears("[data-is=queue] li");
}
/** What the stand-in of this tab was asked, in order: the words of each turn and of each addition. */
function asked(n, method = "turn/start") {
  const homes = join(w.place, "homes");
  const key = readdirSync(homes).sort((a, b) => a - b)[n - 1];
  return readFileSync(join(readFileSync(join(homes, key), "utf8"), "record.jsonl"), "utf8")
    .split("\n")
    .filter((l) => l.startsWith("client "))
    .map((l) => JSON.parse(l.slice(7)))
    .filter((m) => m.method === method)
    .map((m) => m.params.input?.[0]?.text);
}
/** Whether the disk has this message on the queue of a tab. */
function onDisk(words) {
  const kept = join(w.place, "kept");
  const queues = readdirSync(kept, { recursive: true }).filter((name) => /queue$/.test(name));
  return queues.some((name) => {
    try {
      return readFileSync(join(kept, name), "utf8").includes(words);
    } catch {
      return false; // It went while it was looked for.
    }
  });
}
/** The tree that WebView2 gives to a screen reader. */
const heard = async () =>
  (await w.send("Accessibility.getFullAXTree")).nodes.filter((n) => !n.ignored).map((n) => ({ role: n.role?.value, name: n.name?.value ?? "", ...Object.fromEntries((n.properties ?? []).map((p) => [p.name, p.value.value])) }));
const button = async (name) => (await heard()).find((n) => n.role === "button" && n.name.startsWith(name));
/** Closes the window and opens it again on the same data. */
async function again(hard) {
  await w.close(hard, true);
  w = await open(pictures, w.place, { DESK_CODEX_TRIAL_FRESH: "" });
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await appears(".panel");
}
/** Light of a colour as it is on the screen, and the contrast of two of them. */
const CONTRAST = `(()=>{const c=document.createElement("canvas").getContext("2d",{willReadFrequently:true});
  const rgb=v=>{c.clearRect(0,0,1,1);c.fillStyle=v;c.fillRect(0,0,1,1);return [...c.getImageData(0,0,1,1).data]};
  const light=v=>{const [r,g,b]=rgb(v).map(x=>(x/=255)<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
  const under=e=>{for(;e;e=e.parentElement){const v=getComputedStyle(e).backgroundColor;if(rgb(v)[3]===255)return light(v)}return 1};
  window.contrast=(selector)=>{const e=document.querySelector(selector),a=light(getComputedStyle(e).color),b=under(e);return Math.round((Math.max(a,b)+.05)/(Math.min(a,b)+.05)*100)/100}})()`;
/** Selects these words of an answer with the mouse. */
async function select(from, to = from) {
  const [a, b] = await w.js(`(()=>{
    const range=document.createRange();
    const at=(words,end)=>{const walk=document.createTreeWalker(document.querySelector(".list"),NodeFilter.SHOW_TEXT);
      let found;for(let n;(n=walk.nextNode());)if(n.data.includes(words)&&n.parentElement.closest(".answer"))found=n;
      found.parentElement.scrollIntoView({block:"center"});
      const i=found.data.indexOf(words)+(end?words.length:0);range.setStart(found,i);range.setEnd(found,i);return ()=>{range.setStart(found,i);range.setEnd(found,i);const b=range.getBoundingClientRect();return [b.x+(end?1:0),b.y+b.height/2]}};
    const both=[at(${q(from)},false),at(${q(to)},true)];return both.map(f=>f())})()`);
  const mouse = (type, [x, y], buttons) => w.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
  await mouse("mousePressed", a, 1);
  await mouse("mouseMoved", b, 1);
  await mouse("mouseReleased", b, 0);
  await appears("[data-do=quote]");
  return w.js("String(getSelection())");
}

try {
  w = await open(pictures);
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await w.send("Emulation.setDeviceMetricsOverride", { width: 900, height: 1000, deviceScaleFactor: 1, mobile: false });

  console.log("A long turn with ten steps, and a message that waits for its end");
  await begin("steps");
  await say("подреди снимките");
  const since = Date.now();
  await works();
  check("two ways to write to it", [await text("[data-do=add]"), await text("[data-do=queue]")], ["Добави сега", "На опашка"]);
  await queue("направи същото и за декември");
  check("the line is free", await draft(), "");
  check("it is above the line, and says when it goes", [await all("[data-is=queue] .words"), await standing()], [["направи същото и за декември"], "На опашка: 1 съобщение. Тръгва само, когато ходът свърши добре."]);
  check("whole in its tip", await w.js(`document.querySelector("[data-is=queue] .words").title`), "направи същото и за декември");
  check("while one waits there is no place for a second", [await has("[data-do=queue]"), await text("[data-do=add]")], [false, "Добави сега"]);
  await w.until(`document.querySelectorAll(".list [data-kind=command], .list .step").length>0||document.querySelector(".list").innerText.includes("каталог.md")`, 30_000);
  check("a turn that goes on is not folded", await has("[data-do=work]"), false);
  check("and nothing has gone yet", asked(1), ["подреди снимките"]);
  await appears("[data-do=work]", 60_000);
  const took = Math.round((Date.now() - since) / 1000);
  const line = await text("[data-do=work]");
  const [, seconds] = /^▸ Работа: (\d+) с, 10 стъпки$/.exec(line) ?? [];
  check(`ten steps are one line with the time that was measured: ${line}, on this clock ${took} s`, Math.abs(Number(seconds) - took) <= 2);
  await empty();
  await works();
  check("the message goes by itself, once, as a turn of its own", [asked(1), asked(1, "turn/steer")], [["подреди снимките", "направи същото и за декември"], []]);
  check("it stands in the conversation as every other", (await all(".person")).at(-1), "направи същото и за декември");
  check("the answer of the first turn is seen", (await text(".list")).includes("Готово. Двете снимки от морето"));

  console.log("Folded and open, with the mouse, the keys and for a screen reader");
  check("folded is heard", (({ name, expanded }) => [/^Работа: \d+ с, 10 стъпки$/.test(name), expanded])(await button("Работа")), [true, false]);
  const words = (await heard()).filter((n) => n.role === "StaticText").map((n) => n.name);
  const after = (one) => words.filter((_, n) => words[n - 1] === one);
  check("who speaks is heard before the words of the person", after("Ти каза:"), ["подреди снимките", "направи същото и за декември"]);
  check("and before those of Codex", after("Codex каза:").some((one) => one.startsWith("Готово. Двете снимки от морето")) || after("Codex каза:"));
  check("and it is not on the screen", await w.js(`[".person",".answer"].map((one)=>{const s=getComputedStyle(document.querySelector(".list "+one),"::before");return [s.position,s.width,s.height,s.clipPath].join(" ")})`), Array(2).fill("absolute 1px 1px inset(50%)"));
  const seen = () => w.js(`document.querySelector(".list").innerText.includes("море-1.jpg .\\\\")`);
  check("the steps are not seen", await seen(), false);
  await press("work");
  await appears("[data-do=work][aria-expanded=true]");
  check("a press opens it, in the same place", [await seen(), (await button("Работа")).expanded], [true, true]);
  await enter();
  await appears("[data-do=work][aria-expanded=false]");
  check("Enter closes it", await seen(), false);

  await queue("и една снимка за корицата");
  await w.js(`document.querySelector(".list").scrollTop=1e6`);
  await w.until(`document.querySelectorAll("[data-do=work]").length===2`, 60_000);
  await works();
  await queue("после ми кажи какво е останало");
  const c = colours(w, check);
  await w.js(CONTRAST);
  for (const theme of ["light", "dark"]) {
    await c.choose("modern", theme);
    for (const [height, name] of [[1420, "1-two-folded-one-open"], [560, "2-queue"]]) {
      await w.send("Emulation.setDeviceMetricsOverride", { width: 900, height, deviceScaleFactor: 1, mobile: false });
      await w.until(`innerHeight===${height}`);
      await w.js(`new Promise((r)=>{document.querySelector(".list").scrollTop=1e6;requestAnimationFrame(()=>requestAnimationFrame(r))})`);
      await w.picture(`${name}-${theme}`);
    }
  }
  check("while it goes on: two folded and one open", [await w.js(`document.querySelectorAll("[data-do=work]").length`), asked(1).length], [2, 3]);
  for (const look of ["modern", "2026", "today"])
    for (const theme of ["light", "dark"]) {
      await c.choose(look, theme);
      const now = await w.js(`["[data-do=work]","[data-is=queue] [role=status]","[data-is=queue] .words","[data-do=queue-now]","[data-do=queue-change]","[data-do=queue-off]"].map((s)=>contrast(s))`);
      check(`${look}, ${theme}: every text of them is read, ${Math.min(...now)} to 1 or more`, Math.min(...now) >= 4.5);
    }
  await c.choose("modern", "light");
  for (const width of [420, 600]) {
    await w.send("Emulation.setDeviceMetricsOverride", { width, height: 640, deviceScaleFactor: 1, mobile: false });
    await w.until(`innerWidth===${width}`);
    check(`at ${width} nothing is wider than the panel, and the three buttons are in sight`, await w.js(`(()=>{const p=document.querySelector(".panel").getBoundingClientRect();return [document.querySelector(".write").scrollWidth<=document.querySelector(".write").clientWidth,[...document.querySelectorAll("[data-is=queue] button")].filter(e=>{const b=e.getBoundingClientRect();return b.left>=p.left&&b.right<=p.right+1&&b.bottom<=innerHeight&&b.height>0}).length]})()`), [true, 3]);
  }
  await w.picture("3-queue-narrow");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 900, height: 1000, deviceScaleFactor: 1, mobile: false });

  console.log("What the person does with it");
  await w.click(".write textarea");
  await w.insert("и къде е");
  await press("queue-change");
  await empty();
  check("back into the line, before what was typed there", await draft(), "после ми кажи какво е останало\nи къде е");
  await enter(2);
  await appears("[data-is=queue] li");
  check("Ctrl+Enter puts it on the queue", [await draft(), asked(1).length, asked(1, "turn/steer").length], ["", 3, 0]);
  check("both rows of it are in the tip, and one on the page", await w.js(`(()=>{const e=document.querySelector("[data-is=queue] .words");return [e.title,e.getClientRects().length===1&&e.clientHeight<30]})()`), ["после ми кажи какво е останало\nи къде е", true]);
  const names = (await heard()).filter((n) => n.role === "button").map((n) => n.name);
  check("each button says what it does", ["Изпрати сега", "Промени", "Махни"].every((n) => names.includes(n)));
  check("how many wait is heard", (await heard()).some((n) => n.name.startsWith("На опашка: 1 съобщение")));
  await press("queue-now");
  await empty();
  await w.until(`document.querySelectorAll("[data-middle=true]").length===1`);
  check("„Изпрати сега“ gives it to the turn that goes on", [asked(1, "turn/steer"), asked(1).length], [["после ми кажи какво е останало\nи къде е"], 3]);
  await queue("това не ми трябва");
  await press("queue-off");
  await empty();
  check("„Махни“ takes it off", [await draft(), asked(1).length, asked(1, "turn/steer").length], ["", 3, 1]);

  console.log("A message that stays after a stop");
  await queue("второ");
  await press("stop");
  await waits("Не е изпратено: ходът беше спрян. Чака теб.");
  await quietly();
  check("the turn that was cut is not folded", await w.js(`document.querySelectorAll("[data-do=work]").length`), 2);
  await w.picture("4-stays-after-a-stop");
  await say("нещо друго");
  await works();
  check("another turn does not take it", [asked(1).slice(3), await standing()], [["нещо друго"], "На опашка: 1 съобщение. Не е изпратено: ходът беше спрян. Чака теб."]);
  await press("stop");
  await quietly();
  await press("queue-now");
  await empty();
  await works();
  check("a press sends it", asked(1).slice(3), ["нещо друго", "второ"]);
  await press("stop");
  await quietly();

  console.log("A turn that fails in the middle");
  await begin("steps-fail");
  await say("подреди снимките");
  await works();
  await queue("второ");
  await waits("Не е изпратено: ходът завърши с грешка. Чака теб.");
  await quietly();
  check("its steps and the error are seen, and nothing is folded", [await has("[data-do=work]"), (await text(".list")).includes("Get-Content .\\каталог.md"), /the limit is reached|грешка/.test(await text(".list"))], [false, true, true]);
  check("nothing went", asked(2), ["подреди снимките"]);
  await w.picture("5-failed-in-the-middle");

  console.log("A request that waits, and one that was refused");
  await begin("steps-words");
  await say("ask-command");
  await appears("[data-request]");
  await queue("здравей");
  check("while the request waits the message waits too", asked(3), ["ask-command"]);
  await w.until(`document.querySelector("[data-do=decline]")?.disabled===false`);
  await press("decline");
  await w.until(`document.querySelectorAll(".person").length===2`);
  await quietly();
  check("the turn ended well, and the message went", asked(3), ["ask-command", "здравей"]);
  check("what was refused is not folded away", [await has("[data-do=work]"), (await text(".list")).includes("стари-снимки")], [false, true]);

  console.log("After the closing of the program");
  for (const hard of [false, true]) {
    const how = hard ? "after a sudden end" : "after the cross";
    await say("wait");
    await works();
    await queue("само веднъж");
    const was = asked(3).length;
    await again(hard);
    await waits(`Не е изпратено: ${NAME} беше затворен преди края на хода. Чака теб.`);
    check(`${how} it is there, and not sent`, [await all("[data-is=queue] .words"), asked(3).length, onDisk("само веднъж")], [["само веднъж"], was, true]);
    await press("go-on");
    await appears(".panel[data-ready=true]");
    await say("здравей пак");
    await w.until(`document.querySelector(".list").innerText.includes("здравей пак")`);
    await quietly();
    check(`${how} neither the return nor another turn sends it`, asked(3).filter((one) => one === "само веднъж").length, hard ? 1 : 0);
    const people = await w.js(`document.querySelectorAll(".person").length`);
    await press("queue-now");
    await empty();
    // Off the queue is not yet sent: the page waits for the answer of the bridge in between.
    await w.until(`document.querySelectorAll(".person").length===${people + 1}`);
    await quietly();
    check(`${how} a press does, once`, asked(3).filter((one) => one === "само веднъж").length, hard ? 2 : 1);
    for (let i = 0; onDisk("само веднъж") && i < 200; i++) await sleep(50);
    check(`${how} the disk has it on the queue no more`, onDisk("само веднъж"), false);
  }
  await w.send("Emulation.setDeviceMetricsOverride", { width: 900, height: 1000, deviceScaleFactor: 1, mobile: false });

  console.log("A passage in the next message");
  await say("steps");
  await works().catch(() => {});
  await quietly();
  await w.until(`document.querySelector(".list").innerText.includes("Нищо не съм изтрил.")`);
  const before = asked(3).length;
  await w.click(".write textarea");
  await w.insert("За това: да.");
  for (let i = 0; i < 4; i++) await w.key("ArrowLeft", "ArrowLeft", 37);
  check("with the mouse", await select("За това ми стига", "един ред:"), "За това ми стига един ред:");
  const quote = await button("Цитирай");
  check("the button is heard, with its key", [quote?.name, quote?.keyshortcuts], ["Цитирай", "Control+Shift+Q"]);
  check("it stands by what is selected", await w.js(`(()=>{const b=document.querySelector("[data-do=quote]").getBoundingClientRect(),r=getSelection().getRangeAt(0).getBoundingClientRect();return Math.abs(b.top-r.bottom)<12&&Math.abs(b.left-r.right)<12})()`));
  await w.js(CONTRAST);
  const d = colours(w, check);
  for (const look of ["modern", "2026", "today"])
    for (const theme of ["light", "dark"]) {
      await d.choose(look, theme);
      await select("За това ми стига", "един ред:");
      const now = await w.js(`contrast("[data-do=quote]")`);
      check(`${look}, ${theme}: „Цитирай“ is read, ${now} to 1`, now >= 4.5);
    }
  await d.choose("modern", "light");
  await select("За това ми стига", "един ред:");
  await w.picture("6-quote-button");
  await press("quote");
  await goes("[data-do=quote]");
  check("at the caret, and what was typed stays", await draft(), "За това:\n> За това ми стига един ред:\n\n да.");
  check("the keyboard is in the line, and nothing is sent", [await w.js(`document.activeElement===document.querySelector(".write textarea")`), asked(3).length, asked(3, "turn/steer").length], [true, before, 0]);
  await w.key("KeyA", "a", 65, 2);
  await w.key("Delete", "Delete", 46);
  await select("Move-Item .\\снимки\\сняг", "сняг-*.jpg");
  await w.key("KeyQ", "Я", 81, 10);
  await w.until(`document.querySelector(".write textarea").value`);
  check("with the key, and code stays code", await draft(), "> ```powershell\n> Move-Item .\\снимки\\сняг-*.jpg\n> ```\n\n");
  for (const theme of ["light", "dark"]) {
    await d.choose("modern", theme);
    await w.picture(`7-quotation-in-the-line-${theme}`);
  }
  await d.choose("modern", "light");
  // The caret stands behind the quotation: one goes on writing at once.
  await w.insert("Направи го.");
  await enter();
  await w.until(`document.querySelectorAll(".person").length&&[...document.querySelectorAll(".person")].at(-1).innerText.includes("Направи го.")`);
  await quietly();
  check("it goes only with a press, with the quotation in it", asked(3).at(-1), "> ```powershell\n> Move-Item .\\снимки\\сняг-*.jpg\n> ```\n\nНаправи го.");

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
