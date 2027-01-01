// What the types do not see in a file of texts, for the tests of the panels.
import { pairOf } from "./both.ts";

const CYRILLIC = /[Ѐ-ӿ]/;
/** Marks that no text holds of its own, given in place of a name or a number. */
const GIVEN = [701, 702, 703, 704];

/** `alike`: names of texts that are the same in both languages, such as the name of a program. */
export function faultsOf(words, alike = [], at = "") {
  const pair = pairOf(words);
  if (!pair) return [`${at || "it"} is not made by inBoth`];
  const [bg, en] = pair;
  const faults = [];
  for (const name of new Set([...Object.keys(bg), ...Object.keys(en)])) {
    const where = at + name;
    const [one, other] = [bg[name], en[name]];
    if (typeof one !== typeof other) faults.push(`${where}: only in one language`);
    else if (typeof one === "object") faults.push(...faultsOf(words[name], alike, `${where}.`));
    else {
      const say = (text) => (typeof text === "function" ? text(...GIVEN) : text);
      const [first, second] = [say(one), say(other)];
      if (!first.trim() || !second.trim()) faults.push(`${where}: empty`);
      if (CYRILLIC.test(second)) faults.push(`${where}: Bulgarian letters in the English`);
      if (!CYRILLIC.test(first) && !alike.includes(where)) faults.push(`${where}: no Bulgarian letters in the Bulgarian`);
      for (const given of GIVEN) if (first.includes(given) !== second.includes(given)) faults.push(`${where}: what is given at place ${GIVEN.indexOf(given) + 1} is only in one language`);
      const end = (text) => text.match(/(…|[.:?!])?$/)[0];
      if (end(first) !== end(second)) faults.push(`${where}: ends in another way`);
    }
  }
  return faults;
}
