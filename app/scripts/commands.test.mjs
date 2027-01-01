// Every command that Rust offers to the page is allowed to it: `npm run test:page`. One that is left
// out compiles, passes the tests of Rust, and is refused in the window alone.
import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";

const app = resolve(import.meta.dirname, "..");
const read = (...path) => readFileSync(join(...path), "utf8").replace(/^\s*\/\/.*$/gm, "");
const sorted = (names) => [...new Set(names)].sort();
/** What stands between the brackets of `generate_handler!`, without the module of each. */
const offered = (rust) => {
  const found = [...rust.matchAll(/generate_handler!\[([^\]]*)\]/g)];
  assert.ok(found.length, "the list of the commands is found");
  return sorted(found.flatMap(([, list]) => list.split(",").map((one) => one.trim().split("::").pop()).filter(Boolean)));
};
/** What a build.rs names, each of which gets a permission. */
const named = (build) => sorted([...build.matchAll(/"([a-z][a-z_]*)"/g)].map(([, name]) => name));
const allowed = (text) => sorted([...text.matchAll(/"allow-([a-z-]+)"/g)].map(([, name]) => name.replaceAll("-", "_")));

test("the commands of the window", () => {
  const commands = offered(read(app, "src-tauri/src/main.rs"));
  const build = read(app, "src-tauri/build.rs");
  assert.deepEqual(named(build.slice(build.indexOf(".commands(&["), build.indexOf("]);"))), commands);
  assert.deepEqual(allowed(read(app, "src-tauri/capabilities/main.json")), commands);
});

const panels = resolve(app, "../panels");
for (const panel of readdirSync(panels).filter((name) => existsSync(join(panels, name, "bridge/build.rs"))))
  test(`the commands of panels/${panel}`, () => {
    const bridge = join(panels, panel, "bridge");
    const commands = offered(read(bridge, "src/lib.rs"));
    assert.deepEqual(named(read(bridge, "build.rs")), commands);
    assert.deepEqual(allowed(read(bridge, "permissions/default.toml")), commands);
  });
