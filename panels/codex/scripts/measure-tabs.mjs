// From a press on a tab to its conversation on the screen, three rounds of six presses, in the
// built trial window: `npm run measure:tabs`. One conversation holds an answer of 200 KB, the other
// one short message. Nothing else heavy should run meanwhile.
import { family, left, open, sleep } from "./window.mjs";

const ROUNDS = 3;
const TIMES = 6;
const middle = (all) => [...all].sort((a, b) => a - b)[Math.floor(all.length / 2)];
const line = (what, all) =>
  console.log(`${what}: ${all.map((one) => middle(one).toFixed(0)).join(", ")} ms; median ${middle(all.flat()).toFixed(0)}, peak ${Math.max(...all.flat()).toFixed(0)}`);

const w = await open();
await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
async function begin(play, tab) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await w.until(`document.querySelector('[data-tab="${tab}"].front')&&document.querySelector(".panel[data-ready=true]")`);
  await w.click(".write textarea");
  await w.insert(`разговор ${tab}`);
  await w.key("Enter", "Enter", 13);
  await w.until(`document.querySelector(".answer[data-over=true]")&&document.querySelector(".panel[data-turn=none]")`, 60_000);
}
/** To the picture in which the words of the person and the end of the answer are there. */
const press = (tab) =>
  w.js(`new Promise(r=>{const b=document.querySelector('[data-tab="${tab}"] [data-do=front]');const from=performance.now();b.click();
    const look=()=>{if(document.querySelector(".person")?.innerText.includes("разговор ${tab}")&&document.querySelector(".answer[data-over=true] .under")){const c=new MessageChannel();c.port1.onmessage=()=>r(performance.now()-from);c.port2.postMessage(0)}else requestAnimationFrame(look)};requestAnimationFrame(look)})`);
await begin("big", 1);
await begin("by-words", 2);
const [large, small] = [[], []];
for (let r = 0; r < ROUNDS; r++) {
  large.push([]);
  small.push([]);
  for (let i = 0; i < TIMES; i++) {
    await sleep(400);
    large.at(-1).push(await press(1));
    await sleep(400);
    small.at(-1).push(await press(2));
  }
}
line("from a press on a tab to a conversation with an answer of 200 KB, the middle of each round", large);
line("to a conversation with one short answer", small);
const all = family(w.pid);
await w.close();
console.log((await left(all)).length ? "something was left" : "nothing is left");
