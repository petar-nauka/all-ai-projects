// The number of the program is written in one place, `[workspace.package]` of src-tauri/Cargo.toml:
// from there Tauri writes it into the program, and the installer reads it in the program. The other
// files that must carry one are compared with it here.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const app = join(import.meta.dirname, "..");
const read = (...path) => readFileSync(join(app, ...path), "utf8").replaceAll("\r\n", "\n");
const cargo = read("src-tauri/Cargo.toml");
const number = cargo.match(/^\[workspace\.package\]\nversion = "(\d+\.\d+\.\d+)"$/m)?.[1];

test("the number stands in its one place", () => {
  assert.ok(number, "no [workspace.package] with a version in src-tauri/Cargo.toml");
  assert.notEqual(number, "0.1.0", "every build before 30 December 2026 has this one");
  assert.match(cargo, /^\[package\]\nname = "project-desk"\nversion\.workspace = true$/m);
});

test("the settings of Tauri have none, or it would go before the one of Cargo.toml", () => {
  for (const name of ["tauri.conf.json", "tauri.installer.conf.json"]) assert.equal(JSON.parse(read("src-tauri", name)).version, undefined, name);
});

test("package.json and the two files with the locked packages have the same one", () => {
  const lock = JSON.parse(read("package-lock.json"));
  const crates = read("src-tauri/Cargo.lock").split("\n[[package]]\n");
  const ours = ["project-desk", "desk-core", "desk-test-client"].map((name) => crates.find((one) => one.startsWith(`name = "${name}"\n`))?.match(/^version = "(.*)"$/m)?.[1]);
  assert.deepEqual([JSON.parse(read("package.json")).version, lock.version, lock.packages[""].version, ...ours], Array(6).fill(number));
});
