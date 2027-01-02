// The piece above the list, in the open trial window: the rows of the sessions that need the person,
// from made-up sessions. For trial.mjs, and alone with `npm run trial -- --above`.
import { sleep } from "./window.mjs";

export async function aboveTheList(w, check, { set, fresh, told, at }) {
  const { js, key, click } = w;
  const q = JSON.stringify;
  const line = (which) => `.above [data-line="${which}"]`;
  const lines = (where) => js(`[...document.querySelectorAll(${q(`.above ${where} [data-line]`)})].map(e=>e.dataset.line)`);
  const text = (selector) => js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").replace(/\\uFE0E/g,"").trim()??null`);
  const height = (selector) => js(`document.querySelector(${q(selector)})?.getBoundingClientRect().height??null`);
  /** Where everything in the panel stands, without the piece itself. */
  const shape = () => js(`[...document.querySelectorAll(".projects>*:not(.above),.projects>*:not(.above) *")].map(e=>{const b=e.getBoundingClientRect();return [e.tagName,b.x,b.y,b.width,b.height].join(" ")})`);
  const pressAt = async ([x, y]) => {
    for (const [type, buttons] of [["mousePressed", 1], ["mouseReleased", 0]]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
    await sleep(80);
  };
  const away = async () => {
    await w.mouse(900, 5);
    await sleep(80);
  };
  /** Not at once after a change: a row that has just moved takes no press. */
  const press = async (selector) => {
    await sleep(450);
    await click(selector);
  };
  const event = async (what) => {
    await js(`(${what},new Promise(r=>setTimeout(r,120)))`);
  };

  console.log("\nThe sessions above the list");
  await set("above", "sessions");
  await fresh(5);
  await away();
  check("five projects and nine sessions: the two that wait, each with its word", [await lines(".top"), await text(`${line(2)} .state`), await text(`${line(5)} .state`)], [["2", "5"], "? Въпрос", "? Разрешение"]);
  check("under them „Работят“ with its number, folded", [await text(line("works")), await js(`document.querySelector('${line("works")}').ariaExpanded`), await lines(".below")], ["Работят 4", "false", []]);
  check("the numbers beside the projects are those of the same sessions", await js(`(()=>{const sum=(n)=>[1,2,3,4,5].reduce((s,p)=>s+(made.numbers.get(p)?.[n]??0),0);return [sum("waits"),sum("works")]})()`), [2, 4]);
  await press(line(5));
  check("a press asks for the session that is written on the row", [await told(), await text("article h2")], ["покажи сесията „Стари албуми“ в „Архив със снимки“", "Архив със снимки"]);
  await press(line("works"));
  await away();
  check("„Работят“ opens; one that works says since when", [await lines(".below"), /^▶ от \S+$/.test(await text(`${line(7)} .state`))], [["7", "3", "1", "6"], true]);
  await press(line(6));
  check("a press on one that works", await told(), "покажи сесията „Надписи“ в „Архив със снимки“");
  await away();
  await press(line("works"));
  await away();

  await js(`document.querySelector('[data-field="search"]').focus()`);
  await key("Tab", "Tab", 9);
  await key("Tab", "Tab", 9);
  const first = await js("document.activeElement.dataset.line??null");
  await key("ArrowDown", "ArrowDown", 40);
  const second = await js("document.activeElement.dataset.line??null");
  await key("Tab", "Tab", 9);
  check("Tab: the field, the sign, one row of the sessions, then the list", [first !== null, second !== null, (await at())?.includes("/")], [true, true, true]);

  console.log("\nThe list under it");
  const listAt = () => js(`document.querySelector(".list").getBoundingClientRect().top`);
  const orders = () => js(`[...document.querySelectorAll(".list [data-row]")].map(e=>e.dataset.row+" "+(e.querySelector("[data-numbers]")?.ariaLabel??""))`);
  await fresh(5);
  const [rows, y] = [await orders(), await listAt()];
  await set("above", "today");
  check("the same projects in the same order with the same numbers", await orders(), rows);
  const without = await shape();
  check("without the piece there is no place for it", [await js(`!!document.querySelector(".above")`), (await listAt()) < y], [false, true]);
  await set("above", "sessions");
  await event("sessions.all=[]");
  check("a piece that has nothing to say has no height, and every point of the panel stands as without it", [await height(".above"), q(await shape()) === q(without)], [0, true]);
  await fresh(5);
  await event("sessions.become(2,'works'),sessions.become(5,'works')");
  check("nobody waits: one short line says it", [await text(".above p"), await text(line("works"))], ["Никоя сесия не те чака.", "Работят 6"]);
  await event("sessions.become(3,'waits')");
  await away();
  check("one asks: it comes up", [await lines(".top"), await text(`${line(3)} .state`)], [["3"], "? Искане"]);
  await event("sessions.become(3,'over')");
  check("it ends: its row says so", await text(`${line(3)} .state`), "✓ Готово");
  await press(line(3));
  await away();
  check("he looks at it: it leaves the top by itself", await lines(".top"), []);

  // The list moves when the piece above it gets another height: a press at that moment is not taken.
  await fresh(5);
  await sleep(450);
  // Low enough for another project, and not a session, to come under the mouse.
  const spot = await js(`(()=>{const b=[...document.querySelectorAll(".list [data-project]")].at(-1).getBoundingClientRect();return [b.x+60,b.y+13]})()`);
  const under = () => js(`document.elementFromPoint(${spot})?.closest("[data-project]")?.dataset.project??null`);
  await w.mouse(...spot);
  const aimed = await under();
  const before = await js("made.told.length");
  await event("sessions.become(1,'waits')");
  const came = await under();
  await pressAt(spot);
  const early = (await js("made.told.length")) - before;
  await sleep(450);
  await pressAt(spot);
  check("a press on the list just after it was moved from above does nothing, a later one goes to the project under it", [came !== null && came !== aimed, early, await told()], [true, 0, `отвори „${await js(`made.nameOf(${came})`)}“`]);

  const room = () => js(`(()=>{const h=(s)=>document.querySelector(s)?.getBoundingClientRect().height,t=document.querySelector(".above .top");return [t.children.length,Math.round(h(".above .top")),t.scrollHeight>t.clientHeight,Math.sign(Math.round(h(".above")-h(".projects")*.6)),Math.round(h(".list"))]})()`);
  const tall = async (height) => {
    await w.send("Emulation.setDeviceMetricsOverride", { width: 1000, height, deviceScaleFactor: 1, mobile: false });
    await sleep(100);
  };
  console.log("\nSix that wait, with room for them");
  await fresh(12);
  await event("[1,2,3].forEach(p=>{made.numbers.set(p,{works:1,waits:2});sessions.follow(p,made.numbers.get(p))})");
  await tall(900);
  const [six, needs, moves, under60] = await room();
  check("they are all seen and nothing scrolls, in less than three fifths of the panel", [six, needs, moves, under60], [6, 6 * 61, false, -1]);

  console.log("\nTwelve that wait");
  await fresh(12);
  await event("[1,2,3,4].forEach(p=>{made.numbers.set(p,{works:1,waits:3});sessions.follow(p,made.numbers.get(p))})");
  for (const high of [900, 700, 520]) {
    await tall(high);
    const [many, top, scrolls, over, list] = await room();
    check(`a window ${high} high: they get three fifths and scroll by themselves in ${top} points, and ${list} are left for the projects`, [many, scrolls, over, list >= 120], [12, true, 0, true]);
    await js(`document.querySelector(".list").scrollTop=1e9`);
    check(`${high}: the last project can be reached`, await js(`(()=>{const l=document.querySelector(".list"),r=[...l.querySelectorAll("[data-row]")].at(-1).getBoundingClientRect(),b=l.getBoundingClientRect();return r.bottom<=b.bottom+1&&r.top>=b.top})()`));
    await press(line("works"));
    const [, upper, , all, rest] = await room();
    check(`${high}: with „Работят“ open they give it room, in the same three fifths`, [(await lines(".below")).length > 0, upper <= 274, all <= 0, rest >= 120], [true, true, true, true]);
    await press(line("works"));
  }
  await w.send("Emulation.clearDeviceMetricsOverride");
  await away();

  console.log("\nIts widths, and what is heard");
  await fresh(5);
  await event(`(made.projects=made.projects.map(p=>p.id===1?{...p,name:"Много дълго име на един проект, което не се побира на реда си"}:p),sessions.become(2,"waits",{name:"Много дълго име на сесия, което не се побира никъде",words:"Чака те: разрешение за Bash"}))`);
  for (const width of [180, 260, 420]) {
    await set("width", width);
    const seen = await js(`(()=>{const b=(e)=>e.getBoundingClientRect(),p=document.querySelector(".projects"),rows=[...p.querySelectorAll(".above li button")];
      const cut=(e)=>e.scrollWidth>e.clientWidth&&getComputedStyle(e).textOverflow==="ellipsis",one=p.querySelector('.above [data-line="2"]');
      return [rows.every(r=>b(r).right<=b(p).right&&b(r.querySelector(".state")).right<=b(r).right-11&&r.querySelector(".state").scrollWidth<=r.querySelector(".state").clientWidth+1),cut(one.querySelector(".project"))||${width}===420,one.title.split("\\n")[0],p.querySelector(".above").scrollWidth<=p.clientWidth]})()`);
    check(`${width}: the word and its sign are whole, the name gives way and is whole in the tip`, seen, [true, true, "Много дълго име на един проект, което не се побира на реда си", true]);
  }
  await set("width", 260);
  await fresh(5);
  const heard = (await w.send("Accessibility.getFullAXTree")).nodes.filter((n) => !n.ignored && n.role?.value === "button").map((n) => [n.name?.value.replace(/(?:\d+ \p{L}+, )?\d+:\d\d/gu, "14:05"), n.properties?.find((p) => p.name === "expanded")?.value.value ?? null]);
  const rows2 = heard.filter(([words]) => /Чака те|^Работят/.test(words)).sort(([a], [b]) => /^Работят/.test(a) - /^Работят/.test(b));
  check("a screen reader hears the project, the session and the state in words, and the number that works", rows2, [
    ["Пробен магазин, Текстове, Класиране на продуктите. Чака те: отговор, от 14:05. Claude, служебен", null],
    ["Архив със снимки, Стари албуми. Чака те: разрешение за Bash, от 14:05. Claude, личен", null],
    ["Работят: 4", false],
  ]);
}
