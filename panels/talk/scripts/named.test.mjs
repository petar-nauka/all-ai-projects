// The files that a text names with `@`: those that were chosen from the list, and those only typed.
import assert from "node:assert/strict";
import test from "node:test";
import { named } from "../src/names.ts";

test("a typed name is found, also in quotes and at the end of a sentence", () => {
  for (const [text, all] of [
    ["виж @.env", [".env"]],
    ["@.env", [".env"]],
    ["(виж @a/.env.local).", ["a/.env.local"]],
    ['виж @"моя папка/.env" и @auth.json, моля', ["моя папка/.env", "auth.json"]],
    ["@.env и пак @.env", [".env"]],
    ["пиши на ivan@b.env", []],
    ["само @ и нищо", []],
    [".env без знака", []],
  ])
    assert.deepEqual(named(text, []), all, text);
});

test("a chosen one is known by its path, and its letters are not read again", () => {
  const chosen = [{ at: 4, name: "a b.pem", path: "тайно/a b.pem", whole: "C:\\п\\тайно\\a b.pem" }];
  assert.deepEqual(named("виж @a b.pem и @.env", chosen), ["тайно/a b.pem", ".env"]);
});
