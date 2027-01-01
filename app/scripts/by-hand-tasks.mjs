// The tasks of a lead session for a person to try, with stand-ins in place of Claude Code and
// Codex. `npm run by-hand:tasks` opens the window, also a second time with what was made
// before; `npm run by-hand:tasks -- words` only shows the words; `npm run by-hand:tasks --
// remove` removes its folder.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, logIn, openWindow, placeFor } from "./by-hand.mjs";

const WORDS = `Думи за всяка сесия, с Claude Code и с Codex. Пишат се в нея, с Enter:
  propose   предлага четири задачи
  faults    предлага задачи с грешки
  result    връща резултат

Още думи за сесия с Claude Code:
  ask       иска разрешение        answer    все едно си отговорил
  fail      грешка: лимитът е достигнат
  work      започва работа         done      готово
  exit      край

Още думи за разговор с Codex:
  ask-command    иска да изпълни команда
  long           работи, докато го спреш
  fail           грешка

Поставен текст не се изпълнява. След твоя Enter сесията само казва, че работи.`;

const place = placeFor("project-desk-by-hand-tasks");
if (process.argv[2] !== "words") {
  const data = join(place, "data");
  if (!existsSync(join(data, "project-desk.sqlite"))) {
    for (const name of ["Магазин", "Статии"]) {
      mkdirSync(join(place, "projects", name), { recursive: true });
      writeFileSync(join(place, "projects", name, "бележка.md"), "Пробен файл.\n");
    }
    execFileSync(join(built, "examples/seed.exe"), [data, join(place, "projects")]);
    logIn(place, "ana", true);
    // With this file the stand-in takes a paste, as the real programs do.
    for (const account of ["claude-personal", "claude-work", "codex-personal", "codex-work"])
      writeFileSync(join(data, "profiles", account, "received.txt"), "");
  }
  openWindow(place);
  console.log(`Пробният прозорец се отваря. Пробната папка е: ${place}\n`);
}
console.log(WORDS);
