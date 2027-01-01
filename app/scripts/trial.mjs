// Works in the window of the built program on fifty generated projects: `npm run trial`.
import { mkdirSync, rmdirSync } from "node:fs";
import { join } from "node:path";
import { call, check, front, middleOf, open, place, prepare, startAgain, tabs, text, trial, widths } from "./window.mjs";

await trial(async () => {
  console.log("A first start, with no projects");
  let w = await open(join(place, "празно"));
  check("„Първи стъпки“ comes by itself", await w.js(text("[data-what=first-steps] h1")), "Първи стъпки");
  check("one tab, in front", [await w.js(tabs), await w.js(front)], [[], "Общ преглед"]);
  await w.picture("1-empty");
  await w.click("#diagnostics");
  await w.until(`document.querySelector("#four")`);
  await w.click("#four");
  await w.until(`document.querySelectorAll("section[data-ok=true]").length===2`);
  check("Диагностика: one account of each program, and the two clients match", await w.js(text(".summary")), "✓ Всички, 2 на брой, работиха едновременно и всеки видя само своя профил и папка.");
  await w.picture("2-diagnostics");
  await w.click("#front header button");
  check("back in Общ преглед, at the first steps", [await w.js(front), await w.js(text("h1"))], ["Общ преглед", "Първи стъпки"]);
  await w.close();

  console.log("Fifty projects");
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const name = (n) => `Проект ${String(n).padStart(2, "0")} с дълго име`;
  for (let n = 1; n <= 50; n++) mkdirSync(join(folders, name(n)), { recursive: true });
  prepare(data, folders);
  w = await open(data);
  check("fifty tabs and fifty rows", await w.js(`[${tabs}.length, document.querySelectorAll("li[data-project]").length]`), [50, 50]);
  await w.picture("3-overview");
  await w.click(`[data-tab="2"] .name`);
  check("a click brings the tab to the front", await w.js(front), name(2));
  check("two places, and no editor without a file", await w.js(`[...document.querySelectorAll(".places > section")].map(s=>s.ariaLabel)`), ["Файлове", "Сесии"]);
  check("the folder is in the bottom bar", (await w.js(text("footer .folder"))).endsWith(`\\Моите проекти\\${name(2)}`));
  await w.picture("4-project");
  await w.picture("5-project-dark", true);

  const before = await w.js(widths);
  await w.drag(`[data-border="0"]`, 90);
  const after = await w.js(widths);
  check("a border is dragged by 90 pixels", after.map((x, i) => Math.abs(x - before[i] - [90, -90][i]) <= 2), [true, true]);
  await w.drag(`[data-border="0"]`, -2000);
  check("a panel is not dragged away to nothing", (await w.js(widths))[0] >= 138);
  await w.drag(`[data-border="0"]`, 60);
  await w.click(".places section:first-child header button");
  check("a panel is folded away", (await w.js(widths))[0], 38);
  await w.picture("6-folded");
  const sizes = await w.js(widths);

  await w.key("Tab", "Tab", 9, 2);
  check("Ctrl+Tab goes to the next tab", await w.js(front), name(3));
  check("its panels have sizes of their own", await w.js(widths), before);
  check("only the tab in front is on the page", await w.js(`document.querySelectorAll(".project").length`), 1);
  await w.key("Tab", "Tab", 9, 10);
  await w.key("Tab", "Tab", 9, 10);
  await w.key("Tab", "Tab", 9, 10);
  await w.key("Tab", "Tab", 9, 10);
  check("Ctrl+Shift+Tab goes back and round to the last", await w.js(front), name(50));

  await w.key("KeyK", "к", 75, 2);
  await w.type("проект 17");
  check("Ctrl+K on a Bulgarian layout finds one project, and after it its changes and its tables", await w.js(`[...document.querySelectorAll("#found li")].map(e=>["Промени в проекта","Маса в проекта"].findIndex(p=>e.innerText.trim().startsWith(p)))`), [-1, 0, 1]);
  await w.picture("7-quick-choice");
  await w.key("Enter", "Enter", 13);
  check("Enter opens it", [await w.js(front), await w.js(`!!document.querySelector("dialog")`)], [name(17), false]);
  await w.key("KeyK", "k", 75, 2);
  await w.key("Escape", "Escape", 27);
  check("Escape closes the choice", await w.js(`!!document.querySelector("dialog")`), false);

  const wide = await w.js(`document.querySelector('[data-tab="1"]').offsetWidth`);
  await w.drag(`[data-tab="1"] .name`, wide * 2.3);
  check("a tab is dragged two places on", (await w.js(tabs)).slice(0, 4), [name(2), name(3), name(1), name(4)]);
  check("a dragged tab comes to the front or the front stays", [name(1), name(17)].includes(await w.js(front)));
  await w.click(`[data-tab="4"] .close`);
  check("a tab is closed", (await w.js(tabs)).length, 49);

  await w.click("#tab-overview");
  check("its project stays", await w.js(`document.querySelectorAll("li[data-project]").length`), 50);
  await w.click(`li[data-project="5"] [data-do=change]`);
  await w.js(`document.querySelector("input[name=name]").select()`);
  await w.type("Умна търсачка");
  await w.click("input[name=group]");
  await w.type("Example Works");
  await w.js(`(()=>{const s=document.querySelector("select[name=profile]");s.value="codex-work";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.picture("8-changing");
  await w.click("form [data-control=main]");
  await w.until(`!document.querySelector("form")`);
  check("renamed, in a group, with another profile", await w.js(`[...document.querySelectorAll("section")].find(s=>s.querySelector("h4")?.innerText==="Example Works")?.querySelector("li").innerText.split("\\n").filter((_,i)=>i!==1)`), ["Умна търсачка", "Codex · Служебен", "Настройки", "Помощници", "Запази проекта…", "Махни"]);
  await w.click(`li[data-project="6"] [data-do=ask]`);
  await w.click(`li[data-project="6"] [data-do=remove]`);
  check("a project is removed, with its tab", await w.js(`[document.querySelectorAll("li[data-project]").length, ${tabs}.length]`), [49, 48]);
  await w.picture("9-overview-dark", true);

  console.log("What the window may not do");
  for (const [what, command, given] of [
    ["run a program", "plugin:shell|execute", { program: "cmd", args: [] }],
    ["set a title", "plugin:window|set_title", { value: "x" }],
    ["open a project that is not there", "set_tabs", { tabs: [9999], front: null }],
    ["put a closed tab in front", "set_tabs", { tabs: [1], front: 2 }],
    ["fold all panels", "set_panels", { id: 1, panels: { widths: [0.3, 0.3, 0.4], folded: [true, true, true] } }],
    ["give an empty name", "change_project", { id: 1, name: " ", group: "", profile: "codex-work" }],
  ]) {
    check(what, await w.js(call(command, given)), "refused");
  }

  console.log("A restart");
  await w.click(`[data-tab="2"] .name`);
  const last = [await w.js(tabs), await w.js(front), await w.js(widths)];
  check("the sizes of the first project held meanwhile", last[2], sizes);
  await w.close();
  w = await open(data);
  check("the same tabs, order, front and sizes", [await w.js(tabs), await w.js(front), await w.js(widths)], last);
  // Not rmSync: Node 24.12 leaves a folder with a Cyrillic name in place and says nothing.
  rmdirSync(join(folders, name(7)));
  await w.close();
  w = await open(data);
  await w.click("#tab-overview");
  await w.until(`document.querySelector('li[data-project="7"] .bad')`);
  check("a folder that is gone is named", await w.js(`document.querySelectorAll("li .bad").length`), 1);

  console.log("A second start on the same data");
  check("no second window opens", (await startAgain(data)).code, 0);
  await w.click(`[data-tab="3"] .name`);
  check("the first one goes on working", await w.js(front), name(3));

  console.log("Measured");
  const switches = await w.js(`(async()=>{
    const names=[...document.querySelectorAll("[data-tab] .name")]; const out=[];
    for(let i=0;i<120;i++){
      const t=performance.now(); names[(i*7)%names.length].click();
      await new Promise(r=>requestAnimationFrame(()=>setTimeout(r)));
      out.push(performance.now()-t); await new Promise(r=>setTimeout(r,30));
    } return out})()`);
  console.log(`     to another project tab, until it is drawn: ${middleOf(switches)}`);
  await w.close();
  const starts = [];
  for (let i = 0; i < 10; i++) {
    w = await open(data);
    starts.push(w.usable);
    await w.close();
  }
  console.log(`     from start to a usable window, 49 projects: ${middleOf(starts)}`);
});
