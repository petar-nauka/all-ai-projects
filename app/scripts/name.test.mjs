// The name of the program: one, and in its places alone. node --test scripts/name.test.mjs
import assert from "node:assert/strict";
import { cpSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { NAME } from "../../words/both.ts";
import { names, PLACES, rename } from "../../words/name.mjs";

const root = join(import.meta.dirname, "../..");
const read = (file) => readFileSync(join(root, file), "utf8").replaceAll("\r\n", "\n");

test("the page, Rust, the settings and the kit have the same name", () => {
  const all = names(root);
  assert.ok(all.length >= PLACES.length - 1);
  for (const [file, name] of all) assert.equal(name, NAME, file);
});

test("one run changes it in all of them, and nothing beside it", () => {
  const place = mkdtempSync(join(tmpdir(), "desk-name-"));
  try {
    const files = names(root).map(([file]) => file);
    for (const file of files) {
      mkdirSync(dirname(join(place, file)), { recursive: true });
      cpSync(join(root, file), join(place, file));
    }
    for (const bad of ["", " Име", "Име", 'A"B', "A/B", "A  B", "A ", "A".repeat(41)]) assert.throws(() => rename(place, bad), Error, bad);
    for (const [, name] of names(place)) assert.equal(name, NAME);
    const other = NAME === "Another-Name 2" ? "One more" : "Another-Name 2";
    assert.deepEqual(rename(place, other), files);
    assert.deepEqual(names(place), files.map((file) => [file, other]));
    rename(place, NAME);
    for (const file of files) assert.deepEqual(readFileSync(join(place, file)), readFileSync(join(root, file)), file);
  } finally {
    rmSync(place, { recursive: true });
  }
});

/** The first name of the program. It stays where something is found by it, and only there. */
const FIRST = "Project Desk";
const STAYS = {
  // The folder of the data.
  "app/src-tauri/src/main.rs": ['.join("Project Desk")'],
  "portable/README-BG.txt": ["%LOCALAPPDATA%\\Project Desk"],
  "portable/README-EN.txt": ["%LOCALAPPDATA%\\Project Desk"],
  "portable/help-bg.txt": ["%LOCALAPPDATA%\\Project Desk"],
  "portable/help-en.txt": ["%LOCALAPPDATA%\\Project Desk"],
  "portable/installer-bg.nsh": ["$LOCALAPPDATA\\Project Desk"],
  "portable/installer-en.nsh": ["$LOCALAPPDATA\\Project Desk"],
  "portable/installer.mjs": ["LOCALAPPDATA\\\\Project Desk", "%LOCALAPPDATA%\\\\Project Desk"],
  "portable/back-to-061.cmd": ["%LOCALAPPDATA%\\Project Desk", "$env:LOCALAPPDATA 'Project Desk'"],
  "portable/back-to-061.txt": ["%LOCALAPPDATA%\\Project Desk"],
  // The shortcut of the versions before.
  "app/src-tauri/src/named.rs": ['EARLIER: [&str; 1] = ["Project Desk"]'],
  // With another sentence „Тайни“ would not open, and a file of a project would not be known.
  "crates/desk-secrets/src/hello.rs": ['b"Project Desk, the key of the secrets under Windows Hello"', '"Project Desk secrets {}"'],
  "crates/desk-secrets/src/password.rs": ['b"Project Desk, the key of the secrets"'],
  "crates/desk-secrets/src/store.rs": ['"Project Desk, the file of the secrets"', '"Project Desk, a secret with a lock"', '"Project Desk, the secret {number}"'],
  "crates/desk-parcel/src/form.rs": ['"Project Desk parcel "'],
  "crates/desk-parcel/src/lock.rs": ['"Project Desk locked "'],
  "crates/desk-parcel/src/prepare.rs": ['"Project Desk replaced"'],
};
/** Folders that are not looked into: what a build has made there comes and goes while this reads. */
const PASSED = /^(node_modules|target|dist|out|gen|tests|examples|scripts|trial)$/;
const files = (folder) =>
  readdirSync(join(root, folder), { withFileTypes: true })
    .flatMap((one) => (one.isDirectory() ? (PASSED.test(one.name) ? [] : files(`${folder}/${one.name}`)) : one.isFile() ? [`${folder}/${one.name}`] : []))
    .filter((file) => /\.(ts|svelte|rs|html|json|mjs|cmd|txt|nsh)$/.test(file) && !/\.test\.mjs$|(^|\/)words\/name\.mjs$/.test(file));
/** What is no comment and no test. */
const code = (file) => {
  const text = file.endsWith(".rs") ? read(file).split("\n#[cfg(test)]\n")[0] : read(file);
  return text.replace(/<!--.*?-->|\/\*.*?\*\//gs, "").replace(/^\s*(\/\/|;|#(?!P)).*$/gm, "").replace(/\s\/\/ .*$/gm, "");
};

test("no other text has the name written out, neither this one nor the first", () => {
  const found = [];
  for (const file of ["app/src", "app/src-tauri/src", "app/src-tauri/crates", "crates", "panels", "portable", "words"].flatMap(files)) {
    let text = code(file);
    for (const place of PLACES) if (place[0] === file) text = text.replace(NAME, "");
    if (text.includes(NAME)) found.push(`${file}: ${NAME}`);
    for (const one of STAYS[file] ?? []) {
      // Gone from its place, a mark would be as bad as a new one.
      assert.ok(read(file).includes(one), `${file}: ${one}`);
      text = text.replaceAll(one, "");
    }
    for (const line of text.split("\n")) if (line.toLowerCase().includes(FIRST.toLowerCase())) found.push(`${file}: ${line.trim().slice(0, 160)}`);
  }
  assert.deepEqual(found, []);
});

test("in an English sentence it is “the app”, or the name in quotation marks", () => {
  const bare = [];
  const look = (file, mark, line) => {
    const left = line.replaceAll(`“${mark}”`, "").replaceAll(`"${mark}"`, "");
    if (left.includes(mark) && !/[Ѐ-ӿ]/.test(line)) bare.push(`${file}: ${line.trim().slice(0, 160)}`);
  };
  for (const file of ["app/src", "panels"].flatMap(files).filter((name) => name.endsWith(".ts")))
    for (const line of code(file).split("\n")) look(file, "${NAME}", line);
  for (const line of read("portable/README-EN.txt").split("\n")) look("README-EN.txt", "{{name}}", line);
  for (const line of read("portable/installer-en.nsh").split("\n")) for (const mark of ["${PRODUCTNAME}", "{{product_name}}"]) look("installer-en.nsh", mark, line);
  assert.deepEqual(bare, []);
});

test("the installer guards the folder of the data by its own name", () => {
  const guard = read("portable/installer.mjs").split("\n").filter((line) => line.includes("$LOCALAPPDATA"));
  assert.equal(guard.filter((line) => line.includes("$LOCALAPPDATA\\\\Project Desk\\\\")).length, 3);
  assert.deepEqual(guard.filter((line) => /LOCALAPPDATA\\\\\\?\$\{PRODUCTNAME\}/.test(line)).map((line) => line.trim().slice(0, 4)), ["old:"]);
  for (const file of ["portable/installer-bg.nsh", "portable/installer-en.nsh"]) {
    assert.equal(read(file).split("$LOCALAPPDATA\\Project Desk").length, 3, file);
    assert.doesNotMatch(read(file), /LOCALAPPDATA\\\$\{PRODUCTNAME\}/);
  }
});
