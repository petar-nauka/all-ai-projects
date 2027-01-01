// A message goes once or not at all: the played cases of what may come between its hour and its going.
import assert from "node:assert/strict";
import { test } from "node:test";
import { Shelf } from "../src/lib/messages/shelf.ts";
import { Timetable } from "../src/lib/messages/timetable.ts";

const HOUR = 1_000_000;
const MINUTE = 60_000;
const OF = { conversation: "one", account: "claude-personal", provider: "anthropic", payment: "subscription" };
const SEND = { how: "send" };

/** Every wait is a turn of the event loop, and the clock goes only by the beats. */
const tick = () => new Promise((done) => setImmediate(done));
const ticks = async (n) => {
  for (let i = 0; i < n; i++) await tick();
};
/** All that happens in one beat is over before the next. */
const BEAT = 30;

function desk(more = {}) {
  const d = {
    time: HOUR - 10_000, given: [], disk: [], stayed: [], told: [], beats: 0,
    fails: () => false,
    of: { ...OF }, way: () => SEND, paysOn: false, allowed: false, bad: false, reached: false, there: () => true,
    /** Runs while the program takes a message. */
    during: async () => {},
    /** Runs while the disk writes. */
    writes: async () => {},
    /** Runs at each beat. */
    beat: () => {},
    slept: 0, others: () => false,
    ...more,
  };
  d.all = new Map();
  d.shelf = new Shelf(d.all, async (list) => {
    await d.writes(list);
    await tick();
    if (d.fails(list)) throw new Error("disk");
    d.disk = structuredClone(list);
  });
  d.table = new Timetable(d.shelf, {
    now: () => d.time,
    rest: async (ms) => {
      d.time += ms;
      d.beat(++d.beats);
      if (d.beats > 2000) throw new Error("it never ends");
      await ticks(BEAT);
    },
    there: (id) => d.there(id),
    belongs: async () => (await tick(), d.of && { ...d.of }),
    way: (id) => d.way(id),
    paysOn: () => d.paysOn,
    allowed: () => d.allowed,
    endedBadly: () => d.bad,
    stillReached: async () => d.reached,
    give: async (id, text) => {
      d.given.push(`${id}: ${text}`);
      d.at ??= d.time;
      // As it stands on the disk in this moment.
      d.goneAtGiving = d.disk.find((one) => one.session === id)?.goes;
      await d.during(id);
      return d.became ?? "sent";
    },
    stayed: (one) => d.stayed.push(`${one.session}: ${one.why}`),
    refused: (id, e) => d.told.push(`${id}: ${e.message}`),
  });
  d.set = (session, text = "text", at = HOUR, rest = {}) => d.shelf.set(session, () => ({ session, text, at, of: { ...OF }, ...rest }));
  d.run = () => d.table.run(d.others, () => d.slept++);
  d.why = (id = 1) => d.all.get(id)?.why;
  return d;
}

test("at its hour it goes once, and it stands on the disk as gone before that", async () => {
  const d = desk();
  await d.set(1);
  await d.run();
  assert.deepEqual([d.given, d.goneAtGiving, d.disk, d.all.size, d.at - HOUR], [["1: text"], true, [], 0, 0]);
});

test("while one is on its way another is set: none goes twice", async () => {
  const d = desk();
  let once = false;
  d.during = async () => {
    if (once) return;
    once = true;
    await d.set(3, "C", HOUR + MINUTE);
    void d.run();
    await ticks(50);
  };
  await d.set(1, "A");
  await d.set(2, "B");
  await d.run();
  assert.deepEqual(d.given.sort(), ["1: A", "2: B", "3: C"]);
});

test("sent, and the disk refuses to take it off: it does not go again", async () => {
  const d = desk();
  d.fails = () => d.given.length > 0;
  await d.set(1);
  await d.run();
  await d.run();
  assert.deepEqual([d.given, d.all.size, d.told], [["1: text"], 0, ["1: disk"]]);
  // After a closing it is not known, and it stands so on the disk.
  assert.equal(d.disk[0].goes, true);
});

test("when it cannot be written that it goes, it does not go, and it says so", async () => {
  const d = desk();
  await d.set(1);
  d.fails = () => true;
  await d.run();
  assert.deepEqual([d.given, d.why(), d.stayed], [[], "unwritten", ["1: unwritten"]]);
});

test("taken away while another is on its way", async () => {
  const d = desk();
  await d.set(1, "A");
  await d.set(2, "B");
  d.writes = async () => {
    if (d.given.length || !d.all.has(2)) return;
    d.writes = async () => {};
    void d.shelf.drop(2);
  };
  await d.run();
  assert.deepEqual([d.given, d.disk], [["1: A"], []]);
});

test("taken away in every moment before it goes, it does not go; after it, it goes once", async () => {
  // At the n-th step of anything that is waited for.
  for (let n = 0; n < 60; n++) {
    const d = desk();
    await d.set(1);
    const run = d.run();
    await ticks(n);
    const before = d.given.length;
    await d.shelf.drop(1);
    await run;
    assert.equal(d.given.length, before, `at step ${n}`);
    assert.deepEqual([d.disk, d.all.size], [[], 0]);
  }
});

test("changed in every moment before it goes, the old text does not go, and the new one goes once", async () => {
  for (let n = 0; n < 60; n++) {
    const d = desk();
    await d.set(1, "old");
    const run = d.run();
    await ticks(n);
    const before = d.given.length;
    await d.set(1, "new", HOUR + 3 * MINUTE);
    await run;
    await d.run();
    assert.deepEqual(d.given, [...Array(before).fill("1: old"), "1: new"], `at step ${n}`);
    assert.deepEqual(d.disk, []);
  }
});

test("a change that the disk refuses leaves the old one, and it goes", async () => {
  const d = desk();
  await d.set(1, "old");
  d.fails = (list) => list.some((one) => one.text === "new");
  await assert.rejects(d.set(1, "new"));
  await d.run();
  assert.deepEqual(d.given, ["1: old"]);
});

test("„Изпрати сега“ pressed twice sends once, and what is not taken stays with why it did not go", async () => {
  for (const later of [0, 1, 3]) {
    const d = desk();
    await d.set(1, "text", HOUR, { why: "asks" });
    const first = d.table.now(1);
    await ticks(later);
    await Promise.all([first, d.table.now(1)]);
    assert.deepEqual([d.given, d.all.size], [["1: text"], 0]);
  }
  const d = desk({ became: { no: "asks" } });
  await d.set(1, "text", HOUR, { why: "asks" });
  await d.table.now(1);
  assert.deepEqual([d.why(), d.all.get(1).goes], ["asks", undefined]);
  d.fails = () => true;
  await assert.rejects(d.table.now(1));
  assert.deepEqual([d.given.length, d.why()], [1, "asks"], "not written, not sent");
});

test("another conversation, account or way of paying, also one that has no number now", async () => {
  for (const of of [{ conversation: "two" }, { conversation: null }, { account: "claude-work" }, { payment: "prepaid" }, { provider: { other: "Ollama" } }]) {
    const d = desk();
    await d.set(1);
    Object.assign(d.of, of);
    await d.run();
    assert.deepEqual([d.given, d.why()], [[], "other"], JSON.stringify(of));
  }
  const d = desk({ of: null });
  await d.set(1);
  await d.run();
  assert.deepEqual([d.given, d.why()], [[], "refused"], "it cannot be read");
});

test("another conversation while the disk writes that it goes", async () => {
  const d = desk();
  await d.set(1);
  d.writes = async (list) => void (list[0]?.goes && (d.of.conversation = "two"));
  await d.run();
  assert.deepEqual([d.given, d.why(), d.stayed], [[], "other", ["1: other"]]);
});

test("set before the first word of a conversation, it belongs to the number that comes first", async () => {
  const none = { of: { ...OF, conversation: null } };
  const at = HOUR + MINUTE;
  for (const [then, given] of [[() => {}, 1], [(n) => n === 3 && (d.of.conversation = "one"), 1], [(n) => (n === 3 ? (d.of.conversation = "one") : n === 6 && (d.of.conversation = "two")), 0]]) {
    var d = desk({ of: { ...OF, conversation: null } });
    d.beat = then;
    await d.set(1, "text", at, none);
    await d.run();
    assert.equal(d.given.length, given);
  }
});

test("in the middle of a turn it waits for its end, and goes once after it", async () => {
  const d = desk();
  d.way = () => (d.time < HOUR + 10 * MINUTE ? { how: "queue" } : SEND);
  await d.set(1);
  d.beat = () => d.time > HOUR + MINUTE && assert.equal(d.all.get(1)?.turn ?? true, true);
  await d.run();
  assert.deepEqual([d.given, d.disk], [["1: text"], []]);
  assert.ok(d.time - HOUR >= 10 * MINUTE && d.time - HOUR < 11 * MINUTE);
});

test("a turn that begins while the disk writes: it waits again", async () => {
  const d = desk();
  let works = 0;
  d.way = () => (works-- > 0 ? { how: "hold" } : SEND);
  d.writes = async (list) => void (list[0]?.goes && d.time < HOUR + 1000 && (works = 3));
  await d.set(1);
  await d.run();
  assert.deepEqual([d.given, d.disk], [["1: text"], []]);
});

test("a turn of more than half an hour, one that fails, and a sleep in the middle of it", async () => {
  const works = { how: "hold" };
  const long = desk({ way: () => works });
  await long.set(1);
  await long.run();
  assert.deepEqual([long.given, long.why()], [[], "long"]);

  const fails = desk();
  fails.way = () => (fails.time < HOUR + MINUTE ? works : ((fails.bad = true), SEND));
  await fails.set(1);
  await fails.run();
  assert.deepEqual([fails.given, fails.why()], [[], "ended"]);

  const sleeps = desk();
  sleeps.beat = (n) => n === 6 && (sleeps.time += 5 * MINUTE);
  sleeps.way = () => (sleeps.beats < 6 ? works : SEND);
  await sleeps.set(1);
  await sleeps.run();
  assert.deepEqual([sleeps.given, sleeps.why(), sleeps.slept], [[], "late", 1]);
});

test("a sleep before the hour changes nothing, and one over it does", async () => {
  for (const [sleep, given] of [[MINUTE, 1], [21 * MINUTE, 0]]) {
    const d = desk({ beat: (n) => n === 2 && (d.time += sleep) });
    await d.set(1, "text", HOUR + 20 * MINUTE);
    await d.run();
    assert.deepEqual([d.given.length, d.why()], [given, given ? undefined : "late"]);
  }
});

test("those that wait for the end of a turn are told of a sleep, also when none waits for an hour", async () => {
  const d = desk({ beat: (n) => n === 3 && (d.time += MINUTE) });
  d.others = () => d.slept === 0;
  await d.run();
  assert.equal(d.slept, 1);
  assert.equal(d.table.watch()(), false);
});

test("a limit that is still reached, and a session that is gone", async () => {
  const d = desk({ reached: true });
  await d.set(1, "text", HOUR, { limit: { minutes: 300 } });
  await d.set(2, "text");
  d.there = (id) => id !== 2;
  await d.run();
  assert.deepEqual([d.given, d.why(), d.all.has(2)], [[], "limit", false]);
});

test("a new one that he sets while the last is being given is kept, and goes at its own hour", async () => {
  for (let n = 0; n < 20; n++) {
    const d = desk({ during: () => ticks(6) });
    await d.set(1, "old");
    const run = d.run();
    while (!d.given.length) await tick();
    await ticks(n);
    await d.set(1, "new", HOUR + 3 * MINUTE);
    await run;
    await d.run();
    assert.deepEqual([d.given, d.disk], [["1: old", "1: new"], []], `at step ${n}`);
  }
});

test("the old one does not go while it is asked to whom the new one belongs", async () => {
  const d = desk();
  await d.set(1, "old");
  const run = d.run();
  const set = d.shelf.set(1, async () => (await ticks(3 * BEAT), { session: 1, text: "new", at: HOUR + MINUTE, of: { ...OF } }));
  await Promise.all([run, set]);
  await d.run();
  assert.deepEqual(d.given, ["1: new"]);
});

test("one that is slow to be given holds no other back", async () => {
  const d = desk();
  // Four minutes and more.
  d.during = async (id) => void (id === 1 && (await ticks(50 * BEAT)));
  await d.set(1, "A");
  await d.set(2, "B", HOUR + MINUTE);
  await d.run();
  assert.deepEqual([d.given, d.disk], [["1: A", "2: B"], []]);
});

test("a sleep while one is given, or while the disk writes, is one for the others too", async () => {
  const d = desk();
  let over = false;
  d.way = (id) => (id === 2 && !over ? { how: "hold" } : SEND);
  await d.set(2, "B", HOUR - 5000);
  await d.set(1, "A");
  d.during = async (id) => {
    if (id !== 1) return;
    await ticks(2 * BEAT);
    [d.time, over] = [d.time + 20 * MINUTE, true];
    await tick();
  };
  await d.run();
  assert.deepEqual([d.given, d.why(2), d.slept], [["1: A"], "late", 1]);

  const writes = desk();
  await writes.set(1);
  let once = false;
  writes.writes = async (list) => {
    if (!list[0]?.goes || once) return;
    once = true;
    await ticks(2 * BEAT);
    writes.time += MINUTE;
    await ticks(2 * BEAT);
  };
  await writes.run();
  assert.deepEqual([writes.given, writes.why()], [[], "late"]);
});

test("the text of a session that is gone goes with it, also when it did not go", async () => {
  const d = desk();
  await d.set(1, "text", HOUR, { why: "asks" });
  await d.set(2);
  d.there = (id) => id === 2;
  await d.table.tidy();
  assert.deepEqual([d.disk.map((one) => one.session), d.all.size], [[2], 1]);
});

test("into a terminal that is still paid when the tick is gone nothing goes but by a press", async () => {
  const d = desk({ paysOn: true });
  await d.set(1);
  await d.run();
  assert.deepEqual([d.given, d.stayed, d.why()], [[], ["1: pays"], "pays"]);
  await d.table.now(1);
  assert.deepEqual([d.given, d.all.size], [["1: text"], 0]);

  // The tick goes while it waits for the end of a turn.
  const later = desk({ way: () => ({ how: "hold" }), beat: (n) => n === 4 && ((later.way = () => SEND), (later.paysOn = true)) });
  await later.set(1);
  await later.run();
  assert.deepEqual([later.given, later.why()], [[], "pays"]);
});

test("where everything is allowed nothing goes but by a press", async () => {
  const d = desk({ allowed: true });
  await d.set(1);
  await d.run();
  assert.deepEqual([d.given, d.stayed, d.why()], [[], ["1: allowed"], "allowed"]);
  await d.table.now(1);
  assert.deepEqual([d.given, d.all.size], [["1: text"], 0]);

  // It is allowed while the message waits for the end of a turn.
  const later = desk({ way: () => ({ how: "queue" }), beat: (n) => n === 4 && ((later.way = () => SEND), (later.allowed = true)) });
  await later.set(1);
  await later.run();
  assert.deepEqual([later.given, later.why()], [[], "allowed"]);
});

test("one that was set on the subscription does not go to a program that Windows pays for, nor the other way", async () => {
  for (const [before, now, goes] of [[null, "windows", false], ["windows", null, false], ["windows", "windows", true], [undefined, null, true], [undefined, "windows", false]]) {
    const d = desk({ of: { ...OF, payer: now } });
    await d.set(1, "text", HOUR, { of: { ...OF, payer: before } });
    await d.run();
    assert.deepEqual([d.given.length === 1, d.why()], [goes, goes ? undefined : "other"], `${before} to ${now}`);
  }
});
