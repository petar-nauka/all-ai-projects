// One question to several: each is asked once, and its own answer is taken. The library and the sessions are played.
import assert from "node:assert/strict";
import { test } from "node:test";
import { Asking, cameOf, Helping, markOf, whyOfHelper } from "../src/lib/opinions/asking.ts";

const tick = () => new Promise((done) => setImmediate(done));
const refuse = (kind) => Promise.reject({ kind, more: "" });

/** The rules of `desk-table`, as far as the page meets them. That it was given is no error for one that has ended: the
 * answer can be faster. */
function desk(many = 2, more = {}) {
  const d = {
    asked: Array.from({ length: many }, (_, n) => ({ session: 10 + n, state: "waits", turn: null, why: null, text: null })),
    by: null, gave: [], said: [], talks: new Map(), gone: new Set(), full: false, removed: false,
    take: async (session, text, mark) => (d.talks.set(mark, { stage: "works", answer: null }), { mark }),
    ...more,
  };
  const over = (one) => one.state === "answered" || one.state === "ended";
  const open = () => d.asked.every(over);
  const view = () => ({ id: 5, asked: structuredClone(d.asked).map(({ text, ...one }) => one), opinions: open() ? d.asked.map((one) => one.text) : null, comparison: d.by && { mark: d.by.mark, by: structuredClone(d.by), text: d.by.text } });
  /** `of`: which comparison. */
  const change = async (seat, how, of, faster = false) => {
    await tick();
    if (d.removed) return refuse("noOpinions");
    const one = seat === "c" ? d.by : d.asked[seat];
    if (of !== undefined && one.mark !== of) return refuse("seatEnded");
    if (over(one)) return faster ? view() : refuse("seatEnded");
    const no = how(one);
    if (no) return refuse(no);
    return d.full ? refuse("kept") : view();
  };
  const world = {
    look: async () => (await tick(), d.removed ? refuse("noOpinions") : view()),
    ask: async (_, seat) => {
      await tick();
      if (d.asked[seat].state !== "waits") return refuse("underWay");
      if (d.full) return refuse("kept");
      d.asked[seat].state = "goes";
      d.went?.(d.asked[seat]);
      return "the question";
    },
    given: (_, seat, turn) => change(seat, (one) => void Object.assign(one, { state: "asked", turn }), undefined, true),
    answered: (_, seat, text, cut) => change(seat, (one) => (text.length > 1000 ? "tooLarge" : void Object.assign(one, { state: "answered", text, cut }))),
    ended: (_, seat, why) => change(seat, (one) => void Object.assign(one, { state: "ended", why })),
    compare: async (_, who, mark) => {
      const session = who.session ?? null;
      await tick();
      if (d.by && !over(d.by)) return refuse("underWay");
      d.by = { session, mark, state: "goes", turn: null, why: null, text: null };
      return "the answers";
    },
    comparisonGiven: (_, mark, turn) => change("c", (one) => void Object.assign(one, { state: "asked", turn }), mark, true),
    compared: (_, mark, text) => change("c", (one) => void Object.assign(one, { state: "answered", text }), mark),
    comparisonEnded: (_, mark, why) => change("c", (one) => void Object.assign(one, { state: "ended", why }), mark),
    give: async (session, text, mark) => (d.gave.push(session), await tick(), d.take(session, text, mark)),
    helper: async (_, model, text, mark) => (d.gave.push(mark), d.helps(mark)),
    outcome: async (_, mark) => (await tick(), (await d.finds?.(mark)) ?? d.talks.get(mark) ?? null),
    there: (session) => !d.gone.has(session),
    now: () => {},
    said: (_, seat, why) => d.said.push(`${seat}: ${why.kind ?? why}`),
  };
  d.asking = new Asking(world);
  d.view = view;
  d.anew = () => (d.asking = new Asking(world));
  d.ends = (seat, stage, answer = null) => d.talks.set(markOf(5, seat), { stage, answer });
  d.states = () => d.asked.map((one) => one.why ?? one.state);
  return d;
}

test("each is asked once, also by two presses, and gets its own answer", async () => {
  const d = desk(3);
  await Promise.all([d.asking.send(d.view()), d.asking.send(d.view())]);
  assert.deepEqual(d.gave.sort(), [10, 11, 12]);
  assert.deepEqual(d.asked.map((one) => one.turn), [0, 1, 2].map((n) => markOf(5, n)));
  d.ends(1, "done", "second");
  await d.asking.look(5);
  assert.deepEqual(d.states(), ["asked", "answered", "asked"]);
  assert.equal(d.view().opinions, null);
  d.ends(0, "done", "first");
  d.ends(2, "done", "third");
  await d.asking.look(5);
  assert.deepEqual(d.view().opinions, ["first", "second", "third"]);
});

test("nobody looks for a message that is still on its way", async () => {
  let go;
  const d = desk(1, { take: (_, __, mark) => new Promise((done) => (go = () => (d.talks.set(mark, { stage: "waits", answer: null }), done({ mark })))) });
  const sent = d.asking.send(d.view());
  for (let i = 0; i < 5; i++) await tick();
  await d.asking.look(5);
  assert.deepEqual(d.states(), ["goes"]);
  go();
  await sent;
  assert.deepEqual(d.states(), ["asked"]);
});

test("one that does not take it stops no other", async () => {
  const d = desk(3);
  const take = d.take;
  d.take = async (session, text, mark) => {
    if (session === 10) return { no: "asks" };
    if (session === 11) throw new Error("gone");
    return take(session, text, mark);
  };
  await d.asking.send(d.view());
  assert.deepEqual(d.states(), ["notSent", "notSent", "asked"]);
  assert.deepEqual(d.said.sort(), ["0: asks", "1: gone"]);
});

test("what the disk does not take is not sent", async () => {
  const d = desk(2, { full: true });
  await d.asking.send(d.view());
  assert.deepEqual([d.gave, d.states()], [[], ["waits", "waits"]]);
  assert.deepEqual(d.said, ["0: kept", "1: kept"]);
});

test("an answer that the disk did not take is not turned into a fault", async () => {
  const d = desk(1);
  await d.asking.send(d.view());
  d.ends(0, "done", "first");
  d.full = true;
  await d.asking.look(5);
  assert.deepEqual([d.states(), d.said], [["answered"], ["0: kept"]]);
});

test("after a restart nothing is sent again, and what has ended is read", async () => {
  const d = desk(3);
  await d.asking.send(d.view());
  // The program ended before it was written down that the first had it; of the second nothing is there.
  Object.assign(d.asked[0], { state: "goes", turn: null });
  d.talks.delete(markOf(5, 1));
  d.ends(0, "done", "first");
  d.anew();
  await d.asking.send(d.view());
  assert.equal(d.gave.length, 3);
  assert.deepEqual(d.states(), ["answered", "lost", "asked"]);
});

test("a turn that did not end well is no opinion", () => {
  for (const [stage, why] of [["interrupted", "stopped"], ["failed", "fault"], ["limit", "limit"], ["lost", "lost"], ["notSent", "notSent"]]) {
    assert.deepEqual(cameOf({ stage, answer: "a beginning" }), { why });
  }
  for (const stage of ["waits", "held", "works"]) assert.equal(cameOf({ stage, answer: "a beginning" }), null);
  assert.deepEqual(cameOf({ stage: "done", answer: " \n" }), { why: "fault" });
  assert.deepEqual(cameOf({ stage: "done", answer: "x" }), { answer: "x" });
});

test("an answer that is too long leaves nobody waiting", async () => {
  const d = desk(1);
  await d.asking.send(d.view());
  d.ends(0, "done", "x".repeat(1001));
  await d.asking.look(5);
  assert.deepEqual([d.states(), d.said], [["fault"], ["0: tooLarge"]]);
});

test("a session that is gone is not awaited, and a terminal is", async () => {
  const d = desk(3, { take: async () => ({ mark: null }) });
  await d.asking.send(d.view());
  d.gone.add(11);
  await d.asking.look(5);
  assert.deepEqual(d.states(), ["asked", "lost", "asked"]);
});

test("a session that cannot be asked now is asked at its next word", async () => {
  const d = desk(1);
  await d.asking.send(d.view());
  const talks = d.talks;
  d.talks = { get: () => { throw new Error("busy"); } };
  await d.asking.look(5);
  assert.deepEqual(d.states(), ["asked"]);
  d.talks = talks;
  d.ends(0, "done", "first");
  await d.asking.look(5);
  assert.deepEqual(d.states(), ["answered"]);
});

test("a word that comes during a look is not missed", async () => {
  const d = desk(1);
  await d.asking.send(d.view());
  const [look] = [d.asking.look(5)];
  for (let i = 0; i < 3; i++) await tick();
  d.ends(0, "done", "first");
  await Promise.all([look, d.asking.look(5)]);
  assert.deepEqual(d.states(), ["answered"]);
});

/** Two answers, and one that is asked to compare them. */
async function answered(more) {
  const d = desk(2, more);
  await d.asking.send(d.view());
  for (const seat of [0, 1]) d.ends(seat, "done", `answer ${seat}`);
  await d.asking.look(5);
  d.gave.length = 0;
  return d;
}

test("a comparison goes once by two presses, and its own turn is taken", async () => {
  const d = await answered();
  await Promise.all([d.asking.compare(5, { session: 12 }), d.asking.compare(5, { session: 13 })]);
  assert.deepEqual([d.gave, d.by.state], [[12], "asked"]);
  assert.match(d.by.turn, /^op-5-c-\d+-\d+$/);
  d.talks.set("another", { stage: "done", answer: "not this" });
  d.talks.set(d.by.turn, { stage: "done", answer: "both agree" });
  await d.asking.look(5);
  assert.equal(d.by.text, "both agree");
  // Once more, under another name: the first one stays where it is and is not taken for the second.
  const before = d.by.turn;
  await d.asking.compare(5, { session: 12 });
  assert.notEqual(d.by.turn, before);
  assert.equal(d.by.state, "asked");
});

test("a comparison that nobody can find after a restart is lost, and the answers stay", async () => {
  const d = await answered();
  await d.asking.compare(5, { session: 12 });
  // Its name is written down before it goes, so it is found also when its arrival was not written.
  Object.assign(d.by, { state: "goes", turn: null });
  d.anew();
  await d.asking.look(5);
  assert.equal(d.by.state, "goes");
  d.talks.delete(d.by.mark);
  await d.asking.look(5);
  assert.deepEqual([d.by.why, d.gave, d.view().opinions], ["lost", [12], ["answer 0", "answer 1"]]);
  // One that went into a terminal waits for him.
  d.take = async () => ({ mark: null });
  await d.asking.compare(5, { session: 12 });
  await d.asking.look(5);
  assert.equal(d.by.state, "asked");
  d.gone.add(12);
  await d.asking.look(5);
  assert.equal(d.by.why, "lost");
});

test("what comes of a comparison that he left does not land in the next one", async () => {
  const d = await answered();
  await d.asking.compare(5, { session: 12 });
  const first = d.by.mark;
  let found;
  d.finds = (mark) => (mark === first ? new Promise((done) => (found = () => done({ stage: "done", answer: "of the first" }))) : null);
  // While it is looked for, he goes on without it and asks another one.
  const look = d.asking.look(5);
  for (let i = 0; i < 4; i++) await tick();
  Object.assign(d.by, { state: "ended", why: "left" });
  const second = d.asking.compare(5, { session: 13 });
  for (let i = 0; i < 6; i++) await tick();
  assert.notEqual(d.by.mark, first);
  found();
  await Promise.all([look, second]);
  assert.deepEqual([d.by.session, d.by.state, d.by.text, d.said], [13, "asked", null, []]);
});

test("a second comparison begins while a model that he left has not let go, and is not told of the first", async () => {
  let go;
  const d = await answered({ helps: () => new Promise((done) => (go = () => done({ no: "stopped", why: "stopped" }))) });
  const first = d.asking.compare(5, { model: { name: "glm-5.3" } });
  for (let i = 0; i < 8; i++) await tick();
  Object.assign(d.by, { state: "ended", why: "left" });
  await d.asking.compare(5, { session: 12 });
  assert.deepEqual([d.by.session, d.by.state], [12, "asked"]);
  go();
  await first;
  assert.deepEqual([d.by.state, d.said], ["asked", []]);
  // While one is awaited no other begins, and that is said.
  await d.asking.compare(5, { session: 13 });
  assert.deepEqual([d.by.session, d.said], [12, ["c: underWay"]]);
});

test("one that does not take the comparison is told", async () => {
  const d = await answered();
  d.take = async () => ({ no: "asks" });
  await d.asking.compare(5, { session: 12 });
  assert.deepEqual([d.by.why, d.said], ["notSent", ["c: asks"]]);
});

// ---- Models, which are asked once and answer to who has asked them ----

/** One session and one model. */
function withModel(helps) {
  const d = desk(2, { helps });
  Object.assign(d.asked[1], { session: null, name: "mimo-v2.6-flash" });
  return d;
}

test("a model is asked once, and its answer is its own", async () => {
  let go;
  const d = withModel(() => new Promise((done) => (go = () => done({ answer: "from the model", cut: true }))));
  const sent = d.asking.send(d.view());
  for (let i = 0; i < 12; i++) await tick();
  // It works, and looks at the others meanwhile do not take it for lost.
  await d.asking.look(5);
  assert.deepEqual(d.states(), ["asked", "asked"]);
  await d.asking.send(d.view());
  go();
  await sent;
  assert.deepEqual([d.asked[1].text, d.asked[1].cut], ["from the model", true]);
  assert.deepEqual(d.gave.sort(), [10, markOf(5, 1)]);
});

test("a model that gives no answer says why, and the others go on", async () => {
  const d = withModel(async () => ({ no: "too much for the day", why: "limit" }));
  await d.asking.send(d.view());
  assert.deepEqual([d.states(), d.said], [["asked", "limit"], ["1: too much for the day"]]);
});

test("after a restart a model is not asked again: its answer is lost", async () => {
  const d = withModel(() => new Promise(() => {}));
  void d.asking.send(d.view());
  for (let i = 0; i < 12; i++) await tick();
  d.anew();
  await d.asking.look(5);
  assert.deepEqual([d.states()[1], d.gave.length], ["lost", 2]);
});

test("a model that he does not wait for is not paid for, and is no fault later", async () => {
  // Before it was asked.
  const early = withModel(async () => ({ answer: "x", cut: false }));
  early.went = (one) => one.session === null && Object.assign(one, { state: "ended", why: "left" });
  await early.asking.send(early.view());
  assert.deepEqual([early.states()[1], early.gave], ["left", [10]]);
  // The question is removed before it was asked.
  const removed = withModel(async () => ({ answer: "x", cut: false }));
  removed.went = (one) => one.session === null && (removed.removed = true);
  await removed.asking.send(removed.view());
  assert.deepEqual([removed.gave.filter((one) => one !== 10), removed.said], [[], []]);
  // What cannot be written down is not paid for either.
  const full = withModel(async () => ({ answer: "x", cut: false }));
  full.went = (one) => one.session === null && (full.full = true);
  await full.asking.send(full.view());
  assert.deepEqual([full.gave, full.asked[1].why], [[10], "notSent"]);
  // While it was asked.
  let go;
  const late = withModel(() => new Promise((done) => (go = () => done({ no: "stopped", why: "stopped" }))));
  const sent = late.asking.send(late.view());
  for (let i = 0; i < 12; i++) await tick();
  Object.assign(late.asked[1], { state: "ended", why: "left" });
  go();
  await sent;
  assert.equal(late.states()[1], "left");
});

test("a model compares, once", async () => {
  const d = await answered({ helps: async () => ({ answer: "both agree", cut: false }) });
  const by = { model: { name: "glm-5.3", program: "Ollama", account: "", maker: null } };
  await Promise.all([d.asking.compare(5, by), d.asking.compare(5, by)]);
  assert.deepEqual([d.by.text, d.gave.length], ["both agree", 1]);
});

test("why a helper gave no answer, in the words of the opinions", () => {
  for (const [why, said] of [
    [{ too_much: { left: 1, worst: 2, ahead: false } }, "limit"], [{ plan_low: { left: 1, least: 2 } }, "limit"], [{ service: { status: 429, words: "" } }, "limit"],
    [{ service: { status: 500, words: "" } }, "fault"], ["stopped_by_user", "stopped"], ["not_sent", "notSent"], ["no_key", "notSent"], [{ secret_inside: { name: "K" } }, "notSent"],
    ["over", "fault"], [new Error("gone"), "fault"],
  ])
    assert.equal(whyOfHelper(why), said, JSON.stringify(why));
});

test("„Спри“ is not lost, however early it comes", async () => {
  // Before it is asked: it is not asked at all.
  let asked = 0;
  const early = new Helping(async () => false);
  await early.stop("a");
  assert.equal(await early.ask("a", async () => ++asked), null);
  assert.equal(asked, 0);
  // While it is on its way and nobody there knows it yet: it is said again, until somebody does.
  let [known, stops] = [false, 0];
  const late = new Helping(async () => (stops++, known), 1);
  let end;
  const answer = late.ask("b", () => new Promise((done) => (end = done)));
  const stop = late.stop("b");
  await tick();
  known = true;
  await stop;
  assert.ok(stops > 1);
  end("stopped");
  assert.equal(await answer, "stopped");
  // One that has ended meanwhile is let be.
  const over = new Helping(async () => (stops++, false), 1);
  const quick = over.ask("c", async () => "x");
  const nobody = over.stop("c");
  await Promise.all([quick, nobody]);
});
