// What src/marks.ts finds in a text, without a window: `npm run test:marks`.
import { look } from "../src/marks.ts";

let failed = 0;
/** Each mark as its kind, `?` when it is only possible, its text and its line. */
function check(what, program, text, expected, signs = 0) {
  const seen = look(text, program);
  const marks = seen.marks.map((m) => `${m.kind}${m.known ? "" : "?"} ${m.text} ${m.line}`);
  const drawn = seen.pieces.filter((p) => p.mark !== null).map((p) => p.mark);
  const ok =
    JSON.stringify([marks, seen.signs]) === JSON.stringify([expected, signs]) &&
    seen.pieces.map((p) => p.text).join("") === text &&
    marks.every((_, n) => drawn.includes(n));
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify([expected, signs])}\n     seen     ${JSON.stringify([marks, seen.signs, seen.pieces])}`}`);
}

const C = "Claude Code";
const X = "Codex";
check("Claude Code: a command only at the start", C, "/clear сега", ["command /clear 1"]);
check("a word with a slash later is a name of a skill", C, "виж\n  /review и /deploy, /a/b", ["skill /review 2"]);
check("and at the start of a line it can also go alone", C, "виж\n/review сега", ["lineSkill /review 2"]);
check("the shell only at the start; a later line only if it goes alone", C, "!dir a\n!del b\n/etc/c г", ["shell !dir a 1", "line? !del b 2", "line? /etc/c 3"]);
check("files, folders, agents and what is in quotes", C, "@src/а.ts, „@src/б“ (@agent-x) @\"с интервал.md\"", ["file @src/а.ts 1", "file @src/б 1", "file @agent-x 1", "file @\"с интервал.md\" 1"]);
check("an address is not known", C, "до az@example.com.", ["inside? az@example.com 1"]);
check("words that spend more", C, "ultrathink, Ultracode, think hard, ultrathinking", ["effort ultrathink 1", "agents? Ultracode 1"]);
check("the cloud only at the start", C, "& а & б", ["cloud? & а 1"]);
check("a picture, once also after @", C, "снимки/а.png! @б.jpg в.pngx", ["picture? снимки/а.png 1", "file @б.jpg 1"]);
check("plain words", C, "120 км/ч, а/б, 1/2, № 5 # заглавие, C:\\папка\\а.md & б!", []);
check("Codex: a command only at the start and without a second slash", X, "/new сега", ["command /new 1"]);
check("which these are not", X, "виж /new @src/а !dir", []);
check("nor is a path", X, "/a/b в", []);
check("the shell", X, "!dir\n!del б", ["shell !dir 1"]);
check("but not in a long text", X, `!${"а".repeat(1000)}`, []);
check("skills and links, and no variables or sums", X, "$deploy-x, $100, $PATH, $path, $PATHS ${y} [$a](skill://a) [@b](plugin://b).", ["codexSkill $deploy-x 1", "codexSkill $PATHS 1", "codexLink [$a](skill://a) 1", "codexLink [@b](plugin://b) 1"]);
check("a name at the very end opens a list", X, "виж @src/а", ["codexList @src/а 1"]);
check("a picture alone", X, "C:\\а б.png", ["picture? C:\\а б.png 1"]);
check("Another program: nothing is known", "Друга", "/x @a $b", ["other? /x 1", "other? @a 1", "other? $b 1"]);
check("A sign that hides does not hide a mark", C, "а\n\u200b/re\u200bview \u202e@\u00adб", ["lineSkill /review 2", "file @б 2"], 4);
check("signs of every kind", C, "а\0б\u2028в\ufeffг\u3164д\u{e0041}\u{e0042}е\rж\ufe0f", [], 8);
check("but no pictures, lines and tabs", C, "❤️ 👨‍👩‍👧 1️⃣ ▶︎\r\n\tа", []);
check("an empty text", C, "", []);

const long = `${"дълъг текст /дума @файл ".repeat(9000)}`;
const from = performance.now();
const { marks } = look(long, C);
console.log(`     ${Math.round(long.length / 1000)} thousand letters with ${marks.length} marks: ${Math.round(performance.now() - from)} ms`);
console.log(failed ? `${failed} failed` : "all passed");
process.exitCode = failed ? 1 : 0;
