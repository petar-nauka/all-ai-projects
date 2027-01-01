// The conversations with Codex for a person to try, with the stand-in in place of Codex.
// `npm run by-hand:codex` opens the window, also a second time with what was made before;
// `npm run by-hand:codex -- remove` removes its folder.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { openWindow, placeFor } from "./by-hand.mjs";

const place = placeFor("project-desk-by-hand");
for (const n of [1, 2]) {
  mkdirSync(join(place, `Проект ${n}`), { recursive: true });
  writeFileSync(join(place, `Проект ${n}`, "бележка.md"), "Пробен файл.\n", { flag: "a" });
}
for (const account of ["codex-personal", "codex-work"]) {
  const home = join(place, "data/profiles", account);
  mkdirSync(home, { recursive: true });
  const who = { type: "chatgpt", email: `${account}@example.com`, planType: "plus", workspaceName: "Проба" };
  writeFileSync(join(home, "account.json"), JSON.stringify({ account: who, requiresOpenaiAuth: true }));
}
openWindow(place);
console.log(`Пробният прозорец се отваря. Папките за двата проекта са в: ${place}`);
console.log(`
С тези думи, написани на Codex, малката програма отговаря така:
  formats        отговор с таблица, списък, код и връзка
  which          казва само кой модел отговаря и какво е прикачено
  bad            отговор, който опитва да направи нещо, което не бива
  ask-command    иска да изпълни команда
  long           работи, докато го спреш`);
