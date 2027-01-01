// The marks, "Общ преглед" and the notices of Windows for a person to try, with stand-ins in
// place of Claude Code and Codex. The notices are real. `npm run by-hand:overview` opens the
// window, also a second time with what was made before; `npm run by-hand:overview -- words`
// only shows the words; `npm run by-hand:overview -- remove` removes its folder.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, openWindow, placeFor } from "./by-hand.mjs";

const WORDS = `Думи за сесия с Claude Code. Пишат се в терминала ѝ, с Enter:
  open      отваря се              work      започва работа
  ask       иска разрешение        question  задава въпрос
  plan      чака одобрен план      helper    помощник иска разрешение
  answer    все едно си отговорил  done      готово
  stop      прекъсната             fail      грешка: лимитът е достигнат
  exit 0    край                   exit 3    пада
  after 10 ask    същото, но след 10 секунди: имаш време да отвориш друг проект

Думи за разговор с Codex. Пишат се в реда за съобщение, с Enter:
  ask-command     иска да изпълни команда
  ask-question    задава въпрос
  long            работи, докато го спреш
  fail            грешка`;

const place = placeFor("project-desk-by-hand-overview");
if (process.argv[2] !== "words") {
  const data = join(place, "data");
  if (!existsSync(join(data, "project-desk.sqlite"))) {
    for (const name of ["Магазин", "Статии"]) {
      mkdirSync(join(place, "projects", name), { recursive: true });
      writeFileSync(join(place, "projects", name, "бележка.md"), "Пробен файл.\n");
    }
    execFileSync(join(built, "examples/seed.exe"), [data, join(place, "projects")]);
  }
  openWindow(place, { PROJECT_DESK_REAL_NOTICES: "1" });
  console.log(`Пробният прозорец се отваря. Пробната папка е: ${place}\n`);
}
console.log(WORDS);
