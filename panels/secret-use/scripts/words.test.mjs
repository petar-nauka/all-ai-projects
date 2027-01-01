// What the question and the list of the uses say, without a page.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { faultsOf } from "../../../words/faults.mjs";
import { L, notOpened } from "../src/lockWords.ts";
import { allowedWords, aloud, andWords, endedWords, endWords, hour, leftWords, LINE, mixedIn, mixedWords, namesWords, othersWords, permissionWords, plainPieces, shortCommand, sinceWords, untilWords, usedWords, W, when } from "../src/words.ts";

const read = (file) => readFileSync(join(import.meta.dirname, "..", file), "utf8");
const library = (file) => read(`../../crates/desk-secret-use/src/${file}`);
const sources = ["src", "bridge/src"].flatMap((folder) => readdirSync(join(import.meta.dirname, "..", folder)).map((file) => `${folder}/${file}`));
const at = new Date(2026, 11, 30, 2, 5).getTime();

test("the three answers are those of the library", () => {
  const said = (name) => new RegExp(`pub const ${name}: &str = "([^"]+)"`).exec(library("question.rs"))[1];
  assert.deepEqual([W.once, W.untilTheEnd, W.no], [said("ONCE"), said("UNTIL_THE_END"), said("NO")]);
});

test("the line for a session says what desk-secret does", () => {
  const client = library("client.rs") + library("bin/desk_secret.rs");
  for (const word of ["list", "run", "--as"]) {
    assert.match(LINE, new RegExp(`\\b${word}\\b|${word} `));
    assert.ok(client.includes(`"${word}"`), word);
  }
  const minutes = /PATIENCE: Duration = Duration::from_secs\((\d+) \* 60\)/.exec(library("uses.rs"))[1];
  assert.ok(LINE.includes(`up to ${minutes} minutes`));
  assert.ok(!LINE.includes("\n"));
});

test("the words for the password are there in both languages, for all that the Rust side says", () => {
  assert.deepEqual(faultsOf(L), []);
  const kinds = [...read("bridge/src/desk.rs").split("impl From<SecretError> for NotOpened")[1].split("Self { kind, more }")[0].matchAll(/=> "(\w+)"/g)].map(([, kind]) => kind);
  assert.deepEqual(kinds, ["wrongPassword", "wait", "noHello", "notOpened"]);
  for (const kind of kinds) assert.ok(notOpened({ kind, more: "9" }), kind);
  assert.equal(notOpened({ kind: "wait", more: "9" }), "Пробвай пак след 9 сек.");
  for (const other of [new Error("no answer"), "refused", null, { kind: "else" }]) assert.equal(notOpened(other), null);
});

test("one and many", () => {
  assert.deepEqual([othersWords(0), othersWords(1), othersWords(2)], ["", "още 1 въпрос чака", "още 2 въпроса чакат"]);
  assert.equal(aloud("Сесия „А“ иска да ползва „К“", 1), "Сесия „А“ иска да ползва „К“. Чака отговора ти.");
  assert.equal(aloud("Сесия „А“ иска да ползва „К“", 3), "Сесия „А“ иска да ползва „К“. Чакат 3 въпроса.");
  const one = { number: 1, name: "К", variable: "K" };
  assert.match(untilWords([one]), /ще ползва тази тайна и/);
  assert.match(untilWords([one, one]), /ще ползва тези тайни и/);
  assert.equal(namesWords(["А", "Б"]), "„А“, „Б“");
  assert.deepEqual([andWords(["А"]), andWords(["А", "Б"]), andWords(["А", "Б", "В"])], ["„А“", "„А“ и „Б“", "„А“, „Б“ и „В“"]);
});

test("how long a question still waits", () => {
  assert.equal(leftWords(600_000), "Без отговор след 10 мин. сесията получава отказ.");
  assert.equal(leftWords(61_000), "Без отговор след 2 мин. сесията получава отказ.");
  for (const ms of [60_000, 1, -5]) assert.equal(leftWords(ms), "Без отговор до минута сесията получава отказ.");
});

test("the day and the hour", () => {
  assert.equal(hour(at), "02:05");
  assert.equal(sinceWords(at), "от 02:05");
  assert.equal(when(at, at + 60_000), "днес, 02:05");
  assert.equal(when(at, new Date(2026, 11, 31, 0, 1).getTime()), "вчера, 02:05");
  assert.equal(when(at, new Date(2027, 0, 1, 0, 1).getTime()), "30 декември 2026, 02:05");
});

test("how a use ended", () => {
  assert.equal(endedWords({ exit: 0 }, 0), "Завърши за по-малко от секунда.");
  assert.equal(endedWords({ exit: 0 }, 59), "Завърши за 59 сек.");
  assert.equal(endedWords({ exit: 3 }, 120), "Завърши с грешка (код 3) за 2 мин.");
  assert.equal(endedWords({ exit: 0 }, 3 * 3600 + 120), "Завърши за 3 ч. и 2 мин.");
  // The minutes never come to 60.
  assert.equal(endedWords({ exit: 0 }, 3599), "Завърши за 59 мин.");
  assert.equal(endedWords({ exit: 0 }, 2 * 3600 - 1), "Завърши за 1 ч. и 59 мин.");
  for (const how of ["stopped_by_user", "session_over", "asker_gone", "window_closed", "server_changed"]) assert.match(endedWords(how, 5), /^Спряна[^.]*\.$/);
  // Each way of the library has its words.
  const ways = /pub enum How \{([^}]*)\}/.exec(library("record.rs"))[1].match(/^ {4}([A-Z]\w+)/gm).map((way) => way.trim());
  assert.deepEqual(ways, ["Exit", "StoppedByUser", "SessionOver", "AskerGone", "WindowClosed", "ServerChanged"]);
  assert.equal(endWords({ notStarted: "check.mjs се промени, докато четеше" }), "Не е пусната: check.mjs се промени, докато четеше.");
  assert.equal(endWords({ ended: { how: { exit: 0 }, seconds: 5 } }), "Завърши за 5 сек.");
  for (const end of ["runs", "saidNo", "nobodyAnswered", "unknown"]) assert.match(endWords(end), /\.$/);
  for (const allowed of ["once", "until_the_end", "earlier"]) assert.match(allowedWords(allowed), /\.$/);
  assert.equal(allowedWords(null), "");
});

test("words with letters of two alphabets are named, each once", () => {
  const piece = (text, mixed = false) => ({ text, mixed });
  const command = [[piece("shop")], [piece("https://"), piece("сhop", true), piece(".example")], [piece("сhop", true)]];
  assert.deepEqual(mixedIn(command), ["сhop"]);
  assert.equal(mixedWords(["сhop"]), "В „сhop“ има букви от две азбуки. Думата може да не е тази, на която прилича.");
  assert.match(mixedWords(["сhop", "аpi"]), /^В „сhop“, „аpi“ има букви от две азбуки\. Думите/);
});

test("a command in one line, for the list", () => {
  assert.equal(shortCommand(["C:\\Program Files\\shop\\shop.exe", "say", "две думи", "a\nb"]), 'shop.exe say "две думи" "a b"');
  assert.equal(shortCommand(["C:/tools/shop.exe"]), "shop.exe");
  assert.equal(shortCommand([]), "");
  assert.deepEqual(plainPieces(["a\r\nb\nc"]), [[{ text: "a⏎b⏎c", mixed: false }]]);
});

test("whose use it was", () => {
  assert.equal(usedWords({ session: "Каталог", project: "Магазин" }), "сесия „Каталог“, проект „Магазин“");
  assert.equal(permissionWords({ session: "s1", sessionName: "Каталог", secret: 1, name: "К" }), "Сесия „Каталог“ ползва „К“, без да пита.");
});

test("the page, the bridge and the permissions name the same commands", () => {
  const inPage = [...(read("src/bridge.ts") + read("src/helperBridge.ts") + read("src/serverBridge.ts")).matchAll(/ask<[^>]*>\("(\w+)"/g)].map((m) => m[1]).sort();
  const names = (text) => [...text.matchAll(/"([a-z_]+)",?\n/g)].map((m) => m[1]).sort();
  const built = names(/Builder::new\(&\[([^\]]*)\]/.exec(read("bridge/build.rs"))[1]);
  const handled = /generate_handler!\[([^\]]*)\]/.exec(read("bridge/src/lib.rs"))[1].match(/\w+/g).sort();
  const allowed = [...read("bridge/permissions/default.toml").matchAll(/"allow-([a-z-]+)"/g)].map((m) => m[1].replaceAll("-", "_")).sort();
  assert.equal(inPage.length, 22);
  assert.deepEqual([built, handled, allowed], [inPage, inPage, inPage]);
});

test("nothing is written into a log or kept by the page", () => {
  for (const file of sources) assert.doesNotMatch(read(file), /console\.|localStorage|sessionStorage|println!|eprintln!|dbg!/, file);
});

test("no word is left that nothing shows", () => {
  const shown = sources.filter((file) => file.startsWith("src/")).map(read).join("\n");
  assert.deepEqual(Object.keys(W).filter((name) => !new RegExp(`\\bW\\.${name}\\b`).test(shown)), []);
});

test("beside the line stands what he would have to guess: which file, why, and when a session reads it", () => {
  assert.match(W.howText, /CLAUDE\.md за Claude Code.*AGENTS\.md за Codex/);
  assert.match(W.howText, /Без него сесията не знае, че може да поиска тайна\./);
  assert.match(W.howText, /Чете го, когато започва/);
});
