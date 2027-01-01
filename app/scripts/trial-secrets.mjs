// The page „Тайни“ in the main window: `npm run trial:secrets`. Every secret here is made up. The window
// is on a desktop that nobody sees, so it has no clipboard: the program writes into `copied.txt` in the data
// of the trial that something is copied, and its mark, never what (panels/secrets/bridge/src/here.rs).
// What the page does by itself, field by field, is tried in panels/secrets/scripts/trial.mjs.
//   node scripts/trial-secrets.mjs [folder for pictures]
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { measureHere, SEVEN } from "./contrast.mjs";
import { check, desktop, family, left, open, place, prepare, screen, seenHere, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const CTRL_SHIFT = 10;
const SHOP = "example-shop-key-not-real";
const LINES = "-----BEGIN EXAMPLE-----\nизмислен ред, не е ключ\n-----END EXAMPLE-----";
const VALUES = [SHOP, LINES, "измислен ред, не е ключ"];
const NAMES = ["Ключ за опита", "Ключ от три реда"];

/** The same as `mark_of` there: FNV-1a. */
const mark = (value) => Buffer.from(value).reduce((sum, byte) => ((sum ^ BigInt(byte)) * 0x100000001b3n) & 0xffffffffffffffffn, 0xcbf29ce484222325n).toString(16).padStart(16, "0");
const filesIn = (at) => readdirSync(at, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? filesIn(join(at, e.name)) : [join(at, e.name)]));
const shapes = (words) => words.flatMap((v) => [Buffer.from(v), Buffer.from(v, "utf16le"), Buffer.from(Buffer.from(v).toString("base64").slice(0, -4))]);

await trial(async () => {
  // On the desktop that is seen „Копирай“ would write into the clipboard of the person there.
  if (seenHere) throw new Error("not with DESK_QUIET_SHOW");
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const name of ["Магазин", "Списание"]) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const openIt = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const copied = () => (existsSync(join(data, "copied.txt")) ? readFileSync(join(data, "copied.txt"), "utf8") : null);
  const holds = (value) => `holds ${mark(value)}`;

  let w = await openIt();
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const press = (number, what) => w.click(`[data-secret="${number}"] [data-do=${what}]`);
  const byKey = () => w.key("KeyT", "T", 84, CTRL_SHIFT);
  const secrets = `[...document.querySelectorAll("[data-secret] [data-name]")].map(e=>e.textContent)`;
  const put = async (field, value) => {
    await w.click(`dialog [data-field=${field}]`);
    await w.type(value);
  };

  console.log("Where it is");
  check("nothing is kept yet and nothing is copied", [existsSync(join(data, "secrets.desk")), copied()], [false, null]);
  await w.click("#secrets");
  await appears("[data-empty]");
  check("„Тайни“ opens beside „Акаунти“", await words(".secrets h1"), "Тайни");
  check("its way back says where to", await words(".secrets [data-do=back]"), "← Общ преглед");
  await w.click(".secrets [data-do=back]");
  await appears("#secrets");
  check("and goes there, where the key is named", await w.js(`[...document.querySelectorAll("footer")].some(e=>e.innerText.includes("Ctrl+Shift+T тайните и обратно"))`));
  await w.click(`[data-tab="1"] .name`);
  const front = `document.querySelector("[data-tab] [role=tab][aria-selected=true]")?.closest("[data-tab]").dataset.tab ?? null`;
  await w.until(`(${front})==="1"`);
  const shop = await words(`[data-tab="1"] .name`);
  await byKey();
  await appears(".secrets");
  check("by its key from a project, the way back is that project", await words(".secrets [data-do=back]"), `← ${shop}`);
  check("with the keyboard on it", await w.js(`document.activeElement?.dataset.do`), "back");
  await byKey();
  await goes(".secrets");
  check("the same key goes back to it", await w.js(front), "1");
  await byKey();
  await appears(".secrets");
  await w.key("Enter", "Enter", 13);
  await goes(".secrets");
  check("and so does the button", await w.js(front), "1");

  console.log("With the projects of the window");
  await byKey();
  await appears(".secrets [data-do=add]:not(:disabled)");
  const offered = `[...document.querySelectorAll("dialog fieldset label:has([data-project])")].map(e=>e.innerText.trim())`;
  await w.click(".secrets [data-do=add]");
  await appears("dialog [data-field=name]");
  const known = await w.js(offered);
  check("both are offered, by name", [known.length, known[0].startsWith(shop)], [2, true]);
  await byKey();
  await sleep(300);
  check("the key does not take an open form away", await has("dialog [data-field=name]"));
  await put("name", NAMES[0]);
  await put("value", SHOP);
  await w.click(`dialog [data-project="1"]`);
  await w.click("dialog [data-do=act]");
  await goes("dialog");
  await w.until(`${secrets}.length===1`);
  check("the new one is in the list, for its project", await words("[data-for]"), `за ${shop}`);
  check("a session does not know of it yet: said, with the way to the line", (await words("[data-not-known]"))?.startsWith("Сесия не знае за тези тайни, докато в CLAUDE.md"));
  await w.click("[data-do=line]");
  await appears(".uses [data-how][open] [data-line]");
  check("„Към реда“ goes to it, with the keyboard there", await w.js(`document.activeElement?.matches(".uses [data-how] summary")`));
  await w.click(".uses [data-do=back]");
  await appears("[data-not-known]");
  check("and the way back is to the page, with the keyboard on „Ползване на тайните“", await w.js("document.activeElement?.dataset.do"), "uses");
  await w.click(".secrets [data-do=add]");
  await put("name", NAMES[1]);
  await put("value", LINES);
  await w.click("dialog [data-do=act]");
  await w.until(`${secrets}.length===2`);
  check("the file stands in the data folder of this window", existsSync(join(data, "secrets.desk")));
  const onPage = `(()=>{const all=document.documentElement.outerHTML+[...document.querySelectorAll("input,textarea")].map(e=>e.value).join("\\n");return ${q(VALUES)}.filter(v=>all.includes(v))})()`;
  check("no value is on the page", await w.js(onPage), []);
  /** As the page of the project does it, without the form of the project. */
  const rename = (id, name) => w.js(`(async()=>{const ask=window.__TAURI_INTERNALS__.invoke,p=(await ask("arrangement")).projects.find(p=>p.id===${id});await ask("change_project",{id:${id},name:${q(name)},group:p.group,profile:p.profile,allowed:p.allowed})})()`);
  await rename(1, "Друго име");
  await w.js(`window.dispatchEvent(new Event("focus"))`);
  await w.until(`document.querySelector("[data-for]")?.innerText.includes("Друго име")`);
  check("a project renamed meanwhile has its new name at the next look", await words("[data-for]"), "за Друго име");
  await w.js(`window.__TAURI_INTERNALS__.invoke("remove_project",{id:2}).then(()=>1)`);
  await w.click(".secrets [data-do=add]");
  await appears("dialog [data-field=name]");
  await w.key("Escape", "Escape", 27);
  await goes("dialog");
  await w.js(`window.dispatchEvent(new Event("focus"))`);
  await sleep(500);
  await w.js("1"); // The list may come late, and only a look waits for it.
  await w.click(".secrets [data-do=add]");
  await appears("dialog [data-field=name]");
  check("and one that was removed is offered no more", await w.js(offered), ["Друго име"]);
  await w.key("Escape", "Escape", 27);
  await goes("dialog");

  console.log("A copy and its end");
  await press(1, "copy");
  await appears("[data-copied]");
  check("a copy is told, and the program holds the right one", [copied(), await w.js(onPage)], [holds(SHOP), []]);
  await w.picture("1-copied");
  await byKey();
  await goes(".secrets");
  const at = Date.now();
  while (copied() !== "empty" && Date.now() - at < 45_000) await sleep(250);
  check("it is gone by itself while he is in a project", [copied(), await has(".secrets")], ["empty", false]);
  console.log(`     after ${Math.round((Date.now() - at) / 1000)} s of waiting there`);

  console.log("Who may ask");
  // A text of a project never becomes a tag of the page: panels/files tries that. If one did, this is what
  // would hold it: the window runs only its own scripts.
  const foreign = await w.js(`(async()=>{const said=[];addEventListener("message",(e)=>said.push(e.data));const box=document.createElement("div");box.innerHTML='<img src="x" onerror="postMessage(1)">';const f=document.createElement("iframe");f.srcdoc="<script>parent.postMessage(2,'*')<\\/script>";box.append(f);document.body.append(box);postMessage("heard");await new Promise((r)=>setTimeout(r,2000));box.remove();return said})()`);
  check("a script that came with a text does not run, in the window or in a frame of it", foreign, ["heard"]);
  const main = JSON.parse(readFileSync(join(import.meta.dirname, "../src-tauri/capabilities/main.json"), "utf8"));
  const others = readdirSync(join(import.meta.dirname, "../src-tauri/capabilities")).filter((f) => f !== "main.json");
  check("only the capability of the main window has them", [main.windows, main.webviews, main.remote, main.permissions.includes("desk-secrets:default"), others], [["main"], undefined, undefined, true, []]);

  console.log("The ends of the program");
  const dialog = `document.querySelector("dialog[aria-labelledby=closing]")`;
  const waits = `/PS .*>$/.test(${screen}.join(""))`;
  let all;
  /** A PowerShell of the project, with its history in the data of the trial, runs and is asked about. */
  const agreed = async () => {
    await byKey();
    await goes(".secrets");
    await w.click(`[data-tab="1"] .name`);
    await w.click("[data-do=terminal]");
    await w.until(waits);
    await byKey();
    await appears(".secrets");
    const from = await words(".secrets [data-do=back]");
    await byKey();
    await goes(".secrets");
    await w.until(`${screen}.length`);
    await sleep(500);
    check("the key opens it from a terminal too, and nothing is typed there", [from, await w.js(waits)], ["← Друго име", true]);
    await byKey();
    await appears(`[data-secret="2"]`);
    await press(2, "copy");
    await appears("[data-copied]");
    all = family(w.pid);
    check("a PowerShell runs", all.some((p) => p.name.toLowerCase() === "powershell.exe"));
    w.cross();
    await w.until(dialog);
    void w.click("[data-do=close-all]").catch(() => {});
  };
  const ends = {
    "the cross": () => w.cross(),
    "the question, answered with „Спри ги и затвори“": agreed,
    "the end of the Windows session": () => desktop(w.pid, "EndSession"),
  };
  for (const [name, end] of Object.entries(ends)) {
    if (!(await has(".secrets"))) await byKey();
    await appears(`[data-secret="2"]`);
    await press(2, "copy");
    await appears("[data-copied]");
    const before = copied();
    all = family(w.pid);
    await end();
    await w.gone();
    check(`${name}: what was copied is gone with the program`, [before, copied()], [holds(LINES), "empty"]);
    check("and nothing of the window is left", await left(all, 60_000), []);
    w = await openIt();
  }
  // The icon stands only on the desktop that is seen. Its „Спри всичко и затвори“ calls the same two
  // functions as the cross: closing.rs, `from_the_corner`.
  console.log("skip „Спри всичко и затвори“ in the corner: the icon is only on the desktop that is seen");

  console.log("The nine looks");
  const opened = `document.querySelector("#look-choice")?.matches(":popover-open")`;
  const choose = async (what, value) => {
    if (!(await w.js(opened))) await w.click("[data-do=look]");
    await w.until(opened);
    await w.click(`#look-choice input[name=${what}][value="${value}"]`);
    await w.until(`document.querySelector('#look-choice input[name=${what}][value="${value}"]').checked`);
  };
  const readable = async (what) => {
    const { least, window, panels } = await measureHere(w, what);
    check(`${what} can be read, ${least.toFixed(2)} to 1 at the least`, [...window, ...panels], []);
  };
  await w.size(1280, 820);
  for (const look of ["modern", "2026", ...SEVEN])
    for (const theme of ["light", "dark"]) {
      if (await has(".secrets")) await w.click(".secrets [data-do=back]");
      await choose("theme", theme);
      await choose("colours", look);
      await w.key("Escape", "Escape", 27);
      await w.until(`!${opened}`);
      await w.click("#secrets");
      await appears(`[data-secret="2"]`);
      await press(1, "copy");
      await appears("[data-copied]");
      await w.picture(`${look}-${theme}-page`);
      await readable(`${look}, ${theme}: the page`);
      await press(1, "change");
      await appears("dialog [data-field=name]");
      await w.picture(`${look}-${theme}-form`);
      await readable(`${look}, ${theme}: the form`);
      await w.key("Escape", "Escape", 27);
      await goes("dialog");
      const out = await w.js(`(()=>{const p=document.querySelector(".secrets"),b=p.getBoundingClientRect();return [p.scrollWidth>p.clientWidth+1,[...p.querySelectorAll("button")].filter(e=>{const r=e.getBoundingClientRect();return r.width&&(r.left<b.left-1||r.right>b.right+1||e.scrollWidth>e.clientWidth+1)}).map(e=>e.innerText)]})()`);
      check(`${look}, ${theme}: nothing goes out of its place`, out, [false, []]);
    }
  await w.size(720, 520);
  await appears(".secrets");
  check("in the smallest window every button is there", await w.js(`[...document.querySelectorAll('[data-secret="1"] button')].every(e=>{const r=e.getBoundingClientRect();return r.left>=0&&r.right<=innerWidth})`));
  await w.picture("2-smallest");
  await w.size();

  console.log("What is left behind");
  await w.click(".secrets [data-do=back]");
  await w.click("#diagnostics");
  await appears("h1");
  check("„Диагностика“ names none of them", await w.js(`${q([...VALUES, ...NAMES])}.filter(v=>document.body.innerText.includes(v))`), []);
  all = family(w.pid);
  await w.close();
  check("nothing of the window is left", await left(all, 60_000), []);
  const files = filesIn(data);
  const holding = (what, but = []) => files.filter((one) => !but.some((name) => one.endsWith(name)) && shapes(what).some((form) => readFileSync(one).includes(form))).map((one) => one.slice(data.length + 1));
  check("no value in any file that the window left, the browser's own among them", [holding(VALUES), files.length > 50], [[], true]);
  check("and no name of a secret", holding(NAMES), []);
  console.log(`     ${files.length} files, ${(files.reduce((sum, one) => sum + statSync(one).size, 0) / 1e6).toFixed(1)} MB`);
});
