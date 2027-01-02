// The look of the window, point by point as in the task work/2026-12-27-look-in-window:
// `npm run trial:look`. Claude Code and Codex are stand-ins; the plain terminal is a real
// PowerShell, into which nothing is typed. The theme of Windows itself is read and never
// changed. With a folder as an argument the pictures for the user are kept there.
import { mkdirSync, rmdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { colours } from "../../panels/terminal/scripts/colours.mjs";
import { FOUR, measureFour } from "./contrast.mjs";
import { measureForms } from "./forms.mjs";
import { frames } from "./frames.mjs";
import { check, open, place, prepare, screen, sleep, text, trial } from "./window.mjs";

delete process.env.TRIAL_LOOK; // here the first start is the first one
const START = "article [data-do=start]";
const READY = `document.querySelector(".panel[data-ready=true]")`;
const NAMES = ["Каталог", "Търсачка", "Снимки", "Описания", "Преводи"];

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of ["Магазин", "Списание", "Блог"]) mkdirSync(join(folders, n), { recursive: true });
  const shop = join(folders, "Списание");
  writeFileSync(join(shop, "бележка.md"), "# Каталог\n\nПърви **важен** ред с [връзка](https://example.com) и `код`.\n");
  writeFileSync(join(shop, "бяла.html"), "<title>Без цветове</title><p style='font-size:40px'>Страница без свои цветове</p>");
  writeFileSync(join(shop, "жълта.html"), "<style>body{background:#ffee00;color:#003300}</style><p style='font-size:40px'>Страница със свои цветове</p>");
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const variables = { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` };
  let w, c, program;
  const start = async (begun) => {
    w = await open(data, variables, undefined, (pid) => ((program = pid), begun?.(pid)));
    c = colours(w, check);
  };
  const has = (selector) => w.js(`!!document.querySelector(${JSON.stringify(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${JSON.stringify(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const mark = (id) => `document.querySelector('[data-at="session-${id}"] .mark > span')?.innerText`;
  const says = (id, what) => w.until(`${mark(id)}===${JSON.stringify(what)}`);
  const opened = `document.querySelector("#look-choice")?.matches(":popover-open")`;
  const openChoice = async () => {
    if (!(await w.js(opened))) await w.click("[data-do=look]");
    await w.until(opened);
  };
  const choose = async (what, value) => {
    await openChoice();
    await w.click(`#look-choice input[name=${what}][value="${value}"]`);
    await w.until(`document.querySelector('#look-choice input[name=${what}][value="${value}"]').checked`);
    await sleep(150);
  };
  const shut = async () => {
    if (await w.js(opened)) await w.key("Escape", "Escape", 27);
    await w.until(`!${opened}`);
  };
  const both = async (look, theme) => (await choose("colours", look), await choose("theme", theme));
  const said = () => w.js(`[document.querySelector("style[data-colours]").dataset.colours,document.documentElement.dataset.theme??"as Windows",document.querySelectorAll("style[data-colours]").length]`);
  const kept = () => w.js(`(({colours,theme,terminals,forms})=>({colours,theme,terminals,forms}))(window.deskAppearance)`);
  const forms = () => w.js("document.documentElement.dataset.forms");
  /** Everything in sight that has a colour of its own. */
  const parts = [
    ["nav", "backgroundColor", "bar"], ["nav", "color", "on-bar"], [".tab.front", "backgroundColor", "tab-front"], [".tab.front", "borderBottomColor", "bar-mark"],
    [".sessions-row", "backgroundColor", "tab"], [".sessions-row .chosen", "backgroundColor", "tab-front"], [".places > .side", "backgroundColor", "side"],
    [".project > footer", "backgroundColor", "status"], [".project > footer", "color", "on-status"], ["[data-do=terminal]", "color", "on-status"],
  ];
  const terminal = [[".terminal .place", "backgroundColor", "term-page"], [".terminal .xterm-rows", "color", "term-text"], [".terminal .xterm-cursor", "outlineColor", "term-cursor"]];

  console.log("The first start");
  await start();
  const windows = (await w.js(`matchMedia("(prefers-color-scheme: dark)").matches`)) ? "dark" : "light";
  console.log(`     Windows is ${windows}`);
  check("nothing is chosen: Modern, as Windows is, the terminals follow, buttons of words only", [await kept(), await said(), await forms()], [{ colours: "modern", theme: "system", terminals: "follow", forms: "plain" }, ["modern", "as Windows", 1], "plain"]);
  await c.early("the first start");
  check("nothing may be drawn before the script of the page", await w.js(`document.querySelector("script[type=module]").getAttribute("blocking")`), "render");
  await c.have("the window", "modern", windows, [["nav", "backgroundColor", "bar"], ["html", "backgroundColor", "page"]]);

  console.log("The place for the choices");
  await w.click('[data-tab="3"] .name');
  await w.click("[data-do=look]");
  await w.until(opened);
  const inside = () => w.js(`(()=>{const b=document.querySelector("#look-choice").getBoundingClientRect(),f=document.querySelector("[data-do=look]").getBoundingClientRect();return [b.left>=0&&b.right<=innerWidth&&b.top>=0&&b.bottom<=innerHeight, b.bottom<=f.top||b.top>=f.bottom]})()`);
  check("from a project: in the window and beside its button", await inside(), [true, true]);
  /** Every choice is seen at once, and nothing has to be scrolled for. */
  const whole = () => w.js(`(b=>b.scrollHeight<=b.clientHeight||[b.clientHeight,b.scrollHeight])(document.querySelector("#look-choice"))`);
  check("and whole, for there is room under its button", await whole(), true);
  check("five choices, in Bulgarian, and each language by its own name", await w.js(`[...document.querySelectorAll("#look-choice fieldset")].map(f=>[f.querySelector("legend").innerText,[...f.querySelectorAll("label")].map(l=>l.innerText.trim())])`), [["Език", ["Български", "English"]], ["Тема", ["Както е Windows", "Светла", "Тъмна"]], ["Облик", ["Modern", "2026", "Острови", "Тънка линия", "Топла хартия", "Цвят на проекта", "Стъкло", "Пулт", "Цветни острови"]], ["Терминалът в светлата тема", ["Следва темата", "Остава тъмен"]], ["Бутони", ["1: с тънка линия", "2: само думи", "3: като във VS Code"]]]);
  check("the keyboard is on what is chosen now", await w.js(`[document.activeElement.name,document.activeElement.value]`), ["theme", "system"]);
  await w.key("ArrowDown", "ArrowDown", 40);
  await sleep(200);
  check("an arrow chooses, and it is seen at once behind the box", [await said(), await w.js(opened)], [["modern", "light", 1], true]);
  await c.have("chosen by the keyboard", "modern", "light", [["nav", "backgroundColor", "bar"], ["#look-choice", "backgroundColor", "float"]]);
  await w.key("Escape", "Escape", 27);
  check("Escape closes it, and the keyboard is on its button", [await w.js(opened), await w.js(`document.activeElement.dataset.do`)], [false, "look"]);

  console.log("The three forms of the buttons");
  const page = () => w.js(`JSON.stringify([[...document.documentElement.attributes].filter(a=>a.name!=="data-forms").map(a=>[a.name,a.value]),document.documentElement.getAttribute("style"),document.head.children.length,document.body.innerText])`);
  const form = () => w.js(`(()=>{const s=getComputedStyle(document.querySelector(".wide [data-do=changes]")),b=document.querySelector(".wide [data-do=changes]").getBoundingClientRect();return [s.borderTopColor==="rgba(0, 0, 0, 0)",s.borderTopLeftRadius,Math.round(b.height)]})()`);
  await openChoice();
  const [stood, seenForms] = [await page(), {}];
  for (const way of ["lined", "compact", "plain"]) {
    await choose("forms", way);
    seenForms[way] = await form();
    check(`${way}: in force at once, the choice stays open, and only this one attribute of the page is another`, [await forms(), await w.js(opened), (await page()) === stood], [way, true, true]);
    await w.picture(`forms-${way}`);
  }
  check("the three are three", new Set(Object.values(seenForms).map(String)).size, 3);
  console.log(`     no line, corner, height of „Промени“: ${JSON.stringify(seenForms)}`);
  await shut();

  console.log("Five sessions, one in sight and the rest hidden");
  await w.click(`[data-tab="3"] .name`);
  const ids = [];
  for (const [n, account] of ["claude-personal", "codex-work", "claude-work", "codex-personal", "claude-work"].entries()) {
    ids.push(await w.make(account));
    await w.click(START);
    await w.until(account.startsWith("codex") ? READY : `${screen}.some(r=>r.startsWith("[events:"))`);
    await w.menu("rename", `session-${ids[n]}`);
    await w.type(NAMES[n]);
    await w.key("Enter", "Enter", 13);
  }
  const line = async (id, ...all) => {
    await w.choose(id);
    await w.click(".xterm-screen");
    for (const one of all) await w.line(one);
  };
  await line(ids[2], "work", "ask");
  await says(ids[2], "Чака те: разрешение за Bash");
  await line(ids[4], "work", "stop");
  await says(ids[4], "Спряна от теб");
  await line(ids[0], "work");
  await says(ids[0], "Работи");
  await w.click(`[data-path="бележка.md"]`);
  await appears(".cm-content");
  await w.choose(ids[0]);
  await w.until(`${screen}.length>2`);
  const before = await w.js(screen);
  for (const [look, theme] of FOUR) {
    await both(look, theme);
    check(`${look}, ${theme}: one file of colours is loaded, the other is gone`, await said(), [look, theme, 1]);
    const title = (await (await frames(200))(program)).at(-1)?.title;
    check(`${look}, ${theme}: the bar with the title, which Windows draws, follows at once`, theme === "dark" ? title < 128 : title > 128);
    await c.have("the window", look, theme, parts);
    await c.have("the terminal in front", look, theme, terminal);
    await c.have("the editor", look, theme, [[".cm-editor", "backgroundColor", "editor"], [".cm-content", "color", "on-editor"]]);
    await shut();
    await w.choose(ids[2]);
    await w.until(`${screen}.length>2`);
    await c.have("a terminal that was hidden", look, theme, [[".terminal .place", "backgroundColor", "term-page"], [".terminal .xterm-rows", "color", "term-text"]]);
    await w.choose(ids[1]);
    await w.until(READY);
    await c.have("a conversation that was hidden", look, theme, [[".talk .panel", "color", "text"]]);
    await w.choose(ids[0]);
    await w.until(`${screen}.length>2`);
    await sleep(200);
    await w.picture(`five-${look}-${theme}`);
  }
  check("the screen of the terminal is as it was", await w.js(screen), before);

  console.log("A terminal that stays dark in the light theme");
  await both("modern", "light");
  await choose("terminals", "dark");
  const dark = [[".terminal .place", "backgroundColor", "term-page"], [".terminal .xterm-rows", "color", "term-text"]];
  await c.have("the terminal", "modern", "dark", dark);
  await c.have("the window round it", "modern", "light", parts);
  await w.picture("choice-terminal-dark");
  await choose("colours", "2026");
  await c.have("it takes the dark colours of the other look", "2026", "dark", dark);
  await choose("terminals", "follow");
  await c.have("and follows again", "2026", "light", dark);
  await choose("colours", "modern");
  check("from the bar at the bottom: in the window and beside its button", await inside(), [true, true]);
  check("and whole there too", await whole(), true);
  await w.picture("choice");
  await w.size(720, 520);
  check("in the smallest window too", await inside(), [true, true]);
  await w.size();

  console.log("As Windows is, while it changes");
  await choose("theme", "system");
  await shut();
  for (const mode of ["light", "dark", "light"]) {
    await c.windows(mode);
    await c.have("Windows changed", "modern", mode, [...parts, ...terminal]);
  }
  await c.windows();

  console.log("What is chosen, and what is under the mouse");
  /** Its ground as it is seen, whether it has a line of its own, and whether it is bold. */
  const looks = (selector) => w.js(`(()=>{
    const e=document.querySelector(${JSON.stringify(selector)}),s=getComputedStyle(e),clear=(x)=>/rgba.*, 0\\)$|transparent/.test(x);
    const dot=new OffscreenCanvas(1,1).getContext("2d",{willReadFrequently:true});const all=[];for(let n=e;n;n=n.parentElement)all.unshift(getComputedStyle(n).backgroundColor);
    for(const one of all){dot.fillStyle=one;dot.fillRect(0,0,1,1)}
    return {ground:[...dot.getImageData(0,0,1,1).data].slice(0,3).join(","),line:s.boxShadow!=="none"||[s.borderBottomColor,s.borderTopColor].some((x,i)=>parseFloat([s.borderBottomWidth,s.borderTopWidth][i])>1&&!clear(x))}})()`);
  const over = async (selector) => {
    const [x, y] = await w.js(`(()=>{const b=document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect();return [b.x+b.width/3,b.y+b.height/2]})()`);
    await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
    await w.until(`document.querySelector(${JSON.stringify(selector)}).matches(":hover")`);
    await sleep(60);
  };
  const apart = async (what, chosen, other) => {
    await over(chosen);
    const a = await looks(chosen);
    const still = await looks(other);
    await over(other);
    const b = await looks(other);
    check(`${what}: the chosen one has a line, the one under the mouse another ground and no line`, [a.line, b.line, a.ground !== b.ground, b.ground !== still.ground], [true, false, true, true]);
    return b;
  };
  for (const [look, theme] of FOUR) {
    await both(look, theme);
    await shut();
    // A project that waits has its colour above; the line of the chosen one is under it.
    await apart(`${look}, ${theme}: the projects`, '[data-tab="3"]', '[data-tab="2"]');
    await apart(`${look}, ${theme}: the sessions`, `[data-at="session-${ids[0]}"]`, `[data-at="session-${ids[1]}"]`);
    await over(`[data-at="session-${ids[2]}"]`);
    check(`${look}, ${theme}: a tab under the mouse is read`, await weakest(`[data-at="session-${ids[2]}"]`), []);
    await over('[data-tab="2"] .name');
    check(`${look}, ${theme}: a project under the mouse is read, its cross too`, await weakest('[data-tab="2"]'), []);
    for (const button of ["[data-do=look]", "[data-do=terminal]", ".wide [data-do=changes]", ".wide [data-do=together]", "[data-new=codex]", ".line [data-do=end]", '[data-tab="2"] [data-do=close-project]', "[data-do=add-project]", "[data-do=tab-menu]", "[data-do=fold]"]) {
      await over(button);
      check(`${look}, ${theme}: ${button} under the mouse is read`, await weakest(button), []);
    }
    await w.key("KeyK", "k", 75, 2);
    await appears("dialog [role=option]");
    await apart(`${look}, ${theme}: the quick choice`, "dialog [aria-selected=true]", "dialog [aria-selected=false]");
    check(`${look}, ${theme}: it is read, both rows`, [...(await weakest("dialog [aria-selected=true]")), ...(await weakest("dialog [aria-selected=false]"))], []);
    await w.key("Escape", "Escape", 27);
    await w.menu(null, `session-${ids[0]}`);
    await apart(`${look}, ${theme}: the menu of a tab`, "[role=menu] button:focus", "[role=menu] [data-do=close]");
    await over("[role=menu] [data-do=ask]");
    check(`${look}, ${theme}: the red of the menu under the mouse is read`, await weakest("[role=menu] [data-do=ask]"), []);
    await w.key("Escape", "Escape", 27);
  }
  /** The texts in this place that are weaker than 4.5 as they are now. */
  async function weakest(selector) {
    return w.js(`(()=>{
      const dot=new OffscreenCanvas(1,1).getContext("2d",{willReadFrequently:true});
      const light=()=>{const [r,g,b]=[...dot.getImageData(0,0,1,1).data].map(x=>x/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
      const put=(c)=>{dot.fillStyle=c;dot.fillRect(0,0,1,1)};
      const top=document.querySelector(${JSON.stringify(selector)}),weak=[];
      for(const e of [top,...top.querySelectorAll("*")]){
        if(![...e.childNodes].some(n=>n.nodeType===3&&n.data.trim())||!e.checkVisibility()) continue;
        const all=[];for(let n=e;n;n=n.parentElement)all.unshift(getComputedStyle(n).backgroundColor);
        all.forEach(put);const a=light();put(getComputedStyle(e).color);const b=light();
        const ratio=(Math.max(a,b)+.05)/(Math.min(a,b)+.05); if(ratio<4.5) weak.push(e.innerText+" "+ratio.toFixed(2));
      } return weak})()`);
  }

  console.log("Every text and every button in the four looks, the buttons in the three forms");
  const all = async (what) => {
    const weak = await measureFour(w);
    check(`${what}: every text of the window has a contrast of 4.5 or more`, weak.window, []);
    await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
    check(`${what}: every button of the window has its form`, await measureForms(w), []);
    if (weak.panels.length) console.log(`     of a panel: ${weak.panels.join("; ")}`);
  };
  await both("modern", "light");
  await all("a project with five sessions, and the place for the choices");
  await shut();
  await w.beside("tasks");
  await appears(".tasks");
  await all("the tasks, beside an open file");
  await w.beside("tasks");
  await w.click("[data-new=claude-code]");
  await appears(START);
  await all("a new session");
  await w.menu("close");
  await w.until(`${text("[data-what=closed]")}==="1"`);
  await w.click("[data-do=closed]");
  await all("the closed sessions");
  await w.key("Escape", "Escape", 27);
  await w.menu("close", `session-${ids[0]}`);
  await appears(".ask");
  await all("a question under a tab");
  await w.key("Escape", "Escape", 27);
  await w.menu("ask", `session-${ids[0]}`);
  await appears(".ask [data-do=remove]");
  await all("the question before a session goes for good");
  await w.key("Escape", "Escape", 27);
  await w.js(`document.querySelector("summary").click()`);
  await all("the state of the conversation or the processes, unfolded");
  await w.key("KeyO", "О", 79, 10);
  await all("Общ преглед");
  await w.click("li[data-project='1'] [data-do=change]");
  // The form moves „Първи стъпки“ to one pixel from the lower edge. As the keyboard brings it: with room for its ring.
  await w.js(`document.querySelector("[data-do=first-steps]").scrollIntoView({block:"nearest"})`);
  await all("a project that is changed");
  for (const account of ["codex-work", "codex-personal"]) await w.click(`input[name=allowed][value=${account}]`);
  await w.click("form [data-control=main]");
  await w.until(`!document.querySelector("form")`);
  await w.ofProject(1, "remove");
  await all("a project that is about to go");
  await w.page("#accounts");
  await appears("[data-what=accounts]");
  await all("the accounts");
  await w.click("#tab-overview");
  await w.page("#diagnostics");
  await appears("[data-what=heard]");
  await w.click("#four");
  await w.until(`!document.querySelector("#four").disabled`);
  // The press has put it at the very edge, with no place for its ring. The keyboard brings it to the middle.
  await w.js(`document.querySelector("#four").scrollIntoView({block:"center"})`);
  await all("Диагностика, with results");

  console.log("A page of HTML keeps its own colours");
  await w.click(`[data-tab="3"] .name`);
  await appears(".tree");
  for (const page of ["бяла.html", "жълта.html"]) {
    await appears(`[data-path="${page}"]`);
    await w.click(`[data-path="${page}"]`);
    await w.until(`document.querySelector(".tab[data-doc].front")?.dataset.doc===${JSON.stringify(page)}`);
    if (!(await has("iframe"))) await w.key("KeyV", "V", 86, 10);
    await w.until(`document.querySelector("iframe")?.contentDocument?.body?.innerText.includes("Страница")`);
    const seen = [];
    for (const [look, theme] of FOUR) {
      await both(look, theme);
      await shut();
      await sleep(300);
      const [x, y, width, height] = await w.js(`(()=>{const b=document.querySelector("iframe").getBoundingClientRect();return [b.x,b.y,b.width,b.height].map(Math.ceil)})()`);
      // Without its last points, which it may share with the edges of the window.
      seen.push((await w.send("Page.captureScreenshot", { clip: { x, y, width: width - 2, height: height - 2, scale: 1 } })).data);
    }
    check(`${page}: the same picture in the four`, seen.map((s) => s === seen[0]), [true, true, true, true]);
    if (page === "жълта.html") await w.picture("page-dark");
  }

  console.log("The next start");
  for (const [look, theme] of [...FOUR.filter(([, t]) => t !== windows), ...FOUR.filter(([, t]) => t === windows)]) {
    await both(look, theme);
    await shut();
    await w.click("#tab-overview");
    w.cross();
    await sleep(600);
    if (await w.js(`!!document.querySelector("dialog[open]")`).catch(() => false)) void w.click("[data-do=close-all]").catch(() => {});
    await w.gone();
    const watch = await frames();
    let seen;
    await start((pid) => (seen = watch(pid)));
    check(`${look}, ${theme}: it is kept`, [await kept(), await said()], [{ colours: look, theme, terminals: "follow", forms: "plain" }, [look, theme, 1]]);
    await c.early(`${look}, ${theme}`);
    const all = await seen;
    const wrong = all.filter((f) => (theme === "dark" ? f.light > 50 : f.light < 50));
    check(`${look}, ${theme}, with Windows ${windows}: ${all.length} pictures of the window from its first moment, ${all[0]?.at} ms after the start, none in the other theme`, [all.length > 20, wrong.slice(0, 5)], [true, []]);
    const title = all.at(-1)?.title;
    check("the bar with the title, which Windows draws, is in the same theme", theme === "dark" ? title < 128 : title > 128);
    await w.click(`[data-tab="3"] .name`);
    await appears("[data-do=look]");
  }
  await choose("theme", "system");
  await choose("terminals", "dark");
  await choose("forms", "compact");
  await shut();
  await w.close();

  console.log("What cannot be read");
  const file = join(data, "project-desk.sqlite");
  const db = new DatabaseSync(file);
  check("the choice is in the database, and nothing else is with it", JSON.parse(db.prepare("SELECT choice FROM appearance").get().choice), { colours: "2026", forms: "compact", language: "bg", lettersInFiles: 0, lettersInTerminal: 0, terminals: "dark", theme: "system" });
  db.close();
  await start();
  check("the next start has it from its first moment", [await kept(), await forms()], [{ colours: "2026", theme: "system", terminals: "dark", forms: "compact" }, "compact"]);
  await w.close();
  /** Beside the open window nobody else gets into the database. */
  const write = (choice) => {
    const db = new DatabaseSync(file);
    db.prepare("UPDATE appearance SET choice = ?").run(choice);
    db.close();
  };
  write('{"colours":"2026","theme":"dark","terminals":"dark"}');
  await start();
  check("a choice from before the buttons is still in force, with the buttons as at first", [await kept(), await forms()], [{ colours: "2026", theme: "dark", terminals: "dark", forms: "plain" }, "plain"]);
  await w.close();
  write('{"theme":"розова"}');
  await start();
  check("the window opens as the first time", await kept(), { colours: "modern", theme: "system", terminals: "follow", forms: "plain" });
  await w.close();

  console.log("A project that lost its folder");
  rmdirSync(join(folders, "Блог")); // rmSync of Node 24 leaves a folder with a Cyrillic name, and says nothing
  await start();
  await w.click(`[data-tab="1"] .name`);
  await appears("[data-do=files-again]");
  await w.click("[data-new=codex]");
  await appears("[data-what=row-problem]");
  await all("without its folder, and with a program that it does not allow");
  await w.close();
});
