// „Други модели“: what is said of a place, and the page drawn in both languages: `npm run test:page`.
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { faultsOf } from "desk-words/faults";
import { bothLanguages, inLanguage, noBlankButton, openPages } from "../../panels/overview/scripts/pages.mjs";
import { byFit, fitWords, found, goesTo, keyHints, keysFor, listDay, moneyLines, newPlace, priceWords, troublesOf, underList, whyWords } from "../src/lib/modelPlaces.ts";
import { O } from "../src/lib/modelPlacesWords.ts";

const NOW = new Date(2027, 0, 1, 11, 30).getTime();
const place = (id, name, more = {}) => ({ id, name, connected: false, address: null, takesKey: true, tellsMoney: false, listNeedsKey: false, keysPage: "https://keys.invalid/", hosts: ["one.invalid"], textPage: null, keyId: null, listAt: null, ...more });
const ollama = place("ollama-cloud", "Ollama", { tellsMoney: true });
const here = place("ollama-here", "Ollama", { takesKey: false, keysPage: null, connected: true });
const router = place("openrouter", "OpenRouter", { tellsMoney: true });
const face = place("huggingface", "Hugging Face", { hosts: ["router.invalid", "api.invalid"], textPage: "https://text.invalid/" });
const infra = place("deepinfra", "DeepInfra");
const own = place("other-3", "Mine", { address: "https://api.invalid/v1", connected: true, keysPage: null });
const all = [ollama, here, router, face, infra];
const on = (one, keyId = 7) => ({ ...one, connected: true, keyId });
const known = (input, output, inputMost = input, outputMost = output) => ({ kind: "known", input, output, inputMost, outputMost });
const model = (name, more = {}) => ({ name, title: null, context: 200_000, contextHere: null, tools: "yes", price: known(150, 500), otherCharges: false, storesNothing: false, fits: "yes", ...more });
const list = (models, more = {}) => ({ at: NOW - 600_000, models, leftOut: 0, notOffered: 0, away: 0, pricesReadOn: null, ...more });
const money = (more = {}) => ({ at: NOW, included: null, bought: null, limit: null, limitLeft: null, used: null, ...more });
const fresh = (more = {}) => ({ list: null, listTrouble: null, money: null, moneyTrouble: null, ...more });

test("every text stands in both languages", () => assert.deepEqual(faultsOf(O), []));

test("what is left is what the service said, and nothing else", () => {
  const lines = (of, said) => moneyLines(of, money(said), NOW).map(({ what, sum }) => (sum ? `${what}: ${sum}` : what));
  const sum = (left, until = "2027-01-15T10:00:00Z") => ({ kind: "sum", left, of: 10_000, until });
  assert.deepEqual(lines(ollama, { included: sum(7250), bought: 2500 }), ["Остава от включеното в плана: 72,50 $, до 15 януари", "Купен кредит: 25 $"]);
  assert.deepEqual(lines(ollama, { included: sum(0), bought: 0 }), ["Включеното в плана свърши. Подновява се на 15 януари.", "Купен кредит: няма"]);
  assert.deepEqual(lines(ollama, { included: sum(0, null) }), ["Включеното в плана свърши."]);
  assert.deepEqual(lines(ollama, { included: sum(5, null) }), ["Остава от включеното в плана: 0,05 $"]);
  assert.deepEqual(lines(ollama, { included: { kind: "percent", left: 62, until: new Date(2027, 0, 1, 16).toISOString() } }), ["Остава от включеното в плана: 62%, до днес, 16:00"]);
  assert.deepEqual(lines(ollama, {}), []);
  // The limit of a key is not the credit.
  assert.deepEqual(lines(router, { limit: 1000, limitLeft: 840 }), ["Остава от лимита на ключа: 8,40 $"]);
  assert.deepEqual(lines(router, { used: 20 }), ["Ключът няма лимит. Колко кредит има, пише в страницата на OpenRouter."]);
});

test("a price is never rounded, and a zero of a service is its own word", () => {
  const of = (price, at = ollama, more = {}) => priceWords(model("m", { price, ...more }), at);
  assert.equal(of(known(150, 500)), "0,15 $ / 0,50 $");
  assert.equal(of(known(150, 600, 300, 1200)), "0,15 $ – 0,30 $ / 0,60 $ – 1,20 $");
  assert.equal(of(known(15, 3000)), "0,015 $ / 3 $");
  assert.equal(of(known(150, 500), router, { otherCharges: true }), "0,15 $ / 0,50 $ плюс друга такса");
  assert.equal(of({ kind: "unknown" }), "цената не е известна");
  assert.equal(of({ kind: "free" }, router), "безплатно, по думите на OpenRouter");
  assert.equal(of({ kind: "free" }, here), "безплатно, на този компютър");
});

test("under a list stands how its prices are read, and what is not in it", () => {
  const plain = list([model("a")]);
  assert.deepEqual(underList(plain, router), [O.perMillion]);
  assert.deepEqual(underList(list([model("a", { price: known(1, 2, 3, 4) })], { pricesReadOn: "2027-01-01" }), ollama).slice(1), ["Прочетени са в страницата на Ollama на 1 януари 2027. Сега може да са други.", O.spanHours]);
  assert.equal(underList(list([model("a", { price: known(1, 2, 3, 4) })]), face)[1], O.spanHuggingface);
  assert.deepEqual(underList(list([model("a", { price: { kind: "unknown" } })], { notOffered: 2, leftOut: 1 }), router), ["Още 2 имена не са в списъка: сами избират модел или не отговарят в разговор.", "Още 1 име не може да се ползва оттук."]);
});

test("a model that is not for a session says why", () => {
  const of = (at, more) => fitWords(model("m", more), at);
  assert.match(of(ollama, { fits: "noTools" }).says, /не чете файлове/);
  assert.match(of(here, { fits: "setShort", contextHere: 4096 }).says, /само 4[\s ]?096 токена/);
  assert.match(of(router, { fits: "shortContext", context: 32_000 }).says, /най-много 32[\s ]000/);
  // What a service did not say is not said for it.
  assert.equal(of(own, { fits: "unknown" }), null);
  assert.equal(of(here, { fits: "unknown" }).kind, "wait");
  assert.deepEqual(byFit([model("a", { fits: "noTools" }), model("b"), model("c", { fits: "unknown" })]).map((m) => m.name), ["b", "c", "a"]);
  assert.deepEqual(found([model("z-ai/glm-5.3"), model("x", { title: "GLM 5.3 Flash" }), model("qwen")], " glm 5.3 ").map((m) => m.name), ["z-ai/glm-5.3", "x"]);
});

test("to whom the text goes is said for each, and who passes it on is named so", () => {
  assert.match(goesTo(ollama).goes, /отива при Ollama, от всички проекти/);
  for (const one of [router, face]) assert.match(goesTo(one).goes, /и при фирмата, която пуска модела/);
  assert.match(goesTo(face).more[0], /Оттук не може да се поиска/);
  assert.match(goesTo(infra).more[0], /Google и Anthropic/);
  for (const one of [own, newPlace()]) assert.equal(goesTo(one).goes, O.goesAddress);
  assert.deepEqual([keyHints(face).length, keyHints(face)[2], keyHints(ollama).length], [3, "Ключът отива само при router.invalid и api.invalid.", 1]);
});

test("only a key that is by its name for this place is offered from „Тайни“", () => {
  const keys = ["Ollama", "GitHub", "HUGGING_FACE", "ollama 2", "OPENROUTER_API_KEY"].map((name, number) => ({ name, number }));
  const names = (of) => keysFor(of, keys).map((key) => key.name);
  assert.deepEqual([names(ollama), names(face), names(infra), names(newPlace())], [["ollama 2", "Ollama"], ["HUGGING_FACE"], [], []]);
});

test("each trouble has its words, and none is of another moment", () => {
  const now = (why, at = ollama) => whyWords(why, at, all, true);
  const later = (why, at = ollama) => whyWords(why, at, all, false);
  for (const why of ["noNet", "late", "broken", "wrongKey", "refused", "notFound", "tooMany", "serviceDown", "badAnswer", "tooLong", "badKey", "keyOfAnother", "needsKey", "noPlace", "badAddress", "locked", "secretsShut", "keyGone", "dataShut"])
    for (const say of [now, later]) assert.notEqual(say(why), O.why.unknown, why);
  assert.match(now("noNet"), /Ключът не е записан/);
  assert.doesNotMatch(later("noNet"), /не е записан/);
  assert.equal(now("noNet", newPlace()), O.why.nobody);
  assert.equal(now({ hasItsCard: "ollama-cloud" }, newPlace()), "Това е адресът на Ollama в облака. Свържи го от неговата карта.");
  // What is not known is not shown as it came.
  assert.equal(now("<b>x</b>"), O.why.unknown);
});

test("one fault is told once, and what was there stays", () => {
  const kept = list([model("a")]);
  const told = (more, at = on(ollama), had = kept) => troublesOf(fresh(more), at, all, had, NOW);
  assert.deepEqual(told({}), []);
  assert.deepEqual(told({ listTrouble: "locked", moneyTrouble: "locked" }), [O.why.lockedLater]);
  assert.deepEqual(told({ moneyTrouble: "badAnswer" }), ["Ollama не каза колко остава. Моделите могат да се ползват."]);
  assert.deepEqual(told({ moneyTrouble: "wrongKey" }), [O.why.wrongKey("Ollama")]);
  assert.deepEqual(told({ listTrouble: "late" }), ["Новият списък не се прочете. Показан е този от днес, 11:20.", O.why.late("Ollama")]);
  assert.deepEqual(told({ listTrouble: "notFound" }, own, null), [O.noListThere]);
  assert.equal(listDay(new Date(2026, 11, 31, 9, 5).getTime(), NOW), "31 декември 2026, 09:05");
});

// The page itself.
const said = (name, first, type = "") => [`let ${name} = $state${type}(${first})`, `let ${name} = $state${type}("${name}" in globalThis.deskGiven ? globalThis.deskGiven.${name} : ${first})`];
const starts = {
  "ModelPlaces.svelte": [said("places", "null", ".raw<Place[] | null>"), said("failed", "false"), said("adds", '""'), said("turnedOn", "[]", ".raw<string[]>")],
  "PlaceCard.svelte": [said("keys", "null", ".raw<KeyName[] | null>"), said("fresh", "null", ".raw<Fresh | null>"), said("list", "null", ".raw<List | null>"), said("got", "null", ".raw<Connected | null>"), said("oldKey", '""'), said("asks", '""', '<"" | "connect" | "refresh" | "remove">'), said("doing", '""', '<"" | "change" | "remove">'), said("open", "false"), said("why", "null", ".raw<Why | null>"), said("notRemoved", '""'), said("now", "Date.now()")],
  "PlaceHere.svelte": [said("fresh", "null", ".raw<Fresh | null>"), said("asks", "false"), said("removes", "false"), said("problem", '""')],
};
let pages;
before(async () => (pages = await openPages(join(import.meta.dirname, ".."), { starts })));
after(() => pages?.close());

const page = (name, given) => [name, "lib/ModelPlaces.svelte", { back: { words: "←", go() {} }, secrets() {}, changed() {} }, given];
const card = (name, of, given = {}) => [name, "lib/PlaceCard.svelte", { place: of, places: all, onconnected() {}, oncancel() {}, secrets() {} }, { now: NOW, keys: [{ number: 7, name: "K" }, { number: 2, name: `${of.name} 2` }], ...given }];
const local = (name, given) => [name, "lib/PlaceHere.svelte", { place: { ...here, connected: !given.away }, places: all, changed() {} }, given];
const locals = () => [
  local("not yet", { asks: true }),
  local("silent", { fresh: fresh({ listTrouble: "notRunning" }) }),
  local("taken away", { away: true }),
  local("to be taken away", { fresh: fresh({ list: list([]) }), removes: true, problem: "x" }),
  local("no model", { fresh: fresh({ list: list([]) }) }),
  local("only of the cloud", { fresh: fresh({ list: list([], { away: 3 }) }) }),
  local("all kinds", { fresh: fresh({ list: list([model("a"), model("b", { fits: "noTools" }), model("c", { fits: "setShort", contextHere: 4096 }), model("d", { fits: "shortContext" }), model("e", { fits: "unknown" })], { away: 1 }) }) }),
];
const cards = () => [
  ...all.filter((one) => one !== here).map((one) => card(`not connected, ${one.name}`, one)),
  card("a new one", newPlace()),
  card("refused", ollama, { why: "wrongKey" }),
  card("locked", ollama, { why: "locked" }),
  card("connected", on(ollama), { fresh: fresh({ money: money({ included: { kind: "sum", left: 7250, of: 10_000, until: "2027-01-15T10:00:00Z" }, bought: 2500 }) }), list: list([model("a"), model("b", { fits: "noTools" })]), open: true }),
  card("key refused later", on(router), { fresh: fresh({ moneyTrouble: "wrongKey" }) }),
  card("just connected", on(ollama), { got: { ...fresh(), keyId: 7, keyName: "K", sure: true }, oldKey: "K0", fresh: fresh({ moneyTrouble: "badAnswer" }) }),
  card("not sure", on(infra), { got: { ...fresh(), keyId: 7, keyName: "K", sure: false } }),
  card("another key", on(router), { doing: "change" }),
  card("to be removed", on(router), { doing: "remove", notRemoved: "x" }),
  card("without a key", { ...own, takesKey: false }, { doing: "remove", asks: "refresh" }),
];
const whole = () => [page("empty", { places: all }), page("adding", { places: all, adds: "openrouter" }), page("a new one", { places: all, adds: "other" }), page("connected", { places: [on(ollama), here, on(router), face, infra, own] }), page("failed", { failed: true }), page("after the new version", { places: all, turnedOn: ["Ollama"] }), page("with two", { places: all, turnedOn: ["Ollama", "OpenRouter", "DeepInfra"] })];

test("not one Bulgarian letter is left in English, and no button is blank", async () => {
  await bothLanguages(pages, [...locals(), ...cards(), ...whole()]);
  await noBlankButton(pages, [...locals(), ...cards(), ...whole()]);
});

const drawn = (one) => inLanguage("bg", () => pages.draw(one));
test("on the page each place stands once", async () => {
  const at = async (one) => {
    const html = await drawn(one);
    return [[...html.matchAll(/data-place="([^"]*)"/g)].map(([, id]) => id), [...html.matchAll(/data-adds="([^"]*)"/g)].map(([, id]) => id)];
  };
  const [empty, adding, mine, connected] = await Promise.all(whole().slice(0, 4).map(at));
  assert.deepEqual(empty, [["ollama-cloud", "ollama-here"], ["openrouter", "huggingface", "deepinfra", "other"]]);
  assert.deepEqual(adding, [["ollama-cloud", "ollama-here", "openrouter"], ["huggingface", "deepinfra", "other"]]);
  assert.deepEqual(mine, [["ollama-cloud", "ollama-here", "other"], ["openrouter", "huggingface", "deepinfra"]]);
  assert.deepEqual(connected, [["ollama-cloud", "ollama-here", "openrouter", "other-3"], ["huggingface", "deepinfra", "other"]]);
});

test("a key that is refused later takes the green sign away, and a service with trouble of its own does not", async () => {
  const sign = async (moneyTrouble) => /<span class="([a-z]+)[^>]*data-what="state"[^>]*>\s*([^<]*)</.exec(await drawn(card("x", on(router), { fresh: fresh({ moneyTrouble }) }))).slice(1).map((one) => one.trim());
  for (const why of ["wrongKey", "refused", "keyGone"]) assert.deepEqual(await sign(why), ["bad", O.keyFails]);
  for (const why of ["serviceDown", "noNet", "locked"]) assert.deepEqual(await sign(why), ["good", `✓ ${O.yes}`]);
});

test("the page with the cost is in reach at Ollama, and only there", async () => {
  const has = async (of) => (await drawn(card("x", of))).includes('data-do="money" title="https://ollama.com/settings"');
  assert.deepEqual([await has(on(ollama)), await has(ollama), await has(on(router))], [true, false, false]);
});

test("the sentence on where the text goes stands before „Свържи“, and a key of „Тайни“ can be taken", async () => {
  const html = await drawn(card("x", face));
  const places = ["при фирмата, която пуска модела", "Оттук не може да се поиска", 'data-do="connect"', "Ползвай „Hugging Face 2“"].map((words) => html.indexOf(words));
  assert.ok(places.every((at, i) => at > (places[i - 1] ?? 0)), `${places}`);
  assert.doesNotMatch(html, /Ползвай „K“/);
});

test("one and several are told apart, and several have „и“ before the last", async () => {
  const note = (html) => /data-what="turned-on">(.*?)</.exec(html.replace(/<!--.*?-->/gs, ""))[1];
  const of = async (...turnedOn) => note(await drawn(page("x", { places: all, turnedOn })));
  assert.match(await of("Ollama"), /^Ключът ти за Ollama вече работи .* се маха в/);
  assert.match(await of("Ollama", "OpenRouter", "DeepInfra"), /^Ключовете ти за Ollama, OpenRouter и DeepInfra вече работят .* се махат в/);
  assert.deepEqual(underList(list([], { notOffered: 1 }), router).slice(-1), ["Още 1 име не е в списъка: само избира модел или не отговаря в разговор."]);
});

test("OpenCode of our own: how much, from where and into which folder stand before the press", async () => {
  const of = (more = {}) => ["own", "lib/OwnOpenCode.svelte", { given: { version: "2.6.7", here: false, place: "C:\\made\\up", packed: 131_326_699, unpacked: 273_401_224, got: null, failed: null, ...more } }];
  const all = [of(), of({ got: 65_700_000 }), of({ here: true }), ...Object.keys(O.opencode.why).map((failed) => of({ failed }))];
  await bothLanguages(pages, all);
  const none = await drawn(of());
  for (const word of ["registry.npmjs.org", "131 MB", "273 MB", "C:\\made\\up", 'data-do="own-fetch"']) assert.ok(none.includes(word), word);
  const comes = await drawn(of({ got: 65_700_000 }));
  assert.ok(comes.includes("65 от 131 MB") && comes.includes('data-do="own-stop"') && !comes.includes('data-do="own-fetch"'), comes);
  const here = await drawn(of({ here: true }));
  assert.ok(here.includes('data-do="own-remove"') && !here.includes('data-do="own-fetch"'), here);
});
