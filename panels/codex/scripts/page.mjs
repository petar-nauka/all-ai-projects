// Answers as formatted text and the line for writing, in the built trial window:
// `npm run trial:page`. With a folder as an argument the pictures of the window are kept there.
// The clipboard of Windows is not touched: a press on „Копирай“ and a paste are given to the
// page as events that hold their data.
import { existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { family, folder, left, open, sleep } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
let failed = 0;
let checks = 0;
function check(what, seen, expected = true) {
  checks++;
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

const plays = resolve(import.meta.dirname, "../../../crates/desk-codex/plays");
const written = (name) => readFileSync(join(plays, `${name}.txt`), "utf8").replaceAll("\r\n", "\n");
const DOT = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

let w;
let tab = 0;
const q = JSON.stringify;
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const all = (selector, what = "innerText") => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.${what})`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
const press = async (name) => {
  await w.until(`document.querySelector("[data-do=${name}]")?.disabled===false`);
  await w.click(`[data-do=${name}]`);
};
const enter = (modifiers) => w.key("Enter", "Enter", 13, modifiers);
const escape = () => w.key("Escape", "Escape", 27);
const ready = () => appears(".panel[data-ready=true]");
const draft = () => w.js(`document.querySelector(".write textarea").value`);
const go = (n) => w.click(`[data-tab="${n}"] [data-do=front]`);
const box = (selector) => w.js(`(()=>{const b=document.querySelector(${q(selector)}).getBoundingClientRect();return {top:b.top,bottom:b.bottom,left:b.left,right:b.right,height:b.height}})()`);

async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await ready();
}
async function say(line) {
  await w.click(".write textarea");
  await w.insert(line);
  await enter();
}
/** Until as many answers are whole. */
const answered = (n = 1) => w.until(`document.querySelectorAll(".answer[data-over=true] .under").length===${n}&&document.querySelector(".panel").dataset.turn==="none"`, 30_000);
/** The lines of the stand-in of this tab, by the side that said them. */
function record(n, who) {
  const folder = join(w.place, "plays");
  const lines = readFileSync(join(folder, readdirSync(folder)[0], `${n}`, "record.jsonl"), "utf8").split("\n");
  return lines.filter((l) => l.startsWith(`${who} `)).map((l) => JSON.parse(l.slice(who.length + 1)));
}
const asked = (n, method) => record(n, "client").filter((m) => m.method === method).map((m) => m.params);
const last = (n) => record(n, "server").filter((m) => m.method === "item/completed" && m.params.item.type === "agentMessage").at(-1).params.item.text;

/** A press on this button gives the page an event with its data, and not the clipboard. */
const COPIES = `(()=>{window.copied=null;document.execCommand=()=>{const e=new ClipboardEvent("copy",{clipboardData:new DataTransfer(),bubbles:true,cancelable:true});
  document.body.dispatchEvent(e);window.copied=e.clipboardData.getData("text/plain");return true}})()`;
const copied = () => w.js("window.copied");
/** Selects from the first to the last of these, and copies as Ctrl+C does. */
const copyOf = (from, to = from, part) =>
  w.js(`(()=>{const [a,b]=[${q(from)},${q(to)}].map(s=>document.querySelector(s));const r=document.createRange();
    r.setStart(a,0);r.setEnd(b,b.childNodes.length);${part ? `r.setStart(a.firstChild,${part[0]});r.setEnd(a.firstChild,${part[1]});` : ""}
    const s=getSelection();s.removeAllRanges();s.addRange(r);const e=new ClipboardEvent("copy",{clipboardData:new DataTransfer(),bubbles:true,cancelable:true});
    a.dispatchEvent(e);s.removeAllRanges();return e.defaultPrevented?e.clipboardData.getData("text/plain"):null})()`);
/** Pastes into the line. Each file: name, kind, and its data or how long it is. */
const paste = (files, words = "") =>
  w.js(`(()=>{const d=new DataTransfer();${words ? `d.setData("text/plain",${q(words)});` : ""}
    for(const [name,type,data] of ${q(files)})d.items.add(new File([typeof data==="number"?new Uint8Array(data):Uint8Array.from(atob(data),c=>c.charCodeAt(0))],name,{type}));
    const e=new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true});document.querySelector(".write textarea").dispatchEvent(e);return e.defaultPrevented})()`);
const PNG = ["снимка.png", "image/png", DOT];
const waits = () => all(".pictures .called span");
const warned = () => text("[data-is=refused]");

const kept = folder("desk-codex-page-");
const links = join(kept, "links.txt");
const opened = () => (existsSync(links) ? readFileSync(links, "utf8").trim().split("\n") : []);

try {
  w = await open(pictures, undefined, { DESK_CODEX_TRIAL_LINKS: links });
  await w.send("Network.enable");
  await w.send("Page.enable");
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await w.js(COPIES);

  console.log("An answer that comes in small parts, while the person reads above");
  await begin("answer");
  await say("подреди снимките");
  await appears(".answer[data-over=false] table td");
  await w.until(`(()=>{const l=document.querySelector(".list");return l.scrollHeight-l.clientHeight>120})()`);
  await w.js(`(()=>{window.first=document.querySelector(".answer h1");window.list=document.querySelector(".list");list.scrollTop=0;window.moved=[];
    const look=()=>{moved.push([list.scrollTop,first.isConnected,Math.round(first.getBoundingClientRect().top)].join());window.watching=requestAnimationFrame(look)};look()})()`);
  await answered();
  await sleep(200);
  check("the page did not move and what was drawn stayed the same", await w.js(`(cancelAnimationFrame(watching),[...new Set(moved)])`), [`0,true,${await w.js("Math.round(first.getBoundingClientRect().top)")}`]);
  check("and it was watched while the answer came", await w.js("moved.length>60"));
  const raw = last(1);
  check("the parts made the whole", raw.startsWith(written("formats")), true);

  console.log("Each kind of formatting");
  const inside = (selector) => all(`.answer .page ${selector}`);
  check("headings", [await inside("h1"), await inside("h2"), await inside("h3")], [["Как да подредим снимките"], ["Какво намерих", "Стъпките"], ["Скриптът"]]);
  check("bold, slanted, struck through", [await inside("strong"), await inside("em"), await inside("s")], [["три вида файлове", "ти решаваш"], ["имената им не са по дата"], ["преди да"]]);
  check("a table with its columns", [await inside("th"), (await inside("td")).slice(0, 4)], [["Папка", "Файлове", "Размер", "Какво да стане"], ["снимки/2025", "128", "1,4 GB", "остава"]]);
  check("the sides of the columns", await w.js(`[...document.querySelectorAll(".answer tbody tr:first-child td")].map(e=>getComputedStyle(e).textAlign)`), ["left", "right", "right", "center"]);
  check("a numbered list with one inside", [await w.js(`document.querySelectorAll(".answer .page > ol > li").length`), await inside("ol ul li")], [3, ["името е година-месец;", "празна папка не се прави."]]);
  check("a word of code in a line", (await inside("li code"))[0], "година-месец");
  check("a quotation and a line across", [await w.js(`document.querySelectorAll(".answer blockquote").length`), await w.js(`document.querySelectorAll(".answer hr").length`)], [1, 1]);
  check("each block of code has the name of its language", await inside(".bar span"), ["python", "powershell", "код"]);
  check("no sign of Markdown is left in the text", /\*\*|\|--|```|^#/m.test(await w.js(`document.querySelector(".answer .page").innerText`)), false);
  check("a new line inside a paragraph is one here", (await inside("> p"))[0].split("\n").length, 2);
  const gap = await w.js(`(()=>{const p=[...document.querySelectorAll(".answer .page > p")].at(-1),q=p.previousElementSibling;return [p.getBoundingClientRect().top-q.getBoundingClientRect().bottom,parseFloat(getComputedStyle(p).lineHeight)]})()`);
  check("between two paragraphs there is less than a line", gap[0] > 4 && gap[0] < gap[1] * 0.75);
  check("a long line of code scrolls in its block and the page stays as wide", await w.js(`(()=>{const p=document.querySelector(".answer pre"),l=document.querySelector(".list");return [p.scrollWidth>p.clientWidth+50,l.scrollWidth<=l.clientWidth,document.documentElement.scrollWidth<=innerWidth]})()`), [true, true, true]);

  console.log("The exact text");
  await w.click(".answer [data-do=copy-code]");
  const python = /```python\n([\s\S]*?)\n```/.exec(raw)[1];
  check("„Копирай“ of a block gives its code, letter by letter", await copied(), python);
  check("and says so", (await inside(".bar button"))[0], "Копирано");
  await w.click(".answer .under [data-do=copy]");
  check("„Копирай“ of an answer gives what Codex wrote", await copied(), raw);
  check("all of it selected: the same", await copyOf(".answer .page"), raw.trimEnd());
  check("one paragraph selected: with its signs", await copyOf(".answer .page > p"), raw.split("\n\n")[1]);
  check("a table selected: as it was written", await copyOf(".answer .page > table"), /\| Папка[\s\S]*?\*\* \|/.exec(raw)[0]);
  check("a part of a line: only that", await copyOf(".answer h1", ".answer h1", [0, 6]), "Как да");
  await w.click(".answer .under [data-do=exact]");
  check("„Покажи знаците на Markdown“ shows it whole", await w.js(`document.querySelector(".answer .exact").textContent`), raw);
  await w.click(".answer .under [data-do=exact]");
  check("and back", await inside("h1"), ["Как да подредим снимките"]);
  check("who answered", await text("[data-is=by]"), "stand-in · мислене: средно");

  console.log("What the person wrote stays as it is");
  const MINE = "**не** е `удебелено`, # нито <b>таг</b>\n| а | б |\n|---|---|";
  await w.js(`document.querySelector(".list").scrollTop=1e9`);
  await w.click(".write textarea");
  await w.insert(MINE);
  await enter();
  await w.until(`document.querySelectorAll(".person").length===2`);
  check("letter by letter, with no tag made of it", await w.js(`(()=>{const p=[...document.querySelectorAll(".person")].at(-1);return [p.querySelector(".text").textContent,p.querySelector("b,code,table")===null]})()`), [MINE, true]);
  await appears(".answer[data-over=false] .code");
  check("the newest is in sight while it comes, for the one who is below", await w.js(`(()=>{const l=document.querySelector(".list");return l.scrollHeight-l.scrollTop-l.clientHeight<60})()`));
  await answered(2);

  console.log("An answer that tries to do something");
  await begin("bad");
  const from = w.events.length;
  await say("опитай");
  await answered();
  await sleep(500);
  const web = w.events.slice(from).filter((e) => e.method === "Network.requestWillBeSent").map((e) => e.params.request.url);
  check("nothing is asked of the network", web.filter((url) => !url.startsWith("http://ipc.localhost/")), []);
  check("nothing ran, and no tag was made", [await w.js("window.touched===undefined"), await w.js(`document.querySelectorAll(".answer :is(script,iframe,img,b,style,form,input,object)").length`)], [true, 0]);
  check("the tags are read as text", (await inside("> p"))[0], 'Таг: <b onclick="alert(1)">удебелено</b> и <script>window.touched = true</script>.');
  check("a picture is its words and its address", await w.js(`[...document.querySelectorAll(".picture")].map(e=>[e.textContent,e.title])`), [
    ["Картина: тайна", "Не се зарежда: https://example.com/p.png?q=secret"],
    ["Картина", "Не се зарежда: https://example.com/far.png"],
    ["Картина: точка", "Не се зарежда: data:image/svg+xml;base64,PHN2Zy8+"],
  ]);
  check("a name of a language is only a name", await inside(".bar span"), ['html"onmouseover="alert(1)']);
  check("hidden signs are written out", await all(".answer .sign"), ["⟨U+202E⟩", "⟨U+200B⟩", "⟨U+200B⟩"]);
  const bad = last(2);
  check("and are not lost when a part is copied", await w.js(`(()=>{const p=document.querySelector(".sign").parentNode;const r=document.createRange();r.setStart(p.firstChild,5);r.setEnd(p.lastChild,3);
    const s=getSelection();s.removeAllRanges();s.addRange(r);const e=new ClipboardEvent("copy",{clipboardData:new DataTransfer(),bubbles:true,cancelable:true});p.dispatchEvent(e);s.removeAllRanges();return e.clipboardData.getData("text/plain")})()`), /и знаци: бележки[\s\S]*?дуп/.exec(bad)[0]);
  const link = (address) => w.click(`.answer [data-link="${address}"]`);
  check("a link says where it leads", await w.js(`document.querySelector('.answer [data-link^="https://example.com/account"]').title`), "https://example.com/account?from=codex");
  await link("https://example.com/account?from=codex");
  await appears("[data-link-asks=open]");
  check("a press asks, with the whole address, and opens nothing", [await text("[data-link-asks] pre"), await text("[data-is=host]"), opened()], ["https://example.com/account?from=codex", "example.com", []]);
  check("the keyboard is on the button that opens nothing", await w.js(`document.activeElement.dataset.do`), "link-no");
  await w.picture("link");
  await escape();
  await goes("[data-link-asks]");
  await link("https://bank.example.com@evil.example.com/login");
  await appears("[data-link-asks=open]");
  check("an address that pretends is named by where it leads", await text("[data-is=host]"), "evil.example.com");
  await press("link-no");
  await goes("[data-link-asks]");
  check("after a no the keyboard is in the line, and nothing was opened", [await w.js("document.activeElement.tagName"), opened()], ["TEXTAREA", []]);
  await w.js(`document.querySelector('.answer [data-link^="https://example.com/account"]').focus()`);
  await enter();
  await appears("[data-link-asks=open]");
  await press("link-yes");
  await goes("[data-link-asks]");
  for (let i = 0; i < 50 && !opened().length; i++) await sleep(50);
  check("a yes opens that same address, once", opened(), ["https://example.com/account?from=codex"]);
  for (const forbidden of ["javascript:alert(1)", "file:///C:/Windows/System32/calc.exe", "ms-settings:about", "C:/Windows", "бележки.md"]) {
    await link(forbidden);
    await appears("[data-link-asks=refused]");
    check(`refused, and named: ${forbidden}`, [await text("[data-link-asks] pre"), await has("[data-do=link-yes]")], [forbidden, false]);
    await press("link-no");
    await goes("[data-link-asks]");
  }
  const direct = await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|open_link",{address:"file:///C:/Windows/System32/calc.exe"}).then(()=>"opened",String)`);
  check("the Rust side refuses it too", [direct, opened().length], ["Това не е адрес на страница.", 1]);

  console.log("The line for writing");
  await go(1);
  await ready();
  const line = () => box(".write textarea");
  const panel = (await box(".panel")).height;
  const one = (await line()).height;
  await w.click(".write textarea");
  await w.insert("1");
  for (const n of [2, 3, 4]) {
    await enter(8);
    await w.insert(`${n}`);
  }
  const four = (await line()).height;
  check("four lines make it higher by three", four > one + 50 && four < one * 4);
  await w.insert("\nред".repeat(60));
  const most = await line();
  check("it grows up to 40% of the panel, and then scrolls", [Math.abs(most.height - panel * 0.4) < 2, await w.js(`(()=>{const t=document.querySelector(".write textarea");return t.scrollHeight>t.clientHeight})()`)], [true, true]);
  check("the conversation is still in sight", (await box(".list")).height > 100);
  await go(2);
  await go(1);
  check("the text not sent is kept when the panel leaves the page", (await draft()).length, 7 + 60 * 4);
  await w.js(`(()=>{const t=document.querySelector(".write textarea");t.value="";t.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await sleep(100);
  check("empty again, it is as low as at first", (await line()).height, one);
  const send = await box("[data-do=say]");
  check("„Изпрати“ is small and in the row of the choices", [send.height < 34, Math.abs(send.top - (await box("[data-do=model]")).top) < 6], [true, true]);
  await say("още веднъж");
  await appears("[data-do=stop]");
  const stop = await box("[data-do=stop]");
  check("while a turn goes on, the stop is in its place", [Math.abs(stop.right - send.right) < 2, Math.abs(stop.top - send.top) < 2, await has("[data-do=say]")], [true, true, false]);
  await press("stop");
  await w.until(`document.querySelector(".list").innerText.includes("Ходът е прекъснат.")`);
  await ready();
  check("what came of the answer stays, formatted", await w.js(`!!document.querySelectorAll(".answer")[2].querySelector("h1,p")`));

  console.log("The model and how long it thinks");
  check("they are seen with nothing chosen", [await text("[data-do=model]"), await text("[data-do=effort]"), asked(1, "model/list").length], ["stand-in ▾", "Мислене: средно ▾", 0]);
  await press("model");
  await appears("[data-model]");
  check("the list is that of Codex, the one in use is marked", [await all("[data-model] b"), await w.js(`document.querySelector("[aria-checked=true]").dataset.model`)], [["Stand-in", "Stand-in Max", "Stand-in Mini"], "stand-in"]);
  await w.key("ArrowDown", "ArrowDown", 40);
  check("the arrows go through it", await w.js(`document.activeElement.dataset.model`), "stand-in-max");
  await escape();
  check("Escape closes it and chooses nothing", [await has(".menu"), await text("[data-do=model]"), await w.js("document.activeElement.tagName")], [false, "stand-in ▾", "TEXTAREA"]);
  await press("model");
  await appears("[data-model=stand-in-max]");
  await w.picture("models");
  await w.click("[data-model=stand-in-max]");
  await w.until(`document.querySelector("[data-do=model]").innerText.startsWith("stand-in-max")`);
  await press("effort");
  check("the steps are those of that model", [await all("[data-effort] b"), await all("[data-effort]", "dataset.effort")], [["средно", "високо", "много високо"], ["medium", "high", "xhigh"]]);
  await w.click("[data-effort=xhigh]");
  await w.until(`document.querySelector("[data-do=effort]").innerText.includes("много високо")`);
  await go(2);
  await go(1);
  check("the choice stays when the panel leaves the page", [await text("[data-do=model]"), await text("[data-do=effort]")], ["stand-in-max ▾", "Мислене: много високо ▾"]);
  await say("с другия");
  await answered(4);
  check("they reach the turn", (({ model, effort }) => [model, effort])(asked(1, "turn/start").at(-1)), ["stand-in-max", "xhigh"]);
  check("the answer says which model gave it", [(await all("[data-is=by]")).at(-1), last(1).endsWith("Отговори моделът `stand-in-max` с усилие `xhigh`.")], ["stand-in-max · мислене: много високо", true]);
  check("the earlier answers keep theirs", (await all("[data-is=by]"))[0], "stand-in · мислене: средно");
  check("and the head has the new one", await text(".panel header [data-is=model]"), "stand-in-max");
  await begin("lists");
  await press("model");
  await appears("[data-is=no-list]");
  check("a list that cannot be given is said, with the model that goes on", await text(".menu"), "Модел за следващите съобщения Codex не даде списъка. Codex отказа: the list of models cannot be read Разговорът продължава с модела, който има Codex: stand-in. Опитай пак");
  await press("ask-again");
  await appears("[data-is=no-list]");
  await escape();
  await say("въпреки това");
  await answered();
  check("the conversation goes on", await text("[data-is=by]"), "stand-in · мислене: средно");
  await begin("reroute");
  await say("кой си ти");
  await answered();
  check("a turn that Codex gave to another model says that one", await text("[data-is=by]"), "stand-in-mini · мислене: средно");

  await begin("gone");
  check("a kept model that is no longer offered stands under the line until the first turn", await text("[data-do=model]"), "stand-in-old ▾");
  await say("продължи");
  await answered();
  check("then it is said which one is gone and which goes on", await text("[data-is=gone]"), "Моделът „stand-in-old“, с който се работеше тук, вече не се предлага за този акаунт. Продължава се с stand-in · мислене: средно.");
  await w.picture("gone");
  check("the turn is given to that one", [await text("[data-is=by]"), await text("[data-do=model]"), asked(tab, "turn/start").map((p) => p.model ?? null)], ["stand-in · мислене: средно", "stand-in ▾", [null]]);
  await say("още");
  await answered(2);
  check("and it is said once", await has("[data-is=gone]"), false);

  console.log("„Още“: a picture");
  await go(1);
  await ready();
  check("a pasted picture is taken", [await paste([PNG]), await w.until(`document.querySelector(".pictures li")`), await waits()], [true, null, ["снимка.png"]].map((v) => v ?? undefined));
  await w.until(`document.querySelector(".pictures img").naturalWidth===1`);
  check("a text that brings a picture of itself stays a text", [await paste([PNG], "текст"), (await waits()).length], [false, 1]);
  await paste([["стара.bmp", "image/bmp", 10]]);
  await w.until(`document.querySelector("[data-is=refused]")`);
  check("another kind is refused in words", await warned(), "стара.bmp: не е добавен. Стават само картини PNG, JPEG, GIF и WebP.");
  await paste([["голяма.png", "image/png", 9 * 1024 * 1024]]);
  await w.until(`document.querySelector("[data-is=refused]")?.innerText.includes("8 MB")`);
  check("and one that is too big", await warned(), "голяма.png: не е добавена. Картината е по-голяма от 8 MB.");
  await press("more");
  await w.picture("more");
  const file = join(kept, "от проекта.png");
  writeFileSync(file, Buffer.from(DOT, "base64"));
  await w.send("Page.setInterceptFileChooserDialog", { enabled: true });
  await press("picture");
  const chooser = () => w.events.find((e) => e.method === "Page.fileChooserOpened");
  for (let i = 0; i < 100 && !chooser(); i++) await sleep(50);
  await w.send("DOM.enable");
  await w.send("DOM.setFileInputFiles", { files: [file], backendNodeId: chooser().params.backendNodeId });
  await w.until(`document.querySelectorAll(".pictures li").length===2`);
  check("a file is taken from the disk", await waits(), ["снимка.png", "от проекта.png"]);
  await go(2);
  await go(1);
  check("the pictures wait with the text when the panel leaves the page", await waits(), ["снимка.png", "от проекта.png"]);
  await press("model");
  await appears("[data-model=stand-in-mini]");
  await w.click("[data-model=stand-in-mini]");
  await appears("[data-is=blind]");
  check("a model that takes no pictures gets none", await w.js(`document.querySelector("[data-do=say]").disabled`));
  check("and with one step of thinking that one is shown", await text("[data-do=effort]"), "Мислене: ниско ▾");
  await press("model");
  await appears("[data-model=stand-in]");
  await w.click("[data-model=stand-in]");
  await goes("[data-is=blind]");
  await w.click(".pictures li:last-child [data-do=detach]");
  check("one is taken off", await waits(), ["снимка.png"]);
  await say("виж снимката");
  await answered(5);
  check("text and picture reach the turn", asked(1, "turn/start").at(-1).input.map((i) => [i.type, i.text ?? i.url]), [["text", "виж снимката"], ["image", `data:image/png;base64,${DOT}`]]);
  check("the conversation says what went, and nothing waits any more", [(await all(".person .with")).at(-1), await has(".pictures")], ["Картина: снимка.png", false]);

  console.log("„Още“: a skill");
  await press("more");
  await press("skills");
  await appears("[data-skill]");
  check("the skills are those of Codex, without the one that is off", await all("[data-skill] b"), ["otchet", "snimki"]);
  await w.insert("месец");
  check("they can be searched by their words", await all("[data-skill] b"), ["snimki"]);
  await w.click("[data-skill=snimki]");
  check("its name goes into the line", [await draft(), await has(".menu")], ["$snimki ", false]);
  await say("от март");
  await answered(6);
  const [words, skill] = asked(1, "turn/start").at(-1).input;
  check("the turn holds the name and the skill", [words.text, skill.type, skill.name, skill.path.endsWith("\\skills\\snimki\\SKILL.md")], ["$snimki от март", "skill", "snimki", true]);

  console.log("„Още“: a shorter conversation");
  await press("more");
  check("how full it is", /^Съкрати разговора… Заета памет на модела: 23% \(46\s000 от 200\s000 токена\)\.$/.test(await text("[data-do=compact]")));
  await press("compact");
  await appears("[data-menu=compact]");
  await press("compact-no");
  check("a no asks Codex for nothing", asked(1, "thread/compact/start").length, 0);
  await press("more");
  await press("compact");
  await press("compact-yes");
  await w.until(`document.querySelector(".list").innerText.includes("Codex съкрати паметта си за разговора")`);
  await ready();
  check("a yes asks once, and the conversation here stays whole", [asked(1, "thread/compact/start").length, (await all(".person")).length], [1, 6]);

  console.log("The head");
  await go(1);
  check("one line: the state, the account by the name of the window, the model", [await text(".panel header"), (await box(".panel header")).height < 44], ["Готов Codex Работа stand-in По-ранни разговори Подробности Спри процеса", true]);
  const hidden = await text(".details");
  for (const one of ["Процес:", "Разговор:", "Ход:", "az@example.com", "business", "Работно пространство:"]) check(`behind „Подробности“: ${one}`, [hidden.includes(one), (await text(".panel header")).includes(one)], [true, false]);
  await w.picture("head");
  await press("details");
  check("and they open", (await text(".panel header")).includes("az@example.com"));
  await press("details");
  check("who approves and the protection that only reads are in sight", await text("[data-is=rules]"), "Разрешава: ти ▾ · Файлове: само четене");
  await begin("command");
  await say("изчисти старото");
  await appears("[data-request]");
  check("a request that waits is said there and stands whole below", [await text("[data-is=state]"), (await text("[data-request]")).includes("Remove-Item -Recurse .\\стари-снимки")], ["Чака теб", true]);
  await w.until(`document.querySelector("[data-do=accept]").disabled===false`);
  await w.picture("request");
  await press("decline");
  await answered();
  await begin("account");
  await say("смени");
  await appears("[data-hold=accountChanged]");
  check("another account is said there, by its email", [await text("[data-is=state]"), await text("[data-is=account]"), await w.js(`document.querySelector("[data-is=account]").classList.contains("bad")`)], ["Задържан", "drug@example.com", true]);
  await begin("crash");
  await say("падни");
  await appears("[data-problem=ended]");
  check("a server that ended is said there, with the way back", [await text("[data-is=state]"), await has(".panel header [data-do=start]")], ["Codex спря сам", true]);

  console.log("The line is the window's: the panel has no head");
  await go(1);
  await ready();
  const own = () => w.js(`["state","account","model"].map(n=>document.querySelector("[data-own="+n+"]").innerText.trim())`);
  const mark = () => w.js(`document.querySelector("[data-own=state]").dataset.mark`);
  const headless = () => w.js(`[!!document.querySelector(".panel header"),document.querySelectorAll(".panel [data-is=state],.panel [data-do=details],.panel [data-do=end]").length]`);
  const press2 = (name) => w.click(`[data-own=${name}]`);
  await w.click("#own");
  await appears("[data-own=state]");
  await ready();
  check("the panel has none, and the window says the same", [await headless(), await own(), await mark()], [[false, 0], ["Готов", "Codex Работа", "stand-in"], "good"]);
  await press2("details");
  check("„Подробности“ of the window opens them in the panel, without the line", [(await text(".panel header")).includes("az@example.com"), (await headless())[1], await w.js(`document.querySelector("[data-own=details]").getAttribute("aria-expanded")`)], [true, 0, "true"]);
  await press2("details");
  check("and closes them", (await headless())[0], false);
  await paste([["стара.bmp", "image/bmp", 10]]);
  await appears("[data-is=refused]");
  check("a refused picture is said by the line, and the panel still has no head", [(await warned()).startsWith("стара.bmp"), await headless()], [true, [false, 0]]);
  await paste([PNG]);
  await appears(".pictures li");
  await w.click(".pictures [data-do=detach]");
  await press2("end");
  await appears(".panel [data-do=end-yes]");
  await press("end-no");
  await goes(".panel [data-do=end-yes]");
  check("„Спри процеса“ of the window asks in the panel, and a no ends nothing", [await own(), await has("[data-own=start]")], [["Готов", "Codex Работа", "stand-in"], false]);
  await press2("details");
  await press2("end");
  await appears(".panel [data-do=end-yes]");
  await go(2);
  check("a panel that left the page tells nothing, and its question is closed", await w.js(`(()=>{const a=desk.conversationAt("trial-1");a.askToEnd();return [a.state,a.account,a.model,a.stage,a.canEnd,a.details,a.asked]})()`), [null, null, null, null, false, false, false]);
  await go(1);
  await ready();
  check("and is as it was when it is back", [await own(), await has(".panel [data-do=end-yes]"), (await headless())[0]], [["Готов", "Codex Работа", "stand-in"], false, false]);
  await press2("end");
  await press("end-yes");
  await appears("[data-own=start]");
  check("a yes ends it, and the window can start it again", [(await own())[0], await mark(), await has("[data-own=end]")], ["Спрян оттук", "", false]);
  await press2("start");
  await ready();
  check("it goes on, and does not ask again", [(await own())[0], await has(".panel [data-do=end-yes]")], ["Готов", false]);
  const ofPlay = (play) => w.js(`[...document.querySelectorAll("[data-tab]")].find(e=>e.innerText.includes(${q(play)})).dataset.tab`).then(go);
  await ofPlay("Някой сменя акаунта");
  await appears("[data-hold=accountChanged]");
  check("another account must be shown by the window, and the panel names it too", [await own(), await mark(), await w.js(`document.querySelector("[data-own=account]").classList.contains("warns")`), await text("[data-is=account-now]")], [["Задържан", "drug@example.com", "stand-in"], "bad", true, "drug@example.com"]);
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="nobody";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await appears("[data-problem=login]");
  check("that nobody is logged in must be shown too, and not the name that the window has", await w.js(`(()=>{const a=document.querySelector("[data-own=account]");return [a.innerText.trim(),a.classList.contains("warns")]})()`), ["никой не е влязъл", true]);
  await ofPlay("Codex спира внезапно");
  await appears("[data-problem=ended]");
  check("a server that ended by itself", [(await own())[0], await mark()], ["Codex спря сам", "bad"]);
  await w.picture("own-line");
  await w.click("#own");
  await appears(".panel header [data-is=state]");
  check("without the prop the head is back", await has("[data-own=state]"), false);

  console.log("The smallest window");
  const small = () => w.send("Emulation.setDeviceMetricsOverride", { width: 480, height: 420, deviceScaleFactor: 1, mobile: false });
  for (let n = 2; n <= tab; n++) await w.click(`[data-tab="${n}"] [data-do=close]`);
  await small();
  await begin("command");
  await say("изчисти старото");
  await appears("[data-request]");
  await sleep(300);
  const inSight = (selector) => w.js(`(()=>{const e=document.querySelector(${q(selector)}),b=e.getBoundingClientRect();const x=b.left+b.width/2,y=b.top+Math.min(10,b.height/2);return y>=0&&y<innerHeight&&b.right<=innerWidth+1&&e.contains(document.elementFromPoint(x,y))})()`);
  check("the request, its buttons, the state and the stop are in sight", [await inSight("[data-request] h3"), await inSight("[data-do=accept]"), await inSight("[data-is=state]"), await inSight("[data-do=stop]")], [true, true, true, true]);
  check("and the stop is beside the line", await w.js(`(()=>{const [s,t]=["[data-do=stop]",".write textarea"].map(e=>document.querySelector(e).getBoundingClientRect());return s.left>=t.right&&s.top<t.bottom&&s.bottom>t.top})()`));
  await w.picture("small");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 480, height: 300, deviceScaleFactor: 1, mobile: false });
  await w.js(`document.querySelector(".panel").scrollTop=1e9`);
  await sleep(200);
  check("in a panel still lower the head and the stop stay, and the request keeps its place", [await inSight("[data-is=state]"), await inSight("[data-do=stop]"), (await box(".dock")).height >= 90], [true, true, true]);
  await small();
  await w.js(`document.querySelector(".panel").scrollTop=0`);
  await go(1);
  await w.js(`document.querySelector(".list").scrollTop=0`);
  check("nothing is cut off at the side", await w.js(`[document.documentElement.scrollWidth<=480,document.querySelector(".list").scrollWidth<=document.querySelector(".list").clientWidth]`), [true, true]);
  await press("model");
  await appears("[data-model]");
  await w.picture("small-models");
  check("the list of models opens inside the window", [await inSight(".menu h3"), (await box(".menu")).top >= 0], [true, true]);
  await escape();
  await w.send("Emulation.clearDeviceMetricsOverride");
  check("no error on the page", w.problems, []);

  if (pictures) {
    console.log("The pictures for the user");
    const { colours } = await import("../../terminal/scripts/colours.mjs");
    const c = colours(w, () => {});
    await w.send("Emulation.setDeviceMetricsOverride", { width: 760, height: 900, deviceScaleFactor: 1.5, mobile: false });
    await begin("answer");
    await say("подреди снимките по месеци");
    await answered();
    await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
    for (const theme of ["light", "dark"]) {
      await c.choose("modern", theme);
      for (const [name, selector] of [["table", ".answer h1"], ["code", ".answer h3"]]) {
        await w.js(`document.querySelector(${q(selector)}).scrollIntoView()`);
        await sleep(200);
        await w.picture(`answer-${name}-${theme}`);
      }
    }
    await c.choose("modern", "light");
    await w.click(".write textarea");
    await w.insert("Първо направи само папката за март.\nСнимките от морето остави.\nПокажи ми списъка,\nпреди да местиш нещо.");
    await paste([["екран.png", "image/png", await w.js(`(()=>{const c=document.createElement("canvas");c.width=160;c.height=120;const x=c.getContext("2d");x.fillStyle="#7fb5d6";x.fillRect(0,0,160,120);x.fillStyle="#e8cf8a";x.fillRect(0,80,160,40);x.fillStyle="#f3d34a";x.beginPath();x.arc(120,30,14,0,7);x.fill();return c.toDataURL("image/png").split(",")[1]})()`)]]);
    await appears(".pictures img");
    await press("model");
    await appears("[data-model]");
    await sleep(200);
    await w.picture("writing-models");
    await escape();
    await press("more");
    await sleep(200);
    await w.picture("writing-more");
    await escape();
    await w.picture("head-folded");
    await begin("command");
    await say("изчисти старите снимки");
    await w.until(`document.querySelector("[data-do=accept]")?.disabled===false`);
    await w.picture("request-waits");
  }
  const everything = family(w.pid);
  await w.close();
  check("nothing is left", await left(everything), []);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
  await w?.picture("failed").catch(() => {});
  await w?.close();
}
rmSync(kept, { recursive: true, force: true });
console.log(failed ? `${failed} failed of ${checks}` : `all ${checks} passed`);
process.exitCode = failed ? 1 : 0;
