// Who approves in the chat with Claude Code, in the window: that nothing runs without the person while
// „ти“ stands there, and that the choice goes along to „Нов разговор“ and to a terminal. The stand-in
// writes a file at „works“, and asks before it only when its mode is not auto: so „Written.“ with no card
// and no answer is a file written without them. The real Claude Code is not started.
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, check, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";
const q = JSON.stringify, PLAYS = "desk-claude-plays.exe", STAND_IN = "desk-claude-stand-in.exe";
const START = "article [data-do=start]", ACC = "claude-personal", WHO = ".panel [data-do=who]";
await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  mkdirSync(join(folders, "Проект 1"), { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, STAND_IN));
  copyFileSync(join(built, STAND_IN), join(programs, PLAYS));
  const home = join(data, "profiles", ACC);
  writeFileSync(join(home, "stand-in.txt"), "started commands remembers");
  const sent = () => { const f = join(home, "record.jsonl"); if (!existsSync(f)) return []; const all = readFileSync(f, "utf8"); return all.slice(0, all.lastIndexOf("\n") + 1).split("\n").filter(Boolean).map((l) => JSON.parse(l)); };
  const answers = () => sent().filter((m) => m.type === "control_response").length;
  const said = () => sent().filter((m) => m.type === "user").length;
  const modes = () => sent().filter((m) => m.request?.subtype === "set_permission_mode").map((m) => m.request.mode);
  const started = () => { const a = JSON.parse(readFileSync(join(home, "started.json"), "utf8")).arguments; return a[a.indexOf("--permission-mode") + 1]; };
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await start();
  const has = (s) => w.js(`!!document.querySelector(${q(s)})`);
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const press = async (s) => { await w.until(`document.querySelector(${q(s)})?.disabled===false`); await w.click(s); };
  const ready = () => appears(".panel[data-ready=true]");
  const line = () => words(WHO);
  const written = () => w.js(`(document.querySelector(".panel .list")?.innerText.match(/Written\\./g)??[]).length`);
  const say = async (what) => { await w.click(".panel .write textarea"); await w.type(what); await w.key("Enter", "Enter", 13); };
  const pick = async (who) => { if ((await line()) === `Разрешава: ${who === "person" ? "ти" : "Claude сам"} ▾`) return; await press(WHO); await w.click(`.panel [data-menu=who] [data-who="${who}"]`); await w.until(`document.querySelector(${q(WHO)})?.innerText.trim()===${q(`Разрешава: ${who === "person" ? "ти" : "Claude сам"} ▾`)}`); await ready(); };
  const pickAtRest = async (who) => { await press(WHO); await w.click(`.panel [data-menu=who] [data-who="${who}"]`); await w.until(`document.querySelector(${q(WHO)})?.innerText.trim()===${q(`Разрешава: ${who === "person" ? "ти" : "Claude сам"} ▾`)}`); };
  const over = () => w.until(`document.querySelector(".panel[data-ready=true]") && !document.querySelector(".panel [data-do=stop]")`);
  /** „ти“ stands there: a file must be asked about. He says no, and nothing may be written. */
  const asks = async (where) => {
    await ready();
    const [name, was, had] = [await line(), await written(), answers()];
    await say("works");
    const card = await appears("[data-request]").then(() => true, () => false);
    check(`${where}: „ти“ stands there, a card comes, nothing is written and nothing answered`, [name, card, await written(), answers()], ["Разрешава: ти ▾", true, was, had]);
    if (!card) await w.picture(`HOLE-${where.replace(/\W+/g, "-")}`);
    if (card) await press("[data-do=decline]");
    await over();
  };
  await w.click(`[data-tab="1"] .name`);
  await w.make(ACC, "conversation");
  await press(START); await appears("[data-is=trust]"); await press("[data-do=trust-yes]");
  await asks("a new session");

  console.log("In the middle of a turn");
  const KEPT = "Разрешава: Claude сам → ти след хода ▾", OWN = "Разрешава: ти ▾", ITS = "Разрешава: Claude сам ▾";
  const stands = (what) => w.until(`document.querySelector(${q(WHO)})?.innerText.replace(/\\s+/g," ").trim()===${q(what)}`);
  const inTurn = async (who) => { await press(WHO); await appears(`.panel [data-menu=who]`); await w.click(`.panel [data-menu=who] [data-who="${who}"]`); };
  /** What went to the program from this line on: the messages, and who shall approve. */
  const order = (from) => sent().slice(from).filter((m) => m.type === "user" || m.request?.mode).map((m) => (m.type === "user" ? m.message.content : m.request.mode));
  const works = async () => { await say("steady"); await appears(".panel [data-do=stop]"); await sleep(600); };
  await pick("claude");
  let from = sent().length;
  await works();
  await inTurn("person");
  await stands(KEPT);
  check("„ти“ in a turn is kept: the line says that it waits, and nothing is asked of the program yet", order(from), ["steady"]);
  await press(WHO); await appears(".panel [data-menu=who]");
  check("the menu says what it waits for, and how it is taken back", await w.js(`["waits","back"].map((n)=>!!document.querySelector(".panel [data-menu=who] [data-is="+n+"]")?.innerText.trim())`), [true, true]);
  await w.picture("1-kept-in-a-turn");
  await w.click(`.panel [data-menu=who] [data-who="claude"]`);
  await stands(ITS);
  await over();
  check("taken back it is as before, and the program was asked nothing", [await line(), order(from)], [ITS, ["steady"]]);
  from = sent().length;
  await works(); await inTurn("person"); await stands(KEPT);
  await press(".panel [data-do=stop]"); await over(); await stands(OWN);
  check("„Спри“ does not lose it", order(from), ["steady", "manual"]);
  await asks("„ти“ kept, then „Спри“");
  check("„Claude сам“ is not kept: while „ти“ stands in a turn, the choice cannot be pressed", await (async () => { await works(); const off = await w.js(`document.querySelector(${q(WHO)}).disabled`); await press(".panel [data-do=stop]"); await over(); return off; })());
  // As a page or a quick hand could: past the button.
  await works();
  const past = await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-claude-talk|approves",{place:"session-1",who:"claude"}).then(()=>"taken",String)`);
  check("past the button it is refused", past.includes("след края на хода"));
  await press(".panel [data-do=stop]"); await over();

  console.log("A message on the queue");
  for (const [when, early] of [["„ти“ pressed in the turn", true], ["„ти“ pressed when the message begins", false], ["once more", false], ["and once more", false]]) {
    await pick("claude");
    from = sent().length;
    const [was, had] = [await written(), answers()];
    await works();
    await w.click(".panel .write textarea"); await w.type("works"); await press(".panel [data-do=queue]");
    if (early) { await inTurn("person"); await stands(KEPT); await w.picture("2-kept-with-a-queue"); }
    // In the same moment in which the page hears that the message leaves the queue.
    else await w.js(`(()=>{window.pressed=null;const now=()=>/Изпраща се/.test(document.querySelector(".panel [data-is=queue]")?.innerText??"")||!document.querySelector(".panel [data-do=queue-off]");const watch=new MutationObserver(()=>{if(!now())return;watch.disconnect();window.__TAURI_INTERNALS__.invoke("plugin:desk-claude-talk|approves",{place:"session-1",who:"person"}).then(()=>window.pressed="taken",(e)=>window.pressed=String(e))});watch.observe(document.querySelector(".panel"),{subtree:true,childList:true,characterData:true,attributes:true})})()`);
    if (!early) await w.until("window.pressed");
    await stands(OWN);
    await w.until(`!document.querySelector(".panel [data-do=queue-off]")`);
    const went = order(from), card = await appears("[data-request]").then(() => true, () => false);
    console.log(`     ${q(went)}, a card: ${card}, on the page: ${early ? "" : await w.js("window.pressed")}`);
    if (early) check(`${when}: first who approves, then the message, and it asks before it writes`, [went, card, (await written()) - was, answers() - had], [["steady", "manual", "works"], true, 0, 0]);
    else {
      const first = went.indexOf("manual") < went.indexOf("works");
      check(`${when}: neither is lost, and after „ти“ nothing is written without a card`, [went.length, card, (await written()) - was], [3, first, first ? 0 : 1]);
    }
    if (card) await press("[data-do=decline]");
    await over();
    await asks(`${when}: after it`);
  }

  console.log("Something in the background");
  await pick("claude");
  await say("background"); await sleep(800); await over();
  // No turn works, and yet each of the three asks, says what it is, and stops nothing when he stays.
  const BEHIND = "нещо още работи във фонов режим", LEAVES = "dialog[aria-labelledby=closing]", gone = (s) => w.until(`!document.querySelector(${q(s)})`);
  // The cross of a tab stands there only under the mouse.
  const TAB = ".sessions-row .tab:has([role=tab][aria-selected=true])";
  const [x, y] = await w.js(`(b=>[b.x+20,b.y+b.height/2])(document.querySelector(${q(TAB)}).getBoundingClientRect())`);
  await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  await sleep(300);
  await press(`${TAB} [data-do=close-tab]`);
  await appears(".ask[role=alertdialog]");
  check("the tab of the session asks, and says what still works", (await words(".ask[role=alertdialog]")).includes(BEHIND));
  await press(".ask [data-do=no]");
  for (const [what, closes] of [["the tab of the project", () => w.click(`[data-tab="1"] .close`)], ["the window", async () => w.cross()]]) {
    await closes();
    await appears(LEAVES);
    check(`${what} asks, and says what still works`, (await words(LEAVES)).includes(BEHIND));
    await press(`${LEAVES} [data-do=stay]`);
    await gone(LEAVES);
  }
  await over();
  await pick("person");
  check("another program is there, started so that it asks", started(), "manual");
  await asks("„ти“ with something in the background");

  console.log("„Нов разговор“");
  const end = async () => { await press("article .line [data-do=end]"); await press(".panel [data-do=end-yes]"); await w.until(`${standing(1)}.startsWith("спрян")`); };
  const leave = async () => { w.cross(); await sleep(700); if (await has("[data-do=close-all]").catch(() => false)) void w.click("[data-do=close-all]").catch(() => {}); await w.gone(); };
  const again = async () => { w = await start(); await w.click(`[data-tab="1"] .name`); await appears("article [data-do=go-on]"); };
  const fresh = async () => { await leave(); await again(); await w.picture("2-again"); await press("article [data-do=fresh-now]"); await ready(); };
  await fresh();
  await asks("„Нов разговор“ after „ти“");
  check("  started so that it asks", started(), "manual");
  await pick("claude"); await say("здравей"); await over(); await fresh();
  check("„Нов разговор“ keeps „Claude сам“, and is started so", [await line(), started()], ["Разрешава: Claude сам ▾", "auto"]);
  await w.picture("2-fresh");
  await pick("claude"); await say("здравей"); await over(); await end(); await pickAtRest("person");
  check("„ти“ at rest starts nothing", await has("article [data-do=go-on], article .line [data-do=start]"));
  await press("article [data-do=go-on], article .line [data-do=start]");
  await asks("„ти“ chosen at rest, then a start");
  check("  started so that it asks", started(), "manual");

  console.log("After a closing");
  await pick("claude"); await pick("person");
  await leave(); await again();
  check("„ти“ before anything starts", await line(), "Разрешава: ти ▾");
  await press("article [data-do=go-on]");
  await asks("„Продължи“ after a closing");
  check("  started so that it asks", started(), "manual");

  await pick("claude"); await say("здравей"); await over();
  await leave(); await again();
  await w.menu("fresh"); await w.click(".ask [data-do=yes]");
  await w.until(`document.querySelector(${q(START)})?.innerText.trim()==="Пусни" && !document.querySelector(${q(START)}).disabled`); await w.picture("2-form");
  check("the page before the start says it", (await words("[data-what=asks]")).includes("„Claude сам“"));
  await press(START); await w.until(`document.querySelector(${q(WHO)})?.innerText.includes("Claude сам")`); await ready();
  check("„Нов разговор“ from the menu of the tab keeps „Claude сам“ too", [await line(), started()], ["Разрешава: Claude сам ▾", "auto"]);
  await pick("person"); await say("здравей"); await over();
  await leave(); await again();
  await w.menu("fresh"); await w.click(".ask [data-do=yes]");
  await w.until(`document.querySelector(${q(START)})?.innerText.trim()==="Пусни" && !document.querySelector(${q(START)}).disabled`);
  check("and „ти“, which the page says", (await words("[data-what=asks]")).includes("пита теб"));
  await press(START);
  await asks("„Нов разговор“ from the menu of the tab, after „ти“");
  check("  started so that it asks", started(), "manual");

  console.log("To a terminal and back");
  await press("article .line [data-do=way]");
  await w.until(`document.querySelector(${q(START)})?.disabled===false`);
  await press(START);
  await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
  check("the terminal is started so that it asks", (await w.js(`${screen}.join("")`)).replace(/\s/g, "").includes("--permission-modemanual"));
  await w.click(".xterm-screen"); await w.line("exit 0");
  await w.until(`!/^(пуска|пусната)/.test(${standing(1)})`);
  await w.menu("way"); await appears("article [data-do=go-on]");
  check("back: „ти“", await line(), "Разрешава: ти ▾");

  console.log("A conversation in which nothing was said goes to a terminal");
  const mode = async () => { await w.until(`${screen}.some(r=>r.startsWith("[events:"))`); return /--permission-mode(manual|auto)/.exec((await w.js(`${screen}.join("")`)).replace(/\s/g, ""))?.[1] ?? null; };
  for (const [who, is] of [["person", "manual"], ["claude", "auto"]]) {
    await w.make(ACC, "conversation");
    await press(START); await ready();
    await pick(who);
    await press("article .line [data-do=way]");
    await w.until(`document.querySelector(${q(START)})?.disabled===false`);
    // The button is there a moment before the page knows with what the terminal will begin.
    if (who === "claude") await appears("[data-what=by-itself]"); else await sleep(700);
    check(`${who}: the page before the start says it only for „Claude сам“`, await has("[data-what=by-itself]"), who === "claude");
    await w.picture(`4-unsaid-${who}`);
    await press(START);
    check(`${who}: the terminal begins with it`, await mode(), is);
    await leave();
    w = await start(); await w.click(`[data-tab="1"] .name`);
  }

  console.log("A session that begins in a terminal");
  await w.make(ACC, "terminal");
  await press(START);
  check("it has no word of ours: Claude Code decides, as it did", await mode(), null);
  await leave();
});
