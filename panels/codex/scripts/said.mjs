// The search in what was said, in the built trial window: `npm run trial:said`. With a folder as an
// argument the pictures of the window and the times are kept there. The kept conversations are those
// of `trial/src-tauri/src/said.rs`. Codex is played by the stand-in. The clipboard of Windows is
// not touched and no browser is opened.
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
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
const q = JSON.stringify;
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const all = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
const [enter, escape, down, up] = [["Enter", 13], ["Escape", 27], ["ArrowDown", 40], ["ArrowUp", 38]].map(([name, number]) => () => w.key(name, name, number));
const servers = () => family(w.pid).filter((p) => p.name === "desk-codex-stand-in.exe").length;
async function noServers() {
  for (let i = 0; i < 40 && servers(); i++) await sleep(250);
  return servers();
}
const size = (width, height) => w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
const seen = (selector) =>
  w.js(`(()=>{const e=document.querySelector(${q(selector)});if(!e)return false;const b=e.getBoundingClientRect();const o=document.elementFromPoint(b.x+b.width/2,b.y+Math.min(b.height/2,10));return b.top>=0&&b.top<innerHeight&&(e===o||e.contains(o))})()`);
const now = () => w.js(`(()=>{const e=document.activeElement;return e.dataset.said??e.dataset.do??e.dataset.is??e.tagName})()`);
const choose = (one) => w.js(`(()=>{const s=[...document.querySelectorAll(".look select")].find((e)=>[...e.options].some((o)=>o.value==="${one}"));s.value="${one}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
const words = () => all("[data-said] .passage");
const marks = () => w.js(`[...document.querySelectorAll("[data-said] mark")].map(e=>e.textContent)`);
const drawn = (name) => w.js(`[...(CSS.highlights.get("${name}")??[])].map(String)`);
const says = () => text("[data-is=said-says]");
/** The passage stands in sight in what is read. */
const inSight = () =>
  w.js(`(()=>{const r=[...CSS.highlights.get("desk-said-here")][0]?.getBoundingClientRect(),l=document.querySelector("[data-is=said-reading] .list").getBoundingClientRect();return !!r&&r.height>0&&r.top>=l.top&&r.bottom<=l.bottom})()`);
/** Light of a colour as it is on the screen, over all grounds under it, and the contrast of a text
 * with its ground. `drawn` is the name of the marks that are drawn on it. */
const LIGHT = `(()=>{const c=document.createElement("canvas").getContext("2d",{willReadFrequently:true});c.canvas.width=c.canvas.height=1;
  const light=(colours)=>{c.fillStyle="#000";c.fillRect(0,0,1,1);for(const one of colours){c.fillStyle=one;c.fillRect(0,0,1,1)}const [r,g,b]=[...c.getImageData(0,0,1,1).data].slice(0,3).map(v=>{v/=255;return v<=.04045?v/12.92:((v+.055)/1.055)**2.4});return .2126*r+.7152*g+.0722*b};
  window.contrast=(e,drawn)=>{const of=getComputedStyle(e,drawn?"::highlight("+drawn+")":undefined);const under=[];for(let p=e;p;p=p.parentElement)under.unshift(getComputedStyle(p).backgroundColor);if(drawn)under.push(of.backgroundColor);const a=light([...under,of.color]),b=light(under);return Math.round((Math.max(a,b)+.05)/(Math.min(a,b)+.05)*100)/100}})()`;

let tab = 0;
async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await appears(".panel[data-ready=true]");
}
async function turn(words) {
  const before = await w.js(`document.querySelectorAll(".person").length`);
  await w.click(".write textarea");
  await w.insert(words);
  await enter();
  await w.until(`document.querySelectorAll(".person").length>${before}&&document.querySelector(".panel[data-turn=none]")`);
}
async function list() {
  await w.click("[data-do=past]");
  await w.until(`document.querySelector("[data-is=past-rows][aria-busy=false]")`);
  await w.click("[data-do=by-said]");
  await appears("[data-is=said-rows]");
}
/** Types these words, and waits for the end of the search. */
async function look(words) {
  await w.click("[data-is=past-find]");
  await w.key("KeyA", "a", 65, 2);
  await w.insert(words);
  // What stood there before goes with the first part of the new one.
  await w.js(`window.asked=${q(words)}`);
  await w.until(`document.querySelector("[data-is=said-rows]").dataset.words===window.asked&&document.querySelector("[data-is=said-rows][aria-busy=false]")`);
}

const homeOf = (n) => {
  const place = join(w.place, "homes");
  return readFileSync(join(place, readdirSync(place).sort((a, b) => a - b)[n - 1]), "utf8");
};
const lines = (n) => {
  const file = join(homeOf(n), "record.jsonl");
  return existsSync(file) ? readFileSync(file, "utf8").split("\n").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7))) : [];
};
/** Every file that is kept, with a sum of what is in it. */
const kept = () => Object.fromEntries(readdirSync(join(w.place, "kept")).sort().map((name) => [name, createHash("sha256").update(readFileSync(join(w.place, "kept", name))).digest("hex")]));
/** The files of WebView2, and all else but the conversations, in which this word is. */
function written(word) {
  const [plain, wide] = [Buffer.from(word), Buffer.from(word, "utf16le")];
  const found = [];
  let read = 0;
  const into = (folder) => {
    for (const one of readdirSync(folder, { withFileTypes: true })) {
      const path = join(folder, one.name);
      if (one.isDirectory()) into(path);
      else
        try {
          const all = readFileSync(path);
          read++;
          if (all.includes(plain) || all.includes(wide)) found.push(path.slice(w.place.length));
        } catch {}
    }
  };
  into(w.place);
  return [found, read > 20];
}

const HOW = "Търси се в думите ти и в отговорите на Codex. Разговор, който само Codex пази, не се претърсва.";
const SEARCHED = "светулкитеникъдегиняма";
const times = {};
try {
  w = await open(pictures);
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await size(1000, 820);
  await w.js(LIGHT);

  console.log("The second way");
  await begin("past-said");
  await turn("здравей оттук");
  await sleep(500);
  await list();
  check("it is chosen, the keyboard is in the field, and the page says what is searched", [await w.js(`[...document.querySelectorAll(".ways button")].map(e=>[e.innerText,e.ariaPressed])`), await now(), await text("[data-is=past] .how")], [[["По име", "false"], ["В казаното", "true"]], "past-find", HOW]);
  const before = kept();
  const asked = lines(1).length;
  await look("мальовица");
  const found = await words();
  check("the places come with the words marked, also in large letters", [(await marks()).map((one) => one.toLowerCase()).every((one) => one === "мальовица"), (await marks()).includes("МАЛЬОВИЦА"), (await marks()).includes("Мальовица"), found.length], [true, true, true, 4]);
  // A day of another year has the year too.
  check("a row says who spoke, in which conversation and when", (await all("[data-said] small")).filter((one) => !/^(ти писа|Codex отговори) · „(План за пътуването до Рила|Rename the photos.*)“ · (вчера|.*\d\d\.\d\d(\.\d{4}( г\.)?)?), \d\d:\d\d/.test(one)), []);
  check("nothing of another account, of another project, of what only Codex has, or of a command", [/тайна|списък|кучета|python/i.test((await all("[data-is=said-rows] li")).join(" ")), found.length], [false, 4]);
  check("how many is said", await says(), "Намерени места: 4, разговори с тях: 2 от 4.");
  check("what cannot be read is named, and not shown", [/^Един запазен разговор не се чете: said-\d+-broken\. Файлът му е оставен, както е\.$/.test(await text("[data-is=said-unread]")), (await text("[data-is=past]")).includes("това не е запазен")], [true, false]);
  const tree = (await w.send("Accessibility.getFullAXTree")).nodes;
  const nodes = tree.filter((n) => !n.ignored).map((n) => [n.role?.value, n.name?.value ?? ""]);
  const named = (role) => nodes.filter((n) => n[0] === role).map((n) => n[1]);
  check("a screen reader hears the two ways, the list and what each row is", [named("group").includes("Къде да се търси"), named("list").includes("Намерени места, най-новите разговори първи"), named("button").filter((n) => /мальовица.*(ти писа|Codex отговори).*„/i.test(n)).length], [true, true, 4]);
  check("and how many were found", (() => {
    const by = new Map(tree.map((n) => [n.nodeId, n]));
    // Its words can stand a few nodes below it.
    const under = (n) => !!n && (n.role?.value === "status" || under(by.get(n.parentId)));
    return tree.filter(under).map((n) => n.name?.value ?? "").join(" ").includes("Намерени места: 4, разговори с тях: 2 от 4.");
  })());
  for (const theme of ["light", "dark"]) {
    await choose(theme);
    await sleep(200);
    await w.picture(`1-places-${theme}`);
  }

  console.log("One is read");
  await enter();
  await w.until(`document.activeElement.dataset.said`);
  check("Enter in the field goes to the first row and opens nothing", await has("[data-is=said-reading]"), false);
  await down();
  await up();
  await down();
  const row = await now();
  const passage = (await words())[1];
  await enter();
  await appears("[data-is=said-here]");
  check("Enter on a row opens the conversation at that place, in sight and marked", [await inSight(), (await drawn("desk-said-here")).map((one) => one.toLowerCase()), await now()], [true, ["мальовица"], "said-here"]);
  check("and it is that message", await w.js(`(()=>{const flat=(s)=>s.toLowerCase().replace(/[^а-яa-z0-9]+/g,"");return flat(document.querySelector("[data-is=said-here]").innerText).includes(flat(${q(passage)}).slice(0,40))})()`));
  check("the page says that it is a copy", /^„План за пътуването до Рила“ Запазено копие от вчера, .*само за четене\. Нищо не е пуснато и нищо не е изпратено\.$/.test((await w.js(`["h4","h4+p"].map(s=>document.querySelector("[data-is=said-reading] "+s).innerText).join(" ")`)).replace(/\s+/g, " ")));
  for (const theme of ["light", "dark"]) {
    await choose(theme);
    await sleep(200);
    await w.picture(`2-read-${theme}`);
  }
  check("nothing was asked of Codex, nothing was sent, and what stands in the panel stays", [lines(1).slice(asked).map((m) => m.method), servers(), await all(".list > .person .text, .panel > .list .person .text").then((all) => all.includes("здравей оттук"))], [[], 1, true]);
  check("no file of the kept ones was changed, none was made, and none was put aside", kept(), before);
  await escape();
  await goes("[data-is=said-reading]");
  await w.until(`document.activeElement.dataset.said===${q(row)}`);
  check("Esc goes back to the row, and nothing stays marked", [await drawn("desk-said"), await drawn("desk-said-here"), await has("[data-is=past]")], [[], [], true]);

  console.log("Words");
  await look("rila ПРЕВЪРТЯНО");
  check("every word must be in the message", [await words(), await says()], [[], "Никъде няма тези думи. Претърсени разговори: 4."]);
  await look("Имената RILA");
  check("two languages, and other letters", [await marks()], [["Rila", "Имената"]]);
  await look("здравей");
  check("the conversation that stands here is searched too, and says so", (await all("[data-said] small")).map((one) => /^● стои тук сега · (ти писа|Codex отговори)/.test(one)).includes(true));
  await w.click("[data-said]");
  await appears("[data-is=said-here]");
  await w.click("[data-do=said-open]");
  await goes("[data-is=past]");
  check("and „Към разговора“ only goes to it", [await now(), servers(), lines(1).slice(asked).map((m) => m.method)], ["TEXTAREA", 1, []]);

  console.log("The largest");
  await list();
  const large = readdirSync(join(w.place, "kept")).find((name) => name.endsWith("said-long.kept"));
  const bytes = statSync(join(w.place, "kept", large)).size;
  check(`it is of the largest size that is kept: ${bytes} bytes`, bytes > 4_190_000 && bytes <= 4 * 1024 * 1024 + 100);
  // The time of the commands themselves, and how long the page stood still meanwhile.
  await w.js(`(()=>{window.gaps=[];let last=performance.now();const step=(t)=>{gaps.push(t-last);last=t;window.frames=requestAnimationFrame(step)};requestAnimationFrame((t)=>{last=t;window.frames=requestAnimationFrame(step)})})()`);
  const tell = async () => w.js(`Math.round(Math.max(...gaps.splice(0)))`);
  const timed = async (words) => {
    await w.click("[data-is=past-find]");
    await w.key("KeyA", "a", 65, 2);
    await w.js("void gaps.splice(0)");
    const spent = await w.js(`(async()=>{const f=document.querySelector("[data-is=past-find]");f.value=${q(words)};const t=performance.now();f.dispatchEvent(new Event("input",{bubbles:true}));const r=document.querySelector("[data-is=said-rows]");let first=0;while(!(r.dataset.words===${q(words)}&&r.ariaBusy==="false")){if(!first&&r.dataset.words===${q(words)})first=performance.now()-t;await new Promise(requestAnimationFrame)}const end=performance.now()-t;return {first:Math.round(first||end),end:Math.round(end)}})()`);
    return { ...spent, stood: await tell() };
  };
  times["one place in the largest, with the pause of 250 ms after the typing"] = await timed("светулки");
  check("one place in the middle of it is found", [await words().then((all) => all.length), await marks()], [1, ["светулки"]]);
  times["a word that is nowhere"] = await timed(SEARCHED);
  times["a word that is in almost every message"] = await timed("разходка");
  check("too many places are said, and the first two hundred are shown", [(await words()).length, /^Показани са 200 места .* а има и още/.test(await says())], [200, true]);
  for (const [name, one] of Object.entries(times)) check(`${name}: all after ${one.end} ms, and the page never stood longer than ${one.stood} ms`, one.stood < 250 && one.end < 3000);
  await look("светулки");
  await w.js("void gaps.splice(0)");
  const opened = await w.js(`(async()=>{const t=performance.now();document.querySelector("[data-said]").click();while(!document.querySelector("[data-is=said-here]"))await new Promise(requestAnimationFrame);return Math.round(performance.now()-t)})()`);
  times["the largest opened at its place"] = { end: opened, stood: await tell() };
  check(`it opens at the place after ${opened} ms`, [await inSight(), await drawn("desk-said-here"), opened < 3000], [true, ["светулки"], true]);
  check("only what is round the place is drawn, and the rest at a press", [await w.js(`document.querySelectorAll("[data-is=said-reading] .person").length<60`), await has("[data-do=said-older]"), await has("[data-do=said-newer]")], [true, true, true]);
  await w.js("cancelAnimationFrame(frames)");

  console.log("Both looks and both themes, and small windows");
  for (const look2 of ["modern", "2026"]) {
    if (!(await w.js(`[...document.querySelectorAll(".look select option")].some(o=>o.value==="${look2}")`))) {
      check(`the look ${look2} is there`, false);
      continue;
    }
    await choose(look2);
    for (const theme of ["light", "dark"]) {
      await choose(theme);
      await sleep(150);
      const read = await w.js(`[...[...document.querySelectorAll("[data-is=said-reading] h4,[data-is=said-reading] h4+p,[data-do=said-back],[data-do=said-open],[data-do=said-older]")].map(e=>contrast(e)),...["desk-said-here"].map(n=>contrast([...CSS.highlights.get(n)][0].startContainer.parentElement,n)),contrast([...CSS.highlights.get("desk-said-here")][0].startContainer.parentElement,"desk-said")]`);
      await w.click("[data-do=said-back]");
      await appears("[data-said]");
      const rows = await w.js(`[...document.querySelectorAll("[data-said] mark,[data-said] small,[data-said] .passage,[data-is=said-says],[data-is=said-unread],.ways button,.how")].map(e=>contrast(e))`);
      const least = Math.min(...read, ...rows);
      check(`${look2}, ${theme}: every text is read, the marked ones too, ${least} to 1 or more`, [least >= 4.5, read.length, rows.length > 7], [true, 7, true]);
      await w.click("[data-said]");
      await appears("[data-is=said-here]");
    }
  }
  await choose("modern");
  await size(480, 420);
  await sleep(300);
  check("in the smallest window the passage and the way back are in sight", [await inSight(), await seen("[data-do=said-back]")], [true, true]);
  check("nothing goes out to the side", await w.js(`[...document.querySelectorAll(".past,.said,.reading,.reading .list")].every(e=>e.scrollWidth<=e.clientWidth)`));
  await w.picture("3-smallest-read");
  await escape();
  await appears("[data-said]");
  check("and the field, both ways and a row", [await seen("[data-is=past-find]"), await seen("[data-do=by-name]"), await seen("[data-do=by-said]"), await seen("[data-said]"), await w.js(`document.querySelector(".past").scrollWidth<=document.querySelector(".past").clientWidth`)], [true, true, true, true, true]);
  await w.picture("4-smallest-places");
  await size(1000, 820);

  console.log("It is opened in the place, by a press of its own");
  await look("челник");
  await w.click("[data-said]");
  await appears("[data-is=said-here]");
  await w.click("[data-do=said-open]");
  await goes("[data-is=past]");
  check("it stands in the place to be read, and no turn was begun", [(await all(".person .text"))[0].startsWith("Помогни ми да подредя"), await has("[data-do=go-on]"), await noServers(), lines(1).filter((m) => m.method === "turn/start").length], [true, true, 0, 1]);

  console.log("Codex is not started, and another account");
  await w.js(`document.querySelector("#other").click()`);
  const these = family(w.pid);
  await w.close(false, true);
  check("the window is closed, and nothing of it runs", await left(these), []);
  check("the word that was looked for is nowhere on the disk", written(SEARCHED), [[], true]);
  w = await open(pictures, w.place, { DESK_CODEX_TRIAL_FRESH: "" });
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await size(1000, 820);
  await appears("[data-do=past]");
  await list();
  const said = lines(1).length;
  await look("мальовица");
  check("with the other account only its own is found", [await words(), await says()], [["Мальовица не е за този списък.", "Чужда тайна за Мальовица."], "Намерени места: 2, разговори с тях: 1 от 1."]);
  await w.click("[data-said]");
  await appears("[data-is=said-here]");
  check("it is read, and Codex is asked nothing", lines(1).slice(said).map((m) => m.method), []);
  await escape();
  await escape();
  await goes("[data-is=past]");
  check("Esc closes the list, and nothing runs", await noServers(), 0);
  check("the page had no error", w.problems, []);
  if (pictures) writeFileSync(join(pictures, "times.json"), `${JSON.stringify({ at: new Date().toISOString(), bytes, times }, null, 2)}\n`);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
} finally {
  if (w) {
    const these = family(w.pid);
    await w.close();
    check("nothing is left of the window", await left(these), []);
    check("nor of its folder", existsSync(w.place), false);
  }
}
console.log(`${checks - failed} of ${checks} checks passed`);
process.exit(failed ? 1 : 0);
