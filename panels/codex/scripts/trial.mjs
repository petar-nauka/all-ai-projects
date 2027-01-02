// Opens the built trial window and works in it: `npm run trial`. The window is real; Codex is
// played by the stand-in of the library. The debugging port is open only for these starts.
// With a folder as an argument the pictures of the window are kept there.
import { readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { family, left, open, sleep } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
let failed = 0;
function check(what, seen, expected = true) {
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

let w;
let tab = 0;
const has = (selector) => w.js(`!!document.querySelector(${JSON.stringify(selector)})`);
const text = (selector) => w.js(`document.querySelector(${JSON.stringify(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const appears = (selector) => w.until(`document.querySelector(${JSON.stringify(selector)})`);
const goes = (selector) => w.until(`!document.querySelector(${JSON.stringify(selector)})`);
const reads = (words, inside = ".list") => w.until(`document.querySelector(${JSON.stringify(inside)})?.innerText.includes(${JSON.stringify(words)})`);
const press = async (name) => {
  await w.until(`document.querySelector("[data-do=${name}]")?.disabled===false`);
  await w.click(`[data-do=${name}]`);
};
const enter = (modifiers) => w.key("Enter", "Enter", 13, modifiers);
const ready = () => appears(".panel[data-ready=true]");
const is = (name) => text(`[data-is=${name}] b`);
const draft = () => w.js(`document.querySelector(".write textarea").value`);

async function begin(play, able = true) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  tab++;
  await appears(`[data-tab="${tab}"].front`);
  if (able) await ready();
}
const go = (n) => w.click(`[data-tab="${n}"] [data-do=front]`);
async function say(line) {
  await w.click(".write textarea");
  await w.type(line);
  await enter();
}
/** The folder of the stand-in of this tab. */
function home(n) {
  const plays = join(w.place, "plays");
  return join(plays, readdirSync(plays)[0], `${n}`);
}
/** What the panel sent to it: the messages, as they arrived. */
function sent(n) {
  const lines = readFileSync(join(home(n), "record.jsonl"), "utf8").split("\n");
  return lines.filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7)));
}
const answers = (n) => sent(n).filter((m) => !m.method && m.result).map((m) => m.result);
const turns = (n) => sent(n).filter((m) => m.method === "turn/start").length;
const middle = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];

try {
  w = await open(pictures);
  console.log("The account, the rules and a line in Bulgarian");
  await begin("echo");
  check("the account is in the line, and whole behind „Подробности“", await text("[data-is=account]"), "az@example.com");
  await press("details");
  check("whole", await text("[data-is=account-whole]"), "Имейл: az@example.com План: business Работно пространство: Работа");
  check("the person approves", (await text("[data-is=rules]")).startsWith("Разрешава: ти "));
  check("the sandbox is told in the words of Codex", (await text("[data-is=rules]")).endsWith("Файлове: само четене"));
  check("three states, apart", [await is("process"), await is("conversation"), await is("turn")], ["пуснат", "отворен", "няма"]);
  const SENTENCE = "Щъркелът ѝ каза: „Ю“ № 5 — €";
  await w.click(".write textarea");
  await w.type(SENTENCE);
  await enter(8);
  await w.type("втори ред");
  check("Shift+Enter is a new line and sends nothing", [await draft(), turns(1)], [`${SENTENCE}\nвтори ред`, 0]);
  await enter();
  await reads(`Получих твоя ред: „${SENTENCE}`);
  const input = sent(1).find((m) => m.method === "turn/start").params;
  check("the line reaches the stand-in whole", input.input[0].text, `${SENTENCE}\nвтори ред`);
  check("the person is named as the one who approves", sent(1).find((m) => m.method === "thread/start").params.approvalsReviewer, "user");
  await ready();
  await w.picture("1-echo");

  console.log("How it stands, told by itself");
  const stands = (n) => w.js(`desk.standing().find(c=>c.place==="trial-${n}")`);
  await w.until(`desk.standing()[0].last==="done"`);
  check("what is told is what the question gives", await w.js(`desk.conversations().then(all=>JSON.stringify(all)===JSON.stringify(desk.standing()))`));
  const told = await w.js("desk.told()");
  await sleep(2000);
  check("at rest nothing is told", await w.js("desk.told()"), told);

  console.log("A text into the line, not sent");
  const PIECE = "Щъркелът ѝ каза: „Ю“ № 5 — €\n\tвтори ред\n";
  const put = (n, text) => w.js(`desk.putInto("trial-${n}",${JSON.stringify(text)})`);
  await w.type("виж това:");
  check("it is put", await put(1, PIECE.replace("\n", "\r\n") + "\u001b[201~\u0007\u0085край"), "put");
  check("whole, below what was typed, without the signs of control", await draft(), `виж това:\n${PIECE}[201~край`);
  await sleep(500);
  check("and nothing is sent", turns(1), 1);
  check("a place that is not there refuses", await put(77, "x"), "notRunning");
  await w.click(".write textarea");
  await w.key("KeyA", "a", 65, 2);
  await w.key("Delete", "Delete", 46);

  console.log("A long answer and Стоп");
  await begin("long");
  await say("разкажи");
  await reads("5. Дъжд");
  const length = () => w.js(`document.querySelector(".answer").innerText.length`);
  const first = await length();
  check("„Работи“ while the turn runs", await is("turn"), "Работи");
  await w.type("следващото");
  await enter();
  await w.until(`document.querySelector(".answer").innerText.length>${first + 60}`);
  check("the answer grows in parts", (await length()) > first);
  check("what is typed meanwhile goes to the same turn and begins no other", [await draft(), turns(2), sent(2).filter((m) => m.method === "turn/steer").length], ["", 1, 1]);
  await w.picture("2-long");
  await press("stop");
  await reads("Ходът е прекъснат.");
  await ready();
  check("the last turn is told as interrupted", (await stands(2)).last, "interrupted");
  const stopped = await length();
  await sleep(500);
  check("after Стоп nothing more comes", await length(), stopped);
  check("the interruption was asked for once", sent(2).filter((m) => m.method === "turn/interrupt").length, 1);

  console.log("A request for a command");
  await begin("command");
  await w.js(`(()=>{window.seen={};new MutationObserver(()=>{const b=document.querySelector("[data-do=accept]");
    if(b&&!seen.came)Object.assign(seen,{came:performance.now(),closed:b.disabled});
    if(b&&!b.disabled&&!seen.open)seen.open=performance.now()}).observe(document.body,{childList:true,subtree:true,attributes:true})})()`);
  await say("изчисти старото");
  await appears("[data-request]");
  await w.until("window.seen.open");
  const seen = await w.js("window.seen");
  check("the buttons are closed when the request comes, and open soon", seen.closed && seen.open - seen.came > 400 && seen.open - seen.came < 2000);
  const card = await text("[data-request]");
  for (const part of ["Codex иска да изпълни команда", "чака теб", "Искам да изтрия папката със старите снимки.", "Remove-Item -Recurse .\\стари-снимки", "C:\\Пробна папка", "Разреши", "Откажи", "Спри хода"])
    check(`the request shows: ${part}`, card.includes(part));
  check("while it waits, „Работи“ is not shown", await is("turn"), "чака теб");
  await w.picture("3-request");
  await w.type("да");
  await enter();
  await w.type("да y ");
  await w.key("Escape", "Escape", 27);
  await sleep(3000);
  check("keys while typing answer nothing", [answers(3).length, await has("[data-request]"), await draft()], [0, true, "да y "]);

  console.log("The panel leaves the page and comes back");
  await go(1);
  await appears('[data-tab="3"] [data-waits]');
  check("the request is off the page and its tab says that it waits", await has("[data-request]"), false);
  await sleep(1000);
  check("nobody answered it meanwhile", answers(3).length, 0);
  check("a text reaches the line of one whose panel is not on the page", await put(3, "z"), "put");
  await go(3);
  await appears("[data-request]");
  check("back again: the same request and the text that was typed", [await text("[data-request]"), await draft()], [card, "да y \nz"]);
  await press("accept");
  await reads("Готово, направих го.");
  check("Разреши allows, this once", answers(3), [{ decision: "accept" }]);
  check("the keyboard is again in the line", await w.js(`document.activeElement.tagName`), "TEXTAREA");
  await ready();
  await enter();
  await press("decline");
  await reads("Добре, няма да го правя.");
  check("Откажи refuses", answers(3).at(-1), { decision: "decline" });
  await ready();
  await say("пак");
  await press("cancel");
  await reads("Ходът е прекъснат.");
  check("„Спри хода“ at a request cancels", answers(3).at(-1), { decision: "cancel" });
  check("what was allowed is in the line of its turn, and the rest is seen", await w.js(`[...document.querySelectorAll(".list [data-state]")].map(e=>e.dataset.state)`), ["declined", "cancelled"]);
  await press("work");
  check("what was decided stays in the conversation", await w.js(`[...document.querySelectorAll(".list [data-state]")].map(e=>e.dataset.state)`), ["accepted", "declined", "cancelled"]);
  await w.picture("4-decided");

  console.log("Other kinds of request");
  await begin("files");
  await say("поправи");
  await appears("[data-request]");
  const files = await text("[data-request]");
  for (const part of ["бележки.md", "+# Бележки", "-# Белешки", "стар.txt", "изтрит"]) check(`the changes show: ${part}`, files.includes(part));
  await w.picture("5-files");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 480, height: 420, deviceScaleFactor: 1, mobile: false });
  await go(1);
  await go(4);
  await appears("[data-request]");
  await sleep(300);
  check("in the smallest window the request is in sight", await w.js(`(()=>{const r=document.querySelector("[data-request]").getBoundingClientRect();return r.top>=0&&r.top<innerHeight-60})()`));
  await w.picture("13-small");
  await w.send("Emulation.clearDeviceMetricsOverride");
  await press("decline");
  await reads("Добре, няма да го правя.");
  await begin("network");
  await say("вземи");
  await appears("[data-request]");
  const network = await text("[data-request]");
  check("a request for the network says so", network.includes("Codex иска достъп до мрежата") && network.includes("https://example.com"));
  await w.picture("6-network");
  await begin("permissions");
  await say("вземи");
  await appears("[data-request]");
  const rights = await text("[data-request]");
  check("more rights are said in words", rights.includes("Достъп до мрежата") && rights.includes("Запис в: C:\\Друга папка"));
  await press("accept");
  await reads("Готово, направих го.");
  check("only what was asked is given, for this turn", answers(6), [
    { permissions: { fileSystem: { write: ["C:\\Друга папка"] }, network: { enabled: true } }, scope: "turn" },
  ]);
  check("the other conversation still waits", answers(5).length, 0);

  await begin("hidden");
  await say("пусни");
  await appears("[data-request]");
  check("a hidden sign in a command is written out", await text("[data-request] pre"), "notepad бележки⟨U+202E⟩txt.exe");
  await press("cancel");

  console.log("A question of Codex");
  await begin("question");
  await say("направи");
  await appears("[data-question]");
  check("the conversation waits for an answer", await is("conversation"), "чака отговор");
  check("it cannot be sent half answered", await w.js(`document.querySelector("[data-do=reply]").disabled`));
  await w.click('input[value="Зелен"]');
  await w.click('[data-question] input[type=text]');
  await w.type("бележки ѝ.md");
  await w.picture("7-question");
  await press("reply");
  await reads("Записах:");
  check("the answers reach the stand-in", answers(8), [{ answers: { colour: { answers: ["Зелен"] }, name: { answers: ["бележки ѝ.md"] } } }]);
  await begin("unknown");
  await say("направи");
  await appears("[data-do=stop-here]");
  check("a question without an answer here is said to be so", (await text(".dock")).includes("на което този прозорец не може да отговори"));
  await w.picture("8-cannot");
  await press("stop-here");
  await reads("Ходът е прекъснат.");
  check("nothing was answered", answers(9).length, 0);

  console.log("The account");
  await begin("bare");
  await press("details");
  check("a missing part is shown as missing", [await text("[data-is=account]"), await text("[data-is=account-whole]")], ["Codex не даде имейла", "Имейл: Codex не го даде План: plus Работно пространство: Codex не го даде"]);
  await begin("nobody", false);
  await appears("[data-problem=login]");
  check("nobody is logged in: it is said and nothing begins", [await has(".panel[data-ready=true]"), sent(11).some((m) => m.method === "thread/start")], [false, false]);
  await begin("account");
  await say("смени");
  await appears("[data-hold=accountChanged]");
  check("the new account is on top", await text("[data-is=account]"), "drug@example.com");
  await say("още");
  check("the next turn is held", [turns(12), await draft()], [1, "още"]);
  await w.picture("9-account");
  check("no host asks here, so the panel does", await has("[data-is=waits-for-account]"), false);
  await press("seen");
  await ready();
  await enter();
  await w.until(`document.querySelectorAll(".person").length===2`);
  check("after it is seen, work goes on", (await draft()) === "");

  console.log("Endings");
  await begin("crash");
  await say("падни");
  await appears("[data-problem=ended]");
  check("a sudden end is said", await is("process"), "спря сам, с код 9");
  check("and nothing is said of a conversation or a turn beside it", [await has("[data-is=turn]"), await has("[data-is=conversation]")], [false, false]);
  check("the last turn is told as lost", (await stands(13)).last, "lost");
  const before = await draft();
  check("a text for one that has ended is refused", await put(13, "изгубено"), "notRunning");
  check("and nothing of it is kept", await draft(), before);
  await w.picture("10-crash");
  await press("start");
  await ready();
  await reads("върна разговора");
  check("a new start returns, and sends nothing again", [sent(13).filter((m) => m.method === "thread/resume").length, turns(13)], [1, 1]);
  await say("падни пак");
  await appears("[data-problem=ended]");
  for (const kept of readdirSync(home(13)).filter((f) => f.endsWith(".json") && f !== "account.json")) rmSync(join(home(13), kept));
  await press("start");
  await appears("[data-problem=return]");
  check("a conversation that Codex has no more is said to be so", (await text("[data-problem=return]")).startsWith("Codex не можа да отвори предишния разговор"));
  await press("fresh");
  await ready();
  check("a new one is begun only when asked for", sent(13).filter((m) => m.method === "thread/start").length, 2);
  await go(2);
  await ready();
  await say("още");
  await appears(".panel[data-turn=works]");
  await press("end");
  check("a warning says what ends", (await text("[role=alertdialog]")).includes("Текущият ход се прекъсва"));
  await w.picture("11-end");
  await press("end-no");
  check("Остави го leaves it", await is("process"), "пуснат");
  await press("end");
  await press("end-yes");
  await appears("[data-do=start]");
  check("Спри процеса ends this one", await is("process"), "спрян оттук");
  await go(3);
  check("and no other", await is("process"), "пуснат");

  console.log("What does not begin");
  await begin("strange");
  await say("чудно");
  await reads("още съм тук");
  check("unknown messages are counted, without alarm", [Number(await is("unknown").catch(() => 0)) || Number(await w.js(`document.querySelector("[data-is=unknown] b").textContent`)) > 0, await has("[role=alert]")].map(Boolean), [true, false]);
  await begin("reviewer", false);
  await appears("[data-problem=reviewer]");
  check("another reviewer: no turn", [await has(".panel[data-ready=true]"), turns(15)], [false, 0]);
  await begin("version", false);
  await appears("[data-problem=version]");
  check("another version is named, and the terminal is offered", await text("[data-problem=version]"), "Намерен е Codex 0.130.0. Този прозорец е проверен само с 0.180. Докато не бъде проверен и с тази версия, работи с Codex в терминал.");
  await w.picture("12-version");
  await begin("newer", false);
  await appears("[data-problem=untried]");
  check("a newer one waits for the person, and this window has no terminal", [(await text("[data-problem=untried] p")).startsWith("Codex 0.181.0 още не е изпробван тук."), await has("[data-do=in-terminal]")], [true, false]);
  await press("let-in");
  await appears("[data-is=untried]");
  check("let in, it goes on and says what it is", await text("[data-is=untried]"), "Codex 0.181.0, неизпробвана версия");

  console.log("Closing");
  await w.click(`[data-tab="5"] [data-do=close]`);
  await goes(`[data-tab="5"]`);
  await w.until(`!desk.standing().some(c=>c.place==="trial-5")`);
  let all = family(w.pid);
  const servers = all.filter((p) => p.name === "desk-codex-stand-in.exe");
  check("the open conversations have a server each, the ended ones have none", servers.length, 12);
  check("no problem in the page", w.problems, []);
  await w.close();
  check("the cross ends everything", await left(all), []);

  w = await open();
  tab = 0;
  await begin("command");
  await say("пак");
  await appears("[data-request]");
  all = family(w.pid);
  await w.close(true);
  check("a crash of the window leaves no server", (await left(all)).filter((p) => p.name.startsWith("desk-")), []);

  console.log("A window that asks about the account itself");
  w = await open(pictures, undefined, { DESK_CODEX_TRIAL_HOST: "1" });
  tab = 0;
  const hold = join(w.place, "hold");
  // As the real window does once the person has answered there.
  const askAgain = (n) => w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|account_seen",{place:"trial-${n}"})`);
  const dock = () => w.js(`(()=>{const d=document.querySelector(".dock");return [d.innerText.trim(),d.querySelectorAll("button").length]})()`);
  const LINE = ["Разговорът чака акаунта.", 0];
  await begin("account");
  check("with its yes nothing is said", await dock(), ["", 0]);
  writeFileSync(hold, "");
  await say("смени");
  await reads("Акаунтът беше сменен.");
  await appears("[data-is=waits-for-account]");
  await w.until(`document.querySelector("[data-is=account]").innerText.includes("drug@example.com")`);
  check("one line, no box and nothing to press", [await dock(), await has("[data-hold]")], [LINE, false]);
  await say("още");
  check("the next turn is held", [turns(1), await draft()], [1, "още"]);
  await w.picture("14-host");
  await askAgain(1);
  await sleep(500);
  check("asked again and still no: the same line", await dock(), LINE);
  rmSync(hold);
  await askAgain(1);
  await ready();
  check("after its yes the line is gone", await dock(), ["", 0]);
  await enter();
  await w.until(`document.querySelectorAll(".person").length===2`);
  writeFileSync(hold, "");
  await begin("echo", false);
  await appears("[data-is=waits-for-account]");
  await appears("[data-do=start]");
  check("not let at the opening: the same line", [await dock(), await has("[data-problem]")], [LINE, false]);
  check("and no conversation was begun", sent(2).filter((m) => m.method === "thread/start").length, 0);
  rmSync(hold);
  await press("start");
  await ready();
  check("„Пусни отново“ goes on after the yes", await dock(), ["", 0]);
  await begin("reviewer", false);
  await appears("[data-problem=reviewer]");
  check("what is not about the account is said as before", (await dock())[0].startsWith("Codex не се съгласи"));
  check("no problem in this page", w.problems, []);
  all = family(w.pid);
  await w.close();
  check("nothing of it is left", await left(all), []);

  console.log("A turn that fails");
  w = await open(pictures);
  tab = 0;
  const look = (theme) => w.js(`(()=>{for(const s of document.querySelectorAll(".look select"))if([...s.options].some((o)=>o.value===${JSON.stringify(theme)})){s.value=${JSON.stringify(theme)};s.dispatchEvent(new Event("change",{bubbles:true}))}})()`);
  const saidNow = () => w.js(`[document.querySelector("[data-is=state]").innerText,document.querySelector("[data-is=state]").dataset.mark,document.querySelector(".tab.front [data-failed]")?.innerText??""]`);
  for (const [play, said, words] of [
    ["fail-limit", "Грешка: лимитът е достигнат", "You've hit your usage limit."],
    ["fail-network", "Грешка: няма връзка с услугата", "stream disconnected before completion: error sending request"],
    ["fail", "Грешка", "the limit is reached"],
  ]) {
    await begin(play);
    await say("подреди снимките");
    await w.until(`document.querySelector("[data-is=state]").innerText.startsWith("Грешка")`);
    check(`${play}: the line above says it, with the cause, and the tab too`, await saidNow(), [said, "bad", "✕ грешка"]);
    check("the words of Codex stay in the conversation", (await text(".list")).includes(words));
    await look("light");
    await sleep(200);
    await w.picture(`15-${play}-light`);
    await look("dark");
    await sleep(200);
    await w.picture(`15-${play}-dark`);
    await look("light");
    await w.click("#own");
    check("a window with a line of its own says the same", await w.js(`(()=>{const e=document.querySelector("[data-own=state]");return [e.innerText,e.dataset.mark]})()`), [said, "bad"]);
    await w.click("#own");
    await sleep(1000);
    check("it stays so, and nothing is sent again", [await saidNow(), turns(tab)], [[said, "bad", "✕ грешка"], 1]);
  }
  await go(1);
  await ready();
  check("so it is after another conversation was in front", (await saidNow())[0], "Грешка: лимитът е достигнат");
  // What stands above and in the tab at every moment from here on.
  await w.js(`(()=>{window.seen=[];const look=()=>{const p=document.querySelector(".panel");const one=[p.dataset.turn,document.querySelector("[data-is=state]").innerText,!!document.querySelector(".tab.front [data-failed]")].join("|");if(seen.at(-1)!==one)seen.push(one);requestAnimationFrame(look)};look()})()`);
  await say("пак");
  await w.until(`document.querySelectorAll(".person").length===2&&document.querySelector(".panel[data-turn=none]")&&!document.querySelector(".tab.front [data-failed]")`);
  check("the next turn goes well, and the failure is gone", await saidNow(), ["Готов", "good", ""]);
  const during = (await w.js(`window.seen`)).filter((one) => !one.startsWith("none"));
  check("it was gone as soon as that turn began", [during.length > 0, during.filter((one) => one.includes("Грешка"))], [true, []]);
  check("no problem in this page either", w.problems, []);
  all = family(w.pid);
  await w.close();
  check("nothing of this one is left", await left(all), []);

  console.log("Measured");
  w = await open();
  tab = 0;
  const times = [];
  for (let i = 0; i < 3; i++)
    times.push(
      await w.js(`new Promise(done=>{const from=performance.now();document.querySelector("#play").value="echo";
        document.querySelector("#play").dispatchEvent(new Event("change",{bubbles:true}));document.querySelector("#add").click();
        const n=document.querySelectorAll("[data-tab]").length+1;
        const look=()=>document.querySelector('[data-tab="'+n+'"].front')&&document.querySelector(".panel[data-ready=true]")?done(performance.now()-from):requestAnimationFrame(look);
        requestAnimationFrame(look)})`),
    );
  console.log(`     from asking for a conversation to writing in it, ms: ${times.map(Math.round).join(", ")}; median ${Math.round(middle(times))}, peak ${Math.round(Math.max(...times))}`);
  for (const n of [2, 3]) await w.click(`[data-tab="${n}"] [data-do=close]`);
  await sleep(3000);
  all = family(w.pid);
  const sum = (list, what) => list.reduce((n, p) => n + p[what], 0);
  console.log(`     one reading with one conversation: ${sum(all, "own")} MB of its own in ${all.length} processes, working set ${sum(all, "set")} MB; the stand-in ${sum(all.filter((p) => p.name.includes("stand-in")), "own")} MB`);
  await w.close();
  check("nothing is left", await left(all), []);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
  await w?.picture("failed").catch(() => {});
  await w?.close();
}
console.log(failed ? `${failed} failed` : "all passed");
process.exitCode = failed ? 1 : 0;
