// Makes the pictures of the panel for a person to look at, light and dark, from the built trial window:
// `npm run pictures -- <folder>`. Everything in them is made up.
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { colours } from "../../terminal/scripts/colours.mjs";
import { hands } from "./hands.mjs";
import { open } from "./window.mjs";

if (!process.argv[2]) throw new Error("say in which folder: npm run pictures -- <folder>");
const folder = resolve(process.argv[2]);
mkdirSync(folder, { recursive: true });
let w = await open(folder);
try {
  let h = hands(w);
  let c = colours(w, () => {});
  const both = async (name) => {
    for (const theme of ["light", "dark"]) {
      await c.choose("modern", theme);
      await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
      await w.js("new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))");
      await w.picture(`${name}-${theme}`);
    }
  };
  // 1. It went on after the window was closed.
  let n = await h.begin("words", "Кога се садят доматите?");
  await h.last(n, "done");
  await h.only(n);
  const { place } = w;
  const { keys } = h;
  await w.close(false, true);
  w = await open(folder, place, { DESK_CLAUDE_TRIAL_FRESH: "" });
  h = hands(w, n);
  for (const [tab, key] of keys) h.keys.set(tab, key);
  c = colours(w, () => {});
  await h.appears("[data-do=go-on]");
  await both("1a-before-going-on");
  await h.press("go-on");
  await h.ready();
  await h.say("А чушките?");
  await h.reads("wrote: А чушките?");
  await h.ready();
  await both("1b-went-on");
  // 2. A picture in a message.
  n = await h.begin("words", "");
  await h.draw("градина.png");
  await h.paste("градина.png");
  await h.appears(".pictures li");
  await w.click(".write textarea");
  await w.type("Какво е посадено тук?");
  await h.only(n);
  await both("2a-picture-waits");
  await w.click(".write textarea");
  await w.key("Enter", "Enter", 13);
  await h.last(n, "done");
  await both("2b-picture-sent");
  // 3. The choice of a model.
  n = await h.begin("trust");
  await h.press("trust-no");
  await h.appears("[data-do=go-on]");
  await h.only(n);
  await h.press("model");
  await h.appears("[data-menu=model]");
  await both("3-model");
  // 4. The limit.
  n = await h.begin("near", "Провери плана.");
  await h.last(n, "done");
  await h.only(n);
  await both("4a-limit-near");
  n = await h.begin("reached", "Провери плана.");
  await h.last(n, "failed");
  await h.only(n);
  await both("4b-limit-reached");
  // 5. Given to a terminal.
  n = await h.begin("words", "Подреди плана за градината.");
  await h.last(n, "done");
  await h.only(n);
  await w.click("#terminal");
  await h.appears("[data-is=in-terminal]");
  await both("5-in-terminal");
} finally {
  await w.close();
}
console.log(`the pictures are in ${folder}`);
