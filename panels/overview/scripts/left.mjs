// The part for the left edge, in the open trial window: beside „Общ преглед“, with the events of the
// strip. Every event goes through the library and the bridge, as in the real window. For trial.mjs,
// and alone with `npm run trial -- --left`.
import { sleep } from "./window.mjs";

/** At each change on the page: who stands on top here is who stands there in the first, the second
 * and the last part, in the same order, and the number is that of the third. */
const SAME = `(()=>{
  window.same={turns:0,wrong:[]};
  const look=()=>{
    const part=document.querySelector(".left .sessions"),there=(g)=>{const h=document.querySelector('.list [data-part="'+g+'"]');return h?[...h.nextElementSibling.querySelectorAll("[data-row]")].map(r=>r.dataset.row.slice(1)):[]};
    if(window.heldNow||!document.querySelector(".list")) return;
    const should=[...there("waits"),...there("failed"),...there("review")].join(" ")+" | "+there("works").length;
    const seen=[...(part?.querySelectorAll(".top [data-line]")??[])].map(e=>e.dataset.line).join(" ")+" | "+(part?.querySelector(".works b")?.innerText??0);
    same.turns++;
    if(seen!==should) same.wrong.push(seen+" for "+should);
  };
  new MutationObserver(look).observe(document.querySelector("main"),{subtree:true,childList:true,characterData:true});
})()`;

const CONTRAST = `(()=>{const c=document.createElement("canvas").getContext("2d",{willReadFrequently:true});
  const rgb=v=>{c.clearRect(0,0,1,1);c.fillStyle=v;c.fillRect(0,0,1,1);return [...c.getImageData(0,0,1,1).data]};
  const light=v=>{const [r,g,b]=rgb(v).map(x=>(x/=255)<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
  const under=e=>{for(;e;e=e.parentElement){const v=getComputedStyle(e).backgroundColor;if(rgb(v)[3]===255)return light(v)}return 1};
  let least=99,seen=0;for(const e of document.querySelectorAll(".sessions *")){if(![...e.childNodes].some(n=>n.nodeType===3&&n.data.trim()))continue;seen++;const a=light(getComputedStyle(e).color),b=under(e);least=Math.min(least,(Math.max(a,b)+.05)/(Math.min(a,b)+.05))}return seen?least:0})()`;

export async function leftSide(w, check, { event, choose, appears, has, text }) {
  const { js, key } = w;
  /** Not at once after an event: a row that has just moved takes no press. */
  const click = async (selector) => {
    await sleep(450);
    await w.click(selector);
  };
  const list = (where) => js(`[...document.querySelectorAll(${JSON.stringify(`.left ${where} [data-line]`)})].map(e=>e.dataset.line).filter(l=>l!=="works")`);
  const top = () => list(".top");
  const below = () => list(".below");
  const line = (which) => `.left [data-line="${which}"]`;
  const of = (which, what) => js(`document.querySelector(${JSON.stringify(line(which))})?.${what}`);
  const state = (which) => js(`document.querySelector(${JSON.stringify(`${line(which)} .state`)})?.innerText.replace(/\\s+/g," ").replace(/\\uFE0E/g,"").trim()??null`);
  const works = () => js(`(e=>e?[e.ariaLabel,e.ariaExpanded]:null)(document.querySelector('.left [data-line="works"]'))`);
  const at = () => js(`document.activeElement?.dataset?.line??null`);
  const yOf = (which) => js(`Math.round(document.querySelector(${JSON.stringify(line(which))})?.getBoundingClientRect().top??-1)`);
  const middle = (which) => js(`(()=>{const b=document.querySelector(${JSON.stringify(line(which))}).getBoundingClientRect();return [b.x+60,b.y+b.height/2]})()`);
  const under = ([x, y]) => js(`document.elementFromPoint(${x},${y})?.closest("[data-line]")?.dataset.line??null`);
  const pressAt = async ([x, y]) => {
    for (const [type, buttons] of [["mousePressed", 1], ["mouseReleased", 0]]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
    await sleep(80);
  };
  const opened = () => js(`document.querySelector("[data-open]")?.dataset.open??null`);
  const overview = async () => {
    await js(`document.querySelector('[data-tab="overview"]').click()`);
    await sleep(80);
  };
  /** The mouse is over a row: from now on the two may differ. */
  const over = async (which) => {
    await js("window.heldNow=true");
    const spot = await middle(which);
    await w.mouse(...spot);
    return spot;
  };
  const away = async () => {
    await w.mouse(700, 400);
    await sleep(80);
    await js("window.heldNow=false");
  };

  console.log("The part for the left edge");
  if (!(await has(".left"))) await click("[data-do=left]");
  await overview();
  await js(SAME);
  await event("ten");
  check("nobody waits and nobody works: it takes no room", [await has(".left .sessions"), await js(`document.querySelector(".left").childElementCount`)], [false, 0]);
  await event("begin");
  check("only one that works: one line says that nobody waits, and „Работят“ is folded", [await text(".left p"), await works(), await top(), await below()], ["Никоя сесия не те чака.", ["Работят: 1", "false"], [], []]);

  await event("plan");
  check("on top the one that waits, and the number of those that work", [await top(), await works(), await below()], [["3"], ["Работят: 4", "false"], []]);
  check("the first line: the project, and the state as a word with its sign", [await text(`${line(3)} .project`), await state(3)], ["Пробен магазин", "? Въпрос"]);
  check("the second: the session, then its task", await js(`[...document.querySelector('${line(3)} .names').children].map(e=>e.innerText)`), ["Текстове", "Класиране"]);
  check("the third: the account", await text(`${line(3)} .account`), "Claude, служебен");
  check("the second is the strongest, the third is dim", await js(`(()=>{const s=(q)=>getComputedStyle(document.querySelector('${line(3)} '+q));return [s(".names b").fontWeight>s(".project").fontWeight,s(".account").color!==s(".project").color]})()`), [true, true]);
  check("the question is whole in the tip and nowhere else", [(await of(3, "title")).endsWith("\n\nДа включим ли съвместими продукти?"), await js(`document.querySelector(".left").innerText.includes("съвместими")`)], [true, false]);

  await event("ask");
  await event("fail");
  await event("end");
  check("one asks, one fails, one ends: they come up in the order of the overview", [await top(), await works()], [["1", "3", "2", "6"], ["Работят: 1", "false"]]);
  check("each says why by a word and a sign", [await state(3), await state(1), await state(2), await state(6)], ["? Въпрос", "? Разрешение", "✕ Грешка", "✓ Готово"]);
  check("and in three colours", await js(`new Set([1,2,6].map(n=>getComputedStyle(document.querySelector('.left [data-line="'+n+'"] .state')).color)).size`), 3);
  await w.picture("10-left");
  // The new one comes below it and it does not move, so a press at that very moment is good.
  await event("account");
  await w.click(line(1));
  check("a press just after a change that did not move the row goes to it", await opened(), "1");
  await overview();
  await away();
  await event("codex");
  check("the check of the account, and a conversation with Codex", [await state(11), await state(5)], ["? Акаунт", "? Искане"]);
  check("nobody works: no line for it", await works(), null);
  await event("answer");
  check("one is answered: it goes down", [(await top()).includes("3"), await works()], [false, ["Работят: 1", "false"]]);

  await event("plan");
  await click(line("works"));
  await away();
  check("a press opens „Работят“", [await works(), await below(), await top()], [["Работят: 4", "true"], ["1", "2", "6", "11"], ["3"]]);
  check("one that works says since when", /^▶ от \d\d:\d\d$/.test(await state(1)));
  await w.picture("11-left-open");
  await click(line("works"));
  await away();
  check("another closes it", [await works(), await below()], [["Работят: 4", "false"], []]);
  const [same, wrong] = await js("[same.turns,same.wrong]");
  check(`at each of ${same} changes on the page it said what the overview said`, [same >= 10, wrong.slice(0, 5)], [true, []]);

  console.log("To the session, with the mouse and with the keys");
  await click(line(3));
  await away();
  check("a press asks for the session, as in the overview", [await opened(), await text("[data-open] h2")], ["3", "Пробен магазин · Текстове"]);
  await event("ask");
  await click(line("works"));
  await away();
  await js(`document.querySelector('${line(1)}').focus()`);
  const walked = [await at()];
  for (let i = 0; i < 6; i++) {
    await key("ArrowDown", "ArrowDown", 40);
    walked.push(await at());
  }
  check("the arrow goes over the rows and the line „Работят“, and stops at the last", walked, ["1", "3", "works", "2", "6", "11", "11"]);
  await key("Enter", "Enter", 13);
  check("Enter asks for the session", await opened(), "11");
  await key("Home", "Home", 36);
  check("Home goes to the first", await at(), "1");
  await key("End", "End", 35);
  await key("ArrowUp", "ArrowUp", 38);
  await key("ArrowUp", "ArrowUp", 38);
  await key("ArrowUp", "ArrowUp", 38);
  await key("Enter", "Enter", 13);
  check("Enter on „Работят“ folds it, and the keyboard stays", [await at(), await works()], ["works", ["Работят: 3", "false"]]);
  await key("Tab", "Tab", 9);
  check("Tab leaves the part", await js(`!document.querySelector(".left .sessions").contains(document.activeElement)`));
  await key("Tab", "Tab", 9, 8);
  check("and back it comes to one row, the same", await at(), "works");
  await js("document.activeElement.blur()");
  await sleep(5300);

  console.log("The row that he is about to press");
  await overview();
  await event("plan");
  await event("ask");
  await sleep(450);
  let spot = await over(3);
  await event("answer");
  check("the one under the mouse is answered: it stays, and says that it works", [await under(spot), (await state(3)).startsWith("▶"), await top()], ["3", true, ["1", "3"]]);
  check("the number is true at once", await works(), ["Работят: 4", "false"]);
  await pressAt(spot);
  check("the press goes to it, and not to the next one", await opened(), "3");
  await overview();
  await away();
  check("the mouse leaves: it goes down", await top(), ["1"]);

  await event("plan");
  await click(line("works"));
  await js("window.heldNow=true");
  await sleep(450);
  spot = await over(1);
  await event("ask");
  check("one that works asks while the mouse is on it: it stays, with its new word", [await under(spot), await state(1), await below()], ["1", "? Разрешение", ["1", "2", "6", "11"]]);
  await pressAt(spot);
  check("the press goes to it", await opened(), "1");
  await overview();
  await away();
  check("the mouse leaves: it goes up", [await top(), await below()], [["1", "3"], ["2", "6", "11"]]);
  await click(line("works"));
  await away();

  await event("plan");
  await sleep(450);
  spot = await over("works");
  await event("ask");
  const [now, was] = [await under(spot), await works()];
  await pressAt(spot);
  check("a new row comes above the line under the mouse: a press at that moment does nothing", [now, await opened(), await works()], ["1", null, was]);
  await sleep(450);
  await pressAt(spot);
  check("a little later it goes to what stands there now", await opened(), "1");
  await overview();
  await away();

  await event("plan");
  spot = await over(3);
  await event("answer");
  await sleep(2500);
  check("a mouse that rests: for a while the row stays", await under(spot), "3");
  await sleep(3200);
  check("after five seconds without a movement it goes where it belongs", [await top(), await under(spot)], [[], "works"]);
  await away();

  await event("plan");
  await event("end");
  spot = await over(1);
  await sleep(450);
  await pressAt(spot);
  await sleep(300);
  check("one that has ended is pressed: it is seen now, and stays while the mouse is there", [await opened(), await top(), await state(1)], ["1", ["3", "1"], "✓ Готово"]);
  await overview();
  await sleep(200);
  await away();
  check("then it leaves the top by itself", await top(), ["3"]);

  await event("many");
  await js(`document.querySelector(".left .top").scrollTop=2000`);
  await sleep(100);
  const far = await js(`(()=>{const b=document.querySelector(".left .top").getBoundingClientRect();return [b.x+60,b.y+b.height/2]})()`);
  await js("window.heldNow=true");
  await w.mouse(...far);
  const closed = await under(far);
  await event("plan");
  check("the session of the row under the mouse is closed: it says so", [Number(closed) > 25, await state(await under(far))], [true, "– Затворена"]);
  await overview();
  await pressAt(far);
  check("and leads nowhere", await opened(), null);
  await away();
  check("the mouse leaves: it is gone", await top(), ["3"]);

  await event("ask");
  await js(`document.querySelector('${line(1)}').focus()`);
  await key("ArrowDown", "ArrowDown", 40);
  await js("window.heldNow=true");
  await event("answer");
  check("the one with the keyboard is answered: it stays, with the keyboard", [await at(), await top()], ["3", ["1", "3"]]);
  await sleep(5300);
  check("later it goes down, and the keyboard is on „Работят“ and on no other session", [await at(), await top()], ["works", ["1"]]);
  await js("document.activeElement.blur(),window.heldNow=false");

  console.log("Many, narrow, and what is heard");
  await event("four");
  check("thirty sessions of which four wait: four rows, and nothing scrolls", [await top(), await js(`(e=>e.scrollHeight<=e.clientHeight)(document.querySelector(".left .top"))`)], [["1", "5", "8", "12"], true]);
  await event("many");
  check("two hundred wait: they take the height that there is, and scroll by themselves", await js(`(e=>[e.clientHeight>274,e.scrollHeight>10000,document.querySelector(".left").clientHeight-document.querySelector(".left .sessions").offsetHeight])(document.querySelector(".left .top"))`), [true, true, 0]);
  await event("plan");
  await event("long");
  await event("ask");
  await event("fail");
  await event("account");
  for (const width of [180, 260, 420]) {
    await js(`(()=>{const e=document.querySelector("[data-do=left-width]");e.value=${width};e.dispatchEvent(new Event("input",{bubbles:true}))})()`);
    await sleep(80);
    const seen = await js(`(()=>{const p=document.querySelector(".left .sessions"),b=(e)=>e.getBoundingClientRect(),rows=[...p.querySelectorAll("li button")];
      const whole=rows.every(r=>{const s=r.querySelector(".state");return s.scrollWidth<=s.clientWidth+1&&b(s).right<=b(r).right-11&&b(s).left>=b(r.querySelector(".project")).right});
      const cut=(e)=>e.scrollWidth>e.clientWidth&&getComputedStyle(e).textOverflow==="ellipsis",one=p.querySelector('[data-line="1"]');
      return [Math.round(b(p).width),p.scrollWidth<=p.clientWidth,whole,cut(one.querySelector(".project"))&&cut(one.querySelector(".names b")),one.title.split("\\n").slice(0,2).every(t=>t.length>60&&!t.includes("…")),rows.every(r=>b(r).height===61)]})()`);
    check(`${width}: nothing goes out, the word and its sign are whole, long names are cut and whole in the tip`, seen, [width - 1, true, true, true, true, true]);
    await w.picture(`12-left-${width}`);
  }
  await js(`(()=>{const e=document.querySelector("[data-do=left-width]");e.value=260;e.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await event("long");
  await event("plan");
  await event("ask");
  const tree = (await w.send("Accessibility.getFullAXTree")).nodes.filter((n) => !n.ignored);
  const from = tree.find((n) => n.role?.value === "region" && n.name?.value === "Сесии, които те чакат или работят");
  const inside = [];
  const walk = (n) => {
    if (n.role?.value === "button") inside.push([n.name?.value.replace(/(?:\d+ \p{L}+, )?\d+:\d\d/u, "14:05"), n.properties?.find((p) => p.name === "expanded")?.value.value ?? null]);
    for (const id of n.childIds ?? []) {
      const child = tree.find((one) => one.nodeId === id);
      if (child) walk(child);
    }
  };
  if (from) walk(from);
  check("a screen reader hears the project, the session, the state in words; the number and whether it is open", inside, [
    ["Пробен магазин, Търсене. Чака те: разрешение за Bash, от 14:05. Claude, служебен", null],
    ["Пробен магазин, Текстове, Класиране. Чака те: отговор, от 14:05. Claude, служебен", null],
    ["Работят: 3", false],
  ]);
  for (const words of inside) console.log(`     heard: ${JSON.stringify(words)}`);
  await event("fail");
  await event("end");
  await js(`document.querySelector('.left [data-line="works"]').click()`);
  for (const look of ["modern", "2026", "none"])
    for (const theme of ["light", "dark"]) {
      await choose("look", look);
      await choose("theme", theme);
      await sleep(100);
      const least = await js(CONTRAST);
      const [x, y] = await middle(3);
      await w.mouse(x, y);
      const hovered = await js(CONTRAST);
      await w.mouse(700, 400);
      check(`${look}, ${theme}: every text of it can be read (contrast ${least.toFixed(1)}, under the mouse ${hovered.toFixed(1)})`, least >= 4.5 && hovered >= 4.5);
    }
  await choose("look", "modern");
  await choose("theme", "system");
  check("no problem in the page", w.problems, []);
}
