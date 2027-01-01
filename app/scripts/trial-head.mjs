// The line over a session as wide as a half of a window and wider: the word of the state and the account stay
// whole in the nine looks, and nothing goes out of the line. The words of the check and the hour give way
// first, then a second line comes.
//   node scripts/trial-head.mjs [a folder for pictures at 600]    TRIAL_LETTERS=modern,console: only these looks    WIDTHS=560,680: only these
// Real here: the conversation with the stand-in of Codex, its check, its buttons, the terminal, the width.
// Put in the page: the other words of the state, and the line of a conversation with Claude Code, with the
// two words that it has more („В терминал“, „· пробно“) and without „По-ранни“.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { SEVEN } from "./contrast.mjs";
import { check, family, left, open, place, prepare, trial } from "./window.mjs";

const q = JSON.stringify;
/** With the way it shows itself: a line that waits has a space of its own in some looks. */
const WORDS = { Готово: "over", Работи: "works", "Чака разрешение": "waits", Грешка: "failed" };
const widths = (process.env.WIDTHS ?? "540,560,600,640,680,713,760,800,880,960").split(",").map(Number);

/** What in the line is not whole, as the user sees it: empty when all is well. */
const cut = `(()=>{
  const line=document.querySelector("article .line"),box=line.getBoundingClientRect(),found=[];
  // Of the words about the account its name has to be whole, and that Claude Code is on trial here.
  const about=line.querySelector(".about"),account=[...about.childNodes].find(n=>n.nodeType===3&&n.data.trim());
  for(const [name,first,last] of [["state",line.querySelector(".mark > span")],["account",account,about.querySelector("[data-what=trial]")]]){
    const r=document.createRange();r.selectNodeContents(first);if(last)r.setEndAfter(last);
    const b=r.getBoundingClientRect();let from=b.left,to=b.right;
    for(let p=first.parentElement;p!==line.parentElement;p=p.parentElement){if(getComputedStyle(p).overflowX==="visible")continue;const c=p.getBoundingClientRect();from=Math.max(from,c.left);to=Math.min(to,c.right)}
    if(first.nodeType===1){const c=first.getBoundingClientRect();to=Math.min(to,c.right)}
    if(b.width<8||to-from<b.width-1.5)found.push(name+" "+Math.max(0,Math.round(to-from))+" of "+Math.round(b.width));
  }
  for(const b of line.querySelectorAll("button")){const r=b.getBoundingClientRect();if(r.width&&(r.left<box.left-1||r.right>box.right+1||r.bottom>box.bottom+1||b.scrollWidth>b.clientWidth+1))found.push("button "+b.textContent.trim())}
  const kids=[...line.children].filter(e=>e.getClientRects().length).map(e=>e.getBoundingClientRect());
  if(kids.some((a,i)=>kids.some((b,j)=>j>i&&a.left<b.right-1&&b.left<a.right-1&&a.top<b.bottom-1&&b.top<a.bottom-1)))found.push("one over another");
  return found;
})()`;
const asClaude = `(()=>{const l=document.querySelector("article .line"),t=document.createElement("span");t.dataset.what="trial";t.textContent=" · пробно";l.querySelector(".about").append(t);l.querySelector("[data-do=past]").style.display="none";const b=l.querySelector("[data-do=end]"),c=b.cloneNode(true);c.dataset.do="way";c.textContent="В терминал";b.after(c)})()`;
const asItIs = `(()=>{const l=document.querySelector("article .line");l.querySelector("[data-what=trial]").remove();l.querySelector("[data-do=way]").remove();l.querySelector("[data-do=past]").style.display=""})()`;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  mkdirSync(join(folders, "Магазин"), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  await w.size(1920, 1000);
  await w.click("nav [data-tab] .name");
  await w.make("codex-work", "conversation");
  await w.click("article [data-do=start]");
  await w.until(`document.querySelector(".panel[data-ready=true] textarea")`);
  await w.click(".panel .write textarea");
  await w.type("ask-files");
  await w.key("Enter", "Enter", 13);
  await w.until(`document.querySelector(".panel .card") && document.querySelector("article .checked") && document.querySelector("article .line[data-how=waits]")`);

  const opened = `document.querySelector("#look-choice")?.matches(":popover-open")`;
  const look = async (name) => {
    await w.size(1920, 1000);
    await w.click("[data-do=look]");
    await w.until(opened);
    await w.click(`#look-choice input[name=colours][value="${name}"]`);
    await w.until(`document.querySelector("style[data-colours]").dataset.colours===${q(name)}`);
    await w.key("Escape", "Escape", 27);
    await w.until(`!${opened}`);
  };
  const across = `document.querySelector("article").getBoundingClientRect().width`;
  /** The window as wide as the session needs. */
  const wide = async (points) => {
    let window = await w.js("innerWidth");
    for (let turn = 0; turn < 6 && Math.abs((await w.js(across)) - points) > 0.6; turn++) {
      window += Math.round(points - (await w.js(across)));
      await w.size(window, 1000);
    }
    return Math.round(await w.js(across));
  };
  const looks = process.env.TRIAL_LETTERS?.split(",") ?? ["modern", "2026", ...SEVEN];
  const told = `document.querySelector("article .line .mark > span").textContent`;
  const each = async (what, words, short) => {
    for (const name of looks) {
      await look(name);
      const [bad, reached] = [[], []];
      for (const points of widths) {
        reached.push(await wide(points));
        if (process.argv[2] && points === 600) await w.picture(`${name}-${short}-600`);
        const real = [await w.js(told), await w.js(`document.querySelector("article .line").dataset.how`)];
        for (const [word, how] of words ? Object.entries(words) : [real]) {
          await w.js(`(()=>{const l=document.querySelector("article .line");l.dataset.how=${q(how)};l.querySelector(".mark > span").textContent=${q(word)}})()`);
          const found = await w.js(cut);
          if (found.length) bad.push(`${points}, ${word}: ${found.join("; ")}`);
        }
        await w.js(`(()=>{const l=document.querySelector("article .line");l.dataset.how=${q(real[1])};l.querySelector(".mark > span").textContent=${q(real[0])}})()`);
      }
      check(`${name}, ${what}: the widths are the ones asked for, within a point`, reached.every((r, i) => Math.abs(r - widths[i]) <= 1));
      check(`${name}, ${what}: the state, the account and the buttons are whole`, bad, []);
    }
  };
  await each("a conversation", WORDS, "codex");
  await w.size(1920, 1000);
  await w.js(asClaude);
  await each("a conversation with Claude Code, put in the page", WORDS, "claude");
  await w.js(asItIs);
  await w.size(1920, 1000);
  await w.make("codex-work", "terminal");
  await w.click("article [data-do=start]");
  await w.until(`document.querySelector("article .checked") && document.querySelector("article .line [data-do=end]")`);
  await each("a terminal", WORDS, "terminal");

  const all = family(w.pid);
  process.kill(w.pid);
  await w.gone();
  check("nothing of the window is left", await left(all, 60_000), []);
});
