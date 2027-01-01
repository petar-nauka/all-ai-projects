// What the menu of the tree offers for a place outside this window, and the words when something is
// not opened. The Rust side is a stand-in: nothing is opened here.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { createServer } from "vite";

const panel = join(import.meta.dirname, "..");
let vite, outside, bridge;
const calls = [];
let answer = () => null;

before(async () => {
  globalThis.window = globalThis;
  globalThis.__TAURI_INTERNALS__ = {
    transformCallback: () => 1,
    unregisterCallback: () => {},
    invoke: async (command, given) => {
      calls.push([command, given]);
      return answer(command, given);
    },
  };
  vite = await createServer({
    root: panel,
    configFile: false,
    logLevel: "error",
    appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    optimizeDeps: { noDiscovery: true },
    // Of its own: the tests of the panel run beside each other.
    cacheDir: "node_modules/.vite-outside",
  });
  outside = await vite.ssrLoadModule("/src/outside.ts");
  bridge = await vite.ssrLoadModule("/src/bridge.ts");
});
after(() => vite?.close());

const row = (kind, broken = false) => ({ kind, broken });
const offered = (...given) => outside.choices(...given).map(({ id, words, why }) => [id, words, !!why]);
const OPEN = ["outside", "Отвори с програмата по подразбиране"];
const SHOW = ["show", "Покажи в папката"];
const FOLDER = ["open-folder", "Отвори папката"];
const COPY = ["copy-path", "Копирай пътя"];

test("a file has two ways out and a path, a folder and the empty place one way and a path", () => {
  for (const known of [null, "opens", "noProgram"]) assert.deepEqual(offered(row("file"), known), [[...OPEN, false], [...SHOW, false], [...COPY, false]]);
  assert.deepEqual(offered(row("folder"), null), [[...FOLDER, false], [...COPY, false]]);
  assert.deepEqual(offered(null, null), [[...FOLDER, false], [...COPY, false]]);
});

test("what would run is pale and says why, and its place can still be shown", () => {
  assert.deepEqual(offered(row("file"), "runs"), [[...OPEN, true], [...SHOW, false], [...COPY, false]]);
  assert.match(outside.choices(row("file"), "runs")[0].why, /^Може да пусне програма\./);
});

test("a link that leads out is pale in both, and has a path of its own", () => {
  assert.deepEqual(offered(row("link"), "outsideRoot"), [[...OPEN, true], [...SHOW, true], [...COPY, false]]);
  assert.deepEqual(offered(row("link"), "folder"), [[...OPEN, true], [...SHOW, false], [...COPY, false]]);
  assert.deepEqual(offered(row("link"), "opens"), [[...OPEN, false], [...SHOW, false], [...COPY, false]]);
});

test("a name that is not text can be given to nobody", () => {
  assert.deepEqual(offered(row("file", true), null), [[...OPEN, true], [...SHOW, true], [...COPY, true]]);
  assert.deepEqual(offered(row("folder", true), null), [[...FOLDER, true], [...COPY, true]]);
});

test("the calls carry the number of the project and the path in it, never a whole path", async () => {
  calls.length = 0;
  answer = () => "opens";
  assert.equal(await bridge.howOpens(3, "Отчети/цени.xlsx"), "opens");
  await bridge.openFile(3, "Отчети/цени.xlsx");
  await bridge.showInFolder(3, "Отчети/цени.xlsx");
  await bridge.openFolder(3, "");
  await bridge.wholePath(3, "Отчети/цени.xlsx");
  const at = { root: 3, path: "Отчети/цени.xlsx" };
  assert.deepEqual(calls, [
    ["plugin:desk-files|how_opens", at],
    ["plugin:desk-files|open_file", at],
    ["plugin:desk-files|show_in_folder", at],
    ["plugin:desk-files|open_folder", { root: 3, path: "" }],
    ["plugin:desk-files|whole_path", at],
  ]);
});

test("an answer that did not come leaves the choice, and one that leads out does not", async () => {
  const says = async (code) => {
    answer = () => Promise.reject({ code, detail: null, onDisk: null });
    return bridge.howOpens(1, "а");
  };
  assert.equal(await says("outsideRoot"), "outsideRoot");
  assert.equal(await says("notFound"), null);
  assert.equal(await says("unknownRoot"), null);
});

test("each refusal of the Rust side has words of its own, with the name of the file", () => {
  const said = (code) => outside.notDone("Отчети/цени.xlsx", bridge.explain({ code, detail: null }));
  for (const code of ["runs", "noProgram", "longPath", "notFound", "outsideRoot", "accessDenied"]) {
    assert.match(said(code), /^„цени\.xlsx“: /, code);
    assert.doesNotMatch(said(code), /Windows отговори с грешка/, code);
  }
  assert.match(said("runs"), /„Покажи в папката“/);
  assert.equal(outside.notDone("", "Папката я няма."), "Папката я няма.");
});

test("what was copied is said by the name of the file, and of the project without one", () => {
  assert.equal(outside.copied("Отчети/цени.xlsx"), "Пътят на „цени.xlsx“ е копиран.");
  assert.equal(outside.copied(""), "Пътят на проекта е копиран.");
});

test("a save that did not go through opens nothing, and says so", () => {
  assert.match(outside.notSaved("Файлът е само за четене."), /^Файлът е само за четене\. .*не е отворен\.$/);
  assert.match(outside.notSaved(null), /^Файлът е променен и на диска\./);
});

test("the program allows each call that the page makes", () => {
  const read = (path) => readFileSync(join(panel, path), "utf8");
  const made = [...read("src/bridge.ts").matchAll(/call(?:<[^(]*>)?\("([a-z_]+)"/g)].map((m) => m[1]);
  assert.ok(made.includes("open_file") && made.includes("how_opens"));
  const [build, allowed] = [read("bridge/build.rs"), read("bridge/permissions/default.toml")];
  for (const command of made) {
    assert.ok(build.includes(`"${command}"`), command);
    assert.ok(allowed.includes(`"allow-${command.replaceAll("_", "-")}"`), command);
  }
});
