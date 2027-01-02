// The groups in the row at the top: `npm run trial:groups`. The projects are made up, Claude Code is a stand-in.
// With a folder as an argument the pictures are kept there: 3, 12 and 30 projects, and the nine looks.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { SEVEN } from "./contrast.mjs";
import { began, check, front, left, family, open, place, prepare, screen, sleep, trial } from "./window.mjs";

const q = JSON.stringify;
const CTRL_SHIFT = 10;
/** By the number of the project, from 1: the folders are taken in the order of their names. */
const GROUPS = { "Примерна Фирма": [1, 10], Магазини: [11, 16], Клиенти: [17, 21], Лични: [22, 25] };
const NAMES = Array.from({ length: 30 }, (_, n) => `Проект ${String(n + 1).padStart(2, "0")}`);

/** The row as it stands: a group as „Name+3“ or folded „Name-3“, a project by its number, the one in front with „!“. */
const ROW = `[...document.querySelectorAll("nav [data-group], nav [data-tab]")].map(e=>e.dataset.group?e.dataset.group+(e.querySelector("[aria-expanded=true]")?"+":"-")+e.dataset.count:e.dataset.tab+(e.classList.contains("front")?"!":"")).join(" ")`;
const ENDS = `[...document.querySelectorAll("nav .end")].map(e=>[e.querySelector("[data-what=count]")?.innerText??"0",e.querySelector("[data-what=waits]")?.innerText??""])`;
const group = (name) => `nav [data-group="${name}"]`;
const plate = (name) => `${group(name)} .fold`;
const tab = (id) => `nav [data-tab="${id}"]`;
const whole = (selector) => `(()=>{const e=document.querySelector(${q(selector)}),r=document.querySelector("nav .row").getBoundingClientRect(),b=e.getBoundingClientRect();return b.width>0&&b.left>=r.left-1&&b.right<=r.right+1&&getComputedStyle(e).opacity==="1"&&e.contains(document.elementFromPoint(b.left+b.width/2,b.top+b.height/2))})()`;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const name of NAMES) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await start();
  const invoke = (command, given) => w.js(`window.__TAURI_INTERNALS__.invoke(${q(command)},${q(given)}).then(()=>"")`);
  const kept = (what) => w.js(`window.__TAURI_INTERNALS__.invoke("arrangement").then(a=>${what})`);
  const groupOf = (id) => kept(`a.projects.find(p=>p.id===${id}).group`);
  const becomes = async (what, expression, expected) => {
    for (let i = 0; i < 100 && q(await w.js(expression)) !== q(expected); i++) await sleep(50);
    check(what, await w.js(expression), expected);
  };
  const mouse = (type, x, y, more = {}) => w.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: type === "mouseReleased" ? 0 : 1, clickCount: 1, ...more });
  const away = () => mouse("mouseMoved", 5, 600, { buttons: 0, button: "none" });
  const at = (selector, part = 0.5) => w.js(`(b=>[b.left+b.width*${part},b.top+b.height/2])(document.querySelector(${q(selector)}).getBoundingClientRect())`);
  const menuOf = async (selector, item) => {
    const [x, y] = await at(selector);
    for (const type of ["mousePressed", "mouseReleased"]) await mouse(type, x, y, { button: "right", buttons: type === "mousePressed" ? 2 : 0 });
    await w.until(`document.querySelector("[role=menu]:popover-open")`);
    const seen = await w.js(`[...document.querySelectorAll("[role=menu]:popover-open [data-menu]")].map(b=>b.dataset.menu)`);
    if (item) await w.click(`[role=menu]:popover-open [data-menu=${item}]`);
    else await w.key("Escape", "Escape", 27);
    return seen;
  };
  /** Carries it from its middle to a part of another, and lets it go there. */
  const carry = async (from, to, part, look) => {
    const [x, y] = await at(from, 0.3);
    await mouse("mousePressed", x, y);
    let x2;
    for (let i = 1; i <= 12; i++) {
      [x2] = await at(to, part);
      await mouse("mouseMoved", x + ((x2 - x) * i) / 12, y);
      await sleep(30);
    }
    await look?.();
    await mouse("mouseReleased", x2, y);
    await away();
    await sleep(150);
  };
  /** Which projects have a tab, and which group each is in; then a new start shows it. */
  const arrange = async (tabs, groups, shown) => {
    await w.close();
    w = await start();
    for (let id = 1; id <= 30; id++) {
      const name = Object.entries(groups).find(([, ids]) => ids.includes(id))?.[0] ?? "";
      await invoke("set_group", { id, group: name });
    }
    await invoke("set_tabs", { tabs, front: shown });
    const edge = await kept("a.edge");
    await invoke("set_edge", { edge: { ...edge, shown: false, folded: [], row: [] } });
    await w.close();
    w = await start();
    await w.until(`document.querySelector("nav [data-tab]")`);
    await away();
  };
  const span = ([from, to]) => Array.from({ length: to - from + 1 }, (_, n) => from + n);

  console.log("The two signs, and three projects with no group");
  await arrange([1, 2, 3], {}, 2);
  check("no group, and no difference: the tabs one after another", await w.js(ROW), "1 2! 3");
  check("each sign has its name, for the mouse and for a reader, and no words", await w.js(`["nav [data-do=edge]","#tab-overview"].map(s=>{const e=document.querySelector(s);return [e.ariaLabel,e.title.startsWith(e.ariaLabel),e.innerText.trim()]})`), [["Проекти", true, ""], ["Общ преглед", true, ""]]);
  const height = await w.js(`document.querySelector("nav").offsetHeight`);
  check("the row is as high as it was", height, 43);
  await w.picture("3-projects");
  await w.click("nav [data-do=edge]");
  check("„Проекти“ shows the list and stays on", [await w.js(`!!document.querySelector("#edge")`), await w.js(`document.querySelector("nav [data-do=edge]").ariaPressed`)], [true, "true"]);
  await w.click("nav [data-do=edge]");
  await w.click("#tab-overview");
  check("„Общ преглед“ is in front", await w.js(`document.querySelector("#tab-overview").ariaSelected`), "true");

  console.log("Into a group and out of it, by the menu");
  check("the menu of a tab", await menuOf(tab(1)), ["settings", "helpers", "ideas", "harness", "favourite", "group", "versions", "copies", "save", "open", "close", "remove"]);
  await menuOf(tab(1), "group");
  await w.click("dialog [data-field=group]");
  await w.type("Работа");
  await w.click("dialog [data-do=act]");
  await becomes("a new group stands with its name before its project", ROW, "Работа+1 1 2 3");
  await menuOf(tab(3), "group");
  await w.click("dialog input[type=radio][value='0']");
  await w.click("dialog [data-do=act]");
  await becomes("a second one goes to it, from its other end", ROW, "Работа+2 1 3 2");
  check("written, the same group as in the list on the left", [await groupOf(1), await groupOf(3), await groupOf(2)], ["Работа", "Работа", ""]);
  check("the menu has one more there", await menuOf(tab(3)), ["settings", "helpers", "ideas", "harness", "favourite", "group", "out", "versions", "copies", "save", "open", "close", "remove"]);
  await menuOf(tab(3), "out");
  await becomes("out again: it stands alone", ROW, "Работа+1 1 3 2");
  check("written", await groupOf(3), "");
  await menuOf(plate("Работа"), "rename");
  await w.type("Служба");
  await w.click("dialog [data-do=act]");
  await becomes("the name of the group is changed in the row", ROW, "Служба+1 1 3 2");

  console.log("By dragging");
  await arrange([1, 2, 3, 4, 5, 6], { А: [1, 2], Б: [4, 5] }, 6);
  check("the first time all groups are open", await w.js(ROW), "А+2 1 2 3 Б+2 4 5 6!");
  await carry(tab(3), tab(1), 0.3);
  await becomes("a project between two others of a group is one of it", ROW, "А+3 3 1 2 Б+2 4 5 6!");
  check("written, with the group", [await groupOf(3), await kept("a.tabs")], ["А", [3, 1, 2, 4, 5, 6]]);
  await carry(tab(3), tab(6), 0.9);
  await becomes("carried out of it, it is in none", ROW, "А+2 1 2 Б+2 4 5 6! 3");
  check("written too", await groupOf(3), "");
  await w.click(plate("Б"));
  await becomes("a press on the name folds the group", ROW, "А+2 1 2 Б-2 6! 3");
  await carry(tab(3), plate("Б"), 0.75, async () => check("over the name of a folded group: it is counted in it before it is let go", await w.js(`document.querySelector(${q(group("Б"))}).dataset.count`), "3"));
  await becomes("let go there, it is in the group and out of the row", ROW, "А+2 1 2 Б-3 6!");
  check("written", await groupOf(3), "Б");
  await carry(plate("Б"), tab(1), 0.2);
  await becomes("a whole group is carried by its name, and stays folded", ROW, "Б-3 А+2 1 2 6!");
  check("no press came of it", await kept("a.edge.row"), ["Б"]);

  console.log("By the keyboard");
  const focus = (selector) => w.js(`document.querySelector(${q(selector)}).focus()`);
  const focused = `document.activeElement.closest("[data-tab],[data-group]")?.dataset.tab??document.activeElement.closest("[data-group]")?.dataset.group`;
  await focus(`${tab(6)} .name`);
  await w.key("ArrowLeft", "ArrowLeft", 37, CTRL_SHIFT);
  await becomes("a step beside an open group is into it, and the keyboard goes along", `[${ROW},${focused}]`, ["Б-3 А+3 1 2 6!", "6"]);
  await w.key("ArrowRight", "ArrowRight", 39, CTRL_SHIFT);
  await becomes("and out of it at its end", `[${ROW},${focused}]`, ["Б-3 А+2 1 2 6!", "6"]);
  await becomes("written", `window.__TAURI_INTERNALS__.invoke("arrangement").then(a=>a.projects.find(p=>p.id===6).group)`, "");
  await focus(plate("Б"));
  await w.key("Enter", "Enter", 13);
  await becomes("Enter on a name opens the group", ROW, "Б+3 4 5 3 А+2 1 2 6!");
  await w.key("ArrowRight", "ArrowRight", 39, CTRL_SHIFT);
  await becomes("the whole group goes one place on, with the keyboard", `[${ROW},${focused}]`, ["А+2 1 2 Б+3 4 5 3 6!", "Б"]);
  await w.key("F10", "F10", 121, 8);
  await w.until(`document.querySelector("[role=menu]:popover-open")`);
  await w.key("Escape", "Escape", 27);
  await becomes("Shift+F10 opens its menu, Escape gives the keyboard back", focused, "Б");

  console.log("A folded group: who is in front, and who waits");
  await w.click(`${tab(4)} .name`);
  await w.click(plate("Б"));
  await becomes("the one in front stays beside its folded group", ROW, "А+2 1 2 Б-3 4! 6");
  await w.click(`${tab(1)} .name`);
  await becomes("another in front: it is folded whole", ROW, "А+2 1! 2 Б-3 6");
  await w.key("Tab", "Tab", 9, 2);
  await w.key("Tab", "Tab", 9, 2);
  await becomes("Ctrl+Tab goes over what is folded", ROW, "А+2 1 2 Б-3 6!");
  await w.click("nav [data-do=edge]");
  await w.click(`#edge [data-project="5"]`);
  await becomes("a row on the left puts it in front beside its group, which stays folded", ROW, "А+2 1 2 Б-3 5! 6");
  check("the list on the left is folded by itself, and is not", [await kept("a.edge.folded"), await kept("a.edge.row")], [[], ["Б"]]);
  await w.click("nav [data-do=edge]");
  await w.make("claude-work");
  await w.click("article [data-do=start]");
  await w.until(`${began} && ${screen}.some(r=>r.startsWith("[events:"))`);
  await w.line("ask");
  await w.until(`document.querySelector('${tab(5)} [data-waits]')`);
  check("in front it says so itself, and the name does not say it twice", await w.js(`!!document.querySelector('${group("Б")} [data-waits]')`), false);
  const wide = () => w.js(`document.querySelector(${q(group("Б"))}).offsetWidth`);
  const plain = await wide();
  await w.click(`${tab(1)} .name`);
  await becomes("folded away, the name of the group says that one waits", `document.querySelector('${group("Б")} [data-waits]')?.dataset.waits`, "1");
  check("its name takes no more place for it, so nothing moves", await wide(), plain);
  await w.picture("waits-in-a-group");
  await w.size(720, 520);
  await sleep(200);
  for (const width of [1280, 720, 520]) {
    await w.size(width, 700);
    await sleep(200);
    const sign = await w.js(`!!document.querySelector('${group("Б")} [data-waits]')&&${whole(`${group("Б")} [data-waits]`)}`);
    const counted = (await w.js(ENDS)).some(([, waits]) => waits === "?1");
    check(`at ${width} it is seen on the name, or counted at an end`, sign !== counted || [sign, counted]);
  }
  await w.size();
  // Its session runs, so the window asks first.
  w.cross();
  await w.until(`document.querySelector("dialog[aria-labelledby=closing]")`);
  await w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  w = await start();
  await w.until(`document.querySelector("nav [data-tab]")`);
  check("a new start: the groups are folded as he left them", await w.js(ROW), "А+2 1! 2 Б-3 6");

  console.log("A hand that shakes, and a second press on a cross");
  /** A press on this part of it, steps of so many points, and it is let go. */
  const shake = async (selector, part, steps) => {
    let [x, y] = await at(selector, part);
    await mouse("mousePressed", x, y);
    for (const step of steps) {
      await mouse("mouseMoved", (x += step), y);
      await sleep(30);
    }
    await mouse("mouseReleased", x, y);
    await sleep(120);
    await away();
  };
  const rowIn = async () => [await w.js(ROW), await kept("a.tabs"), await kept("a.projects.filter(p=>p.group).map(p=>p.id+p.group)")];
  await arrange([1, 2, 3, 4, 5, 6], { А: [1, 2], Б: [4], В: [5, 6] }, 3);
  await w.js(`document.querySelector('${tab(3)} .name').click()`);
  const calm = await rowIn();
  const plainRow = calm[0].replaceAll("!", "");
  for (const id of [1, 2, 3, 4, 5, 6]) {
    const found = [];
    // Near both edges of its words and in the middle: 6 points away, 8, and away and back.
    for (const part of [0.05, 0.5, 0.95]) for (const steps of [[6], [-6], [6, 2], [-6, -2], [6, 6, -6, -6]]) {
      await shake(`${tab(id)} .name`, part, steps);
      const now = await rowIn();
      if (JSON.stringify([now[0].replaceAll("!", ""), now[1], now[2]]) !== JSON.stringify([plainRow, calm[1], calm[2]])) found.push([part, steps, now]);
    }
    check(`project ${id}: fifteen presses that shook change neither its place nor its group`, found, []);
    check("each was a press: it is in front", await w.js(`document.querySelector("nav .tab.front").dataset.tab`), `${id}`);
  }
  await shake(plate("В"), 0.5, [6]);
  await becomes("a name that is shaken is pressed, and folds", `[...document.querySelectorAll("nav [data-group]")].map(e=>e.querySelector("[aria-expanded=true]")?"+":"-").join("")`, "++-");
  await shake(plate("В"), 0.5, [-6]);
  await w.js(`document.querySelector('${tab(3)} .name').click()`);
  await sleep(100);
  for (const [id, far] of [[2, 260], [4, -300], [1, 330], [3, -200]]) {
    // Carried far, so that the others move, and back to where it was taken from.
    const steps = Array.from({ length: 10 }, () => far / 10);
    let changed = false;
    const [x, y] = await at(`${tab(id)} .name`, 0.4);
    await mouse("mousePressed", x, y);
    for (let n = 1; n <= 20; n++) {
      await mouse("mouseMoved", x + (n <= 10 ? steps[0] * n : steps[0] * (20 - n)), y);
      await sleep(30);
      changed ||= (await w.js(ROW)) !== calm[0];
    }
    await mouse("mouseReleased", x, y);
    await away();
    await sleep(150);
    check(`project ${id} carried away and back: it had moved, and all is as before`, [changed, await rowIn()], [true, calm]);
  }
  const twice = async (selector) => {
    const [x, y] = await at(selector);
    for (const clickCount of [1, 2]) {
      for (const type of ["mousePressed", "mouseReleased"]) await mouse(type, x, y, { clickCount });
      await sleep(120);
    }
    await away();
  };
  await twice(`${tab(1)} .close`);
  await becomes("two quick presses on a cross close one project, and not the next", `[...document.querySelectorAll("nav [data-tab]")].map(e=>e.dataset.tab).join()`, "2,3,4,5,6");
  const [cx, cy] = await at(`${tab(2)} .close`);
  for (const type of ["mousePressed", "mouseReleased"]) await mouse(type, cx, cy);
  await becomes("the next single press closes again", `[...document.querySelectorAll("nav [data-tab]")].map(e=>e.dataset.tab).join()`, "3,4,5,6");
  // A row that is longer than its place: there the middle button of a browser begins to scroll.
  await w.size(620, 520);
  await sleep(300);
  const longer = await w.js(`(r=>r.scrollWidth>r.clientWidth)(document.querySelector("nav .row"))`);
  // A tab may be under the names at the right: one that the mouse meets.
  const met = await w.js(`[...document.querySelectorAll("nav [data-tab]")].find(t=>{const r=t.querySelector(".name").getBoundingClientRect();return document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)?.closest(".name")===t.querySelector(".name")})?.dataset.tab`);
  const [mx, my] = await at(`${tab(met)} .name`);
  for (const clickCount of [1, 2]) {
    await w.send("Input.dispatchMouseEvent", { type: "mousePressed", x: mx, y: my, button: "middle", buttons: 4, clickCount });
    await w.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: mx, y: my, button: "middle", buttons: 0, clickCount });
    await sleep(200);
  }
  await away();
  check("two quick presses of the middle button close one, in a row that is longer than its place", [longer, await w.js(`[...document.querySelectorAll("nav [data-tab]")].map(e=>e.dataset.tab).join()`)], [true, ["3", "4", "5", "6"].filter((id) => id !== met).join()]);
  await w.size(1280, 820);

  /** The row goes on to where a tab begins, a moment after it was moved or the mouse has left it. */
  const rests = async () => {
    // What has just moved it is heard in the next picture of the page.
    await w.js("new Promise((r)=>requestAnimationFrame(()=>requestAnimationFrame(()=>setTimeout(r))))");
    await w.until(`document.querySelector("nav .row").hasAttribute("data-rests")`);
  };

  console.log("Twelve");
  await arrange(span([1, 12]), { "Примерна Фирма": span([1, 4]), Магазини: span([5, 8]) }, 7);
  await w.size(1280, 800);
  await w.click(plate("Магазини"));
  await away();
  await rests();
  await w.picture("12-projects");
  check("the group of the one in front can be read", [await w.js(whole(group("Магазини"))), await w.js(whole(tab(7)))], [true, true]);
  await w.size(720, 520);
  await sleep(300);
  await w.picture("12-projects-720");
  check("at 720 too, and the tab names it for the mouse and the reader", [await w.js(whole(group("Магазини"))), await w.js(whole(tab(7))), await w.js(`(e=>e.title.split("\\n")[0])(document.querySelector("${tab(7).replaceAll('"', "'")} .name"))`)], [true, true, "Група „Магазини“"]);

  // A tab that would be seen in part under the name of a group is not drawn: its place must not stay empty.
  // The widest empty place before a tab, from the left end of the row; before a name at the right one may be.
  const EMPTY = `(()=>{const r=document.querySelector("nav .row").getBoundingClientRect();let end=r.left,most=0;
    for(const e of [...document.querySelectorAll("nav [data-tab], nav [data-group]")].filter(e=>getComputedStyle(e).opacity==="1").map(e=>({b:e.getBoundingClientRect(),tab:!!e.dataset.tab})).filter(({b})=>b.right>r.left+1&&b.left<r.right-1).sort((a,b)=>a.b.left-b.b.left)){
      if(e.tab)most=Math.max(most,e.b.left-end);end=Math.max(end,e.b.right)}
    return Math.round(most)})()`;
  const atEnd = `(r=>r.scrollLeft+r.clientWidth>=r.scrollWidth-1)(document.querySelector("nav .row"))`;
  for (const [width, shown] of [[1280, 7], [1280, 12], [720, 7], [720, 12]]) {
    await w.size(width, 700);
    await w.js(`document.querySelector("#tab-overview").click()`);
    for (const name of ["Примерна Фирма", "Магазини"]) if (await w.js(`document.querySelector(${q(plate(name))}).ariaExpanded`) === "false") await w.js(`document.querySelector(${q(plate(name))}).click()`);
    await sleep(100);
    await w.js(`document.querySelector('${tab(shown)} .name').click()`);
    await away();
    await rests();
    check(`${width} wide, project ${shown} in front: it is seen whole, and there is no empty place before a tab`, [await w.js(whole(tab(shown))), await w.js(`${EMPTY}<=10||${EMPTY}`)], [true, true]);
    const [x, y] = await at("nav .row");
    const found = [];
    // By the wheel to both ends of the row, in steps smaller than a tab.
    for (const by of [-37, 37]) {
      let steps = 0;
      const there = () => w.js(by > 0 ? atEnd : `document.querySelector("nav .row").scrollLeft<=1`);
      for (; steps < 60 && !(await there()); steps++) {
        await mouse("mouseWheel", x, y, { button: "none", buttons: 0, deltaX: 0, deltaY: by });
        await rests();
        const empty = await w.js(EMPTY);
        if (empty > 10) found.push([by, steps, empty]);
      }
      if (steps === 60) found.push([by, "the end is not reached"]);
    }
    check("nor after any step of the wheel, and both ends are reached", found, []);
    await away();
  }

  // The pointer rests where it pressed: the second press must meet the same name, and so must a third.
  for (const [width, shown] of [[720, 1], [720, 7], [720, 12], [1280, 1], [1280, 7], [1280, 12], [520, 7]]) {
    await w.size(width, 700);
    await w.js(`document.querySelector("#tab-overview").click()`);
    for (const name of ["Примерна Фирма", "Магазини"]) if (await w.js(`document.querySelector(${q(plate(name))}).ariaExpanded`) === "false") await w.js(`document.querySelector(${q(plate(name))}).click()`);
    await sleep(100);
    await w.js(`document.querySelector('${tab(shown)} .name').click()`);
    await away();
    await rests();
    const moved = [];
    let tried = 0;
    for (const name of ["Примерна Фирма", "Магазини"]) {
      await w.js(`document.querySelector(${q(group(name))}).scrollIntoView({block:"nearest",inline:"center"})`);
      await rests();
      if (!(await w.js(whole(group(name))))) continue;
      tried++;
      const [x, y] = await at(plate(name), 0.5);
      const under = () => w.js(`document.elementFromPoint(${x},${y})?.closest("[data-group]")?.dataset.group ?? null`);
      const from = await w.js(`document.querySelector(${q(plate(name))}).getBoundingClientRect().left`);
      await mouse("mouseMoved", x, y, { buttons: 0, button: "none" });
      for (let press = 1; press <= 4; press++) {
        await mouse("mousePressed", x, y);
        await mouse("mouseReleased", x, y);
        await sleep(250);
        const now = await w.js(`document.querySelector(${q(plate(name))}).getBoundingClientRect().left`);
        if ((await under()) !== name || Math.abs(now - from) > 1) moved.push([name, press, Math.round(now - from), await under()]);
      }
      if (await w.js(`document.querySelector(${q(plate(name))}).ariaExpanded`) !== "true") moved.push([name, "not as it was after four presses"]);
      await away();
      await sleep(150);
    }
    check(`${width} wide, project ${shown} in front: a name that is pressed again and again stays under the pointer`, [tried, moved], [2, []]);
  }
  // Few projects: opened, the row does not hold them, and folded it does. Its ends come and go with that.
  await arrange(span([1, 7]), { А: [1, 2], Б: [4, 5, 6] }, 3);
  for (const width of [880, 960, 1040]) for (const name of ["А", "Б"]) {
    await w.size(width, 700);
    await away();
    await sleep(250);
    const [x, y] = await at(plate(name), 0.5);
    const lefts = [];
    for (let press = 0; press < 5; press++) {
      lefts.push(await w.js(`Math.round(document.querySelector(${q(plate(name))}).getBoundingClientRect().left)`));
      if (press === 4) break;
      await mouse("mousePressed", x, y);
      await mouse("mouseReleased", x, y);
      await sleep(250);
    }
    check(`${width} wide, seven projects: „${name}“ stays where it is through four presses`, [new Set(lefts).size, lefts], [1, lefts]);
    await away();
    await sleep(200);
    check("when the mouse is gone the row is as it was, with the project in front in sight", [await w.js(`!!document.querySelector("nav .spare")`), await w.js(whole(tab(3)))], [false, true]);
  }

  console.log("Thirty");
  await arrange(span([1, 30]), Object.fromEntries(Object.entries(GROUPS).map(([name, ids]) => [name, span(ids)])), 3);
  await w.size(1280, 800);
  await sleep(300);
  const names = Object.keys(GROUPS);
  check("all open: the names of all groups are in sight", await w.js(`[${names.map((n) => whole(group(n)))}]`), [true, true, true, true]);
  const counts = async () => (await w.js(ENDS)).reduce((sum, [n]) => sum + Number(n), 0);
  const seenTabs = () => w.js(`[...document.querySelectorAll("nav [data-tab]")].filter(t=>getComputedStyle(t).opacity==="1"&&(b=>r=>b.left>=r.left-4&&b.left+b.width/2<=r.right)(t.getBoundingClientRect())(document.querySelector("nav .row").getBoundingClientRect())).length`);
  check("every project is seen or counted", (await counts()) + (await seenTabs()), 30);
  for (const id of [10, 16, 25, 30, 1]) {
    await w.js(`document.querySelector("nav .row").scrollLeft=document.querySelector("nav .row").scrollLeft`);
    await w.key("Tab", "Tab", 9, 2);
    await invoke("plugin:event|emit", { event: "nothing" }).catch(() => {});
    await w.js(`document.querySelector('${tab(id)} .name').click()`);
    await sleep(250);
    check(`project ${id} in front stands whole in sight, not under a name`, await w.js(whole(tab(id))));
  }
  for (const name of names.slice(1)) await w.click(plate(name));
  await away();
  await sleep(200);
  check("three folded", await w.js(ROW), `Примерна Фирма+10 1! 2 3 4 5 6 7 8 9 10 Магазини-6 Клиенти-5 Лични-4 26 27 28 29 30`);
  check("the row is not higher for it", await w.js(`document.querySelector("nav").offsetHeight`), height);
  const still = () => w.js(`[...document.querySelectorAll("nav [data-group]")].map(e=>Math.round(e.getBoundingClientRect().left))`);
  const before = await still();
  await w.click(`${tab(3)} .name`);
  await away();
  check("a press on another tab moves no name", await still(), before);
  await w.picture("30-projects");
  await w.picture("30-projects-dark", true);
  await w.size(720, 520);
  await sleep(300);
  await w.picture("30-projects-720");
  check("at 720 the group of the one in front is read", [await w.js(whole(group("Примерна Фирма"))), await w.js(whole(tab(3)))], [true, true]);
  await w.size(1280, 800);

  console.log("The nine looks");
  for (const look of ["modern", "2026", ...SEVEN]) {
    await w.click("[data-do=look]");
    await w.until(`document.querySelector("#look-choice")?.matches(":popover-open")`);
    await w.click(`#look-choice input[name=colours][value="${look}"]`);
    await w.until(`document.querySelector("style[data-colours]").dataset.colours===${q(look)}`);
    await w.key("Escape", "Escape", 27);
    for (const theme of ["light", "dark"]) {
      await w.js(`document.documentElement.dataset.theme=${q(theme)}`);
      await away();
      await sleep(250);
      const seen = await w.js(`(()=>{
        const nav=document.querySelector("nav"),row=nav.querySelector(".row").getBoundingClientRect(),n=nav.getBoundingClientRect(),out=[];
        const dot=new OffscreenCanvas(1,1).getContext("2d",{willReadFrequently:true});
        const rgb=(c,under=[255,255,255])=>{dot.fillStyle="rgb("+under.join(" ")+")";dot.fillRect(0,0,1,1);dot.fillStyle=c;dot.fillRect(0,0,1,1);return [...dot.getImageData(0,0,1,1).data].slice(0,3)};
        const light=c=>{const [r,g,b]=c.map(x=>x/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
        const ratio=(a,b)=>{const [x,y]=[light(a),light(b)].sort((p,q)=>q-p);return (x+.05)/(y+.05)};
        const style=e=>getComputedStyle(e),under=e=>e?rgb(style(e).backgroundColor,under(e.parentElement)):[255,255,255],bar=under(nav);
        for(const e of nav.querySelectorAll(".plate")){const g=rgb(style(e).backgroundColor,bar);if(ratio(rgb(style(e).color,g),g)<4.5)out.push("words of a group")}
        const box=nav.querySelector(".turn"),ground=rgb(style(box).backgroundColor,bar),sign=nav.querySelector("[data-do=edge]");
        if(ratio(rgb(style(sign).color,ground),ground)<3)out.push("the sign");
        if(ground.every((c,i)=>Math.abs(c-bar[i])<8))out.push("the ground of the signs is that of the row");
        for(const e of nav.querySelectorAll(".system,.system-sign,.group,.plate,.tab")){const b=e.getBoundingClientRect();if(b.top<n.top-.5||b.bottom>n.bottom+.5)out.push("hangs out: "+e.className)}
        const [a,b]=[nav.querySelector(".turn").getBoundingClientRect(),nav.querySelector(".fixed").getBoundingClientRect()];
        if(Math.abs(a.right-b.left)>.6||a.height!==b.height)out.push("the two boxes do not join");
        return out})()`);
      check(`${look}, ${theme}: the four names are in sight, and the project in front`, await w.js(`[${[...names.map(group), tab(3)].map(whole)}]`), [true, true, true, true, true]);
      check(`${look}, ${theme}: read, on a ground of their own, and whole in the row`, seen, []);
      await w.picture(`look-${look}-${theme}`, theme === "dark");
    }
  }
  const all = family(w.pid);
  await w.close();
  check("nothing of it runs on", await left(all), []);
});
