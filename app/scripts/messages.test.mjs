// When a ready message is sent and when it is only put in the field: `npm run test:page`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { Touch } from "../../panels/terminal/src/touch.ts";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { inTalk, inTerminal, isLast } from "../src/lib/messages/follow.ts";
import { afterLimit, ahead, clock, LATEST, LONGEST_TURN, nextAt, stillReached, whyNot } from "../src/lib/messages/when.ts";
import { faultsOf } from "../../words/faults.mjs";
import { dayWords, M, willWords } from "../src/lib/messages/words.ts";
import { giveTo } from "../src/lib/messages/give.ts";
import { found, readyOf, Untouched, wayOf } from "../src/lib/messages/rules.ts";

const quiet = { way: "terminal", claude: true, runs: true, works: false, waits: false, quiet: true };
const talk = { ...quiet, way: "conversation" };
const way = (stand, text = "Запиши докъде си", sends = true) => {
  const { how, why } = wayOf(stand, text, sends);
  return why ? `${how}: ${why}` : how;
};

test("Enter is pressed in a terminal only where nothing is asked and nothing of his is there", () => {
  assert.equal(way(quiet), "send");
  assert.equal(way({ ...quiet, works: true }), "hold");
  assert.equal(way({ ...quiet, quiet: false }), "put: touched");
  assert.equal(way({ ...quiet, waits: true }), "no: asks");
  assert.equal(way({ ...quiet, waits: true }, "text", false), "no: asks", "also not put over a question");
  assert.equal(way({ ...quiet, claude: false }), "put: codex");
  assert.equal(way({ ...quiet, claude: false, works: true }), "put: codex");
  assert.equal(way({ ...quiet, runs: false }), "no: off");
  assert.equal(way(quiet, "text", false), "put: yours");
  assert.equal(way(quiet, " !dir"), "put: command");
});

test("no state of a terminal but the quiet one gets an Enter", () => {
  const each = [true, false];
  for (const claude of each) for (const runs of each) for (const works of each) for (const waits of each) for (const still of each) for (const sends of each) {
    const { how } = wayOf({ way: "terminal", claude, runs, works, waits, quiet: still }, "text", sends);
    assert.equal(how === "send", claude && runs && !works && !waits && still && sends);
  }
});

test("a conversation gets it at once, on its queue, or in its field beside the question", () => {
  assert.equal(way(talk), "send");
  assert.equal(way({ ...talk, claude: false }), "send");
  assert.equal(way({ ...talk, works: true }), "queue");
  const open = { ...talk, claude: false, deaf: true };
  assert.deepEqual([way(open), way({ ...open, works: true }), way({ ...open, works: true, waits: true })], ["send", "put: turn", "put: asks"], "OpenCode takes nothing in the middle of a turn");
  assert.equal(way({ ...talk, works: true, waits: true }), "put: asks");
  assert.equal(way(talk, "text", false), "put: yours");
  assert.equal(way(talk, "!dir"), "send", "there it is a text as any other");
  assert.equal(way({ ...talk, runs: false }), "no: off");
});

const counts = (touch) => (({ all, enter }) => ({ all, enter }))(touch.now());
/** A terminal and what is known of it. */
function terminal() {
  const known = new Untouched();
  let touch = new Touch();
  const types = (...all) => all.forEach((one) => touch.hears(one));
  return { restarts: () => (touch = new Touch()), types, says: (own) => known.hears(own, touch.now()), is: () => known.is(touch.now()), known };
}

test("what he typed before a turn is gone with it, and what he typed after his Enter is not", () => {
  const t = terminal();
  t.types("1", "\r"); // The question about the folder.
  assert.equal(t.is(), false, "before the program has said anything");
  t.says("open");
  assert.equal(t.is(), false, "a program that was just started may still show a list of its own");
  t.says("works");
  t.says("over");
  assert.equal(t.is(), true);
  t.types("a", "b");
  assert.equal(t.is(), false);
  t.types("\r");
  assert.equal(t.is(), false, "until the turn is heard");
  t.says("works");
  t.says("over");
  assert.equal(t.is(), true);
  t.types("c", "\r", "d");
  t.says("works");
  t.says("over");
  assert.equal(t.is(), false, "the next line was begun before the turn was heard");
});

test("after a new start of the program nothing is known of its field until a turn has ended in it", () => {
  const t = terminal();
  t.says("open");
  t.types(..."twenty letters of his", "\r");
  t.says("works");
  t.says("over");
  assert.equal(t.is(), true);
  t.restarts();
  assert.equal(t.is(), false, "before anything is heard of the new one");
  t.says("over");
  assert.equal(t.is(), false, "the word of the one before");
  t.says("open");
  assert.equal(t.is(), false);
  t.types("h");
  assert.equal(t.is(), false, "fewer than were typed in the one before");
  t.types("\r");
  t.says("works");
  t.says("over");
  assert.equal(t.is(), true);
  t.restarts();
  t.says("works");
  t.says("closed");
  t.says("open");
  assert.equal(t.is(), false);
});

test("a list that he has opened is still there, though he has pressed Enter", () => {
  const t = terminal();
  t.says("works");
  t.says("over");
  assert.equal(t.is(), true);
  t.types("/model", "\r");
  assert.equal(t.is(), false);
  t.types("\x1b[B");
  assert.equal(t.is(), false);
});

test("the answer to a question is no half line, and a half line under a question stays one", () => {
  const t = terminal();
  t.says("open");
  t.types("x", "\r");
  t.says("works");
  t.says("waits");
  t.types("1");
  t.says("works");
  t.says("over");
  assert.equal(t.is(), true);

  t.types("y", "\r");
  t.says("works");
  t.types("half");
  t.says("waits");
  t.types("1");
  t.says("works");
  assert.equal(t.is(), false);
  t.says("over");
  assert.equal(t.is(), false);
  t.types("\r");
  t.says("works");
  t.says("over");
  assert.equal(t.is(), true);
});

test("a question that ends otherwise than by going on leaves a doubt", () => {
  const t = terminal();
  t.says("works");
  t.says("waits");
  t.types("\x1b\x1b");
  t.says("over");
  assert.equal(t.is(), false);
});

test("what the terminal answers by itself is not his, and all that he does is", () => {
  const touch = new Touch();
  for (const own of ["\x1b[?1;2c", "\x1b[>0;276;0c", "\x1b[12;40R", "\x1b[I", "\x1b[O", "\x1b[?2026;2$y", "\x1b[?0u", "\x1b]11;rgb:00/00/00\x07", "\x1bP1$r0m\x1b\\", "\x1b[<64;10;5M", "\x1b[<35;10;5M", ""]) touch.hears(own);
  assert.deepEqual(counts(touch), { all: 0, enter: 0 });
  const his = ["a", "я", "\x1b", "\x1b[A", "\x1b[1;5C", "\x1b[15~", "\x7f", "\x03", "\t", "\x1b\r", "\x1b[200~c R\x1b[201~", "\x1b[<0;10;5M"];
  for (const one of his) touch.hears(one);
  assert.deepEqual(counts(touch), { all: his.length, enter: 0 });
  touch.hears("\r");
  assert.deepEqual(counts(touch), { all: his.length + 1, enter: his.length + 1 });
});

test("a text is found by its name first, then by what is in it", () => {
  const all = [["Преглед", "Запиши какво си видял"], ["Запиши докъде си", "Кратко"], ["Край", "Спри"]].map(([name, text]) => ({ name, text, sends: true }));
  const names = (typed) => found(all, typed).map((one) => one.name);
  assert.deepEqual(names(""), ["Преглед", "Запиши докъде си", "Край"]);
  assert.deepEqual(names("ЗАПИШИ"), ["Запиши докъде си", "Преглед"]);
  assert.deepEqual(names("запиши видял"), ["Преглед"]);
  assert.deepEqual(names("няма"), []);
});

test("what is not a list of texts is not taken for one", () => {
  assert.deepEqual(readyOf([{ name: "a", text: "b", sends: false, later: 1 }]), [{ name: "a", text: "b", sends: false }]);
  assert.deepEqual(readyOf([]), []);
  for (const bad of [null, {}, "x", [null], [{ name: "a", text: "b" }], [{ name: 1, text: "b", sends: true }]]) assert.equal(readyOf(bad), null);
});

/** A terminal in which things happen while the text is on its way. */
function given(happens = {}) {
  const did = [];
  let [typed, rests, turn, waited] = [3, true, 1, 0];
  const at = (when) => happens[when]?.({ types: () => typed++, asks: () => (rests = false), begins: () => turn++ });
  return {
    did,
    paste: async (text) => {
      if (happens.refuses) return happens.refuses;
      did.push(text);
      typed++;
      at("pasted");
      return "pasted";
    },
    enter: () => {
      if (happens.gone) return false;
      did.push("Enter");
      typed++;
      at("entered");
      return true;
    },
    typed: () => typed,
    rests: () => rests,
    turn: () => turn,
    now: () => waited,
    pause: async (ms) => {
      waited += ms;
      if (did.at(-1) === "Enter" && waited > 3000) at("later");
    },
  };
}

test("the text goes with one Enter, and only a turn that begins says that it was taken", async () => {
  for (const [happens, answer] of [[{ entered: (t) => t.begins() }, "sent"], [{ later: (t) => t.begins() }, "sent"], [{}, "unclear"]]) {
    const t = given(happens);
    assert.equal(await giveTo(t, "text"), answer);
    assert.deepEqual(t.did, ["text", "Enter"], "one Enter, whatever is heard after it");
  }
  const command = given();
  assert.equal(await giveTo(command, "/compact"), "sent");
});

test("no Enter when something came between the text and it", async () => {
  for (const happens of [{ pasted: (t) => t.types() }, { pasted: (t) => t.asks() }]) {
    const t = given(happens);
    assert.equal(await giveTo(t, "text"), "put");
    assert.deepEqual(t.did, ["text"]);
  }
  for (const refuses of ["notUnderstood", "notRunning"]) {
    const t = given({ refuses });
    assert.equal(await giveTo(t, "text"), refuses);
    assert.deepEqual(t.did, []);
  }
  assert.equal(await giveTo(given({ gone: true }), "text"), "put");
});

test("every text is there in both languages, and none stands outside words.ts", () => {
  assert.deepEqual(faultsOf(M), []);
  const folder = join(import.meta.dirname, "../src/lib/messages");
  for (const file of readdirSync(folder).filter((name) => name !== "words.ts")) {
    const code = readFileSync(join(folder, file), "utf8").replace(/<!--[^]*?-->|\/\*[^]*?\*\/|(^|\s)\/\/.*/g, "");
    assert.doesNotMatch(code, /[Ѐ-ӿ]/, file);
  }
});

const WHY = "not gone";
/** What one of several is said to do, after each word that is heard of its conversation. */
function talkSays(from, ...heard) {
  const all = [];
  let now = from;
  for (const [turn, more = {}] of heard) {
    now = inTalk(now, { alive: true, turn, waits: false, last: null, ...more }, WHY);
    all.push(now.step);
  }
  return all;
}

test("in a conversation the turn before and its own are told apart", () => {
  const done = { last: "done" };
  assert.deepEqual(talkSays({ step: "given", was: null }, [null, done], ["asked"], ["works"], ["works", { waits: true }], ["works"], [null, done]), ["given", "works", "works", "asks", "works", "done"]);
  const queued = { step: "waiting", was: "works" };
  assert.deepEqual(talkSays(queued, ["works"], [null, done], ["asked"], ["works"], [null, done]), ["waiting", "waiting", "works", "works", "done"]);
  assert.deepEqual(talkSays(queued, ["asked"], [null, { last: "interrupted" }]), ["works", "stopped"], "the end between the two was not heard");
  assert.deepEqual(talkSays({ step: "waiting", was: "asked" }, ["asked"], ["works"], ["asked"]), ["waiting", "waiting", "works"]);
  for (const last of ["interrupted", "failed", "lost"]) assert.deepEqual(inTalk(queued, { alive: true, turn: null, waits: false, last }, WHY), { step: "not", why: WHY });
  assert.deepEqual(inTalk(queued, { alive: false, turn: null, waits: false, last: null }, WHY), { step: "not", why: WHY });
  assert.equal(inTalk({ step: "works" }, { alive: false, turn: "works", waits: false, last: null }, WHY).step, "ended");
});

test("in a terminal an end counts only when it is another one than before", () => {
  const says = (now, own, end, stopped = false) => inTerminal(now, { own, end, stopped }).step;
  const given = { step: "given", was: "over 1" };
  assert.equal(says(given, "over", "over 1"), "given");
  assert.equal(says(given, "open", ""), "given");
  assert.equal(says(given, "works", ""), "works");
  assert.equal(says(given, "over", "over 2"), "done", "a turn too short to be seen at work");
  const works = { step: "works", was: "over 1" };
  assert.equal(says(works, "waits", ""), "asks");
  assert.equal(says({ step: "asks" }, "works", ""), "works");
  assert.equal(says(works, "over", "over 2"), "done");
  assert.equal(says(works, "over", "over 2", true), "stopped");
  assert.equal(says(works, "failed", "failed 2"), "failed");
  for (const own of ["closed", "open", null]) assert.equal(says(works, own, ""), "ended");
  assert.equal(says({ step: "waiting", was: "over 1" }, "works", ""), "waiting", "who holds it tells when it goes");
});

test("what is over stays as it was, also when he goes on in the session", () => {
  for (const step of ["done", "stopped", "failed", "ended", "put", "unclear", "not"]) {
    const now = { step };
    assert.ok(isLast(step));
    assert.equal(inTalk(now, { alive: true, turn: "works", waits: true, last: null }, WHY), now);
    assert.equal(inTerminal(now, { own: "works", stopped: false, end: "" }), now);
  }
});

test("an hour is the next time that the clock shows it", () => {
  const now = new Date(2026, 11, 31, 22, 40, 30);
  assert.deepEqual(nextAt("23:15", now), new Date(2026, 11, 31, 23, 15));
  assert.deepEqual(nextAt("03:15", now), new Date(2027, 0, 1, 3, 15));
  assert.deepEqual(nextAt("22:40", now), new Date(2027, 0, 1, 22, 40), "the minute that has begun is over");
  for (const no of ["", "3:15", "24:00", "12:60", "12:00:00"]) assert.equal(nextAt(no, now), null, no);
  assert.equal(clock(new Date(2027, 0, 1, 3, 5).getTime()), "03:05");
  const then = nextAt("03:15", now);
  assert.deepEqual([dayWords(now, now), dayWords(then, now), willWords(then, "03:15", now)], ["днес", "утре, 1 януари", "На 1 януари в 03:15 ще се изпрати:"]);
});

const AT_HOUR = { lateBy: 0, turn: false, slept: false, other: false, paysOn: false, allowed: false, endedBadly: false };
const TURN = { ...AT_HOUR, turn: true };
const [ASKS, OFF] = [{ how: "put", why: "asks" }, { how: "no", why: "off" }];

test("at its hour a message goes only where it would go by a press, and not too late", () => {
  const send = { how: "send" };
  assert.equal(whyNot(send, AT_HOUR), null);
  assert.equal(whyNot(send, { ...AT_HOUR, lateBy: LATEST }), null);
  assert.equal(whyNot(send, { ...AT_HOUR, lateBy: LATEST + 1 }), "late");
  assert.equal(whyNot(send, { ...AT_HOUR, slept: true }), "late");
  assert.equal(whyNot(send, { ...AT_HOUR, other: true }), "other");
  // Also while its turn goes on: at the end of it, it would be paid just the same.
  for (const way of [send, { how: "hold" }, { how: "put", why: "touched" }]) assert.equal(whyNot(way, { ...AT_HOUR, paysOn: true }), "pays");
  for (const way of [send, { how: "queue" }]) assert.equal(whyNot(way, { ...AT_HOUR, allowed: true }), "allowed");
  assert.equal(whyNot({ how: "put", why: "turn" }, AT_HOUR), "turn", "OpenCode takes it only after its turn");
  assert.equal(whyNot(send, { ...AT_HOUR, endedBadly: true }), null, "a turn that was over before the hour");
  const no = [
    [OFF, "off"], [{ how: "no", why: "asks" }, "asks"], [ASKS, "asks"],
    [{ how: "put", why: "touched" }, "doubt"], [{ how: "put", why: "codex" }, "doubt"], [{ how: "put", why: "command" }, "doubt"],
  ];
  for (const [way, why] of no) assert.equal(whyNot(way, AT_HOUR), why, JSON.stringify(way));
});

test("in the middle of a turn it waits for the end, at most half an hour, and not over a sleep", () => {
  for (const way of [{ how: "queue" }, { how: "hold" }, { how: "no", why: "occupied" }]) {
    assert.equal(whyNot(way, AT_HOUR), "turn");
    assert.equal(whyNot(way, { ...TURN, lateBy: LONGEST_TURN }), "turn");
    assert.equal(whyNot(way, { ...TURN, lateBy: LONGEST_TURN + 1 }), "long");
    assert.equal(whyNot(way, { ...TURN, slept: true }), "late");
    assert.equal(whyNot(way, { ...TURN, other: true }), "other");
  }
  assert.equal(whyNot(ASKS, TURN), "turn", "its turn goes on after his answer");
  assert.equal(whyNot({ how: "send" }, { ...TURN, lateBy: LONGEST_TURN }), null);
  assert.equal(whyNot({ how: "send" }, { ...TURN, lateBy: LONGEST_TURN + 1 }), "long");
  assert.equal(whyNot({ how: "send" }, { ...TURN, endedBadly: true }), "ended");
  assert.equal(whyNot(OFF, TURN), "off");
});

test("a limit is offered only when its beginning is told and ahead, and a newer word that it is reached stops it", () => {
  const now = 1_000_000_000;
  const one = (minutes, inSeconds, more = {}) => ({ minutes, used: 50, near: null, resetsAt: inSeconds === null ? null : now / 1000 + inSeconds, at: now, ...more });
  const all = [one(10_080, 5000), one(300, 60), one(60, -1), one(30, null)];
  assert.deepEqual(ahead(all, now).map((l) => l.minutes), [300, 10_080]);
  assert.equal(afterLimit(all[1]), now + 120_000);
  assert.equal(stillReached(all, 300, now), false);
  assert.equal(stillReached([one(300, 60, { near: "reached" })], 300, now), true);
  assert.equal(stillReached([one(300, 60, { used: 100 })], 300, now), true);
  assert.equal(stillReached([one(300, -60, { near: "reached" })], 300, now), false, "of the window that is over");
  assert.equal(stillReached([one(10_080, 60, { near: "reached" })], 300, now), false, "another limit is said by the program at the sending");
});
