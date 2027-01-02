// The question whether to look for a newer version, and its notice, drawn without a window and in both
// languages. Rust is not asked: what it would say is given here.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { createServer } from "vite";
import { faultsOf } from "../../words/faults.mjs";
import { N } from "../src/lib/newerWords.ts";

const app = join(import.meta.dirname, "..");
let said = "bg";
let vite, render, Strip, Field, newer;
before(async () => {
  globalThis.deskLanguage = () => said;
  vite = await createServer({
    root: app, configFile: join(app, "vite.config.ts"), logLevel: "error", appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
    // Of its own: the tests of the window run beside each other.
    cacheDir: "node_modules/.vite-newer",
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  Strip = (await vite.ssrLoadModule("/src/lib/NewerVersion.svelte")).default;
  Field = (await vite.ssrLoadModule("/src/lib/NewerField.svelte")).default;
  newer = await vite.ssrLoadModule("/src/lib/newer.svelte.ts");
});
after(async () => {
  delete globalThis.deskLanguage;
  await vite?.close();
});

const found = (more = {}) => ({ version: "0.6.0", news: { bg: "По-бързо.", en: "Faster." }, hidden: false, ...more });
const stands = (more = {}) => ({ lets: true, npm: true, opencode: null, own: "0.5.0", newer: null, end: null, told: null, ...more });
const state = (now, more = {}) => ({ stands: now, checking: false, pressed: false, fault: null, choose() {}, chooseNpm() {}, check() {}, open() {}, hide() {}, ...more });
const draw = (what, now, more, language = "bg") => {
  said = language;
  try {
    return render(what, { props: { newer: state(now, more) } }).body.replace(/<!--.*?-->/gs, "").replace(/\s+/g, " ").trim();
  } finally {
    said = "bg";
  }
};

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(N), []));

test("where there is nobody to ask nothing is drawn", () => {
  assert.equal(draw(Strip, null), "");
  assert.equal(draw(Field, null), "");
});

test("the question stands until it is answered, and neither answer is ahead of the other", () => {
  const asks = draw(Strip, stands({ lets: null }));
  assert.match(asks, /Да проверявам ли за нова версия\?/);
  assert.match(asks, /GitHub и npm виждат интернет адреса ти/);
  assert.deepEqual([...asks.matchAll(/data-control="(\w+)"/g)].map(([, kind]) => kind), ["quiet", "quiet"]);
  for (const lets of [true, false]) assert.equal(draw(Strip, stands({ lets })), "");
});

test("who allowed GitHub before npm was named is asked once more", () => {
  const asks = draw(Strip, stands({ npm: null }));
  assert.match(asks, /Да питам ли и npm за OpenCode\?.*data-do="newer-npm-yes".*data-do="newer-npm-no"/);
  for (const now of [stands(), stands({ npm: false }), stands({ lets: false, npm: null }), stands({ lets: null, npm: null })]) assert.doesNotMatch(draw(Strip, now), /newer-ask-npm/);
  assert.match(draw(Field, stands({ npm: false })), /data-do="newer-npm"/);
  assert.doesNotMatch(draw(Field, stands({ lets: false, npm: null })), /data-do="newer-npm"/);
});

test("a newer OpenCode is named, and that it was not tried here", () => {
  assert.match(draw(Field, stands({ opencode: "2.7.0" })), /OpenCode: има 2\.7\.0, още не е изпитана тук\./);
  assert.doesNotMatch(draw(Field, stands()), /още не е изпитана/);
});

test("a notice only to who has let it, and not after it was put away", () => {
  assert.match(draw(Strip, stands({ newer: found() })), /Има нова версия: 0\.6\.0\. Сега ползваш 0\.5\.0\..*По-бързо\./);
  for (const now of [stands({ lets: false, newer: found() }), stands({ newer: found({ hidden: true }) })]) {
    assert.equal(draw(Strip, now), "");
    assert.match(draw(Field, now), /Има нова версия: 0\.6\.0/);
  }
  assert.match(draw(Strip, stands({ lets: null, newer: found() })), /Да проверявам ли/);
});

test("what others wrote is a text and never a page", () => {
  const news = { bg: `<img src=x onerror="alert(1)"> [тук](https://b.example)`, en: null };
  for (const what of [Strip, Field]) {
    const drawn = draw(what, stands({ newer: found({ news }) }));
    assert.match(drawn, /&lt;img src=x/);
    assert.doesNotMatch(drawn, /<(img|a)\b/);
  }
  // Nothing in this language: the number alone, and not the text for others.
  assert.doesNotMatch(draw(Strip, stands({ newer: found({ news }) }), {}, "en"), /img|What is new/);
});

test("in English there is not one Bulgarian letter", () => {
  for (const now of [stands({ lets: null }), stands({ npm: null, opencode: "2.7.0" }), stands({ newer: found() }), stands()])
    for (const what of [Strip, Field]) assert.doesNotMatch(draw(what, now, { fault: "notKept" }, "en"), /[Ѐ-ӿ]/);
});

test("a failure is told only to who has pressed", () => {
  const time = () => "днес";
  const last = (more, pressed) => newer.lastCheck(stands(more), pressed, time);
  assert.equal(last({}, false), N.never);
  assert.equal(last({ end: "told", told: 1 }, false), N.last("днес"));
  assert.equal(last({ end: "told", told: 1, newer: found() }, true), N.checked("днес"));
  for (const [end, words] of [["noNetwork", N.noNetwork], ["strange", N.strange], ["tooOften", N.strange]]) {
    assert.equal(last({ end, told: 1 }, false), N.last("днес"));
    assert.equal(last({ end, told: 1 }, true), words);
  }
});

test("the page and Rust call the same things by the same names", () => {
  const rust = readFileSync(join(app, "src-tauri/src/newer.rs"), "utf8");
  const page = readFileSync(join(app, "src/lib/newer.svelte.ts"), "utf8");
  for (const name of ["newer_stands", "newer_choose", "newer_choose_npm", "newer_check", "newer_hide", "newer_open"]) {
    assert.match(rust, new RegExp(`pub fn ${name}\\(`));
    assert.match(page, new RegExp(`"${name}"`));
  }
  for (const [one, other] of [["NotKept", "notKept"], ["NotOpened", "notOpened"]]) {
    assert.match(rust, new RegExp(`^    ${one},$`, "m"));
    assert.match(page, new RegExp(`"${other}"`));
  }
  const when = readFileSync(join(app, "../crates/desk-newer/src/when.rs"), "utf8");
  for (const [one, other] of [["Told", "told"], ["NoNetwork", "noNetwork"], ["TooOften", "tooOften"], ["Strange", "strange"]]) {
    assert.match(when, new RegExp(`^    ${one},$`, "m"));
    assert.match(page, new RegExp(`"${other}"`));
  }
});

test("„Прочети ме“ speaks of it exactly when there is somebody to ask", () => {
  const rust = readFileSync(join(app, "src-tauri/src/newer.rs"), "utf8");
  const [, name] = /^const REPOSITORY: Option<&str> = (None|Some\("[^"]+"\));$/m.exec(rust);
  for (const [file, words] of [["README-BG.txt", N.lets], ["README-EN.txt", "Check for a new version"]])
    assert.equal(readFileSync(join(app, "../portable", file), "utf8").includes(words), name !== "None", file);
});
