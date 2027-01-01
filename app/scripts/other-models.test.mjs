// The words about a model of another maker, paid with a key: `npm test`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { faultsOf } from "../../words/faults.mjs";
import { costLine, folds, W as ofOpenCode } from "../../panels/opencode/src/words.ts";
import { card, freshWords, goesOn, hasNoKey, money, payWords, priceOf, reason, W } from "../src/lib/otherModels.ts";

const ollama = {
  id: "ollama",
  name: "Ollama",
  client: "claude-code",
  keysPage: "https://ollama.com/settings/keys",
  moneyPage: "https://ollama.com/settings/billing",
  models: [
    { name: "glm-5.3-flash", input: 150, output: 500, context: 1_000_000 },
    { name: "kimi-k3", input: 3000, output: 15_000, context: 1_048_576 },
  ],
  readOn: "2026-12-30",
};

test("every text is there in both languages, with the same things put in it", () =>
  assert.deepEqual(faultsOf(W), []));

test("in English there is no Bulgarian, and a price and a day are written as one writes them there", (t) => {
  t.after(() => (globalThis.deskLanguage = undefined));
  globalThis.deskLanguage = () => "en";
  assert.deepEqual([150, 3000, 125].map(money), ["$0.15", "$3", "$0.125"]);
  const all = [...card(ollama, "glm-5.3-flash"), ...card(ollama, "some-new:9b")].flat().join("\n");
  assert.match(all, /\$0\.15 .*\$0\.50 .*30\/12\/2026/);
  const held = ["not-allowed-here", "key-gone", "key-shut", "key-changed", "somebody-is-logged-in", "login-not-known", "not-pressed"].map((why) => ({ why }));
  const said = [...held, { why: "new-version", worked: "1", now: "2" }, { why: "new-version", worked: "1", now: "0.0.0" }].map((one) => JSON.stringify(reason(one, "Ollama", "Work")));
  assert.doesNotMatch([all, ...said, ...Object.values(goesOn), payWords("Ollama", null, false), freshWords("Ollama")].join("\n"), /[Ѐ-ӿ]/);
});

test("who answers and through whom, in both languages", (t) => {
  assert.equal(W.answers("ergo", "Ollama"), "Отговаря: ergo, през Ollama");
  assert.equal(W.asks("ergo", "Ollama"), "Модел: ergo, през Ollama");
  t.after(() => (globalThis.deskLanguage = undefined));
  globalThis.deskLanguage = () => "en";
  assert.equal(W.answers("ergo", "Ollama"), "Answered by: ergo, through Ollama");
  assert.equal(W.asks("ergo", "Ollama"), "Model: ergo, through Ollama");
});

test("a price is written as it was read and never rounded", () => {
  assert.deepEqual([150, 500, 1400, 3000, 15_000, 125].map(money), ["0,15 $", "0,50 $", "1,40 $", "3 $", "15 $", "0,125 $"]);
  assert.equal(priceOf(ollama, "kimi-k3"), "3 $ / 15 $");
  assert.equal(priceOf(ollama, "some-new:9b"), "цената не е известна тук");
  assert.equal(priceOf(undefined, "kimi-k3"), "цената не е известна тук");
});

test("the card says where the text goes, who pays and who approves, and since when the price is", () => {
  const all = Object.fromEntries(card(ollama, "glm-5.3-flash"));
  assert.match(all["Къде отива текстът"], /^При Ollama, не при Anthropic/);
  assert.match(all["Как се плаща"], /0,15 \$ .*0,50 \$ .*30\.12\.2026/);
  assert.match(all["Кой разрешава"], /^Ти/);
  assert.match(all["Другите ти сесии"], /не може да им пише и те не могат да пишат на нея/);
  // No price is guessed for a model that is not in the list.
  const strange = Object.fromEntries(card(ollama, "some-new:9b"))["Как се плаща"];
  assert.match(strange, /не е известна тук: виж я в ollama\.com/);
  assert.doesNotMatch(strange, /\$/);
});

test("of OpenCode the card says the same servers and price, and what it does not have", (t) => {
  t.after(() => (globalThis.deskLanguage = undefined));
  const open = { ...ollama, id: "opencode-ollama", client: "opencode" };
  const [one, other] = [ollama, open].map((service) => Object.fromEntries(card(service, "glm-5.3-flash")));
  assert.equal(other["Къде отива текстът"], one["Къде отива текстът"]);
  assert.ok(other["Как се плаща"].startsWith(one["Как се плаща"]));
  assert.match(other["Кой разрешава"], /^Ти, .*всяка команда/);
  assert.match(other["Как се плаща"], /докато натиснеш „Спри хода“.*всяка стъпка се плаща/);
  assert.doesNotMatch(one["Как се плаща"], /сам не спира/);
  assert.match(other["Какво няма"], /Терминал/);
  globalThis.deskLanguage = () => "en";
  assert.doesNotMatch(card(open, "glm-5.3-flash").flat().join("\n"), /[Ѐ-ӿ]/);
});

test("every reason says that nothing was started, and what to do", () => {
  const plain = ["not-allowed-here", "key-gone", "key-shut", "key-locked", "key-changed", "somebody-is-logged-in", "login-not-known", "not-pressed"];
  for (const held of [...plain.map((why) => ({ why })), { why: "new-version", worked: "2.1.358", now: "2.1.359" }]) {
    const said = reason(held, "Ollama", "Проба");
    assert.ok(said.what, held.why);
    assert.match(said.todo, /^Сесията не е пусната и нищо не е изпратено\./, held.why);
  }
  assert.match(reason({ why: "new-version", worked: "2.1.358", now: "2.1.359" }, "Ollama", "Ollama").what, /от 2\.1\.358 на 2\.1\.359/);
  assert.doesNotMatch(reason({ why: "new-version", worked: "2.1.358", now: "0.0.0" }, "Ollama", "Ollama").what, /0\.0\.0/);
});

test("of a program that works without the tick it says what goes on and what does not", () => {
  assert.match(goesOn.conversation, /Ход, който вече тече, ще свърши\..*нищо не се плаща/);
  assert.match(goesOn.terminal, /продължава, докато ти не я спреш, и всяко съобщение в нея се плаща/);
});

test("an account off the list: where to put it back, and of one from another computer that nobody logs in to it", (t) => {
  t.after(() => (globalThis.deskLanguage = undefined));
  const both = (noKey) => ["bg", "en"].map((now) => ((globalThis.deskLanguage = () => now), reason({ why: "off-the-list", noKey }, "Ollama", "Проба")));
  for (const [plain, came] of [[both(false), both(true)]]) {
    assert.match(plain[0].todo, /нищо не се изпраща\. Върни го от „Акаунти“/);
    assert.match(came[0].todo, /от друг компютър.*през Ollama и се плаща с ключ.*Не влизай в него с акаунта си в Claude/);
    assert.match(came[1].todo, /another computer.*model from Ollama.*Do not log in to it with your Claude account/);
    assert.ok([...plain, ...came].every((said) => said.to === "accounts" && said.what.includes("Проба")));
  }
  assert.deepEqual([{ key: 0 }, { key: 3 }, null, undefined].map(hasNoKey), [true, false, false, false]);
});

test("the button always says that it is paid", () => {
  const words = [payWords("Ollama", null, false), payWords("Ollama", { why: "not-pressed" }, true), payWords("Ollama", { why: "new-version", worked: "1", now: "2" }, true)];
  assert.match(freshWords("Ollama"), /^Нов разговор.*плаща се$/);
  assert.deepEqual(words, ["Пусни с Ollama, плаща се", "Продължи с Ollama, плаща се", "Пусни въпреки това, плаща се"]);
});

test("the cost of OpenCode is only a least when something of it is not known", () => {
  const spent = { cost: 4_500_000, into: 1, out: 1, unknown: 0, unknownAtMost: 0 };
  assert.equal(costLine(spent, "2026-12-31", false)[0], "Дотук около 0,0045 $, по цени от 31.12.2026");
  const [known, not] = costLine({ ...spent, unknown: 1, unknownAtMost: 46_000_000 }, "2026-12-31", false);
  assert.equal(known, "Дотук поне 0,0045 $, по цени от 31.12.2026");
  assert.match(not, /^За 1 въпрос не е известно: най-много още 0,05 \$$/);
});

test("why there is no key names each reason, and what was held back stays in sight", () => {
  assert.deepEqual(faultsOf(ofOpenCode), []);
  for (const word of ["липсва", "сменен", "„Тайни“", "отметката", "5 минути"]) assert.ok(ofOpenCode.card.key("Ollama").includes(word), word);
  for (const why of ["network", "unclear", "notUnderstood"]) {
    assert.ok(ofOpenCode.own.held[why]);
    assert.equal(folds({ kind: "heldBack", why, place: "" }), "apart");
  }
});
