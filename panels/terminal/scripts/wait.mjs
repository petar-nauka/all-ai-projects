// How a trial waits. A state is read only after it was waited for: the question is asked again until
// the answer is the right one, or until a limit, and at the limit the words say what was waited
// for, how long, and what was seen last. A pause of a fixed length is right only on a quiet computer.
//
//   await check("the program has ended", () => w.stage(2), "ended");   the question, not its answer
//   await until("the file", () => files().includes("a.txt"));
//
// That something does NOT happen has no state to wait for. Make something happen after it, wait for
// that, and look then: a letter that is typed after a paste arrives after it; `w.calm()` of the
// window says that the page has got the answers to all it has asked.
//
//   await after("nothing is asked", () => w.calm(), question, null);
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

/** The limit. Only a trial that fails comes to it. */
export const PATIENCE = 60_000;
/** The end of the waiting for work that goes on and on. */
const LONGEST = 600_000;
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** A pause that is itself what is tried or measured, or a text of a known age. */
export function pause(ms, reason) {
  if (!reason) throw new Error("a pause gives its reason");
  return sleep(ms);
}

const seconds = (ms) => `${Number((ms / 1000).toFixed(1))} s`;
const shown = (seen) => (seen instanceof Error ? `${seen}` : (JSON.stringify(seen)?.slice(0, 700) ?? "nothing"));

/** Of two lists too long to be shown whole: where they differ first. */
function difference(expected, seen) {
  if (!Array.isArray(expected) || !Array.isArray(seen) || Math.max(...[expected, seen].map((l) => JSON.stringify(l).length)) <= 700) return "";
  const at = expected.findIndex((one, i) => JSON.stringify(one) !== JSON.stringify(seen[i]));
  const i = at < 0 ? expected.length : at;
  return `\n     the first difference, at ${i}: expected ${shown(expected[i])}, seen ${shown(seen[i])}; ${expected.length} and ${seen.length} long`;
}

/** The answer, or the reason why there is none yet: a file that is not there, a part of the page. */
async function answer(read) {
  try {
    return await read();
  } catch (why) {
    return why instanceof Error ? why : new Error(String(why));
  }
}

/** Asks until the answer is `good`. The last question is asked after the limit has passed. A wait of
 * more than 10 s is named also when it ends well: on a computer with nothing else to do it is a fault. */
async function asked(what, read, good, patience, signs, longest) {
  let [last, since] = [undefined, Date.now()];
  for (const from = Date.now(); ; await sleep(30)) {
    if (signs) {
      const now = JSON.stringify(await answer(signs));
      if (now !== last) [last, since] = [now, Date.now()];
    }
    const [waited, still] = [Date.now() - from, Date.now() - since];
    const seen = await answer(read);
    const right = !(seen instanceof Error) && good(seen);
    if (right && waited > 10_000) console.log(`     (${seconds(waited)} until: ${what})`);
    if (right || still >= patience || waited >= longest) return { seen, good: right, waited, still };
  }
}

/** Waits for a state and gives it. For the end of long work `signs` is a question whose answer
 * changes for as long as it goes on: the limit counts from the last change, for how long the work
 * itself takes depends on what else the computer does. */
export async function until(what, read, good = Boolean, { patience = PATIENCE, signs, longest = LONGEST } = {}) {
  const found = await asked(what, read, good, patience, signs, longest);
  if (found.good) return found.seen;
  const long = signs ? `${seconds(found.waited)} for ${what}, the last ${seconds(found.still)} with no sign that anything goes on` : `${seconds(patience)} for ${what}`;
  throw new Error(`waited ${long}; seen last: ${shown(found.seen)}`);
}

/** Waits until the answer has been the same for `quiet` ms, and gives it. For what comes to rest
 * and has no other sign of it; first wait for the thing that sets it in motion. */
export async function steady(what, read, quiet = 500, { patience = PATIENCE } = {}) {
  let [before, since] = [undefined, Date.now()];
  return until(`${what} to stay the same for ${seconds(quiet)}`, read, (seen) => {
    const now = JSON.stringify(seen);
    if (now !== before) [before, since] = [now, Date.now()];
    return Date.now() - since >= quiet;
  }, { patience });
}

/** What a trial counts with. `check(what, seen, expected)`: `seen` is a question that is asked until
 * the answer is what is expected, or a value that can no longer change. With `stop` the first
 * failure ends the trial: for the deliberate faults one is enough. */
export function checks({ stop = !!process.env.DESK_STOP_AT_FIRST, patience = PATIENCE, say = console.log } = {}) {
  const all = { passed: 0, failed: 0, check, after, finish };
  const same = (now, expected) => JSON.stringify(now) === JSON.stringify(expected);
  let waits;
  function count(what, ok, expected, seen, last) {
    ok ? all.passed++ : all.failed++;
    say(ok ? `ok   ${what}` : `FAIL ${what}\n     expected ${shown(expected)}\n     ${seen}${difference(expected, last)}`);
    if (!ok && stop && all.failed === 1) throw new Error("stopped at the first");
    return ok;
  }
  const nobodyWaits = () => {
    if (waits) throw new Error(`${waits}: nobody waits for this question`);
  };
  /** A question is asked only when somebody waits for its answer. One that nobody waits for would pass
   * or fail unseen: so the next check, or the end, says it. */
  function check(what, seen, expected = true) {
    if (seen instanceof Promise) throw new Error(`${what}: give the question, and not its first answer`);
    nobodyWaits();
    if (typeof seen !== "function") return count(what, same(seen, expected), expected, `seen     ${shown(seen)}`, seen);
    waits = what;
    let answer;
    const ask = async () => {
      const found = await asked(what, seen, (now) => same(now, expected), patience);
      waits = undefined;
      return count(what, found.good, expected, `seen last ${shown(found.seen)}, asked again for ${seconds(patience)}`, found.seen);
    };
    return { then: (yes, no) => (answer ??= ask()).then(yes, no) };
  }
  /** That something has not happened: read once, after a `sign` that comes later than it would. */
  async function after(what, sign, read, expected = true) {
    nobodyWaits();
    await sign();
    const seen = await answer(read);
    return count(what, same(seen, expected), expected, `seen     ${shown(seen)}`, seen);
  }
  /** The last line of a trial, and the code that it ends with. `number` is how many checks it has: one
   * that was taken out, or passed over, is a failure. Without it nothing is said of the number. */
  function finish(number) {
    if (waits) {
      all.failed++;
      say(`FAIL ${waits}: nobody waits for this question`);
    }
    const made = all.passed + all.failed;
    if (!all.failed && number !== undefined && made !== number) {
      all.failed++;
      say(`FAIL as many checks as the trial has\n     expected ${number}\n     seen     ${made}`);
    }
    say(`${all.passed} of ${all.passed + all.failed} checks passed`);
    return all.failed ? 1 : 0;
  }
  return all;
}

/** What a program writes into a file, piece after piece. Only what was expected is taken as read: so a
 * sign too many that comes late is seen in the next piece. */
export function tail(file) {
  let at = 0;
  return {
    now: () => (existsSync(file) ? readFileSync(file).subarray(at).toString() : ""),
    took: (text) => void (at += Buffer.byteLength(text)),
    /** All that is there now, whatever it is. */
    skip: () => void (at = existsSync(file) ? statSync(file).size : 0),
  };
}

/** What breaks the rules above in the text of a script. */
export function faultsOf(name, text) {
  return text.split("\n").flatMap((line, i) => {
    const says = (what) => [`${name}:${i + 1}: ${what}: ${line.trim()}`];
    if (/^\s*(\/\/|\*|\/\*)/.test(line)) return [];
    if (/\b(sleep|setTimeout)\(/.test(line) && !/ \/\/ fixed: \w/.test(line)) return says("waits a fixed time");
    if (/\bpause\((?![^,]*(\([^)]*\))?[^,]*, ")/.test(line)) return says("a pause without its reason");
    const [, before, seen] = /^(.*?)\bcheck\((?:"[^"]*"|`(?:\$\{[^}]*\}|[^`])*`|[\w.]+), (.*)$/.exec(line) ?? [];
    if (seen === undefined || /function $/.test(before)) return [];
    const question = /^(async )?\(\) =>/.test(seen);
    if (question && !/(await|return|=>) $/.test(before)) return says("a question that nobody waits for");
    if (!question && /\bawait /.test(seen)) return says("reads once and does not ask again");
    return [];
  });
}

/** Of all trial scripts in a folder. `real.mjs` works with the keyboard of Windows and is not run. */
export const faultsIn = (folder) =>
  readdirSync(folder)
    .filter((f) => f.endsWith(".mjs") && !f.endsWith(".test.mjs") && !["wait.mjs", "real.mjs"].includes(f))
    .flatMap((f) => faultsOf(f, readFileSync(join(folder, f), "utf8")));
