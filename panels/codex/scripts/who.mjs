// Who approves, in the built trial window and with the stand-in: `npm run trial:who`. The three
// choices, the second press for the third, the way back in a turn, and a Codex that does not take
// the choice. With a folder as an argument the pictures of the window are kept there.
import { resolve } from "node:path";
import { family, left, open, sleep } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
let [failed, checks, tab] = [0, 0, 0];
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
const ready = () => appears(".panel[data-ready=true]");
const press = async (name) => {
  await w.until(`document.querySelector("[data-do=${name}]")?.disabled===false`);
  await w.click(`[data-do=${name}]`);
};
const choose = async (who) => {
  await press("who");
  await appears(`[data-row][data-who=${who}]`);
  await w.click(`[data-row][data-who=${who}]`);
};
async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await ready();
}
async function say(line) {
  await w.click(".write textarea");
  await w.insert(line);
  await w.key("Enter", "Enter", 13);
}
const who = () => text("[data-do=who]");

try {
  w = await open(pictures);
  console.log("A new conversation");
  await begin("who");
  check("the person approves, and nothing is red", [await who(), await has("[data-is=rules] .warn"), await has("[data-is=all-allowed]")], ["Разрешава: ти ▾", false, false]);
  await say("ask-files");
  await appears(".dock .card [data-do=accept], .dock .card [data-do=allow], .dock .card button");
  check("a change is asked about", (await all(".dock .card")).length, 1);
  await press("stop");
  await ready();

  console.log("Codex decides");
  await press("who");
  await appears("[data-row][data-who=codex]");
  check("three choices, and the first holds", await w.js(`[...document.querySelectorAll("[data-row][data-who]")].map(e=>[e.dataset.who,e.ariaChecked])`), [["person", "true"], ["codex", "false"], ["all", "false"]]);
  await w.picture("menu");
  await w.click("[data-row][data-who=codex]");
  await w.until(`document.querySelector(".rules")?.dataset.who==="codex"&&document.querySelector(".panel").dataset.ready==="true"`);
  check("it is said under the field, in red", [await who(), await has("[data-is=rules] .warn")], ["Разрешава: Codex сам ▾", true]);
  await say("ask-files");
  await appears("[data-is=decided][data-how=approved]");
  await ready();
  await say("ask-command");
  await appears("[data-is=decided][data-how=denied]");
  await ready();
  const lines = await all("[data-is=decided]");
  check("what it allowed and what it refused, with the reason", [lines[0].startsWith("Codex сам разреши промяна на файлове:"), lines[1].startsWith("Codex сам отказа команда, и не е изпълнено:"), lines.every((l) => l.includes("Защо:"))], [true, true, true]);
  check("nobody else was asked", (await all(".dock .card")).length, 0);
  await w.picture("codex");
  await press("more");
  await appears("[data-do=review]");
  check("a review and a summary are for the person only", await w.js(`["review","compact"].map(d=>document.querySelector("[data-do="+d+"]").disabled)`), [true, true]);
  await w.key("Escape", "Escape", 27);
  await say("wait");
  await appears(".panel[data-turn=works]");
  await press("who");
  await appears("[data-row][data-who=all]");
  check("in a turn the third cannot be chosen", await w.js(`document.querySelector("[data-row][data-who=all]").disabled`));
  await w.click("[data-row][data-who=person]");
  await appears("[data-is=after-turn]");
  check("the first waits for the end of the turn", [await who(), await w.js(`document.querySelector(".panel").dataset.turn`)], ["Разрешава: Codex сам → ти след хода ▾", "works"]);
  await press("stop");
  await w.until(`document.querySelector(".rules")?.dataset.who==="person"&&document.querySelector(".panel").dataset.ready==="true"`);
  check("and holds after it", await who(), "Разрешава: ти ▾");

  console.log("Everything is allowed");
  await choose("all");
  await appears("[data-do=all-yes]");
  check("a card asks once more, with the keyboard on the refusal", [await w.js(`document.activeElement.dataset.do`), await who()], ["all-no", "Разрешава: ти ▾"]);
  await w.picture("card");
  await press("all-no");
  await goes("[data-do=all-yes]");
  check("refused: as before", await who(), "Разрешава: ти ▾");
  await choose("all");
  await press("all-yes");
  await appears(".panel [data-is=all-allowed]");
  await ready();
  check("a red line stands over the conversation", [await text(".panel [data-is=all-allowed] b"), await who()], ["Всичко е позволено: Codex не пита.", "Разрешава: никой, всичко е позволено ▾"]);
  await say("ask-command");
  await appears(".panel[data-ready=true]");
  await sleep(300);
  check("nothing is asked", (await all(".dock .card")).length, 0);
  await w.picture("all");
  await say("wait");
  await appears(".panel[data-turn=works]");
  await w.click(".panel [data-is=all-allowed] [data-do=who-person]");
  await goes(".panel [data-is=all-allowed]");
  await ready();
  check("„ти“ in a turn stops it at once, and holds", [await who(), await w.js(`document.querySelector(".panel").dataset.turn`)], ["Разрешава: ти ▾", "none"]);
  await say("ask-command");
  await appears(".dock .card button");
  check("and the next command is asked about", (await all(".dock .card")).length, 1);

  console.log("A Codex that does not take it");
  for (const [play, words] of [["who-forbidden", "Думите на Codex:"], ["who-replaced", "Вместо това отговори: разрешава ти;"]]) {
    await begin(play);
    await choose("all");
    await press("all-yes");
    await appears("[data-problem=notTaken]");
    check(`${play}: a card says it, and nothing can be sent`, [(await text("[data-problem=notTaken]")).includes(words), await has(".panel[data-ready=true]"), await has(".panel [data-is=all-allowed]")], [true, false, false]);
    await w.picture(play);
    await w.click("[data-problem=notTaken] [data-do=who-again]");
    await appears("[data-problem=notTaken] [data-do=all-yes]");
    check(`${play}: once more asks once more`, [await has(".panel [data-is=all-allowed]"), await has("[data-do=who-again]")], [false, false]);
    await w.click("[data-problem=notTaken] [data-do=all-yes]");
    await goes("[data-problem=notTaken] [data-do=all-yes]");
    await appears("[data-problem=notTaken] [data-do=who-again]");
    await w.click("[data-problem=notTaken] [data-do=who-again]");
    await appears("[data-problem=notTaken] [data-do=all-no]");
    await w.click("[data-problem=notTaken] [data-do=all-no]");
    await appears("[data-problem=notTaken] [data-do=who-person]");
    await w.click("[data-problem=notTaken] [data-do=who-person]");
    await ready();
    check(`${play}: it goes on with the person`, await who(), "Разрешава: ти ▾");
  }
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack ?? e}`);
  await w?.picture("failed").catch(() => {});
} finally {
  if (w) {
    const its = family(w.pid);
    await w.close();
    check("nothing is left running", (await left(its)).length, 0);
  }
}
console.log(`${checks} checks, ${failed} failed`);
process.exitCode = failed ? 1 : 0;
