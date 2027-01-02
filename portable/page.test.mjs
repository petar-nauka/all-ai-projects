// The pages „Прочети ме“ and “Read me”, two of each: node --test project-desk/portable/page.test.mjs
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { tmpdir } from "node:os";
import { CALLED, KINDS, PAGES, licencesIn, numberIn, pageFrom, questionsFor } from "./page.mjs";

const here = import.meta.dirname;
const read = (name) => readFileSync(join(here, name), "utf8").replaceAll("\r\n", "\n");
/** With the questions of „Помощ“ in their place. */
const whole = (name) => read(name).replace("{{questions}}", () => questionsFor(name));
/** With the name of the program put in, and the other facts not yet. */
const named = (page) => page.replace(/\{\{(name)\}\}/gi, (_, which) => CALLED[which]);
const source = named(whole("README-BG.txt"));
const facts = { ...CALLED, version: "0.3.0", built: "30.12.2026, 02:00" };
const [folder, installed] = KINDS.map((kind) => pageFrom(whole("README-BG.txt"), kind, facts));

test("each page is whole: no sign of the source is left, and the nine parts stand in their order", () => {
  for (const page of [folder, installed]) {
    assert.doesNotMatch(page, /\[\[|\]\]|\{\{|\}\}/);
    assert.deepEqual([...page.matchAll(/^(\d)\. [А-Я]/gm)].map((found) => found[1]).join(""), "123456789");
    assert.match(page, /Версия 0\.3\.0, построена на 30\.12\.2026, 02:00/);
    assert.doesNotMatch(page, /\n{4}/);
  }
});

const english = named(whole("README-EN.txt"));
/** What begins a line, or stands on it alone: a sign, a key, an address. The words are left out. */
const shape = (page) => page.split("\n").map((line) => /^(- |\d\) |\d\. |Ctrl\+\S+|\[\[.*|https?:.*|%.*|winget .*|\w+ --version)/.exec(line)?.[1] ?? (line ? "text" : ""));

test("the page in English says the same, line by line, and each names the other", () => {
  assert.deepEqual(shape(english), shape(source));
  for (const kind of KINDS) {
    const page = pageFrom(english, kind, facts);
    assert.doesNotMatch(page, /\[\[|\]\]|\{\{|\}\}/);
    assert.deepEqual(page.match(/[А-Яа-я][А-Яа-я :.]*/g), ["Тази страница на български: Прочети ме."]);
  }
  const [bg, en] = Object.keys(PAGES);
  assert.ok(source.includes(en) && english.includes(bg));
  // What has to be the same in both, and is easy to change in one alone.
  for (const word of ["secrets.desk", "secret-uses.jsonl", "database-copies", '"replaced"', "0.180", "/logout", "LICENSE.txt", "THIRD-PARTY-LICENSES.txt", "project-desk.sqlite"])
    assert.equal(english.split(word).length, source.split(word).length, word);
});

test("the page in English names the buttons with the words of the program", () => {
  const words = {
    "app/src/lib/firstWords.ts": ["First steps", "Start", "Not found"],
    "app/src/lib/pageWords.ts": ["Overview", "Settings"],
    "app/src/lib/menuWords.ts": ["Accounts and limits"],
    "app/src/lib/helpWords.ts": ["Help"],
    "app/src/lib/settingsWords.ts": ["See and change all…"],
    "app/src/lib/words.ts": ["Together"],
    "panels/projects/src/words.ts": ["Rules for the agents…"],
    "app/src/lib/updatesWords.ts": ["How to update"],
    "app/src/lib/networkWords.ts": ["Network with a proxy or its own certificates", "Pass them on to sessions and terminals"],
    "app/src/lib/windowsLoginWords.ts": ["Use the login set in Windows"],
    "panels/table/src/words.ts": ["New table", "Give a turn…"],
    "panels/keys/src/words.ts": ["Keys", "Change"],
    "panels/ideas/src/words.ts": ["Ideas", "Keep them in a file of the project…"],
    "panels/day/src/words.ts": ["Write a summary…"],
    "app/src/lib/messages/words.ts": ["Messages", "To several sessions…", "At a set time…"],
    "panels/secrets/src/lockWords.ts": ["Lock with a password"],
  };
  for (const [file, names] of Object.entries(words)) {
    const program = read(join("..", file));
    for (const name of names) {
      assert.ok(program.includes(name), `${file}: ${name}`);
      assert.ok(english.includes(`"${name}"`), name);
    }
  }
});

test("a stranger is not told of a version that they never had", () => {
  for (const page of [source, english]) assert.doesNotMatch(page, /0\.[1-4]\.\d|form-\d/);
});

test("the licences go with it, and one alone is none", () => {
  const folder = mkdtempSync(join(tmpdir(), "desk-licences-"));
  try {
    writeFileSync(join(folder, "LICENSE"), "MIT");
    assert.equal(licencesIn(folder), null);
    writeFileSync(join(folder, "THIRD-PARTY-LICENSES.txt"), "others");
    assert.deepEqual(licencesIn(folder).map(([, name]) => name), ["LICENSE.txt", "THIRD-PARTY-LICENSES.txt"]);
  } finally {
    rmSync(folder, { recursive: true });
  }
  const { resources } = JSON.parse(read("../app/src-tauri/tauri.installer.conf.json")).bundle;
  for (const name of [...Object.keys(PAGES), "LICENSE.txt", "THIRD-PARTY-LICENSES.txt"]) assert.ok(Object.values(resources).includes(name), name);
});

test("only the page of the folder says that nothing is installed, and only the other one how it is removed from Windows", () => {
  assert.match(folder, /Не се инсталира/);
  assert.doesNotMatch(folder, /инсталатор/i);
  assert.doesNotMatch(installed, /Не се инсталира|папката с програмата|цялата папка/);
  assert.match(installed, /инсталираните приложения/);
});

test("what is not marked stands in both pages, word for word", () => {
  const common = source.replace(/^\[\[(?!край)[^\n]*\n[\s\S]*?^\[\[край\]\]\n/gm, "\0").split("\0");
  assert.ok(common.length > 5);
  for (const piece of common.map((one) => one.replace(/^.*\{\{.*$/gm, "\0").split("\0")).flat())
    for (const page of [folder, installed]) assert.ok(page.includes(piece.trim()), piece.slice(0, 80));
});

test("the page and the installer name the choice with the same words, and it has all of them in both languages", () => {
  const words = (file) => Object.fromEntries([...read(file).matchAll(/^LangString (\w+) \$\{LANG_(?:BULGARIAN|ENGLISH)\} "([^"]*)"$/gm)].map(([, name, text]) => [name, text]));
  const [bg, en] = ["installer-bg.nsh", "installer-en.nsh"].map(words);
  assert.ok(installed.includes(`"${bg.dontUninstall}"`), bg.dontUninstall);
  assert.ok(english.includes(`"${en.dontUninstall}"`), en.dontUninstall);
  assert.deepEqual(Object.keys(en), Object.keys(bg));
  // The name may stand once in English and twice in Bulgarian: there it is “the app” the second time.
  const put = (text) => [...new Set(text.match(/\$\{?\w+\}?|\{\{\w+\}\}/g))].sort();
  for (const name of Object.keys(bg)) {
    assert.deepEqual(put(en[name]), put(bg[name]), name);
    assert.doesNotMatch(en[name], /[А-Яа-я]/);
  }
});

test("both pages name the newer buttons with the words of the program", () => {
  const words = {
    "app/src/lib/sessionWords.ts": ["Разговор (пробно)", "В терминал", "Как"],
    "app/src/lib/pageWords.ts": ["Общ преглед", "Настройки"],
    "app/src/lib/menuWords.ts": ["Акаунти и лимити"],
    "app/src/lib/helpWords.ts": ["Помощ"],
    "app/src/lib/settingsWords.ts": ["Виж и смени всички…"],
    "panels/projects/src/words.ts": ["Правила за агентите…"],
    "app/src/lib/accountWords.ts": ["Добави акаунт", "Може да се ползва във всички проекти"],
    "app/src/lib/words.ts": ["Маса", "Заедно"],
    "app/src/lib/windowsLoginWords.ts": ["Ползвай входа, зададен в Windows"],
    "panels/table/src/words.ts": ["Нова маса", "Дай ход…"],
    "panels/keys/src/words.ts": ["Клавиши", "Смени"],
    "panels/secrets/src/words.ts": ["Тайни", "Копирай"],
    "app/src/lib/messages/words.ts": ["Съобщения", "До няколко сесии…", "В определен час…"],
    "panels/secrets/src/lockWords.ts": ["Заключване с парола"],
  };
  for (const [file, names] of Object.entries(words)) {
    const program = read(join("..", file));
    for (const name of names) {
      assert.ok(program.includes(name), `${file}: ${name}`);
      for (const page of [folder, installed]) assert.ok(page.includes(`"${name}"`), name);
    }
  }
});

test("the keys on both pages are the first ones of the program, and it is said that they can be changed", () => {
  const first = [...read("../panels/keys/src/commands.ts").matchAll(/first: "([^"]+)"/g)].map((found) => found[1]);
  const code = { "\\": "Backslash", "[": "BracketLeft", "]": "BracketRight" };
  for (const page of [folder, installed]) {
    const told = [...page.matchAll(/^(Ctrl\+(?:Shift\+)?)(\S) {2,}/gm)].map(([, held, key]) => held + (code[key] ?? `Key${key}`));
    assert.ok(told.length > 10);
    assert.deepEqual(told.filter((key) => !first.includes(key)), []);
    assert.match(page, /^Това са първоначалните клавиши\.[^\n]*"Клавиши"[^\n]*"Смени"/m);
  }
});

test("both pages say that the keys of „Тайни“ do not travel with a copied folder", () => {
  for (const page of [folder, installed]) {
    assert.match(page, /secrets\.desk[^\n]*само[^\n]*на този компютър/);
    assert.match(page, /^Ctrl\+Shift\+T +.*"Тайни"/m);
  }
});

test("both pages say that a key that was pasted into „Тайни“ stays in the clipboard, and what to do", () => {
  for (const page of [folder, installed]) assert.match(page, /^- [^\n]*постави[^\n]*копираното на Windows[^\n]*Копирай нещо друго[^\n]*Win\+V/m);
});

test("both pages say how a session uses a key, with the words of the question, and what that does not guard from", () => {
  const program = read("../panels/secret-use/src/words.ts") + read("../panels/secrets/src/words.ts");
  for (const page of [folder, installed]) {
    const [says] = page.match(/^- Сесия ползва ключ\.[^\n]*/m) ?? [""];
    for (const name of ["Само този път", "До края на сесията", "Не", "Ползване на тайните"]) {
      assert.ok(program.includes(`"${name}"`), name);
      assert.ok(says.includes(`"${name}"`), name);
    }
    assert.match(says, /Командата получава ключа/);
    assert.match(says, /научава сама при старта си/);
    assert.doesNotMatch(says, /CLAUDE\.md|AGENTS\.md/);
    assert.match(page, /^Ctrl\+Shift\+Y +.*въпроса за ключ/m);
    assert.match(page, /secret-uses\.jsonl/);
    assert.doesNotMatch(page, /Никоя сесия няма бутон или команда/);
  }
});

test("both pages say how a project goes to another computer, with the words of the program, and what stays behind", () => {
  const program = read("../panels/parcel/src/words.ts") + read("../app/src/lib/pageWords.ts") + read("../panels/projects/src/words.ts");
  for (const page of [folder, installed]) {
    const [says] = page.match(/^Проект на друг компютър, с USB диск:[^]*?(?=\n\n\n)/m) ?? [""];
    for (const name of ["Запази проекта…", "Вземи проект…", "Провери копието…", "Заключи файла с парола"]) {
      assert.ok(program.includes(name), name);
      assert.ok(says.includes(`"${name}"`), name);
    }
    assert.match(says, /^Входовете в акаунтите и ключовете от "Тайни" не влизат/m);
    assert.match(says, /Claude Code и Codex не помнят разговора/);
  }
});

test("both pages say how something replaced is put back, and what „Облик“ deletes of it, with the words of the program", () => {
  const parcel = read("../panels/parcel/src/words.ts");
  const look = read("../app/src/lib/words.ts");
  for (const page of [folder, installed]) {
    const [back] = page.match(/^4\) Искаш заменен файл обратно\?[^\n]*/m) ?? [""];
    for (const name of ["Вземи проект…", "Покажи", "Заменено при предишно вземане"]) assert.ok(back.includes(`"${name}"`), name);
    assert.ok(parcel.includes('"Заменено при предишно вземане"') && parcel.includes('"Покажи"'));
    assert.match(back, /двойно щракване[^\n]*"files"[^\n]*Копирай[^\n]*не се връщат в програмата/);
    const [kept] = page.match(/^В папката "replaced"[^\n]*/m) ?? [""];
    assert.ok(look.includes("Пази текста на сесиите след затваряне") && kept.includes('"Пази текста на сесиите след затваряне"'));
    assert.match(kept, /файловете и черновите остават/);
  }
  // Before the button and after it: what is not deleted, and where it is.
  assert.equal(look.split("папката „replaced“ при данните на ${NAME}").length, 3);
});

test("both pages say what goes with the folder of the data, and that the first letters after a start wait", () => {
  for (const page of [folder, installed]) {
    const [away] = page.match(/^4\) Изтрий папката с данните[^\n]*/m) ?? [""];
    for (const what of ["входовете", "черновите", '"Тайни"', '"Вземи проект…" е заменило']) assert.ok(away.includes(what), what);
    assert.match(page, /^Каквото пишеш веднага след "Пусни" или "Продължи"[^\n]*чака[^\n]*Enter натискаш ти/m);
  }
});

test("a sign that is written wrong stops the making", () => {
  for (const [why, text] of [
    ["another kind", "[[в облака]]\nа\n[[край]]\n"],
    ["no end", "[[в папка]]\nа\n"],
    ["an end alone", "а\n[[край]]\n"],
    ["one in another", "[[в папка]]\n[[инсталирана]]\nа\n[[край]]\n[[край]]\n"],
    ["not on a line of its own", "а [[край]]\n"],
    ["an unknown fact", "{{час}}\n"],
  ])
    assert.throws(() => pageFrom(text, KINDS[0], facts), Error, why);
  assert.throws(() => pageFrom("а\n", "другаде", facts));
});

test("the number is read from the program itself, and a program without exactly one stops the making", () => {
  const info = (...four) => {
    const bytes = Buffer.alloc(52);
    bytes.writeUInt32LE(0xfeef04bd, 0);
    bytes.writeUInt32LE(0x10000, 4);
    four.forEach((one, i) => bytes.writeUInt16LE(one, 8 + [2, 0, 6, 4][i]));
    return bytes;
  };
  const other = Buffer.from("MZ нещо друго");
  assert.equal(numberIn(Buffer.concat([other, info(0, 2, 0, 0), other])), "0.2.0");
  assert.equal(numberIn(Buffer.concat([other, info(12, 34, 56, 0)])), "12.34.56");
  assert.throws(() => numberIn(other));
  assert.throws(() => numberIn(Buffer.concat([info(0, 1, 0, 0), info(0, 2, 0, 0)])));
});
