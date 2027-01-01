// When the text of a new start takes the place of the kept one: `npm test`. No window and no
// program here, and the file is a variable; `npm run trial:kept` does the same in the window.
import assert from "node:assert/strict";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import { Attempt, brought, ENDED_BY_DESK, INTERRUPTED, joined, PROVEN_AFTER, WENT } from "../src/starts.ts";

const WHEN = "28.12.2026 г. в 14:55 ч.";
const earlier = (text = "ред от преди") => ({ text, cut: false, when: WHEN, before: "closing" });
const LINE = `──── Дотук е текст отпреди затварянето, ${WHEN} ────`;

/** One place and its file. The screen of a start is what it writes, under the text from before when
 * that stays `above`. */
class Place {
  constructor(file) {
    this.file = file;
  }
  start(at = 0, above = false) {
    const held = this.file === null ? null : earlier(this.file);
    this.attempt = new Attempt(held, at);
    this.above = above;
    this.screen = held && above ? `${held.text}\n${LINE}\n` : "";
    return this;
  }
  /** The program writes, and the text is kept as the panel does it. */
  says(text) {
    this.screen += text;
    return this.keeps();
  }
  keeps() {
    if (!this.attempt.rests) this.file = this.attempt.whole({ text: this.screen, cut: false }, this.above).text;
    return this;
  }
  ends(code, at) {
    this.fate = this.attempt.ends(code, at);
    return this.keeps();
  }
}

for (const above of [false, true]) {
  const how = above ? "above" : "away";
  test(`${how}: a start that fails leaves the kept text`, () => {
    const place = new Place("ред от преди").start(0, above).says("няма разговор").ends(1, 900);
    assert.deepEqual([place.fate, place.file], ["failed", "ред от преди"]);
  });

  test(`${how}: so does a second one in a row`, () => {
    const place = new Place("ред от преди");
    for (const code of [1, 2]) assert.equal(place.start(0, above).says("няма разговор").ends(code, 900).fate, "failed");
    assert.equal(place.file, "ред от преди");
  });

  test(`${how}: a start that lasts takes the place`, () => {
    const place = new Place("ред от преди").start(0, above).says("ново");
    assert.equal(place.attempt.lasts(PROVEN_AFTER - 1), false);
    assert.equal(place.keeps().file, "ред от преди");
    assert.equal(place.attempt.lasts(PROVEN_AFTER), true);
    assert.equal(place.keeps().file, above ? `ред от преди\n${LINE}\nново` : "ново");
    assert.equal(place.ends(1, PROVEN_AFTER + 1).fate, "worked");
  });

  test(`${how}: a program that ends well has worked, however soon`, () => {
    const place = new Place("ред от преди").start(0, above).says("ново").ends(0, 10);
    assert.deepEqual([place.fate, place.file], ["worked", above ? `ред от преди\n${LINE}\nново` : "ново"]);
  });

  test(`${how}: what was typed is written, under the text from before`, () => {
    const place = new Place("ред от преди").start(0, above);
    place.attempt.hears("з");
    place.says("здравей").ends(1, 900);
    assert.deepEqual([place.fate, place.file], ["worked", `ред от преди\n${LINE}\nздравей`]);
  });
}

test("a start after which nothing was kept is written at once, and can fail too", () => {
  const place = new Place(null).start().says("няма разговор");
  assert.equal(place.file, "няма разговор");
  assert.equal(place.ends(1, 900).fate, "failed");
});

test("one that a person stopped has not failed, and leaves the kept text", () => {
  for (const code of [ENDED_BY_DESK, INTERRUPTED]) {
    const place = new Place("ред от преди").start().says("зарежда…").ends(code, 900);
    assert.deepEqual([place.fate, place.file], ["stopped", "ред от преди"]);
  }
});

test("a program that did not start has failed", () => {
  assert.equal(new Attempt(earlier(), 0).ends(null, 5).toString(), "failed");
});

test("after its end no time makes a start a good one", () => {
  const attempt = new Attempt(earlier(), 0);
  attempt.ends(1, 900);
  assert.equal(attempt.lasts(PROVEN_AFTER * 2), false);
  assert.equal(attempt.rests, true);
});

test("the end is told late: the time of the start counts and not the timer", () => {
  const attempt = new Attempt(earlier(), 0);
  assert.deepEqual([attempt.ends(1, PROVEN_AFTER), attempt.rests], ["worked", false]);
});

test("typed is only what has letters: not Enter, an arrow or an answer of the terminal", () => {
  const typed = (text) => {
    const attempt = new Attempt(earlier(), 0);
    attempt.hears(text);
    return !attempt.rests;
  };
  for (const text of ["а", "y", "1", "🙂", "\x1b[200~поставено\x1b[201~", "два реда\r"]) assert.equal(typed(text), true, JSON.stringify(text));
  for (const text of ["", "\r", "\x03", "\x7f", "\x1b[A", "\x1b[?1;2c", "\x1b[12;1R", "\x1b[I", "\x1b]11;rgb:0c0c/0c0c/0c0c\x1b\\", "\x1b[<0;3;4M"]) assert.equal(typed(text), false, JSON.stringify(text));
});

test("too much for one file: the oldest lines go, whole ones, and it is said", () => {
  const { text, cut } = joined(earlier("стар ред\n".repeat(10)), { text: "ново", cut: false }, 180);
  assert.equal(cut, true);
  assert.ok(new TextEncoder().encode(text).length <= 180);
  assert.match(text, /^(стар ред\n)+\n?──── Дотук/);
  assert.ok(text.endsWith("\nново"));
  assert.deepEqual(joined(earlier("старо"), { text: "ново", cut: false }), { text: `старо\n${LINE}\nново`, cut: false });
  assert.equal(joined({ ...earlier("старо"), cut: true }, { text: "ново", cut: false }).cut, true);
});

test("the part of a text that came from another computer ends at its line, the last one of them", () => {
  assert.equal(brought("ред\nдруг"), null);
  assert.equal(brought(`ред\n${WENT}`), `ред\n${WENT}`);
  assert.equal(brought(`ред\n${WENT}\nоттук\n${WENT}\nпак`), `ред\n${WENT}\nоттук\n${WENT}`);
  // The line is written by the library of the project file.
  const library = readFileSync(new URL("../../../crates/desk-parcel/src/texts.rs", import.meta.url), "utf8");
  assert.ok(library.includes(`WENT: &str = "${WENT}"`));
});
