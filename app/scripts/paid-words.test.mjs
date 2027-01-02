// From what a session with another model is paid: the same answer in every place of the window.
import assert from "node:assert/strict";
import { test } from "node:test";
import { eachPaid, paidAndLeft, paidFrom, paidRow } from "../src/lib/paidWords.ts";

const PLACES = [{ id: "ollama-cloud", tellsMoney: true }, { id: "openrouter", tellsMoney: true }, { id: "together", tellsMoney: false }];
const here = { place: "ollama-here", name: "Ollama" }, own = { place: null, name: "Моя" };
const all = (service) => [paidFrom(service), paidRow(service), eachPaid(service), paidAndLeft(service, PLACES)];

for (const language of ["bg", "en"])
  test(`a model on this computer is free everywhere, and a platform that he wrote may be: ${language}`, () => {
    globalThis.deskLanguage = () => language;
    for (const text of all(here)) assert.ok(/безплатно|free/i.test(text) && !/плаща|paid|сметка|account/i.test(text), text);
    for (const text of all(own)) assert.ok(/ако|if/i.test(text) && !/сметка|account|кредит|credit/i.test(text), text);
    for (const text of all({ place: "openrouter", name: "OpenRouter" })) assert.ok(/сметката ти в OpenRouter|your OpenRouter account/.test(text), text);
    delete globalThis.deskLanguage;
  });

test("what is left is where it can be seen", () => {
  const left = (place) => paidAndLeft({ place, name: "X" }, PLACES);
  for (const place of ["ollama-cloud", "openrouter"]) assert.equal(left(place), "Плаща се от сметката ти в X. Колко остава, пише в „Други модели“.");
  assert.equal(left("together"), "Плаща се от сметката ти в X. Колко остава, се вижда само там.");
  // A list that is not read yet says nothing of what a card shows.
  assert.equal(paidAndLeft({ place: "openrouter", name: "X" }, []), "Плаща се от сметката ти в X. Колко остава, се вижда само там.");
});
