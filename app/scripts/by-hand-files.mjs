// The drafts and "Изпрати откъса" for a person to try, on a small project made here.
// `npm run by-hand:files` opens the window, also a second time with what was made before;
// `npm run by-hand:files -- remove` removes its folder.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, openWindow, placeFor } from "./by-hand.mjs";

const place = placeFor("project-desk-by-hand-files");
const data = join(place, "data");
const project = join(place, "projects/Пробен проект");
if (!existsSync(join(data, "project-desk.sqlite"))) {
  mkdirSync(project, { recursive: true });
  writeFileSync(
    join(project, "статия.md"),
    "# Пробна статия\n\nПърви абзац. Маркирай го и натисни „Изпрати откъса“.\n\nВтори абзац. Лисицата каза на сина ѝ: „Ела!“\n",
  );
  writeFileSync(join(project, "бележки.md"), "Тук пиши каквото искаш.\n");
  // A stand-in with this file in the folder of its account takes a paste, as the real ones do.
  for (const account of ["claude-personal", "claude-work", "codex-personal", "codex-work"]) {
    mkdirSync(join(data, "profiles", account), { recursive: true });
    writeFileSync(join(data, "profiles", account, "received.txt"), "");
  }
  execFileSync(join(built, "examples/seed.exe"), [data, join(place, "projects")]);
}
openWindow(place);
console.log(`Пробният прозорец се отваря. Пробният проект е в: ${project}`);
