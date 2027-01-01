// Opens the built trial window and works in it: `npm run trial`. The window is real; Claude Code is
// played by the stand-in of the library. The debugging port is open only for these starts.
// With a folder as an argument the pictures of the window are kept there.
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { counter, hands, holding, played } from "./hands.mjs";
import { family, left, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const { count, check } = counter();
const STAND_IN = "desk-claude-stand-in.exe";
/** A word that stands nowhere else. */
const PRIVATE = "щъркел-седемнадесет";

let w;
try {
  w = await open(pictures);
  let h = hands(w);

  console.log("The question before the first start in a folder");
  const trust = await h.begin("trust");
  await h.appears("[data-is=trust]");
  check("the state says who waits", await h.text("[data-is=state]"), "Чака теб");
  check("the folder is named whole", (await h.text("[data-is=folder]")).endsWith(`\\Проекти\\Нов проект ${h.keys.get(trust)}`));
  check("and that nothing in it starts by itself", await h.has("[data-is=folder-has]") && !(await h.has("[data-is=folder-has] dl")) && !(await h.has("[data-is=folder-unread]")));
  check("nothing is started and nothing can be sent", [played(w).length, await h.has(".panel[data-ready=true]"), h.sent(trust).length], [0, false, 0]);
  await h.press("trust-no");
  await h.appears("[data-do=go-on]");
  check("„Не сега“ starts nothing", [played(w).length, await h.has("[data-is=trust]")], [0, false]);
  await h.press("go-on");
  await h.press("trust-yes");
  await h.ready();
  check("„Да“ starts the stand-in, and only it", played(w).map((p) => p.name), [STAND_IN]);
  check("the folder is in the file of the trusted ones", readFileSync(join(w.place, "trusted"), "utf8").includes(`Нов проект ${h.keys.get(trust)}`));

  console.log("A line in Bulgarian, and the answer");
  const echo = await h.begin("echo", "");
  const SENTENCE = `Щъркелът ѝ каза: „Ю“ № 5 — € ${PRIVATE}`;
  await w.click(".write textarea");
  await w.type(SENTENCE);
  await w.key("Enter", "Enter", 13, 8);
  await w.type("втори ред");
  check("Shift+Enter is a new line and sends nothing", h.messages(echo).length, 0);
  await w.key("Enter", "Enter", 13);
  await h.reads(`wrote: ${SENTENCE}`);
  await h.last(echo, "done");
  check("the line reaches the stand-in whole, once", h.messages(echo), [`${SENTENCE}\nвтори ред`]);
  await h.state("Готов");
  await h.press("details");
  check("the details name the model, the mode and the folder", [(await h.text("[data-is=about]")).includes("модел stand-in"), (await h.text("[data-is=mode]")).includes("default"), (await h.text(".details")).includes("Проекти\\Градина")], [true, true, true]);
  await h.press("details");

  const answer = await h.begin("answer", "нареди плана");
  await h.last(answer, "done");
  check("the same folder is not asked about again", await h.has("[data-is=trust]"), false);
  check("the work of the turn is one line", [(await h.all("[data-do=work]")).length, /^▸ Работа: .*3 стъпки$/.test(await h.text("[data-do=work]")), await h.all(".list .did")], [1, true, []]);
  await h.work();
  await h.appears(".list .did");
  check("opened, what Claude did stands before the answer", await h.all(".list .did"), [
    "Друго действие на Claude Code: Read: план.md",
    "Промяна на файлове, изпълнена: променен план.md",
    "Команда, изпълнена: Get-ChildItem *.md",
  ]);
  check("the answer is drawn as formatted text", await w.js(`["h1","table","ol","pre"].map(s=>document.querySelectorAll(".list .answer "+s).length)`), [1, 1, 1, 1]);
  await w.picture("1-answer");
  await h.work();
  await h.goes(".list .did");

  console.log("An answer in parts, and „Спри хода“");
  const long = await h.begin("long", "разкажи");
  await h.reads("more more");
  const length = () => w.js(`document.querySelector(".list .answer").innerText.length`);
  const first = await length();
  await w.until(`document.querySelector(".list .answer").innerText.length>${first + 60}`);
  check("the answer grows while the turn goes on", await h.text("[data-is=state]"), "Работи");
  await w.click(".write textarea");
  await w.type("още");
  await w.key("Enter", "Enter", 13);
  await h.reads("добавено, докато Claude Code работеше");
  check("what is written meanwhile is added to the turn, and begins none", [await h.value(), h.messages(long)], ["", ["разкажи", "още"]]);
  await h.press("stop");
  await h.reads("Ходът е прекъснат.");
  await h.last(long, "interrupted");
  check("the stop was asked for once, and nothing was sent again", [h.stops(long), h.messages(long)], [1, ["разкажи", "още"]]);
  check("what was added and not read is said to be so, with its words", await h.text("[data-is=not-read]"), "Ходът беше спрян, преди Claude да прочете това: още");
  await h.ready();
  check("the program goes on", played(w).length, 4);

  console.log("A request for permission");
  const allow = await h.begin("allow", "запиши файла");
  await h.appears("[data-request]");
  await h.state("Чака теб");
  const card = await h.text("[data-request]");
  for (const part of ["Claude Code иска да промени файлове", "чака теб", "it writes a file", "целият файл", "trial.txt", "+ready", "Разреши", "Откажи", "Спри хода"]) check(`the card shows: ${part}`, card.includes(part));
  // What nobody answered is measured by a whole turn of another conversation, not by a time.
  await h.go(echo);
  await h.appears(`[data-tab="${allow}"] [data-waits]`);
  await h.say("а през това време");
  await h.last(echo, "done");
  await h.reads("wrote: а през това време");
  check("nobody answered it meanwhile", h.answers(allow), []);
  await h.go(allow);
  check("back on the page it is the same request", await h.text("[data-request]"), card);
  await h.able("[data-do=accept]");
  // As two presses before the page has drawn the first.
  await w.js(`(()=>{const b=document.querySelector("[data-do=accept]");b.click();b.click()})()`);
  await h.reads("It is written.");
  await h.last(allow, "done");
  const given = h.answers(allow);
  check("two presses send one answer", given.length, 1);
  check("it allows exactly what was asked", given[0].response, { behavior: "allow", updatedInput: { content: "ready", file_path: "trial.txt" } });
  check("a request that was allowed is folded with the work that it was for", await h.all(".list [data-state]"), []);
  await h.work();
  await h.appears(".list [data-state]");
  check("opened, what was decided is in the conversation", await h.all(".list [data-state]"), ["Искане за разрешение, ти разреши: промяна на файлове: trial.txt"]);
  check("and what was done", (await h.all(".list .did")).some((one) => one.startsWith("Промяна на файлове, изпълнена:")));
  check("the second press is no trouble for the person", await h.has(".panel header [role=alert]"), false);

  await h.say("пак");
  await h.appears("[data-request]");
  await w.click("[data-do=words]");
  await w.type("не сега, първо ми покажи");
  await w.key("Enter", "Enter", 13);
  check("Enter in the words answers nothing", [h.answers(allow).length, await h.has("[data-request]")], [1, true]);
  await h.press("decline");
  await h.reads("Refused: не сега, първо ми покажи");
  await h.last(allow, "done");
  check("„Откажи“ gives Claude his words", h.answers(allow)[1].response, { behavior: "deny", message: "не сега, първо ми покажи" });
  check("and they are in the conversation", await h.text("[data-is=words]"), "Ти каза на Claude при отказа: не сега, първо ми покажи");
  await h.say("и пак");
  await h.appears("[data-request]");
  check("the words of the last refusal are not in the next one", await w.js(`document.querySelector("[data-do=words]").value`), "");
  await h.press("cancel");
  await h.reads("Ходът е прекъснат.");
  await h.last(allow, "interrupted");
  check("„Спри хода“ on a card answers nothing: it stops the turn", [h.answers(allow).length, h.stops(allow)], [2, 1]);
  check("the card says who ended it", (await h.all(".list [data-state=cancelled]")).at(-1), "Искане за разрешение, ти спря хода: промяна на файлове: trial.txt");
  await w.picture("2-decided");

  const odd = await h.begin("odd", "нещо ново");
  await h.appears("[data-refusal]");
  check("a request of an unknown kind has no „Разреши“ and is said to be so", [await h.has("[data-do=accept]"), (await h.text(".dock")).includes("на което този прозорец не може да отговори")], [false, true]);
  check("and nothing is answered by itself", h.answers(odd), []);
  await h.press("cannot");
  await h.last(odd, "done");
  check("the person lets Claude Code know, once", h.answers(odd).map((a) => a.subtype), ["error"]);
  const withdrawn = await h.begin("withdrawn", "питай и се откажи");
  await h.last(withdrawn, "done");
  check("a request that is taken back is told as that", (await h.text(".list [data-state=gone]")).startsWith("Искане за разрешение, вече не е в сила, остана без отговор"));
  check("and nothing was answered", h.answers(withdrawn), []);

  console.log("A question of Claude");
  const question = await h.begin("question", "питай ме");
  await h.appears("[data-question]");
  check("a question is answered and not allowed", await h.has("[data-do=accept]"), false);
  check("half answered it cannot be sent", await w.js(`document.querySelector("[data-do=reply]").disabled`));
  await w.click('input[value="Зелен"]');
  await w.click("[data-question] fieldset:nth-of-type(2) label:last-of-type input");
  await w.click("[data-question] input[type=text]");
  await w.type("Увод, Край");
  await w.picture("3-question");
  await h.press("reply");
  await h.reads("Кой цвят? Зелен; Кои части? Увод, Край");
  await h.last(question, "done");
  const reply = h.answers(question)[0].response;
  check("the answers go back beside the questions", [reply.behavior, reply.updatedInput.answers["Кой цвят?"], reply.updatedInput.answers["Кои части?"], reply.updatedInput.questions.length], ["allow", "Зелен", ["Увод", "Край"], 2]);
  await h.say("пак");
  await h.appears("[data-question]");
  await w.click("[data-do=words]");
  await w.type("реши сам");
  await h.press("refuse-question");
  await h.reads("Refused: реши сам");
  await h.last(question, "done");
  check("a question can be refused with words", h.answers(question)[1].response, { behavior: "deny", message: "реши сам" });

  console.log("What goes wrong");
  const failure = async (play, words, state, how = "failed") => {
    const n = await h.begin(play, "опитай");
    await h.last(n, how);
    await h.reads(words);
    await h.state(state);
    check(`${play}: told as „${state}“, in the conversation and on the tab, and never as done`, [(await h.all(".list .bad")).some((one) => one.includes(words)), await h.has(`[data-tab="${n}"] [data-failed]`)], [true, true]);
    return n;
  };
  await failure("fail", "it went wrong", "Последният ход не успя");
  await w.picture("4-failed");
  await failure("login", "Not logged in", "Няма вход");
  check("a missing login says what to do", (await h.text("[data-problem=login]")).includes("Влез през сесия на Claude Code в терминал"));
  const crash = await failure("crash", "Claude Code спря по средата на хода.", "Claude Code спря сам", "lost");
  check("what came of the answer stays", (await h.text(".list .answer")).includes("Half an ans"));
  check("a sudden end says that nothing is sent again", (await h.text("[data-problem=ended]")).startsWith("Claude Code спря сам. Нищо не се изпраща повторно."));
  await h.press("fresh");
  await h.ready();
  check("a new start is a new conversation, with nothing sent", [h.messages(crash), await h.all(".person")], [["опитай"], []]);
  const retry = await h.begin("retry", "опитай");
  await h.last(retry, "done");
  check("a retry is trouble that goes on, and the turn is done", await h.all(".list .bad"), ["Заявката към модела не успя. Услугата е претоварена. Claude Code опитва пак."]);
  const strange = await h.begin("strange", "чудно");
  await h.last(strange, "done");
  check("lines that are not known are told, with their names", [(await h.all("[data-is=strange]")).length > 0, (await h.all("[data-is=strange]")).join(" ").includes("of_a_later_version")], [true, true]);
  check("and what comes after them is shown", (await h.text(".list")).includes("After it."));
  const broken = await h.begin("broken", "счупи");
  await h.last(broken, "done");
  check("a broken line is told and shown nowhere", [(await h.text("[data-is=strange]")).startsWith("Claude Code изпрати 2 реда, които не могат да се прочетат."), (await h.text(".list")).includes("plain words")], [true, false]);
  const helper = await h.begin("helper", "помощ");
  await h.last(helper, "done");
  check("a helper speaks as a helper", await h.text("[data-is=helper]"), "Помощник, когото Claude пусна, каза: Below.");
  const mode = await h.begin("mode", "работи");
  await h.appears("[data-problem=mode]");
  await w.until(`desk.standing().find(c=>c.place==="trial-${mode}").server.stage==="ended"`);
  check("a mode that does not ask: it is ended and said", (await h.text("[data-problem=mode]")).includes("bypassPermissions"));
  await h.begin("flag");
  await h.appears("[data-problem=ended]");
  check("a program that does not start says its last words", (await h.text("[data-problem=ended]")).includes("unknown option"));
  await h.begin("missing");
  await h.appears("[data-is=missing]");
  check("a computer without Claude Code", [await h.text("[data-is=state]"), await h.has(".panel[data-ready=true]")], ["Claude Code не е намерен", false]);

  console.log("The end of one, asked for by the person");
  await h.go(echo);
  const running = played(w).length;
  await h.press("end");
  await h.press("end-no");
  await h.goes("[data-do=end-no]");
  check("„Остави го“ ends nothing", played(w).length, running);
  await h.press("end");
  await h.press("end-yes");
  await h.state("Спрян оттук");
  await w.until(`desk.standing().find(c=>c.place==="trial-${echo}").server.stage==="ended"`);
  check("„Спри процеса“ ends this one and no other", played(w).length, running - 1);

  console.log("The window is closed and opened again");
  await h.go(answer);
  await h.appears(".list .answer h1");
  await w.click(".write textarea");
  await w.type("недописан ред");
  const shown = await h.text(".list");
  await h.go(allow);
  await h.say("остава да чака");
  await h.appears("[data-request]");
  const before = h.answers(allow).length;
  const everyone = family(w.pid);
  const names = [...new Set(everyone.map((p) => p.name.toLowerCase()))].filter((name) => !["conhost.exe", "msedgewebview2.exe"].includes(name));
  check("no other program than the stand-in was started", names.sort(), ["desk-claude-stand-in.exe", "desk-claude-trial.exe"]);
  check("no error on the page", w.problems, []);
  const { place } = w;
  const { keys } = h;
  await w.close(false, true);
  check("the cross ends every program of the window", await left(everyone), []);
  const record = (n) => readFileSync(join(place, "homes", `${keys.get(n)}`, "record.jsonl"), "utf8");
  const lines = (n) => record(n).trim().split("\n").map((line) => JSON.parse(line));
  check("the request that waited was not answered at the closing", lines(allow).filter((m) => m.type === "control_response").length, before);
  const inside = holding(place, PRIVATE).filter((name) => !/^homes\/\d+\/record\.jsonl$/.test(name));
  check("the words of the person are in the kept conversation and in no other file", [inside.length > 0, inside.filter((name) => !name.startsWith("kept/"))], [true, []]);

  const records = new Map([...keys.keys()].map((n) => [n, holding(place, "\"type\"").includes(`homes/${keys.get(n)}/record.jsonl`) ? record(n) : ""]));
  w = await open(pictures, place, { DESK_CLAUDE_TRIAL_FRESH: "" });
  h = hands(w);
  for (const [n, key] of keys) h.keys.set(n, key);
  await h.go(answer);
  await h.reads("Какво има за засаждане");
  check("the conversation is as it was", await h.text(".list"), shown);
  check("with the line that was not sent", await w.js(`document.querySelector(".write textarea").value`), "недописан ред");
  await h.state("Отпреди затварянето");
  check("it says since when, and offers to go on or to begin a new one", [(await h.text("[data-is=from]")).includes("Разговор отпреди затварянето,"), await h.all("[data-is=earlier] button")], [true, ["Продължи", "Нов разговор"]]);
  await w.picture("5-after");
  await h.go(allow);
  await h.appears("[data-is=from]");
  check("the request that waited is told as left without an answer", (await h.all(".list [data-state=gone]")).length, 1);
  check("and has no buttons", await h.has("[data-request]"), false);
  check("nothing was started", played(w).length, 0);
  check("nothing was sent again", [...records].filter(([n, was]) => was && record(n) !== was).map(([n]) => n), []);
  await h.go(answer);
  await h.press("fresh-now");
  await h.ready();
  check("„Нов разговор“ begins an empty one, with the line still there", [await h.all(".person"), await w.js(`document.querySelector(".write textarea").value`), record(answer).split('"type":"user"').length - 1], [[], "недописан ред", 1]);

  console.log("A sudden end of the window");
  await h.go(allow);
  await h.press("fresh-now");
  await h.ready();
  await h.say("и сега");
  await h.appears("[data-request]");
  const orphans = family(w.pid);
  check("two stand-ins run", orphans.filter((p) => p.name === STAND_IN).length, 2);
  await w.close(true);
  check("a crash of the window leaves no program behind", (await left(orphans)).map((p) => p.name), []);
} catch (e) {
  count.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
console.log(count.failed ? `${count.failed} of ${count.all} failed` : `all ${count.all} passed`);
process.exit(count.failed ? 1 : 0);
