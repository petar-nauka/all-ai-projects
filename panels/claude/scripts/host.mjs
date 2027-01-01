// What the window decides about a conversation, in the built trial window: `npm run trial:host`. The
// number that it has for one that was in a terminal, the check of the account before each start, and its
// own words. The window is real; Claude Code is played by the stand-in, and the box „Акаунтът е
// потвърден“ plays the check. With a folder as an argument the pictures are kept there.
import { resolve } from "node:path";
import { counter, hands, played } from "./hands.mjs";
import { family, left, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const { count, check } = counter();
const STAND_IN = "desk-claude-stand-in.exe";
/** As in trial/src-tauri/src/plays.rs. */
const IN_A_TERMINAL = "00000000-0000-4000-8000-00000000000c";
const FIRST = "Това е проба:";

let w;
try {
  w = await open(pictures);
  const h = hands(w);
  const tick = async (id, on) => {
    if ((await w.js(`document.querySelector("#${id}").checked`)) !== on) await w.click(`#${id}`);
  };
  /** The state in the line of the window, which has it instead of the head of the panel. */
  const state = (words) => w.until(`document.querySelector("[data-own=state]")?.innerText===${JSON.stringify(words)}`);
  const running = () => played(w).map((p) => p.name);
  await tick("own", true);

  console.log("The words of the window before the first message");
  const echo = await h.begin("echo");
  await h.appears("[data-is=trust]");
  check("they stand there while the folder is asked about", (await h.text("[data-is=first]")).startsWith(FIRST));
  await w.picture("host-1-first");
  await h.press("trust-yes");
  await h.ready();
  check("and when one can write", [(await h.text("[data-is=first]")).startsWith(FIRST), await h.has(".list [data-is=first]")], [true, true]);
  await h.say("здравей");
  await h.last(echo, "done");
  check("after the first message they are gone", await h.has("[data-is=first]"), false);
  await tick("own", false);
  await h.begin("echo", "");
  check("a panel that was given none has none", await h.has("[data-is=first]"), false);
  await tick("own", true);

  console.log("A login that is refused");
  const login = await h.begin("login", "здравей");
  await h.last(login, "failed");
  check("where the window checks the account, its words stand in the card", await h.text("[data-problem=login]"), "Claude Code няма вход в акаунта. Виж проверката на акаунта над разговора.");
  await w.picture("host-2-login");
  await tick("own", false);
  await w.until(`document.querySelector("[data-problem=login]").innerText.includes("в терминал")`);
  check("and without them the panel has its own", (await h.text("[data-problem=login]")).includes("Влез през сесия на Claude Code в терминал"));
  await tick("own", true);

  console.log("The check of the account before a start");
  const before = running().length;
  await tick("confirmed", false);
  const account = await h.begin("echo");
  await h.appears("[data-problem=account]");
  await state("Акаунтът не е потвърден");
  check("nothing is started and nothing was sent", [running().length, h.sent(account).length, await h.has(".panel[data-ready=true]")], [before, 0, false]);
  check("the card says why, and the button is there again", [(await h.text("[data-problem=account]")).startsWith("Акаунтът на тази сесия не е потвърден"), await h.text("[data-do=go-on]")], [true, "Пусни"]);
  await w.picture("host-3-account");
  await h.press("go-on");
  await h.appears("[data-problem=account]");
  check("a second press asks again and starts nothing", running().length, before);
  await tick("confirmed", true);
  await h.press("go-on");
  await h.ready();
  check("with the yes the stand-in starts, and the card is gone", [running().length, await h.has("[data-problem=account]")], [before + 1, false]);
  await h.say("вече може");
  await h.last(account, "done");
  await w.click("[data-own=end]");
  await h.press("end-yes");
  await state("Спрян оттук");
  await tick("confirmed", false);
  await w.click("[data-own=go-on]");
  await state("Акаунтът не е потвърден");
  check("the button of the window asks too, and what is read stays", [running().length, (await h.text(".list")).includes("вече може")], [before, true]);
  await tick("confirmed", true);
  await w.click("[data-own=go-on]");
  await h.ready();
  await h.reads("върна разговора");
  check("and goes on with the same conversation", h.messages(account), ["вече може"]);

  console.log("A conversation that was in a terminal alone");
  const known = await h.begin("known");
  await h.appears("[data-do=go-on]");
  check("it waits for a press, and says that nothing of it is here", [await h.text("[data-do=go-on]"), (await h.text("[data-is=earlier]")).includes("Тук няма запазен текст"), h.sent(known).length], ["Продължи", true, 0]);
  await h.press("go-on");
  await h.ready();
  await h.appears("[data-is=unseen]");
  check("that Claude remembers what is not seen is said", await h.all("[data-is=unseen]"), ["Разговорът продължава. Казаното в него досега не се вижда тук, но Claude Code го помни."]);
  check("nothing is said of a number of turns", (await h.text(".list")).includes("върна разговора"), false);
  await h.say("какво говорихме");
  await h.last(known, "done");
  check("it is the conversation of the terminal", (await h.standing(known)).conversation, IN_A_TERMINAL);
  await w.picture("host-4-known");
  await w.click("[data-own=end]");
  await h.press("end-yes");
  await state("Спрян оттук");
  check("it can go on after an end", await h.has("[data-own=go-on]"));

  console.log("Another conversation that began in the terminal");
  const another = await h.begin("another", "първият");
  await h.last(another, "done");
  const number = (await h.standing(another)).conversation;
  await w.click("#terminal");
  await h.appears("[data-is=in-terminal]");
  await w.click("#terminal");
  await h.appears("[data-is=unseen]");
  check("what was read stays, and what follows is told as another one", [(await h.text(".list")).includes("първият"), await h.all("[data-is=unseen]"), (await h.all("[data-is=handed]")).length], [true, ["Оттук нататък разговорът е друг, започнат в терминала. Claude не помни написаното над този ред, а казаното в терминала не се вижда тук."], 1]);
  await w.picture("host-5-another");
  await w.click("[data-own=go-on]");
  await h.ready();
  await h.say("вторият");
  await h.last(another, "done");
  check("the one of the terminal goes on, not the first", [(await h.standing(another)).conversation, number === IN_A_TERMINAL], [IN_A_TERMINAL, false]);

  check("every program that was started is the stand-in", [...new Set(running())], [STAND_IN]);
  check("no error on the page", w.problems, []);
  const everyone = family(w.pid);
  await w.close();
  check("nothing of the window is left", await left(everyone), []);
} catch (e) {
  count.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
console.log(count.failed ? `${count.failed} of ${count.all} failed` : `all ${count.all} passed`);
process.exit(count.failed ? 1 : 0);
