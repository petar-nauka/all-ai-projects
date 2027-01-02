// „Прочети ме“ and “Read me” for the folder that is carried and for the installed program, from
// README-BG.txt and README-EN.txt. The two say the same, line by line: page.test.mjs. What only one of them says stands there between two lines, `[[в папка]]` or `[[инсталирана]]`
// and `[[край]]`. The rest is the same in both. In the place of `{{questions}}` come those of „Помощ“.
import { existsSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { asText, questionsFrom } from "./help.ts";

/** The name that the user sees, and where it comes from. */
export const PAGES = { "Прочети ме.txt": "README-BG.txt", "Read me.txt": "README-EN.txt" };
export const KINDS = ["в папка", "инсталирана"];
const END = "край";
/** The name of the program, as in the program itself. In capitals it is the title of the page. */
const { productName: NAME } = JSON.parse(readFileSync(join(import.meta.dirname, "../app/src-tauri/tauri.conf.json"), "utf8"));
export const CALLED = { name: NAME, NAME: NAME.toUpperCase() };

/** The page of one kind. Whatever in the source is not understood is an error, and not a line of the page. */
export function pageFrom(source, kind, facts) {
  if (!KINDS.includes(kind)) throw new Error(`Няма такава страница: ${kind}.`);
  let within = null;
  const lines = [];
  for (const line of source.replaceAll("\r\n", "\n").split("\n")) {
    const sign = line.match(/^\[\[(.+)\]\]$/)?.[1];
    if (!sign) {
      if (/\[\[|\]\]/.test(line)) throw new Error(`Знакът не е сам на реда си: ${line}`);
      if (!within || within === kind) lines.push(line);
    } else if (sign === END ? !within : within || !KINDS.includes(sign)) throw new Error(`Знакът [[${sign}]] не е на мястото си.`);
    else within = sign === END ? null : sign;
  }
  if (within) throw new Error(`След [[${within}]] няма [[${END}]].`);
  return lines.join("\n").replace(/\{\{(.*?)\}\}/g, (_, name) => {
    if (!Object.hasOwn(facts, name)) throw new Error(`Няма стойност за {{${name}}}.`);
    return facts[name];
  });
}

/** The number that Windows shows for a program, read in the program: Tauri writes it there at the build. */
export function numberIn(bytes) {
  // Begins what Windows calls VS_FIXEDFILEINFO: its sign, and the number of its form.
  const begin = Buffer.from([0xbd, 0x04, 0xef, 0xfe, 0, 0, 1, 0]);
  const at = bytes.indexOf(begin);
  if (at < 0 || bytes.indexOf(begin, at + 1) >= 0) throw new Error("Номерът на версията не се намира точно веднъж в програмата.");
  return [10, 8, 14].map((from) => bytes.readUInt16LE(at + from)).join(".");
}

const LICENCES = ["LICENSE", "THIRD-PARTY-LICENSES.txt"];
/** What has to go with a copy that is given to somebody: our licence and those of others, by the name in
 * the copy. They stand in the public copy of the source, in its first folder; elsewhere the folder is given.
 * Nothing when they are not there. */
export function licencesIn(folder) {
  if (!LICENCES.every((name) => existsSync(join(folder, name)))) return null;
  // With the end of its name Windows knows what opens it.
  return LICENCES.map((name) => [join(folder, name), name.replace(/^LICENSE$/, "LICENSE.txt")]);
}

const two = (n) => String(n).padStart(2, "0");
/** When a program was built, for a person: `30.12.2026, 02:00`. */
export function builtAt(program) {
  const at = statSync(program).mtime;
  return `${two(at.getDate())}.${two(at.getMonth() + 1)}.${at.getFullYear()}, ${two(at.getHours())}:${two(at.getMinutes())}`;
}

/** The questions of „Помощ“ for one of the pages: its middle part. */
export const questionsFor = (source) =>
  asText(questionsFrom(readFileSync(join(import.meta.dirname, source.replace("README", "help").replace(/BG|EN/, (two) => two.toLowerCase())), "utf8").replaceAll("{{name}}", NAME)));

/** The bytes of one of the pages for this program, with the mark that tells every Notepad how the letters are written. */
export function pageFor(program, kind, source) {
  const facts = { ...CALLED, version: numberIn(readFileSync(program)), built: builtAt(program), questions: questionsFor(source) };
  return `\ufeff${pageFrom(readFileSync(join(import.meta.dirname, source), "utf8"), kind, facts).replaceAll("\n", "\r\n")}`;
}
