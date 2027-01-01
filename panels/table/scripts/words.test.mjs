import assert from "node:assert/strict";
import { test } from "node:test";
import { notNow, seatWords, W } from "../src/words.ts";

test("a session that waits for an answer gets no turn: a text could be taken for the answer", () => {
  assert.equal(notNow("waits"), W.answerFirst);
});
test("nor does one that is not started: the heading would stand in the file and the text nowhere", () => {
  assert.equal(notNow("off"), W.startFirst);
});
test("one that works or is free does, and one of which the window says nothing", () => {
  for (const stand of ["works", "free", null, undefined]) assert.equal(notNow(stand), "");
});

test("a seat says who makes its model, also when that is not known", () => {
  assert.equal(seatWords({ program: "Claude Code", account: "Личен", maker: "Anthropic" }), "Claude Code · Личен · Anthropic");
  assert.equal(seatWords({ program: "Claude Code", account: "", maker: null }), "Claude Code · неизвестен производител");
});
