// The conversation in each of the looks, with the words of the drawings of 2027, on the page of the
// made-up program in an Edge without a window. looks.test.mjs measures it. From the command line it
// makes pictures: a scene, a look and a theme in each.
//   node scripts/looks.mjs <folder> [look ...]
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { BOTH, dress, SEVEN, TWO } from "./dress.mjs";
import { open } from "./page.mjs";

const alive = { server: { stage: "alive" }, turn: null, rests: null, earlier: null, unread: null, unkept: null };
const person = (text, more = {}) => ({ kind: "person", text, sent: { how: "yes" }, pictures: [], skills: [], files: [], middle: false, ...more });
const answer = (text) => ({ kind: "answer", text, finished: true, by: { model: "stand-in", effort: "medium" } });
const request = (number, what, more) => ({
  kind: "request", number, what, reason: null, command: null, folder: null, root: null, network: null, permissions: null,
  changes: [], elsewhere: false, raw: { what }, state: "waiting", ...more,
});
const FOUND = `### Какво открих

- Отстъпката се търси само когато \`order.first\` е вярно.
- При втора поръчка групата на клиента не се зарежда.
- Тестовете гледат само първата поръчка, затова не са го хванали.

\`\`\`ts
export function discountFor(order: Order) {
  const rule = findRule(order.customer);
  if (!rule) return 0;
  // за всяка поръчка, не само за първата
  const total = sum(order.items);
  return round(total * (rule.percent ?? 0) / 100);
}
\`\`\``;
const DIFF = "@@ -4,2 +4,3 @@\n-  if (!order.first) return 0;\n+  const rule = findRule(order.customer);\n+  if (!rule) return 0;\n";
/** The text of the drawing, and the two that wait under it. */
const day = [
  person("Провери защо отстъпката не се прилага при втора поръчка и предложи поправка."),
  answer(FOUND),
];

const change = request(1, "files", { changes: [{ path: "src/cart/discount.ts", how: "update", to: null, diff: DIFF }] });
const ask = request(2, "command", { command: "npm test", reason: "Да пусна ли тестовете?" });

/** Each scene is what the program says, and the place it has: wide and high. */
export const SCENES = {
  /** The one of the drawings, as wide as there at 1920: a message, an answer, a change and a question that wait. */
  day: { size: [500, 1240], entries: [...day, change, ask] },
  /** The same with the whole window for it. */
  wide: { size: [1000, 1180], entries: [...day, change, ask] },
  /** The same in the width that it has beside a terminal and an editor at 1280. */
  narrow: { size: [380, 1000], entries: [...day, ask] },
  /** A question with choices. */
  question: {
    size: [500, 760],
    entries: [
      person("Подреди снимките."),
      answer("Има **две** папки с едно име. Коя е тази, която пазиш?"),
      {
        kind: "question", number: 3, blocking: true, state: "waiting",
        parts: [{ id: "a", header: "Папка", text: "Коя папка да остане?", choices: [["Снимки", "214 файла, последна промяна вчера"], ["Снимки (2)", "38 файла"]], other: true, secret: false, answer: null }],
      },
    ],
  },
  /** What a turn did, one after another, with a message in its middle, and what failed. */
  work: {
    size: [760, 1100],
    top: { queued: { text: "После пусни и тестовете.", skills: [], files: [], pictures: [], lost: false, goes: false, held: null }, turn: "works" },
    entries: [
      person("Поправи отстъпката.", { files: ["src/cart/discount.ts"] }),
      { kind: "command", command: "npm test", folder: "", status: "completed", code: 0 },
      { kind: "command", command: "git status --short", folder: "", status: "failed", code: 1 },
      { kind: "files", changes: [{ path: "src/cart/discount.ts", how: "update", to: null, diff: DIFF }], status: "completed" },
      person("Само в кошницата.", { middle: true }),
      request(4, "command", { command: "npm test", state: "accepted" }),
      answer("## Готово\n\nПоправено е в `src/cart/discount.ts`.\n\n1. Групата се зарежда.\n2. Отстъпката се търси винаги.\n\n> Отстъпката важи за всяка поръчка.\n\n| Поръчка | Отстъпка |\n|---|---|\n| първа | 10% |\n| втора | 10% |\n\n#### Остава\n\n- Да се провери\n  - на телефон\n  - на таблет"),
      { kind: "trouble", why: "Връзката прекъсна.", goesOn: true },
      person("Продължи.", { sent: { how: "refused", why: "няма връзка" } }),
    ],
  },
  /** A place lower than its parts: the request and one row for writing. */
  low: { size: [500, 380], entries: [...day, ask] },
  /** The line in use: the keyboard is in it, and it has the name of a file. */
  writing: { size: [500, 520], entries: [person("Здравей."), answer("Здравей. С какво да започна?")], typed: "виж @ноти" },
};

/** Draws a scene from nothing. */
export async function show(w, name) {
  const { size, entries, top = {}, typed = "" } = SCENES[name];
  await w.send("Emulation.setDeviceMetricsOverride", { width: size[0], height: size[1], deviceScaleFactor: 1, mobile: false });
  await w.js(`(()=>{document.activeElement?.blur();const t=document.querySelector(".write textarea");t.value="";t.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await w.tell({ whole: true, top: { ...alive, ...top }, entries: entries.map((one, n) => [n, one]) });
  await w.until(`document.querySelectorAll(".list > *").length >= 2`);
  // The buttons of a request can be pressed after a moment.
  await w.until(`![...document.querySelectorAll(".card [data-do]")].some((b) => b.disabled && b.dataset.do !== "reply")`);
  if (typed) {
    await w.click(".write textarea");
    await w.insert(typed);
    await w.until(`document.querySelector("[data-menu=files] [data-file]")`);
    await w.key("Enter", { number: 13 });
    await w.until(`document.querySelector(".marks mark")`);
  }
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
}

if (process.argv[1] === import.meta.filename) {
  const [folder, ...looks] = process.argv.slice(2);
  const to = resolve(folder);
  mkdirSync(to, { recursive: true });
  const w = await open({ looks: true });
  try {
    for (const scene of Object.keys(SCENES))
      for (const look of looks.length ? looks : [...TWO, ...SEVEN])
        for (const mode of BOTH) {
          // First the look: where the conversation is scrolled to is worked out in it.
          await dress(w, look, mode);
          await show(w, scene);
          const { data } = await w.send("Page.captureScreenshot", { format: "png" });
          writeFileSync(join(to, `${scene}-${look}-${mode}.png`), Buffer.from(data, "base64"));
        }
    if (w.problems.length) throw new Error(w.problems.join("\n"));
  } finally {
    await w.close();
  }
}
