// Who approves: the person, or Claude Code by itself. `npm run trial:who`. The window is real; Claude
// Code is played by the stand-in, and that its answers have this form was read on a page and not seen.
// With a folder as an argument the pictures of the window are kept there.
import { resolve } from "node:path";
import { colours } from "../../terminal/scripts/colours.mjs";
import { counter, hands, played } from "./hands.mjs";
import { left, family, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const { count, check } = counter();

let w;
try {
  w = await open(pictures);
  let h = hands(w);
  const shown = async (name) => {
    if (!pictures) return;
    const c = colours(w, check);
    for (const theme of ["dark", "light"]) {
      await c.choose("modern", theme);
      await w.picture(`${name}-${theme}`);
    }
  };
  const line = () => h.text("[data-do=who]");
  const pick = async (who) => {
    await h.press("who");
    await w.click(`[data-menu=who] [data-who="${who}"]`);
  };
  /** The modes that this one was asked for, in their order. */
  const modes = (n) => h.sent(n).filter((m) => m.request?.subtype === "set_permission_mode").map((m) => m.request.mode);
  const written = (n) => h.messages(n);

  console.log("A new session: the person approves");
  const who = await h.begin("who", "");
  check("„ти“ stands there from the first moment", [await line(), await h.has("[data-do=who] .warn")], ["Разрешава: ти ▾", false]);
  await h.say("works");
  await h.appears("[data-request]");
  check("a file is asked about, and meanwhile the choice cannot be changed", await w.js(`document.querySelector("[data-do=who]").disabled`));
  await h.press("accept");
  await h.last(who, "done");
  await h.ready();
  await h.press("who");
  await h.appears("[data-menu=who]");
  check("two answers with a sentence under each, and „ти“ is chosen", [await h.all("[data-menu=who] [data-row] b"), (await h.all("[data-menu=who] [data-row] small")).map((s) => s.length > 40), await w.js(`[...document.querySelectorAll("[data-menu=who] [data-row]")].map(e=>e.getAttribute("aria-checked"))`)], [["ти", "Claude сам"], [true, true], ["true", "false"]]);
  await shown("who-1-menu");
  await w.key("Escape", "Escape", 27);
  check("Esc changes nothing", [await line(), modes(who)], ["Разрешава: ти ▾", []]);

  console.log("Claude by itself, in the same conversation");
  await pick("claude");
  await h.reads("Claude сам", "[data-do=who]");
  await h.ready();
  check("the line looks different", [await line(), await h.has("[data-do=who] .warn")], ["Разрешава: Claude сам ▾", true]);
  check("asked for in the running program", [modes(who), played(w).length], [["auto"], 1]);
  await h.say("works");
  await h.reads("Written.");
  await h.last(who, "done");
  check("a file is written without a question", [await h.has("[data-request]"), h.answers(who).length], [false, 1]);
  await h.say("allow");
  await h.appears("[data-request]");
  check("what it still asks is the card that is known, and waits", [(await h.text("[data-request]")).includes("trial.txt"), h.answers(who).length], [true, 1]);
  await shown("who-2-by-itself");
  await h.press("decline");
  await h.last(who, "done");
  await h.ready();
  await h.say("blocked");
  await h.appears("[data-is=blocked]");
  await h.last(who, "done");
  check("what Claude Code stopped by itself is said, and why", await h.text("[data-is=blocked]"), "Claude Code сам спря това, защото проверката му го сметна за рисково: Bash. Думите му: It would overwrite the history of others.");
  await shown("who-3-blocked");

  console.log("And back");
  await h.ready();
  await pick("person");
  await h.reads("ти", "[data-do=who]");
  await h.ready();
  await h.say("works");
  await h.appears("[data-request]");
  check("again it asks", [await line(), modes(who)], ["Разрешава: ти ▾", ["auto", "manual"]]);
  await h.press("accept");
  await h.last(who, "done");
  await h.ready();
  await pick("claude");
  await h.reads("Claude сам", "[data-do=who]");
  await h.ready();

  console.log("A plan, and what works in the background");
  await h.say("plans");
  await h.reads("прави само план", "[data-do=who]");
  await h.last(who, "done");
  await h.ready();
  check("the mode that only plans is shown, and nothing is stopped for it", [await line(), await h.has("[data-problem]")], ["Разрешава: Claude сам, прави само план ▾", false]);
  await shown("who-7-plan");
  await h.say("plan-over");
  await w.until(`!document.querySelector("[data-is=plans]")`);
  await h.last(who, "done");
  await h.ready();
  await h.press("who");
  await h.appears("[data-menu=who]");
  check("nothing is said of the background while nothing works there", await h.has("[data-is=behind]"), false);
  await w.key("Escape", "Escape", 27);
  await h.say("background");
  await h.last(who, "done");
  await h.ready();
  await h.press("who");
  await h.appears("[data-is=behind]");
  check("before the press it is said what will stop", await h.text("[data-menu=who] [data-who=person] [data-is=behind]"), "Claude още работи по нещо във фонов режим. С „ти“ то спира: Claude Code се пуска отново в същия разговор.");
  await shown("who-8-behind");
  const programs = played(w).length;
  await w.click("[data-menu=who] [data-who=person]");
  await h.appears("[data-is=cut]");
  await h.ready();
  check("another program goes on in the same conversation, and it is said", [await line(), played(w).length, modes(who).at(-1)], ["Разрешава: ти ▾", programs, "auto"]);
  await h.say("works");
  await h.appears("[data-request]");
  await h.press("accept");
  await h.last(who, "done");
  await h.ready();
  await pick("claude");
  await h.reads("Claude сам", "[data-do=who]");
  await h.ready();

  console.log("A mode that is never named, and a new folder");
  const unnamed = await h.begin("whounnamed", "здравей");
  await h.last(unnamed, "done");
  await h.appears("[data-is=unnamed]");
  check("one quiet line says it, and it goes on", [await h.text("[data-is=unnamed]"), await h.has("[data-problem]")], ["Claude Code не каза в какъв режим работи. Поискано е „ти“, но той не го потвърди.", false]);
  await h.begin("trust");
  await h.appears("[data-is=trust]");
  check("the question about a folder promises what is so with „ти“", (await h.text("[data-is=trust] [data-is=who]")).startsWith("Когато Claude Code поиска разрешение за нещо, въпросът пак идва при теб."));
  await h.press("trust-no");
  await h.goes("[data-is=trust]");
  await pick("claude");
  await h.press("go-on");
  await h.appears("[data-is=trust]");
  check("and with „Claude сам“", (await h.text("[data-is=trust] [data-is=who]")).startsWith("За тази сесия е избрано „Claude сам“"));
  await shown("who-9-folder");
  await h.press("trust-no");

  console.log("Refused in a conversation");
  const not = await h.begin("whonot", "здравей");
  await h.last(not, "done");
  await h.ready();
  await pick("claude");
  await h.appears("[data-is=still-asks]");
  check("it is said, and the person approves as before", [(await h.text("[data-is=still-asks]")).includes("auto mode unavailable for this model"), await line(), await h.has(".panel[data-ready=true]")], [true, "Разрешава: ти ▾", true]);

  console.log("Refused at the start");
  await h.press("end");
  await h.press("end-yes");
  await h.state("Спрян оттук");
  await pick("claude");
  check("at rest it is chosen for the next start, and starts nothing", [await line(), await w.js(`desk.standing().find(c=>c.place==="trial-${not}").server.stage`)], ["Разрешава: Claude сам ▾", "ended"]);
  const before = written(not).length;
  await h.press("go-on");
  await h.appears("[data-problem=notByItself]");
  await h.able("[data-do=who-person]");
  check("nothing was sent, and nothing can be", [written(not).length, await h.has(".panel[data-ready=true]"), await h.text("[data-is=state]")], [before, false, "Избери кой разрешава"]);
  check("only the two answers go on, no third button above", [await h.all("[data-problem=notByItself] button"), await h.has("[data-do=go-on]")], [["Продължи с „ти“", "Опитай пак с „Claude сам“"], false]);
  await shown("who-4-refused");
  await h.press("who-person");
  await h.ready();
  check("with „ти“ it goes on in the same conversation", [await line(), await h.has("[data-problem]")], ["Разрешава: ти ▾", false]);
  await h.say("works");
  await h.appears("[data-request]");

  console.log("Left because of the model");
  const model = await h.begin("whomodel", "здравей");
  await h.last(model, "done");
  await h.ready();
  await pick("claude");
  await h.reads("Claude сам", "[data-do=who]");
  await h.ready();
  await h.say("/model haiku");
  await h.appears("[data-problem=mode]");
  check("it is ended and said, with two answers", [(await h.text("[data-problem=mode]")).startsWith("Claude Code вече не работи в режима „Claude сам“"), await h.all("[data-problem=mode] button")], [true, ["Продължи с „ти“", "Опитай пак с „Claude сам“"]]);
  await h.press("who-claude");
  await h.appears("[data-problem=notByItself]");
  await h.press("who-person");
  await h.ready();
  await h.say("още");
  await h.last(model, "done");
  await h.reads("haiku", "[data-is=model]");
  check("the model that was asked for is there", await line(), "Разрешава: ти ▾");

  console.log("No answer at all");
  const late = await h.begin("wholate", "");
  await pick("claude");
  await w.until(`document.querySelector(".panel[data-ready=false]")`);
  check("until it is confirmed nothing can be sent", await w.js(`document.querySelector("[data-do=who]").disabled`));
  await h.appears("[data-problem=late]");
  await shown("who-5-late");
  check("after some seconds it is said why", (await h.text("[data-problem=late]")).includes("още не е потвърдил кой разрешава"));
  check("with the same two answers", await h.all("[data-problem=late] button"), ["Продължи с „ти“", "Опитай пак с „Claude сам“"]);
  await h.press("who-claude");
  await h.goes("[data-problem=late]");
  await h.appears("[data-problem=late]");
  check("tried again it waits again, and is asked for anew", [modes(late), written(late)], [["auto", "auto"], []]);
  await h.press("who-person");
  await h.ready();
  check("„ти“ starts it again", [await line(), written(late)], ["Разрешава: ти ▾", []]);

  console.log("After a closing");
  const everyone = family(w.pid);
  const { place } = w;
  const { keys } = h;
  check("no error on the page", w.problems, []);
  await w.close(false, true);
  check("no program is left", await left(everyone), []);
  w = await open(pictures, place, { DESK_CLAUDE_TRIAL_FRESH: "" });
  h = hands(w);
  for (const [n, key] of keys) h.keys.set(n, key);
  await h.go(who);
  await h.appears("[data-is=from]");
  check("„Claude сам“ is seen before anything starts", [await line(), await h.has("[data-do=who] .warn"), played(w).length], ["Разрешава: Claude сам ▾", true, 0]);
  await shown("who-6-after");
  await h.go(not);
  await h.appears("[data-is=from]");
  check("and „ти“ where it was chosen last", await line(), "Разрешава: ти ▾");
  await h.go(who);
  await h.press("go-on");
  await h.ready();
  check("it goes on as it was chosen, confirmed anew", [await line(), modes(who).at(-1)], ["Разрешава: Claude сам ▾", "auto"]);
  check("no error on the page after it", w.problems, []);
  await w.close();
} catch (e) {
  count.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
console.log(count.failed ? `${count.failed} of ${count.all} failed` : `all ${count.all} passed`);
process.exit(count.failed ? 1 : 0);
