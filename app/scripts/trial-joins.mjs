// What the panels ask of the window: `npm run trial:joins`. The sign of a message over a terminal
// and Alt+F4 there; the earlier conversations with Codex; links in a terminal; a file of the tree
// for a session. The agent programs are stand-ins. An address that the user lets open is written
// to a file of the trial: no browser is opened. The clipboard is not touched.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { check, family, left, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const DOT = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
const [CTRL, ALT] = [2, 1];
const q = JSON.stringify;
const row = (path) => `[data-path="${path}"]`;
const docInFront = `document.querySelector(".tab[data-doc].front")?.dataset.doc`;
const inFront = `document.querySelector(".sessions-row [role=tab][aria-selected=true] .name")?.innerText`;
const BIRD = "Щъркелът ѝ каза: „Ю“ № 5";
const PAGE = "https://example.com/docs/start?lang=bg#top";
const [TRIP, OLD] = ["11111111-2222-4333-8444-555555555555", "11111111-2222-4333-8444-666666666666"];
const CROSS = "article .terminal .notice [data-do=hush]";
const closing = "dialog[aria-labelledby=closing]";

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const one = join(folders, "Проект 1");
  mkdirSync(join(one, "src"), { recursive: true });
  mkdirSync(join(folders, "Проект 2"), { recursive: true });
  writeFileSync(join(one, "src/App.svelte"), Array.from({ length: 80 }, (_, i) => `ред ${i + 1} на страницата`).join("\n"));
  writeFileSync(join(one, "Моята статия.md"), "Първи ред\n");
  writeFileSync(join(one, "изгрев.png"), Buffer.from(DOT, "base64"));
  writeFileSync(join(folders, "Проект 2/друг.md"), "Друг проект\n");
  const home = (account) => join(data, "profiles", account);
  for (const account of ["codex-work", "codex-personal"]) {
    mkdirSync(home(account), { recursive: true });
    const who = { type: "chatgpt", email: `${account}@example.com`, planType: "plus", workspaceName: "Проба" };
    writeFileSync(join(home(account), "account.json"), q({ account: who, requiresOpenaiAuth: true }));
    writeFileSync(join(home(account), "stand-in.txt"), "record started holds ");
  }
  // Two conversations of the days before, as Codex keeps them for this folder, and one of another.
  const now = Math.floor(Date.now() / 1000);
  const held = [
    [TRIP, one, 86_400, "План за пътуването до Рила"],
    [OLD, one, 3 * 86_400, "Направи списък на снимките"],
    ["11111111-2222-4333-8444-777777777777", join(folders, "Проект 2"), 3_600, "разговор в друга папка"],
  ].map(([id, cwd, ago, preview]) => ({ id, cwd, preview, recencyAt: now - ago, model: "stand-in", reasoningEffort: "medium" }));
  writeFileSync(join(home("codex-work"), "conversations.json"), q(held));
  for (const { id, preview } of held) {
    const items = [
      { type: "userMessage", id: "asked", content: [{ type: "text", text: preview }] },
      { type: "agentMessage", id: "answered", text: `Отговор на: ${preview}` },
    ];
    writeFileSync(join(home("codex-work"), `${id}.json`), q([{ id: "before", status: "completed", items }]));
  }
  prepare(data, folders, programs);
  // These understand a paste, and write down every byte that they get.
  for (const account of ["claude-work", "claude-personal"]) writeFileSync(join(home(account), "received.txt"), "");
  const received = (account) => readFileSync(join(home(account), "received.txt"), "utf8");
  const sent = (method) => {
    const file = join(home("codex-work"), "record.jsonl");
    const lines = existsSync(file) ? readFileSync(file, "utf8").split("\n").filter((l) => l.startsWith("client ")) : [];
    return lines.map((l) => JSON.parse(l.slice(7))).filter((m) => m.method === method).map((m) => m.params);
  };
  /** All that Codex was sent, of whatever kind. */
  const lines = () => {
    const file = join(home("codex-work"), "record.jsonl");
    return existsSync(file) ? readFileSync(file, "utf8").split("\n").filter((l) => l.startsWith("client ")).length : 0;
  };
  /** Every file beside the kept conversations with Codex, by its name, and all that is in it. */
  const keptTalks = () => {
    const files = readdirSync(data, { recursive: true, withFileTypes: true }).filter((f) => f.isFile());
    const folders = new Set(files.filter((f) => /^codex-.*\.kept$/.test(f.name)).map((f) => f.parentPath));
    return Object.fromEntries(files.filter((f) => folders.has(f.parentPath)).map((f) => join(f.parentPath, f.name)).sort().map((f) => [f, readFileSync(f, "utf8")]));
  };
  const links = () => (existsSync(join(data, "links.txt")) ? readFileSync(join(data, "links.txt"), "utf8").trim().split("\n") : []);

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const all = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const go = (n) => w.click(`[data-tab="${n}"] .name`);
  const shows = (what) => w.until(`${screen}.some(r=>r.includes(${q(what)}))`);
  const ready = () => w.until(`document.querySelector(".panel[data-ready=true]")`);
  const typing = `document.activeElement?.closest("article .terminal")!==null`;
  const claude = async (account) => {
    const id = await w.make(account);
    await press("article [data-do=start]");
    // Only after this line it hears a paste: one that comes before is refused, and the window says so.
    await w.until(`${screen}.some(r=>r.includes("[takes a paste]"))`);
    return id;
  };
  const codex = async () => {
    const id = await w.make("codex-work", "conversation");
    await press("article [data-do=start]");
    await ready();
    return id;
  };
  const plain = async () => {
    await w.click("[data-new=terminal]");
    await w.until(`/PS .*>$/.test(${screen}.join(""))`);
    if (await has("[data-do=noted]")) await w.click("[data-do=noted]");
  };
  /** A line typed in the terminal. An opened file has taken the keyboard to the editor. */
  const typed = async (line) => {
    await w.js(`document.querySelector("article .terminal textarea").focus()`);
    await w.line(line);
  };
  /** No button of the line over the session is cut, and none lies over the state. */
  const fits = `(()=>{const l=document.querySelector("article .line").getBoundingClientRect();return [...document.querySelectorAll("article .line button")].every(b=>{const c=b.getBoundingClientRect();return c.left>=l.left-1&&c.right<=l.right+1&&c.bottom<=l.bottom+1&&b.scrollWidth<=b.clientWidth+1})&&[...document.querySelectorAll("article .line .mark > *")].every(m=>m.getBoundingClientRect().right<=document.querySelector("article .line button").getBoundingClientRect().left+1)&&document.documentElement.scrollWidth<=innerWidth})()`;

  // The mouse, with Ctrl held, over the letters of a terminal. The real mouse can lie over the
  // window and tells of itself: only that of this script is heard.
  let mouse = { x: 5, y: 5 };
  const send = (type, more = {}) => w.send("Input.dispatchMouseEvent", { type, ...mouse, ...more });
  const listens = () =>
    w.js(`for(const t of ["mousemove","mouseover","mouseout","mouseenter","mouseleave"])window.addEventListener(t,e=>{if(window.mine&&(Math.abs(e.clientX-window.mine[0])>1||Math.abs(e.clientY-window.mine[1])>1))e.stopImmediatePropagation()},true)`);
  const move = async (to, modifiers = 0) => {
    mouse = to;
    await w.js(`window.mine=[${to.x},${to.y}]`);
    await send("mouseMoved", { modifiers });
    await sleep(150);
  };
  const at = async (what, more) => {
    const found = await w.js(`(()=>{const rows=[...document.querySelectorAll(".xterm-rows > *")],row=rows.findLast(r=>r.innerText.replaceAll("\\u00a0"," ").includes(${q(what)}));if(!row)return null;
      let left=row.innerText.replaceAll("\\u00a0"," ").indexOf(${q(what)})+${more};const m=document.createRange();
      for(const s of row.querySelectorAll("span")){const l=s.textContent.length;if(left<l){m.setStart(s.firstChild,left);m.setEnd(s.firstChild,left+1);const c=m.getBoundingClientRect();return {x:c.x+c.width/2,y:c.y+c.height/2}}left-=l}return null})()`);
    if (!found) throw new Error(`not on the screen: ${what}`);
    return found;
  };
  const ctrlPress = async (what, more) => {
    await move({ x: 5, y: 5 });
    await move(await at(what, more), CTRL);
    // He sees the line under it first, and that comes after a question to the disk.
    await w.js("1");
    await send("mousePressed", { button: "left", buttons: 1, clickCount: 1, modifiers: CTRL });
    await send("mouseReleased", { button: "left", buttons: 0, clickCount: 1, modifiers: CTRL });
    await sleep(250);
  };
  const link = "article .question.link";
  const activeLine = `[document.querySelector(".cm-activeLineGutter")?.innerText.trim(),document.querySelector(".cm-activeLine")?.innerText]`;

  /** The menu of the tree on a file, and its line „Дай на сесия…“. */
  const card = async (path) => {
    await appears(row(path));
    const [x, y] = await w.js(`(()=>{const e=document.querySelector(${q(row(path))});e.scrollIntoView({block:"nearest"});const b=e.getBoundingClientRect();return [b.x+40,b.y+b.height/2]})()`);
    for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "right", buttons: type === "mousePressed" ? 2 : 0, clickCount: 1 });
    await appears("[role=menu]:popover-open [data-menu]");
    if (!(await has("[data-menu=give]"))) {
      await w.key("Escape", "Escape", 27);
      return false;
    }
    await w.click("[data-menu=give]");
    await appears("dialog[data-give]");
    return true;
  };
  const offered = () => w.js(`[...document.querySelectorAll("dialog[data-give] [data-recipient]")].map(r=>[r.dataset.recipient,r.innerText.replace(/\\s+/g," ").trim()])`);
  const giveTo = async (id) => {
    await w.click(`dialog[data-give] [data-recipient="${id}"]`);
    await press("dialog[data-give] [data-do=give]");
    await goes("dialog[data-give]");
  };

  console.log("The tree has nobody to give to");
  w = await start();
  await listens();
  await go(1);
  if (await has("[data-do=files-noted]")) await w.click("[data-do=files-noted]");
  check("with no session the menu has no line for one", await card("Моята статия.md"), false);

  console.log("The earlier conversations with Codex");
  const talk = await codex();
  // In a narrow place it is only „По-ранни“.
  const past = await w.js(`[...document.querySelectorAll("[data-do=past]")].map(b=>b.textContent.replace(/\\s+/g," ").trim())`);
  check("the button stands in the line of the window, once, and nothing was asked", [past, await w.js(`(()=>{const b=document.querySelector("article .line [data-do=past]");return [b.dataset.control,b.ariaExpanded,b.ariaHasPopup]})()`), sent("thread/list").length], [["По-ранни разговори"], ["quiet", "false", "dialog"], 0]);
  await w.click(".panel .write textarea");
  await w.type("parts");
  await w.key("Enter", "Enter", 13);
  await w.until(`document.querySelector(".panel .list")?.innerText.includes(${q(BIRD)})`);
  await ready();
  const rows = () => w.until(`document.querySelector("[data-is=past-rows][aria-busy=false]")`);
  await w.click("article .line [data-do=past]");
  await appears("[data-is=past]");
  await rows();
  check("it opens the list, and says so", await w.js(`document.querySelector("article .line [data-do=past]").ariaExpanded`), "true");
  check("Codex is asked for exactly this folder", sent("thread/list").map((p) => p.cwd), [[one]]);
  check("the present one first, then the older two, and none of another folder", (await all("[data-past] .words")).slice(1), ["План за пътуването до Рила", "Направи списък на снимките"]);
  await w.picture("1-past");
  await w.picture("1-past-dark", true);
  await w.click("article .line [data-do=past]");
  check("the button closes it too", await has("[data-is=past]"), false);
  await w.click(".panel .write textarea");
  await w.key("KeyH", "х", 72, CTRL);
  await appears("[data-is=past]");
  await rows();
  check("Ctrl+H opens it, also with Bulgarian letters", await w.js(`document.querySelector("article .line [data-do=past]").ariaExpanded`), "true");
  await w.size(720, 480);
  check("in the smallest window every button of the line is whole, this one with a shorter word", [await w.js(fits), await w.js(text("article .line [data-do=past]"))], [true, "По-ранни"]);
  await w.picture("2-past-smallest");
  await w.size();

  console.log("What was said in them");
  const servers = () => family(w.pid).filter((p) => p.name === "desk-codex-stand-in.exe").length;
  const ways = await all("[data-is=past] .ways button");
  check("beside the field there is a second way, in what was said", ways, ["По име", "В казаното"]);
  if (ways.length === 2) {
    // The turn is written on the disk a moment after its end.
    for (let i = 0; i < 100 && !Object.values(keptTalks()).some((one) => one.includes("Щъркелът")); i++) await sleep(100);
    const before = { kept: keptTalks(), lines: lines(), servers: servers(), stood: await words(".panel .list:not(.reading .list)") };
    check("the conversation of this trial is kept", Object.keys(before.kept).length > 0);
    await w.click("[data-do=by-said]");
    await w.click("[data-is=past-find]");
    await w.type("ЩЪРКЕЛЪТ");
    await w.until(`document.querySelector("[data-is=said-rows][data-words='ЩЪРКЕЛЪТ'][aria-busy=false]")`);
    const marks = await w.js(`[...document.querySelectorAll("[data-said]")].map(r=>[...r.querySelectorAll("mark")].map(m=>m.textContent))`);
    check("a place comes with the word marked, also with other letters", [marks.length > 0, marks.every((one) => one.includes("Щъркелът"))], [true, true]);
    check("its row says who spoke and that the conversation stands here", /● стои тук сега · Codex отговори · „/.test(await words("[data-said] small")));
    await w.picture("2a-said-places");
    await w.key("Enter", "Enter", 13);
    await w.until(`document.activeElement?.dataset.said`);
    check("Enter in the field goes to the first place and opens nothing", await has("[data-is=said-reading]"), false);
    await w.key("Enter", "Enter", 13);
    await appears("[data-is=said-here]");
    const passage = `[...(CSS.highlights.get("desk-said-here")??[])]`;
    check("Enter on it opens the conversation to be read, at that word, marked and in sight", await w.js(`(()=>{const r=${passage}[0]?.getBoundingClientRect(),l=document.querySelector("[data-is=said-reading] .list").getBoundingClientRect();return [${passage}.map(String).includes("Щъркелът"),!!r&&r.height>0&&r.top>=l.top&&r.bottom<=l.bottom]})()`), [true, true]);
    await w.picture("2b-said-read");
    // Whoever would write or send after the press gets the time for it.
    await sleep(1500);
    check("Codex was sent nothing, and none was started or ended", [lines(), servers()], [before.lines, before.servers]);
    check("no kept file was changed, none came and none went", Object.entries(keptTalks()).flat().join() === Object.entries(before.kept).flat().join());
    check("what stands in the panel is as it was", (await words(".panel .list:not(.reading .list)")) === before.stood);
    await w.key("Escape", "Escape", 27);
    await w.until(`document.activeElement?.dataset.said`);
    check("Esc goes back to the place, and the list stays", [await has("[data-is=said-reading]"), await has("[data-is=past]")], [false, true]);
    await w.click("[data-is=past-find]");
    await w.key("KeyA", "a", 65, CTRL);
    await w.key("Delete", "Delete", 46);
    await w.click("[data-do=by-name]");
    await appears(`[data-past="${TRIP}"]`);
  }
  console.log("One of the earlier ones is chosen");
  const turns = sent("turn/start").length;
  await w.click(`[data-past="${TRIP}"]`);
  await goes("[data-is=past]");
  await w.until(`document.querySelector(".panel .list")?.innerText.includes("Отговор на: План")`);
  check("the chosen one stands there with its text, and nothing was begun in it", [/^↺ По-ранен разговор/.test(await words("[data-is=from]")), sent("turn/start").length - turns, sent("thread/resume").filter((p) => p.threadId === TRIP).length], [true, 0, 0]);
  await sleep(1500);
  check("it does not start by itself", [family(w.pid).filter((p) => p.name === "desk-codex-stand-in.exe").length, await has("[data-do=go-on]")], [0, true]);
  check("the button stays", await has("article .line [data-do=past]"));
  await w.picture("3-past-chosen");
  await press("[data-do=go-on]");
  await ready();
  check("„Продължи“ goes on in that one", sent("thread/resume").at(-1).threadId, TRIP);

  console.log("The cross of a message over a terminal, and Alt+F4");
  const first = await claude("claude-work");
  check("there is no such button over a terminal", await has("[data-do=past]"), false);
  await w.js(`document.querySelector("article .terminal textarea").focus()`);
  await w.js(`(()=>{const d=new DataTransfer();d.items.add(new File([Uint8Array.from(atob("${DOT}"),c=>c.charCodeAt(0))],"image.png",{type:"image/png"}));
    document.querySelector("article .terminal textarea").dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}))})()`);
  await appears(CROSS);
  check("the window says that the picture is kept and its path is given", (await words("article .terminal .notice")).includes("Картината е запазена като файл и пътят ѝ е поставен."));
  const ofWindow = `document.querySelector(".tab .cross svg, .sessions-row svg")!==null`;
  check("a sign of the theme with a name for a screen reader, and no letter", await w.js(`(()=>{const b=document.querySelector(${q(CROSS)});return [!!b.querySelector("svg"),b.innerText.trim(),!!(b.ariaLabel||b.title)]})()`), [true, "", true]);
  check("as the signs of the window are", await w.js(ofWindow));
  await w.picture("4-message");
  await w.click(CROSS);
  await goes(CROSS);
  const before = received("claude-work");
  await w.js(`document.querySelector("article .terminal textarea").focus()`);
  await w.js(`window.f4=null;addEventListener("keydown",e=>{if(e.key==="F4")setTimeout(()=>window.f4=e.defaultPrevented)},true)`);
  await w.key("F4", "F4", 115, ALT);
  await sleep(300);
  check("Alt+F4 in a terminal is left to Windows: the program gets nothing", [await w.js("window.f4"), received("claude-work") === before], [false, true]);

  console.log("An address in a terminal");
  // The path of the picture still waits in the line of the program.
  await w.key("Enter", "Enter", 13);
  await shows("[изпратено]");
  await typed(`echo ${PAGE}`);
  await shows(`<${PAGE}>`);
  await ctrlPress(`<${PAGE}`, 12);
  check("Ctrl and a press ask, with the whole address", await words(`${link} [data-is=address]`), PAGE);
  check("and nothing is opened", links(), []);
  await w.picture("5-address");
  await w.picture("5-address-dark", true);
  await w.click(`${link} [data-do=no]`);
  await sleep(300);
  check("„Не я отваряй“ opens nothing, and the terminal has the keyboard", [await has(link), links(), await w.js(typing)], [false, [], true]);
  await ctrlPress(`<${PAGE}`, 12);
  await w.click(`${link} [data-do=yes]`);
  await sleep(500);
  check("„Отвори в браузъра“ gives exactly that address, once", [links(), await has("article .terminal .notice")], [[PAGE], false]);
  const refused = [];
  for (const address of ["file:///C:/Windows/notepad.exe", "C:\\Windows\\notepad.exe", "javascript:alert(1)", "ms-settings:display", "https://name@example.com/", " https://example.com/", "example.com"])
    refused.push(await w.js(`window.__TAURI_INTERNALS__.invoke("open_address",{address:${q(address)}}).then(()=>"opened",e=>String(e))`));
  check("the window itself refuses what is no address of a page, without repeating it", [[...new Set(refused)], links()], [["Това не е адрес на страница."], [PAGE]]);

  console.log("A path in a terminal");
  await typed("echo src/App.svelte:42:7");
  await shows("<src/App.svelte:42:7>");
  await ctrlPress("<src/App.svelte", 6);
  await w.until(`${docInFront}==="src/App.svelte" && document.querySelector(".cm-activeLine")?.innerText.startsWith("ред 42")`);
  check("the file is opened in the editor, at its line", await w.js(activeLine), ["42", "ред 42 на страницата"]);
  check("without a question, and the line is in sight", [await has(link), await w.js(`(()=>{const a=document.querySelector(".cm-activeLine").getBoundingClientRect(),b=document.querySelector(".cm-scroller").getBoundingClientRect();return a.top>=b.top&&a.bottom<=b.bottom})()`)], [false, true]);
  await w.picture("6-path");
  await typed('echo "Моята статия.md"');
  await shows('<"Моята статия.md">');
  await ctrlPress('<"Моята статия.md', 5);
  await w.until(`${docInFront}==="Моята статия.md"`);
  await typed("echo src/App.svelte");
  await shows("<src/App.svelte>");
  await ctrlPress("<src/App.svelte>", 6);
  await w.until(`${docInFront}==="src/App.svelte" && document.querySelector(".cm-activeLineGutter")`);
  check("without a line the file is brought to the front where it was", (await w.js(activeLine))[0], "42");
  await typed("echo ..\\Проект 2\\друг.md");
  await shows("друг.md>");
  await ctrlPress("друг.md>", 2);
  await sleep(300);
  check("a path out of the project opens nothing", await w.js(docInFront), "src/App.svelte");
  // The program writes down what it got after it has read it: what the presses gave, if they gave
  // something, stands before this line.
  await typed("echo край на връзките");
  await shows("<край на връзките>");
  const pastes = () => received("claude-work").split("\x1b[200~").length - 1;
  for (let i = 0; i < 100 && !(received("claude-work").includes("край на връзките") && pastes()); i++) await sleep(100);
  check("no press on a link gave the program anything: its only paste is the picture", [pastes(), received("claude-work").includes("край на връзките")], [1, true]);

  console.log("A plain terminal");
  await plain();
  await typed("'src/' + 'App.svelte:12'");
  await shows("src/App.svelte:12");
  await ctrlPress("src/App.svelte:12", 6);
  await w.until(`document.querySelector(".cm-activeLine")?.innerText.startsWith("ред 12")`);
  await typed("'https://' + 'example.com/plain'");
  await shows("https://example.com/plain");
  await ctrlPress("https://example.com/plain", 12);
  check("it opens a path and asks for an address too", [(await w.js(activeLine))[0], await words(`${link} [data-is=address]`)], ["12", "https://example.com/plain"]);
  await w.click(`${link} [data-do=no]`);

  console.log("A file of the tree for a session");
  const still = await w.make("claude-personal");
  await go(2);
  const other = await claude("claude-personal");
  check("the tree of the other project offers its own session alone", [await card("друг.md"), (await offered()).map(([id]) => id)], [true, [`${other}`]]);
  await w.key("Escape", "Escape", 27);
  await go(1);
  await w.choose(first);
  check("the card opens", await card("Моята статия.md"));
  check("only the two that run here, the one in front first: no plain terminal, none that is not started, none of the other project", (await offered()).map(([id]) => id), [`${first}`, `${talk}`]);
  console.log(`     they are: ${(await offered()).map(([, says]) => says).join("; ")} (not started: ${still}, other project: ${other})`);
  check("it says what a terminal gets", (await words("dialog [data-is=what-happens]")).includes("се написва в терминала. Enter не се натиска."));
  await w.picture("7-give");
  await w.picture("7-give-dark", true);
  const had = received("claude-work").length;
  await giveTo(first);
  await shows("Не е изпратено.");
  await sleep(700);
  check("a file is written in the terminal, and Enter is not pressed", received("claude-work").slice(had), '\x1b[200~@"Моята статия.md" \x1b[201~');
  await w.until(typing);
  check("the window is at that session, with the keyboard in it", await w.js(`document.querySelector("article")?.ariaLabel===${inFront}`));
  check("the tree says that it is given and not sent", (await words(".given")).endsWith("Съобщението не е изпратено."));
  await w.picture("8-given-terminal");
  const asked = sent("turn/start").length;
  await card("изгрев.png");
  await giveTo(talk);
  await appears(".panel .pictures img");
  await w.until(`document.querySelector('[data-at="session-${talk}"] [role=tab][aria-selected=true]')`);
  await w.until(`document.activeElement?.closest(".panel .write")`);
  check("a picture stands above the line of the conversation, and the window went there", [await w.js(`document.querySelectorAll(".panel .pictures img").length`), await w.js(`document.querySelector(".panel .write textarea").value`)], [1, ""]);
  await w.picture("9-given-conversation");
  check("a folder cannot be given", await card("src"), false);
  await card("Моята статия.md");
  check("the next one is offered to the same session", await w.js(`document.querySelector("dialog [name=recipient]:checked")?.value`), `${talk}`);
  await giveTo(talk);
  await w.until(`document.querySelector(".panel .write textarea").value.includes("Моята статия.md")`);
  await sleep(500);
  check("nothing was sent to Codex", sent("turn/start").length, asked);
  await card("изгрев.png");
  const gave = received("claude-work").length;
  await giveTo(first);
  await w.until(`document.querySelector('[data-at="session-${first}"] [role=tab][aria-selected=true]')`);
  await sleep(700);
  check("a picture for a terminal is its whole path, without Enter", received("claude-work").slice(gave), `\x1b[200~"${join(one, "изгрев.png")}"\x1b[201~`);
  check("the other session of the same program in the other project got nothing", received("claude-personal"), "");

  console.log("The next morning");
  const ran = family(w.pid).filter((p) => /^(claude|codex|desk-codex-stand-in|powershell)\.exe$/i.test(p.name));
  // The cross of the window sends the same to it as Alt+F4 does.
  w.cross();
  await appears(closing);
  check("the question at closing comes over a terminal", await has(`${closing} [data-do=close-all]`));
  void w.click(`${closing} [data-do=close-all]`).catch(() => {});
  await w.gone();
  check("everything has ended", await left(ran), []);
  w = await start();
  await listens();
  await w.until(`document.querySelector("article")`);
  await w.choose(first);
  await appears("article .earlier .earlier");
  await shows("Не е изпратено.");
  check("a session that only rests can get no file", (await card("Моята статия.md")) && (await offered()).length, false);
  await w.choose(talk);
  await appears("[data-is=from]");
  const stood = () => w.js(`[document.querySelector('[data-at="session-${talk}"]').dataset.stands,document.querySelector('[data-at="session-${talk}"] [data-mark]').innerText.trim()]`);
  const resting = await stood();
  await w.click("article .line [data-do=past]");
  await appears("[data-is=past]");
  await rows();
  check("above a conversation from before the closing the list opens too, and says that Codex runs for it alone", [(await words("[data-is=past-only]"))?.startsWith("Codex е пуснат само за списъка"), await stood()], [true, resting]);
  await w.picture("10-past-rests");
  await w.click(`[data-past="${OLD}"]`);
  await goes("[data-is=past]");
  await w.until(`document.querySelector(".panel .list")?.innerText.includes("Отговор на: Направи")`);
  await sleep(1500);
  check("one is opened, and nothing runs", [family(w.pid).filter((p) => p.name === "desk-codex-stand-in.exe").length, await has("[data-do=go-on]"), await stood()], [0, true, resting]);
  console.log(`     its tab says: ${resting.join("; ")}`);
  await press("[data-do=go-on]");
  await ready();
  check("„Продължи“ goes on in it", sent("thread/resume").at(-1).threadId, OLD);
  await w.until(`/^пуснат/.test(${standing(talk)})`);
});
