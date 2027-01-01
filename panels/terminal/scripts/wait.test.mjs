// How the trials wait: `wait.mjs`, `programs.mjs`, and that no trial script reads after a pause.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { appendFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { family, left, named } from "./programs.mjs";
import { checks, faultsIn, faultsOf, pause, sleep, steady, tail, until } from "./wait.mjs";

const quiet = (more = {}) => {
  const said = [];
  return { said, ...{ all: checks({ stop: false, patience: 300, say: (line) => said.push(line), ...more }) } };
};

test("a state that comes late is waited for", async () => {
  const from = Date.now();
  assert.equal(await until("the late one", () => Date.now() - from > 200 && "here"), "here");
});

test("a state that never comes: the words say what, how long, and what was seen last", async () => {
  const from = Date.now();
  await assert.rejects(until("the lamp to be on", async () => "off", (seen) => seen === "on", { patience: 300 }), /^Error: waited 0\.3 s for the lamp to be on; seen last: "off"$/);
  assert.ok(Date.now() - from < 2000);
});

test("a question that cannot be answered yet is asked again, and at the limit its reason is said", async () => {
  let times = 0;
  const later = () => {
    if (++times < 3) throw new Error("no such file");
    return "text";
  };
  assert.equal(await until("the file", later), "text");
  await assert.rejects(until("the file", () => JSON.parse("{"), Boolean, { patience: 100 }), /for the file; seen last: SyntaxError/);
});

test("the last look is after the limit: a slow answer that is right counts", async () => {
  assert.equal(await until("a slow one", () => sleep(200).then(() => "right"), Boolean, { patience: 50 }), "right");
});

test("for as long as something goes on, a state is waited for past the limit; when it stops, not", async () => {
  const lines = (last, from = Date.now()) => () => Math.min(last, Math.floor((Date.now() - from) / 100));
  const eight = lines(8);
  assert.equal(await until("line 8", eight, (n) => n === 8, { patience: 400, signs: eight }), 8);
  const five = lines(5);
  await assert.rejects(until("line 20", five, (n) => n === 20, { patience: 400, signs: five }), (why) => {
    const [, all, last] = /^waited ([\d.]+) s for line 20, the last ([\d.]+) s with no sign that anything goes on; seen last: 5$/.exec(why.message) ?? assert.fail(why.message);
    return all >= 0.9 && last >= 0.4 && last < all;
  });
  let n = 0;
  await assert.rejects(until("the end", () => false, Boolean, { patience: 300, signs: () => n++, longest: 700 }), /^Error: waited \d+\.\d s for the end, .*; seen last: false$/);
});

test("at the end: a check that was taken out, or passed over, is a failure", () => {
  const trial = (number) => {
    const { said, all } = quiet();
    all.check("one", 1, 1);
    all.check("two", 2, 2);
    return [all.finish(number), ...said.slice(2)];
  };
  assert.deepEqual(trial(2), [0, "2 of 2 checks passed"]);
  assert.deepEqual(trial(3), [1, "FAIL as many checks as the trial has\n     expected 3\n     seen     2", "2 of 3 checks passed"]);
  assert.deepEqual(trial(1)[0], 1);
  assert.deepEqual(trial(), [0, "2 of 2 checks passed"]);
  const { said, all } = quiet();
  all.check("one", 1, 2);
  assert.deepEqual([all.finish(5), said.at(-1)], [1, "0 of 1 checks passed"]);
});

test("two long lists: the words say where they differ first", async () => {
  const { said, all } = quiet();
  const lines = Array.from({ length: 300 }, (_, i) => `line ${i}`);
  all.check("all lines", lines.toSpliced(200, 1), lines);
  assert.match(said[0], /\n {5}the first difference, at 200: expected "line 200", seen "line 201"; 300 and 299 long$/);
  await all.check("all lines", () => lines.slice(0, 250), lines);
  assert.match(said[1], /the first difference, at 250: expected "line 250", seen nothing; 300 and 250 long$/);
  all.check("a short one", [1, 2], [1, 3]);
  assert.doesNotMatch(said[2], /difference/);
});

test("steady: the same answer for a while, and not the first one", async () => {
  const from = Date.now();
  const read = () => Math.min(4, Math.floor((Date.now() - from) / 100));
  assert.equal(await steady("the number", read, 250), 4);
  let n = 0;
  await assert.rejects(steady("the number", () => n++, 200, { patience: 400 }), /for the number to stay the same for 0\.2 s; seen last: \d+/);
});

test("a check with an answer is made at once, with a question it waits", async () => {
  const { said, all } = quiet();
  assert.equal(all.check("a value", 1, 1), true);
  assert.equal(all.passed, 1);
  const from = Date.now();
  await all.check("a late one", () => Date.now() - from > 100);
  assert.deepEqual([all.passed, all.failed], [2, 0]);
  await all.check("one that never comes", async () => "old", "new");
  assert.deepEqual([all.passed, all.failed], [2, 1]);
  assert.match(said.at(-1), /^FAIL one that never comes\n +expected "new"\n +seen last "old", asked again for 0\.3 s$/);
  all.check("a wrong value", 1, 2);
  assert.match(said.at(-1), /^FAIL a wrong value\n +expected 2\n +seen +1$/);
});

test("a promise in place of a question is a fault of the script", () => {
  assert.throws(() => quiet().all.check("forgotten", Promise.resolve(1), 1), /give the question/);
});

test("a second check does not begin while a question waits", async () => {
  const { all } = quiet();
  const first = all.check("the first", () => sleep(50), undefined);
  assert.throws(() => all.check("the second", 1, 1), /the first: nobody waits for this question/);
  await first;
  assert.equal(all.check("the second", 1, 1), true);
});

test("a question that nobody waits for is a fault, also when its answer was right at once", async () => {
  const free = async () => true;
  for (const next of [(all) => all.check("the next", 1, 1), (all) => all.after("the next", () => {}, () => 1, 1)]) {
    const { all } = quiet();
    all.check("forgotten", free);
    await sleep(50);
    await assert.rejects(async () => next(all), /forgotten: nobody waits for this question/);
  }
  const { said, all } = quiet();
  all.check("one", 1, 1);
  all.check("the last", free);
  await sleep(50);
  assert.equal(all.finish(1), 1);
  assert.deepEqual(said.slice(1), ["FAIL the last: nobody waits for this question", "1 of 2 checks passed"]);
});

test("a question is waited for in every way that a trial does it", async () => {
  const { said, all } = quiet();
  const given = () => all.check("given on", async () => 1, 1);
  assert.equal(await given(), true);
  assert.equal(await all.check("with then", () => 2, 2).then((ok) => ok), true);
  await Promise.all([all.check("in a list", () => 3, 3)]);
  assert.equal(all.finish(3), 0);
  assert.equal(said.length, 4);
});

test("that something has not happened is read once, after its sign", async () => {
  const { said, all } = quiet();
  let written = "";
  setTimeout(() => (written = "x"), 100);
  await all.after("nothing is written", () => until("the sign", () => written), () => written, "");
  assert.match(said.at(-1), /^FAIL nothing is written\n +expected ""\n +seen +"x"$/);
});

test("what a program wrote: a sign too many is seen in the next piece", () => {
  const folder = mkdtempSync(join(tmpdir(), "desk-trial-tail-"));
  const file = join(folder, "written.txt");
  const written = tail(file);
  assert.equal(written.now(), "");
  appendFileSync(file, "Щър");
  assert.equal(written.now(), "Щър");
  written.took("Щър");
  assert.equal(written.now(), "");
  appendFileSync(file, "x2");
  assert.equal(written.now(), "x2");
  written.skip();
  assert.equal(written.now(), "");
  rmSync(folder, { recursive: true });
});

test("a program that was started and is left is named, one of somebody else is not", async () => {
  const child = spawn(process.execPath, ["-e", "setTimeout(()=>{},60000)"], { stdio: "ignore" });
  try {
    const mine = family(child.pid);
    assert.deepEqual(mine.map((p) => p.id), [child.pid]);
    assert.deepEqual(named(await left(mine, 0)), [`node.exe ${child.pid}`]);
    // The same number and name, made at another time: Windows has given the number again.
    assert.deepEqual(await left([{ ...mine[0], made: mine[0].made - 1e9 }], 0), []);
    const ended = new Promise((r) => child.on("exit", r));
    child.kill();
    await ended;
    assert.deepEqual(await left(mine), []);
  } finally {
    child.kill();
  }
});

test("the rules see a script that breaks them", () => {
  const faults = (text) => faultsOf("a.mjs", text).map((f) => f.replace(/^a\.mjs:/, ""));
  assert.deepEqual(faults(`await sleep(300);`), ["1: waits a fixed time: await sleep(300);"]);
  assert.deepEqual(faults("\nawait w.js(`new Promise(r=>setTimeout(r,150))`);"), ["2: waits a fixed time: await w.js(`new Promise(r=>setTimeout(r,150))`);"]);
  assert.deepEqual(faults(`setTimeout(give_up, 9000); // fixed: a limit`), []);
  assert.deepEqual(faults(`await pause(300);`), ["1: a pause without its reason: await pause(300);"]);
  assert.deepEqual(faults(`await pause(300, "the time of rest that is measured");`), []);
  assert.deepEqual(faults(`check("a", () => read(), 1);`), [`1: a question that nobody waits for: check("a", () => read(), 1);`]);
  assert.deepEqual(faults(`await check("a", () => read(), 1);\ncheck("b", value, 1);`), []);
  assert.deepEqual(faults("check(`${n} a`, [1, await b()], [1, 2]);"), ["1: reads once and does not ask again: check(`${n} a`, [1, await b()], [1, 2]);"]);
  assert.deepEqual(faults(`check("a", list.filter((l) => l), []);`), []);
  assert.deepEqual(faults(`check("a", await w.stage(1), "alive");`), [`1: reads once and does not ask again: check("a", await w.stage(1), "alive");`]);
});

test("no trial script of this panel reads after a pause", () => assert.deepEqual(faultsIn(import.meta.dirname), []));

test("a pause gives its reason", async () => {
  assert.throws(() => pause(1), /reason/);
  await pause(1, "for this test");
});
