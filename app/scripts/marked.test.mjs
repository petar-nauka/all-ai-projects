// What a client draws round its answer in a terminal is not a part of it: `npm test`.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { BEGIN, END, lastProposal, tidy } from "../src/lib/marked.ts";

test("the sign and the margin go, and what stands further in stays", () => {
  assert.equal(tidy("⏺ Ето ги:\n\n  === ЗАДАЧИ ===\n  Цел: Едно\n    и друго  \n  === КРАЙ ===\n"), "Ето ги:\n\n=== ЗАДАЧИ ===\nЦел: Едно\n  и друго\n=== КРАЙ ===");
  assert.equal(tidy("  === ЗАДАЧИ ===\r\n  Цел: Едно\r\n    и друго"), "=== ЗАДАЧИ ===\nЦел: Едно\n  и друго");
});

test("a marking that begins in the middle of a line", () => {
  assert.equal(tidy("ЗАДАЧИ ===\n  Цел: Едно"), "ЗАДАЧИ ===\nЦел: Едно");
});

test("a text without a margin is as it was", () => {
  const text = "=== ЗАДАЧИ ===\nЦел: Едно\n  и друго\n=== КРАЙ ===";
  assert.equal(tidy(text), text);
  assert.equal(tidy("само дума"), "само дума");
  assert.equal(tidy(" \n "), "");
});

test("a marking that began above the answer: the proposal says its own margin", () => {
  const all = "[ready]\npropose\n⏺ Ето ги:\n\n  === ЗАДАЧИ ===\n  Цел: Едно\n    и друго\n  === КРАЙ ===";
  assert.equal(tidy(all), "[ready]\npropose\n⏺ Ето ги:\n\n=== ЗАДАЧИ ===\nЦел: Едно\n  и друго\n=== КРАЙ ===");
});

const FORM = "=== ЗАДАЧИ ===\nЗадача: Класиране\n  и още\n=== КРАЙ ===";
const OLD = "⏺ Ето:\r\n\r\n  === ЗАДАЧИ ===\r\n  Задача: Старо\r\n  === КРАЙ ===\r\n";
const NEW = "⏺ Пак:\r\n\r\n  === ЗАДАЧИ ===\r\n  Задача: Ново\r\n    и друго\r\n  === КРАЙ ===\r\n\r\n  Да започваме ли?\r\n";

test("the last proposal of a terminal, whole and without its margin", () => {
  assert.deepEqual(lastProposal(OLD + NEW, [FORM]), { text: "=== ЗАДАЧИ ===\nЗадача: Ново\n  и друго\n=== КРАЙ ===" });
});

test("one that has no end is not taken, nor the older one in its place", () => {
  assert.deepEqual(lastProposal(`${OLD}⏺ Пак:\r\n  === ЗАДАЧИ ===\r\n  Задача: Но`, [FORM]), { missing: "end" });
});

test("the form in the request of the window is no proposal", () => {
  const asked = `> Раздели тази работа\r\n${FORM.split("\n").map((l) => `  ${l}`).join("\r\n")}\r\n`;
  assert.deepEqual(lastProposal(asked, [FORM]), { missing: "all" });
  assert.deepEqual(lastProposal(OLD + asked, [FORM]), { text: "=== ЗАДАЧИ ===\nЗадача: Старо\n=== КРАЙ ===" });
  assert.deepEqual(lastProposal("", [FORM]), { missing: "all" });
});

test("a proposal is found in either language, whatever the page speaks", () => {
  const FORMS = [FORM, "=== TASKS ===\nTask: Ranking\n=== END ==="];
  const english = "⏺ Here:\r\n\r\n  === TASKS ===\r\n  Task: New\r\n    and more\r\n  === END ===\r\n";
  const text = "=== TASKS ===\nTask: New\n  and more\n=== END ===";
  assert.deepEqual(lastProposal(OLD + english, FORMS), { text });
  assert.deepEqual(lastProposal(english + OLD, FORMS), { text: "=== ЗАДАЧИ ===\nЗадача: Старо\n=== КРАЙ ===" });
  assert.deepEqual(lastProposal(english.replace("=== END ===", "=== КРАЙ ==="), FORMS), { text: text.replace("=== END ===", "=== КРАЙ ===") });
  // Asked in one language, and the page was changed to the other after that.
  for (const form of FORMS) assert.deepEqual(lastProposal(`> ${"\r\n"}${form.replaceAll("\n", "\r\n")}\r\n`, FORMS), { missing: "all" });
});

test("the words of the form are the same at each place that knows them", () => {
  const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), "utf8");
  const [rust, words] = [read("crates/desk-tasks/src/form.rs"), read("panels/tasks/src/words.ts")];
  for (const one of ["bg", "en"]) {
    const form = new RegExp(`^  ${one}: \`(===[^\`]*===)\`,$`, "m").exec(words)[1].split("\n");
    assert.deepEqual([form[0], form.at(-1)], [BEGIN[one], END[one]]);
    for (const line of form.filter((line) => !line.startsWith("  "))) assert.ok(rust.includes(`"${line.split(":")[0]}"`), line);
  }
});
