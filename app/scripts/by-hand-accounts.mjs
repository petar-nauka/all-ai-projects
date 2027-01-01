// The check of the account for a person to try, with stand-ins in place of Claude Code and
// Codex and with people who do not exist. `npm run by-hand:accounts` opens the window, also a
// second time with what was made before; `npm run by-hand:accounts -- boris` changes who is
// logged in, also while the window is open; `npm run by-hand:accounts -- remove` removes its
// folder.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, logIn, openWindow, placeFor } from "./by-hand.mjs";

const PEOPLE = {
  ana: "Влязла е Ана: ana@example.com, Example Lab. С нея започва пробата.",
  boris: "Влязъл е друг човек: boris@example.com, Example Studio.",
  "ana-org": "Влязла е пак Ана, но в друга организация: Example Press.",
  "ana-plan": "Влязла е пак Ана, с друг абонамент.",
  "ana-part": "Влязла е Ана, но програмата не показва организацията.",
  out: "Никой не е влязъл.",
};

const place = placeFor("project-desk-by-hand-accounts");
const data = join(place, "data");
const who = process.argv[2];
if (who && !(who in PEOPLE)) {
  console.log(`Няма такъв. Избери едно от: ${Object.keys(PEOPLE).join(", ")}.`);
  process.exit(1);
}
if (!existsSync(join(data, "project-desk.sqlite"))) {
  for (const n of [1, 2]) {
    mkdirSync(join(place, "projects", `Проект ${n}`), { recursive: true });
    writeFileSync(join(place, "projects", `Проект ${n}`, "бележка.md"), "Пробен файл.\n");
  }
  execFileSync(join(built, "examples/seed.exe"), [data, join(place, "projects")]);
}
if (who) {
  logIn(place, who);
  console.log(`${PEOPLE[who]} Важи за четирите пробни акаунта, от следващата проверка.`);
} else {
  openWindow(place);
  console.log(`Пробният прозорец се отваря. Пробната папка е: ${place}`);
}
