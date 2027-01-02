// What the page says, without a page.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { faultsOf } from "../../../words/faults.mjs";
import { L, lockTrouble } from "../src/lockWords.ts";
import { asTrouble, canBePutAside, changedWords, forWords, leftWords, looksLikeKey, paysWords, troubleWords } from "../src/words.ts";

const read = (file) => readFileSync(join(import.meta.dirname, "..", file), "utf8");
const PROJECTS = [
  { number: 1, name: "Магазин", folder: "C:\\Example\\shop" },
  { number: 2, name: "Сайт", folder: "C:\\Example\\site" },
];
const secret = (more) => ({ number: 7, name: "Ключ", address: "", note: "", all: false, projects: [], ask: false, changed: 0, valueSince: 0, accounts: [], ...more });

test("a secret that pays for an account says so before it goes and before it is changed", () => {
  assert.equal(paysWords(secret({}), false), "");
  assert.equal(paysWords(secret({ accounts: ["Ollama", "Проба"] }), false), "С тази тайна се плаща за „Ollama“, „Проба“. Без нея нови сесии с него няма да тръгват.");
  assert.match(paysWords(secret({ accounts: ["Ollama"] }), true), /избери ключа отново в „Акаунти“/);
});

test("every trouble that the Rust side names has its words", () => {
  const kinds = [...read("bridge/src/desk.rs").matchAll(/=> "(\w+)"|(?:of\(|kind: )"(\w+)"/g)].map(([, a, b]) => a ?? b);
  assert.ok(kinds.length >= 17, kinds.join(" "));
  for (const kind of kinds) assert.notEqual(troubleWords({ kind, more: "" }), "Не стана.", kind);
});

test("a trouble keeps what Windows said, and anything else is said too", () => {
  assert.equal(troubleWords({ kind: "windows", more: "0x8009000b" }), "Windows отказа да отвори или да запише тайните. (0x8009000b)");
  assert.equal(troubleWords(new Error("no answer")), "Не стана. (no answer)");
  assert.equal(asTrouble("refused").more, "refused");
});

test("every text of the lock is there in both languages", () => assert.deepEqual(faultsOf(L), []));

test("what goes wrong with the lock has words without what the machine says", () => {
  assert.equal(troubleWords({ kind: "wrongPassword", more: "" }), "Паролата не е тази.");
  assert.equal(troubleWords({ kind: "wait", more: "27" }), "Пробвай пак след 27 сек.");
  const name = (number) => (number === 7 ? "Ключ" : undefined);
  assert.match(troubleWords({ kind: "altered", more: "7" }, name), /^„Ключ“ е променен извън/);
  assert.match(troubleWords({ kind: "altered", more: "8" }, name), /^Един от ключовете е променен извън/);
  assert.equal(troubleWords({ kind: "helloRefused", more: "" }), "Windows Hello не отвори ключовете. Напиши паролата.");
  assert.equal(troubleWords({ kind: "helloRefused", more: "0x00000002" }), "Windows Hello не отвори ключовете. Напиши паролата. (0x00000002)");
  for (const kind of ["disk", "", "toString"]) assert.equal(lockTrouble(kind, ""), null, kind);
  assert.equal(L.stays(1), "1 ключ се ползва от сесии и след заключването.");
  assert.equal(L.stays(3), "3 ключа се ползват от сесии и след заключването.");
});

test("the shortest password that the page names comes from the library", () => {
  assert.match(read("bridge/src/desk.rs"), /shortest_\w+: SHORTEST_PASSWORD/);
});

test("only a file that does not open can be put aside", () => {
  const can = ["notOpened", "damaged", "newer", "busy", "disk", "windows", ""].filter((kind) => canBePutAside({ kind, more: "" }));
  assert.deepEqual(can, ["notOpened", "damaged"]);
});

test("a key in a field that sessions see is asked about, and what stands there by right is not", () => {
  const made = "0123456789abcdef".repeat(2);
  for (const text of ["sk-made-up-not-real-1", `ключ ${made}`, `https://x.example/?key=${made}`, "eyJhbGciOiJub25lIn0.eyJzdWIiOiJtYWRlIn0.x", `eyJ${"a.b".repeat(65)}`, "https://user:made-up@host.example", "hf_madeUpNotRealAtAll", `X-Key: ${made}`])
    assert.ok(looksLikeKey(text), text);
  for (const text of ["", "Ключ за магазина", "https://n8n.example.com/api/v1", "https://n8n-2.europe-west-1.cloud.example.com:5678", "чете изпълненията, заглавка X-N8N-API-KEY", "workflow 4711, sk- е началото", "https://me@host.example", "NEXT_PUBLIC_SUPABASE_ANON_KEY_OF_THE_SHOP", "изпълненията на работните потоци от 2026-12-31"])
    assert.ok(!looksLikeKey(text), text);
});

test("for whom a secret is", () => {
  assert.equal(forWords(secret(), PROJECTS), "за никой проект");
  assert.equal(forWords(secret({ projects: [{ number: 1, folder: "C:\\Example\\shop" }, { number: 2, folder: "C:\\Example\\site" }] }), PROJECTS), "за Магазин, Сайт");
  assert.equal(forWords(secret({ all: true }), PROJECTS), "за всички проекти, и за новите");
  // The number alone does not make it the same project.
  assert.equal(forWords(secret({ projects: [{ number: 1, folder: "D:\\Old\\books" }] }), PROJECTS), "за books (вече го няма в списъка)");
});

test("the hour of the change, and the older one of the value", () => {
  const at = new Date(2026, 11, 29, 21, 5).getTime();
  const before = new Date(2026, 10, 3, 9, 7).getTime();
  assert.equal(changedWords(secret({ changed: at, valueSince: at + 900 })), "променена на 29 декември 2026, 21:05");
  assert.equal(changedWords(secret({ changed: at, valueSince: before })), "променена на 29 декември 2026, 21:05, стойността е от 3 ноември 2026, 09:07");
});

test("the seconds go down to one and not to zero", () => {
  assert.deepEqual([30_000, 29_001, 1, 0].map(leftWords), ["Ще се изчисти след 30 сек.", "Ще се изчисти след 30 сек.", "Ще се изчисти след 1 сек.", "Ще се изчисти след 0 сек."]);
});

test("the page writes nothing into a log and keeps nothing in the browser", () => {
  for (const file of readdirSync(join(import.meta.dirname, "../src")))
    assert.doesNotMatch(read(`src/${file}`), /console\.|localStorage|sessionStorage|indexedDB|navigator\.clipboard|execCommand/, file);
  for (const file of ["src/lib.rs", "src/desk.rs"]) assert.doesNotMatch(read(`bridge/${file}`), /println!|eprintln!|dbg!|log::/, file);
});
