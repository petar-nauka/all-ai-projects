// The seven looks of 2027 behind „Облик“: `npm run trial:seven`. A working day is made once, with a
// conversation that waits, a terminal that works, the files and the editor; then each look is chosen
// by a press, in the light and in the dark theme, looked at, measured, and opened again. Claude Code
// and Codex are stand-ins, and everything in it is made up. With a folder as an argument the pictures
// are kept there: day-<look>-<theme>.png, as wide as those that were drawn.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { measureHere, SEVEN } from "./contrast.mjs";
import { app, began, check, open, place, prepare, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const NAMES = ["Modern", "2026", "Острови", "Тънка линия", "Топла хартия", "Цвят на проекта", "Стъкло", "Пулт", "Цветни острови"];
const TITLES = Object.fromEntries(SEVEN.map((look, n) => [look, NAMES[n + 2]]));
const THEMES = ["light", "dark"];
const only = process.env.TRIAL_SEVEN?.split(",") ?? SEVEN;
const file = (name) => readFileSync(join(app, "../theme/looks", name), "utf8");
/** The names of the forms, with what stands after them. */
const formsIn = (css) => Object.fromEntries([...css.matchAll(/^\s*(--f-[\w-]+):\s*([^;]+);/gm)].map(([, name, value]) => [name, value]));
const PLAIN = formsIn(file("forms.css"));
/** What a look gives the panels: the first block of its file for each of them. */
const panelsOf = (look) => {
  const all = join(app, "../theme/looks/panels");
  const files = (existsSync(all) ? readdirSync(all) : []).map((panel) => join(all, panel, `${look}.css`)).filter((path) => existsSync(path));
  return Object.assign({}, ...files.map((path) => formsIn(readFileSync(path, "utf8").split("}")[0])));
};
/** A build may write a value shorter: .08em for 0.08em, and a sign for its number. */
const flat = (value) => value.replace(/\\([0-9a-f]{1,6})\s?/gi, (_, sign) => String.fromCodePoint(parseInt(sign, 16))).replace(/\s+/g, " ").replace(/\b0\./g, ".");

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const projects = ["Магазин", "Сайт на училището", "Отчети 2026", "Бележки", "Чат бот", "Архив снимки"];
  for (const n of projects) mkdirSync(join(folders, n), { recursive: true });
  const shop = join(folders, "Магазин");
  for (const n of ["src/cart", "src/pages", "tests", "docs"]) mkdirSync(join(shop, n), { recursive: true });
  for (const n of ["src/cart/cart.ts", "src/cart/delivery.ts", "src/cart/discount.ts", "src/cart/rules.json", "src/main.ts", "tests/cart.test.ts", "tests/delivery.test.ts", "docs/доставка.md", "package.json"]) writeFileSync(join(shop, n), "{}\n");
  writeFileSync(join(shop, "README.md"), "# Кошница\n\nТук се смятат цените, отстъпките и доставката на магазина. Всяка промяна минава първо през тестовете.\n\n## Отстъпки\n\n- **Първа поръчка:** 10 % за нов клиент\n- **Редовен клиент:** 5 % за всяка следваща\n- **Код:** важи до датата в `rules.json`\n\n## Тестове\n\n```sh\nnpm test -- cart\n```\n\nПълното описание е в [docs/доставка.md](docs/доставка.md).\n\n> Не променяй цените направо в базата.\n");
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  let w;
  const start = async () => {
    w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
    await w.size(1920, 1080);
  };
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const opened = `document.querySelector("#look-choice")?.matches(":popover-open")`;
  const field = (what, value) => `#look-choice input[name=${what}][value="${value}"]`;
  const choose = async (what, value) => {
    if (!(await w.js(opened))) await w.click("[data-do=look]");
    await w.until(opened);
    await w.click(field(what, value));
    await w.until(`document.querySelector(${q(field(what, value))}).checked`);
    await sleep(150);
  };
  const shut = async () => {
    if (await w.js(opened)) await w.key("Escape", "Escape", 27);
    await w.until(`!${opened}`);
  };
  /** What stands in the page: the look, the theme, how many files of colours. */
  const said = () => w.js(`[document.querySelector("style[data-colours]").dataset.colours,document.documentElement.dataset.theme??"as Windows",document.querySelectorAll("style[data-colours]").length]`);
  const kept = () => w.js(`(({colours,theme})=>({colours,theme}))(window.deskAppearance)`);
  /** The letters of this place are those of a page that is not marked as Bulgarian. Not every font
   * of these looks has two forms of them; `needed` asks that too, where the font has. The two
   * pictures are compared point by point, so the ground is one colour in them. The same letters are
   * now and then a step or two of 255 different from one picture to the next; another form of a
   * letter was measured to be 187 and more. */
  const usual = async (selector, needed = false) => {
    const drawn = async (lang, rule) => {
      await w.js(`(async()=>{document.documentElement.lang="${lang}";document.documentElement.style.setProperty("--letters",${q(rule)});await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))})()`);
      const [x, y, width, height] = await w.js(`(b=>[b.x,b.y,b.width,b.height])(document.querySelector(${q(selector)}).getBoundingClientRect())`);
      return (await w.send("Page.captureScreenshot", { clip: { x, y, width, height, scale: 1 } })).data;
    };
    await w.js(`document.documentElement.style.setProperty("--f-ground","var(--page)")`);
    const now = await drawn("bg", "");
    const other = await drawn("ru", "normal");
    const without = needed && (await drawn("bg", "normal"));
    await w.js(`document.documentElement.style.removeProperty("--f-ground")`);
    await drawn("bg", "");
    const seen = await differs(now, other);
    if (needed && (await differs(without, other)).most < 100) return "no difference without the rule";
    return seen.most <= 4 || seen;
  };
  /** Where two pictures of one place are not the same: the box, how many points, and by how much at most. */
  const differs = (one, two) => w.js(`(async()=>{const points=async(t)=>{const i=await createImageBitmap(new Blob([Uint8Array.from(atob(t),c=>c.charCodeAt(0))])),c=new OffscreenCanvas(i.width,i.height).getContext("2d");c.drawImage(i,0,0);return c.getImageData(0,0,i.width,i.height)};const a=await points("${one}"),b=await points("${two}");const o={sizes:[a.width,a.height,b.width,b.height],left:1e9,top:1e9,right:0,bottom:0,points:0,most:0};if(a.width!==b.width||a.height!==b.height)return {...o,most:255};for(let k=0;k<a.data.length;k++){const d=Math.abs(a.data[k]-b.data[k]);if(!d)continue;const n=k>>2,x=n%a.width,y=Math.floor(n/a.width);o.left=Math.min(o.left,x);o.right=Math.max(o.right,x);o.top=Math.min(o.top,y);o.bottom=Math.max(o.bottom,y);o.points++;o.most=Math.max(o.most,d)}return o})()`);
  /** How many points of this place have the coloured edges by which Windows sharpens letters, and how
   * many it would have if nothing around the head of the editor had a place or a height of its own. A
   * part of the page that has one can take the edges from what is drawn after it, far from it too. */
  const edges = async (selector) => {
    const count = async () => {
      const [x, y, width, height] = await w.js(`(b=>[b.x,b.y,b.width,b.height])(document.querySelector(${q(selector)}).getBoundingClientRect())`);
      const { data } = await w.send("Page.captureScreenshot", { clip: { x, y, width, height, scale: 1 } });
      return w.js(`(async()=>{const i=await createImageBitmap(new Blob([Uint8Array.from(atob("${data}"),c=>c.charCodeAt(0))])),c=new OffscreenCanvas(i.width,i.height).getContext("2d");c.drawImage(i,0,0);const d=c.getImageData(0,0,i.width,i.height).data;let n=0;for(let k=0;k<d.length;k+=4){const r=d[k]-d[k+1],b=d[k+2]-d[k+1];if(Math.abs(r)>25&&Math.abs(b)>25&&r*b<0)n++}return n})()`);
    };
    const style = (css) => w.js(`(async()=>{let s=document.querySelector("#plain-head");if(!s){s=document.createElement("style");s.id="plain-head";document.head.append(s)}s.textContent=${q(css)};await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))})()`);
    const now = await count();
    await style(`.places>[aria-label="Редактор"],.places>[aria-label="Редактор"]>header{position:static!important;z-index:auto!important}`);
    const plain = await count();
    await style("");
    return [now, plain];
  };
  /** The letters of the conversation, with a file open beside it. */
  const sharp = async (here) => {
    const lost = [];
    for (const selector of [".panel .card", ".panel .write"]) {
      const [now, plain] = await edges(selector);
      if (now < plain * 0.95) lost.push([selector, now, plain]);
    }
    check(`${here}: the editor beside a conversation takes no coloured edges from its letters`, lost, []);
  };
  const word = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();

  console.log("A working day");
  await start();
  if (!(await w.js(`!!document.querySelector("#edge")`))) await w.click("nav [data-do=edge]");
  await appears("#edge");
  const tabOf = (name) => `[...document.querySelectorAll("[data-tab]")].find(t=>t.querySelector(".text").innerText===${q(name)})?.dataset.tab`;
  const project = async (name) => {
    await w.click(`[data-tab="${await w.js(tabOf(name))}"] .name`);
    await w.until(`document.querySelector("nav .tab.front .text")?.innerText===${q(name)}`);
  };
  const claude = async (...lines) => {
    const id = await w.make("claude-personal");
    await press("[data-front] [data-do=start]");
    await w.until(`${began} && document.querySelector("[data-front] .xterm-rows")?.innerText.includes("[events:")`);
    for (const line of lines) await w.line(line);
    return id;
  };
  const mark = (id, what) => w.until(`document.querySelector('[data-at="session-${id}"] [data-mark]')?.dataset.class===${q(what)}`);
  await project("Отчети 2026");
  await mark(await claude("work", "ask"), "waits");
  await project("Чат бот");
  await mark(await claude("work"), "works");
  await project("Бележки");
  await w.make("claude-personal"); // not started
  // Four with the names that they get, and two of them side by side: for the narrower window.
  await project("Архив снимки");
  for (let i = 0; i < 4; i++) await w.make("claude-personal");
  await w.menu("beside", await w.js(`document.querySelector(".sessions-row [data-session]").dataset.at`));
  await w.until(`document.querySelectorAll("[data-half]").length===2`);
  await project("Магазин");
  await w.make("codex-work", "conversation");
  const talk = Number(await w.js(`document.querySelector(".sessions-row [role=tab][aria-selected=true]").closest("[data-session]").dataset.session`));
  await press("[data-front] [data-do=start]");
  await appears(".panel[data-ready=true]");
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
  };
  await say("steps");
  await w.until(`document.querySelectorAll(".answer[data-over=true] .under").length===1`);
  await appears(".panel[data-ready=true]");
  await say("ask-command");
  await mark(talk, "waits");
  const cart = await claude("echo проверявам тестовете на кошницата", "work");
  await mark(cart, "works");
  const over = await claude("work", "done");
  for (const [id, name] of [[cart, "кошница"], [over, "доставка"], [talk, "цени"]]) {
    await w.menu("rename", `session-${id}`);
    await w.type(name);
    await w.key("Enter", "Enter", 13);
  }
  await appears('[data-path="README.md"]');
  await w.click('[data-path="README.md"]');
  await appears(".cm-content");
  const openFile = async (path) => {
    await w.click(`[data-path="${path}"]`);
    await w.until(`document.querySelector(".tab.front[data-doc]")?.dataset.doc===${q(path)}`);
    // The tab is there before the text: what is typed until then goes nowhere.
    await w.until(`!["waiting",undefined].includes(document.querySelector("footer [data-record]")?.dataset.record)`);
  };
  await openFile("package.json");
  await w.click(".cm-content");
  await w.type(" ");
  await w.until(`document.querySelector(".state[data-unsaved=true]")`);
  await openFile("README.md");
  await w.choose(talk);
  await w.menu("beside", `session-${cart}`);
  await w.until(`document.querySelectorAll("[data-half]").length===2`);
  const seen = await w.js(`[...document.querySelectorAll(".sessions-row [data-session]")].map(t=>[t.querySelector(".name").innerText,t.dataset.how??"",t.classList.contains("chosen"),t.classList.contains("beside")])`);
  check("two sessions side by side, one waits and one works", seen, [["цени", "waits", true, false], ["кошница", "works", false, true], ["доставка", "over", false, false]]);
  // About as wide as they are drawn: the files narrower, the sessions wider.
  await w.drag("[data-border='0']", -130);
  await w.drag("[data-border='1']", 90);
  const number = await w.js(`document.documentElement.dataset.projectColour`);
  check("every project has a colour of its own, from 1 to 10", await w.js(`(all=>[all.every(n=>n>=1&&n<=10),new Set(all).size])([...document.querySelectorAll("nav [data-tab]")].map(t=>Number(t.dataset.projectColour)))`), [true, 6]);

  await w.click("[data-do=look]");
  await w.until(opened);
  check("„Облик“ offers nine by name", await w.js(`[...document.querySelectorAll("#look-choice input[name=colours]")].map(i=>[i.value,i.closest("label").innerText.trim()])`), ["modern", "2026", ...SEVEN].map((v, n) => [v, NAMES[n]]));
  await shut();
  const escape = () => w.key("Escape", "Escape", 27);
  /** Once, on 2026-12-30 with answers 1,500 ms late, „Пусни“ did not come there, and nobody knows
   * why: a refusal, the account, or an answer that never came. The next time the page says it. */
  const stopped = async (e) => {
    const [says, form, asked] = await w.js(`[document.querySelector("article")?.innerText,document.querySelector("article form.before-start")?.outerHTML??"there is none",window.answersLate?.open()??"known only with TRIAL_LATE"]`);
    console.log(`     the session says: ${q(says)}\n     its form: ${form}\n     not answered yet: ${q(asked)}`);
    await w.picture("stopped-here");
    throw e;
  };
  /** The other places of the window: how one gets there, and back. */
  const PLACES = [
    ["the place for the choices", async () => (await w.click("[data-do=look]"), await w.until(opened)), shut],
    ["the quick choice", async () => (await w.key("KeyK", "k", 75, 2), await appears("dialog [role=option]")), escape],
    ["the menu of a tab", () => w.menu(null, `session-${over}`), escape],
    ["the question before a session goes for good", async () => (await w.menu("ask", `session-${over}`), await appears(".ask [data-do=remove]")), escape],
    ["the tasks", async () => (await w.click("[data-do=tasks]"), await appears(".tasks")), async () => (await w.click("[data-do=tasks]"), await w.until(`!document.querySelector(".tasks")`))],
    ["a part of a file that is marked", async () => (await w.click(".cm-content"), await w.key("KeyA", "a", 65, 2), await appears("[data-do=send]:enabled")), async () => (await w.key("Home", "Home", 36), await w.until(`document.querySelector("[data-do=send]")?.disabled!==false`))],
    ["a session before its start", async () => (await project("Бележки"), await appears("article [data-do=start]").catch(stopped)), () => project("Магазин")],
    ["Общ преглед", async () => (await w.click("#tab-overview"), await appears("section.overview")), async () => {}],
    ["the accounts", async () => (await w.click("#accounts"), await appears("[data-what=accounts]")), () => project("Магазин")],
  ];
  for (const [look, name] of [["modern", "Modern"], ["2026", "2026"]])
    for (const theme of THEMES) {
      await choose("theme", theme);
      await choose("colours", look);
      await shut();
      await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1079 });
      await w.js(`document.activeElement.blur()`);
      await sharp(`${name}, ${theme}`);
    }
  const numbers = {};
  for (const look of only) {
    const own = formsIn(file(`forms-${look}.css`));
    const panels = panelsOf(look);
    for (const theme of THEMES) {
      const here = `${TITLES[look]}, ${theme}`;
      await choose("theme", theme);
      await choose("colours", look);
      check(`${here}: in force at once, and the choice stays open`, [await said(), await w.js(opened)], [[look, theme, 1], true]);
      check(`${here}: no name in „Облик“ is on two lines`, await w.js(`(()=>{const r=document.createRange();return [...document.querySelectorAll("#look-choice .two label")].filter(l=>(r.selectNodeContents(l.lastChild),r.getClientRects().length!==1)).map(l=>l.innerText)})()`), []);
      if (theme === "light") await w.picture(`choice-${look}`);
      await shut();
      await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1079 });
      await w.js(`document.activeElement.blur()`);
      const inPage = await w.js(`(s=>Object.fromEntries(${q([...Object.keys(PLAIN), ...Object.keys(panels)])}.map(n=>[n,s.getPropertyValue(n).trim()])))(getComputedStyle(document.documentElement))`);
      const written = (all, n) => !all[n].includes("var(") && !all[n].includes("light-dark(");
      const other = Object.keys(own).filter((n) => own[n] !== PLAIN[n] && written(own, n) && flat(inPage[n]) !== flat(own[n]));
      check(`${here}: its forms are in force, by name`, other, []);
      check(`${here}: and what it gives the panels, ${Object.keys(panels).length} names`, Object.keys(panels).filter((n) => (written(panels, n) ? flat(inPage[n]) !== flat(panels[n]) : !inPage[n])), []);
      if (["console", "colour-islands"].includes(look)) {
        const colour = (name) => `(e=>{e.style.color="var(${name})";document.body.append(e);const c=getComputedStyle(e).color;e.remove();return c})(document.createElement("i"))`;
        const lies = (selector) => `getComputedStyle(document.querySelector(${q(selector)})).backgroundColor`;
        const reached = [`${lies("nav .tab.front .numbers [data-waits]")}===${colour("--wait-fill")}`, `${lies('[data-half] .line[data-how="waits"]')}===${colour("--wait-fill")}`, `getComputedStyle(document.querySelector('[data-half] .line[data-how="waits"] .mark span')).color===${colour("--on-wait-fill")}`];
        check(`${here}: the number and the words that the overview panel draws have the forms of the look`, await w.js(`[${reached}]`), [true, true, true]);
      }
      // What only the window knows, in the list and on the cards: the colour and the letter of each
      // project are those of its tab, and the list says how many sessions it has.
      const known = await w.js(`(()=>{const seen=(e)=>!!e&&e.getClientRects().length>0,like=(e)=>[getComputedStyle(e).backgroundColor,e.dataset.letter];
        const tabs=new Map([...document.querySelectorAll("nav [data-tab]")].map(t=>[t.dataset.tab,t.querySelector(".chip")]));
        const rows=[...document.querySelectorAll("section.projects [data-part=rest] [data-project]")],cards=[...document.querySelectorAll("section.sessions .top [data-line]")];
        const chips=(all,of)=>all.filter(e=>seen(e.querySelector(".chip"))).filter(e=>String(like(e.querySelector(".chip")))===String(like(tabs.get(of(e))))).length;
        const byName=(card)=>[...tabs].find(([,chip])=>chip.closest("[data-tab]").querySelector(".text").innerText===card.querySelector(".project").innerText)[0];
        return {edge:document.querySelector("#edge").offsetWidth,rows:chips(rows,r=>r.dataset.project),cards:chips(cards,byName),many:rows.filter(r=>seen(r.querySelector(".sessions"))).map(r=>r.querySelector(".name").innerText+" "+r.querySelector(".sessions").innerText)}})()`);
      const chip = (name) => (panels[name] === "grid" ? 1 : 0);
      // At the usual width of the left panel. In its narrowest the names have that room (panels/projects/README.md).
      const many = panels["--f-projects-sessions"] === "block" ? ["Архив снимки 4", "Бележки 1", "Магазин 3", "Отчети 2026 1", "Чат бот 1"] : [];
      check(`${here}: the list and the cards show the colour, the letter and the number that the window gives them`, known, { edge: 240, rows: 6 * chip("--f-projects-chip"), cards: 3 * chip("--f-overview-chip"), many });
      // A screen that is set in has a line of its own: with one under the head there would be two, a point apart.
      const twoLines = `(()=>{const half=document.querySelector("[data-half] .xterm").closest("[data-half]"),head=getComputedStyle(half.querySelector(".line"));let e=half.querySelector(".xterm"),own=false;for(;e!==half;e=e.parentElement)own||=/inset/.test(getComputedStyle(e).boxShadow);return own&&head.borderBottomStyle!=="none"&&parseFloat(head.borderBottomWidth)>0})()`;
      check(`${here}: one line at most between the head of a session and its terminal`, await w.js(twoLines), false);
      if (look === "glass") {
        await w.js(`document.documentElement.style.setProperty("--f-head-line","1px solid")`);
        check(`${here}: and the look at it finds two when they are there`, await w.js(twoLines), true);
        await w.js(`document.documentElement.style.removeProperty("--f-head-line")`);
      }
      const measured = await measureHere(w, here);
      numbers[here] = [measured.texts, measured.least];
      check(`${here}: every text of the window has a contrast of 4.5 or more`, measured.window, []);
      check(`${here}: and so has every text of a panel`, measured.panels, []);
      const stands = await w.js(`(()=>{const box=(e)=>document.querySelector(e).getBoundingClientRect(),near=(a,b)=>Math.abs(a-b)<=1;
        const clear=(c)=>/^rgba\\(.*, 0\\)$/.test(c),on=document.querySelector("[data-do=waiting][aria-pressed=true]"),own=getComputedStyle(on);
        let under=on.parentElement;while(under.parentElement&&clear(getComputedStyle(under).backgroundColor))under=under.parentElement;
        const seen=own.boxShadow!=="none"||!clear(own.backgroundColor)&&own.backgroundColor!==getComputedStyle(under).backgroundColor;
        return {seen,foot:near(box("#edge footer").top,box(".project > footer").top)&&near(box("#edge footer").bottom,box(".project > footer").bottom),tab:Math.round(box("nav [data-tab]").left-box("#edge").right)}})()`);
      check(`${here}: „Чакащи сесии“ shows that it is on, and stands in one row with the foot`, [stands.seen, stands.foot], [true, true]);
      if (own["--f-bar-lead"]) check(`${here}: the first tab begins over the edge of what is in front`, stands.tab, parseFloat(own["--f-bar-lead"]));
      check(`${here}: nothing is cut or hangs out`, await w.js(`(()=>{const out=[];for(const e of document.querySelectorAll("nav, .sessions-row, .places, .project > footer")){const b=e.getBoundingClientRect();if(b.left<-1||b.right>innerWidth+1||b.bottom>innerHeight+1)out.push(e.className||e.localName)}if(document.documentElement.scrollHeight>innerHeight)out.push("the page scrolls");for(const e of document.querySelectorAll("nav .fixed, .sessions-row .first, .sessions-row .second, .line [data-control]")){if(e.checkVisibility()&&e.scrollHeight>e.clientHeight+3)out.push(e.className+" "+e.innerText)}return out})()`), []);
      await sharp(here);
      await w.picture(`day-${look}-${theme}`, theme === "dark");
      const weak = [];
      const inPanels = [];
      for (const [n, [what, go, back]] of PLACES.entries()) {
        await go();
        await sleep(60);
        const there = await measureHere(w, what);
        numbers[here] = [numbers[here][0] + there.texts, Math.min(numbers[here][1], there.least)];
        weak.push(...there.window);
        inPanels.push(...there.panels);
        await w.picture(`place-${n}-${look}-${theme}`, theme === "dark");
        await back();
      }
      check(`${here}: and so has every text in ${PLACES.length} other places`, weak, []);
      check(`${here}: and of a panel there`, inPanels, []);
      await project("Архив снимки");
      await w.size(1280, 820);
      await sleep(100);
      // To a part of a point: what is less than that too short ends in „…“ too.
      const names = await w.js(`[...document.querySelectorAll(".sessions-row [data-session]")].map(t=>{const n=t.querySelector(".name"),wide=()=>n.getBoundingClientRect().width,has=wide();n.style.minWidth="max-content";const needs=wide();n.style.minWidth="";const i=t.querySelector(".mark i").getBoundingClientRect();return [n.dataset.name,has>=needs-.001||[has,needs],i.width>0&&i.right<=t.getBoundingClientRect().right]})`);
      check(`${here}: in a window 1280 wide each of four sessions has its whole name and its sign`, names, [1, 2, 3, 4].map((n) => [`Сесия ${n}`, true, true]));
      await w.picture(`narrow-${look}-${theme}`, theme === "dark");
      await w.size(1920, 1080);
      await project("Магазин");
    }
    for (const where of ["nav .tab.front .text", ".sessions-row .chosen .name", "[data-path='README.md']", ".talk .panel .list"]) check(`${TITLES[look]}: the letters of ${where} have their usual forms`, await usual(where, where.startsWith(".talk")), true);
  }
  console.log(`     texts, and the least contrast: ${q(numbers)}`);

  /** The window asks when a session works or a file is not saved. */
  const leave = async () => {
    w.cross();
    await sleep(600);
    if (await w.js(`!!document.querySelector("dialog[open]")`).catch(() => false)) void w.click("[data-do=close-all]").catch(() => {});
    await w.gone();
  };
  console.log("The next start");
  for (const look of only)
    for (const theme of THEMES) {
      await choose("theme", theme);
      await choose("colours", look);
      await shut();
      await w.click("#tab-overview");
      await leave();
      await start();
      check(`${TITLES[look]}, ${theme}: it is kept`, [await kept(), await said()], [{ colours: look, theme }, [look, theme, 1]]);
      await project("Магазин");
      await appears("[data-do=look]");
      const colour = await w.js(`document.documentElement.dataset.projectColour`);
      check("the project has its colour again", colour, number);
    }
  check("and „Облик“ says so", [await word("[data-do=look]"), await w.js(`document.querySelector("#look-choice input[name=colours]:checked").value`)], ["Облик", only.at(-1)]);
  await leave();
});
