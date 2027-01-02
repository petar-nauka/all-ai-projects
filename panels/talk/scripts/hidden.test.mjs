// The page writes out exactly the signs of hidden-signs.json. The Rust side is held to the same list by
// `no_hidden_sign_stands_beside_a_yes` in core/src/glance.rs.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { visible } from "../src/visible.ts";

const ranges = JSON.parse(readFileSync(new URL("../hidden-signs.json", import.meta.url), "utf8")).map((pair) => pair.map((one) => parseInt(one, 16)));

test("every hidden sign is written out, and no other", () => {
  for (let code = 0; code < 0x110000; code++) {
    if (code >= 0xd800 && code < 0xe000) continue;
    const sign = String.fromCodePoint(code);
    const listed = sign !== "\n" && sign !== "\t" && ranges.some(([from, to]) => from <= code && code <= to);
    if ((visible(sign) !== sign) !== listed) assert.fail(`U+${code.toString(16)}: listed ${listed}`);
  }
  assert.equal(visible("а\r\nб"), "а\r\nб");
  assert.equal(visible("а\rб"), "а⟨U+000D⟩б");
});
