// The page of one task with all that is known of it, drawn without a window: what vouches for a condition
// and what does not, in both languages. The answer of the program is put where the page would keep it.
import assert from "node:assert/strict";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

const CYRILLIC = /[Ѐ-ӿ]/;
/** What the program answers and what a press opens, for the drawing. */
const GIVEN = [
  ["let detail = $state.raw<Detail | null>(null);", "let detail = $state.raw<Detail | null>((globalThis as any).deskGiven.detail);"],
  ["let asked = $state.raw<Row | null>(null);", "let asked = $state.raw<Row | null>((globalThis as any).deskGiven.row);"],
  ["let picking = $state<number | null>(null);", "let picking = $state<number | null>((globalThis as any).deskGiven.picking);"],
];
let vite, render, View, Card, placeOf, said = "bg";

before(async () => {
  globalThis.deskLanguage = () => said;
  globalThis.window = { __TAURI_INTERNALS__: { transformCallback: () => 1, invoke: () => new Promise(() => {}) } };
  const given = {
    name: "given", enforce: "pre",
    transform(code, id) {
      if (!id.endsWith("TaskView.svelte")) return;
      for (const [from, to] of GIVEN) assert.ok(code.includes(from), from), (code = code.replace(from, to));
      return code;
    },
  };
  vite = await createServer({
    // A cache of its own: the tests run beside each other, and one would throw away the cache of another.
    cacheDir: "../node_modules/.vite-view",
    root: join(import.meta.dirname, "../src"), configFile: false, plugins: [given, svelte({ configFile: false })], resolve: { dedupe: ["svelte"] },
    logLevel: "error", appType: "custom", server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  View = (await vite.ssrLoadModule("/TaskView.svelte")).default;
  Card = (await vite.ssrLoadModule("/DraftCard.svelte")).default;
  ({ placeOf } = await vite.ssrLoadModule("/tasks.svelte.ts"));
});
after(async () => {
  await vite?.close();
  delete globalThis.deskLanguage;
});

const row = { number: 7, project: 1, name: "Search", session: 1, group: "review", state: "Review", aside: false, answered: false, cause: null, failure: null, question: null, why: [], stale: [], since: [], changedAt: 0, revision: 1 };
const task = { number: 7, project: 1, attempt: 1, name: "Search", goal: "g", expected: "e", files: ["src"], accept: ["`npm test` passes"], note: null, own_copy: false, state: "Review", outcome: { text: "t", files: ["src/a"], proofs: [] }, checks: [] };
const whole = { task, stale: { files: [], checks: [], since: [] }, follows: "Yes", apart: [], gaps: [], outside: [], depends: [], answer: null, unsaved: null, toldLead: null, wrote: [], later: [], runs: [], forgot: false, decides: [], writers: [] };
const ran = (id, good, at, more = {}) => ({ id, command: "npm test", folder: "", sure: true, good, code: null, began: 0, at, ...more });
const seen = (good) => ({ id: 9, accept: 0, kind: "Seen", text: "npm test", at: 5, ran: ran(1, good, 5), again: null });
const old = { id: 2, accept: 0, kind: "Before", text: "read it", at: null, ran: null, again: null };
const own = { id: 3, accept: 0, kind: "Own", text: "read it", at: 5, ran: null, again: null };

function draw(page, props, language) {
  said = language;
  try {
    return render(page, { props }).body.replace(/<!--[^]*?-->/g, "");
  } finally {
    said = "bg";
  }
}
/** In English, when it is not in Bulgarian there. */
function view(more, { picking = null, checks = [], proofs = [], files, state = "Review" } = {}) {
  const outcome = { ...task.outcome, proofs };
  const now = { ...row, state };
  globalThis.deskGiven = { row: now, picking, detail: { ...whole, ...more, task: { ...task, state, checks, outcome, files: files ?? task.files } } };
  assert.match(draw(View, { row: now, host: {} }, "bg"), CYRILLIC);
  const english = draw(View, { row: now, host: {} }, "en");
  assert.doesNotMatch(english, CYRILLIC);
  return english;
}
const changed = (path) => ({ path, how: "Changed", hour: 0 });

test("a command that was seen is only seen, and what the session wrote of the check is named", () => {
  const plain = view({}, { checks: [seen(true)] });
  assert.ok(plain.includes("It was only seen that the command ended without an error, not what it checked."));
  assert.ok(!plain.includes("changed files that decide"));
  const decided = view({ decides: [{ check: 9, files: ["package.json", "tests/a.js"] }] }, { checks: [seen(true)] });
  assert.ok(decided.includes("The session itself changed files that decide what is checked: package.json, tests/a.js."));
  assert.ok(!view({}, { checks: [own] }).includes("only seen"));
  assert.ok(!view({}, { checks: [seen(false)] }).includes("only seen"));
});

test("a proof from before is nobody's until he confirms it", () => {
  const gaps = [{ Proof: 0 }];
  const text = view({ gaps }, { checks: [old] });
  assert.ok(text.includes("It is not known by whom") && !text.includes("✓"));
  assert.match(text, /data-control="main" data-do="confirm"/);
  const after = view({}, { checks: [old, own] });
  assert.ok(after.includes("✓ You: read it") && !after.includes('data-do="confirm"'));
});

test("files that were changed since he last had them are shown before he presses", () => {
  const text = view({ gaps: [{ Proof: 0 }], stale: { files: [], checks: [], since: [changed("src/a")] } }, { proofs: [{ accept: 0, text: "read it" }] });
  assert.match(text, /data-is="since"[^]*Changed since the result was saved[^]*src\/a · changed on/);
  assert.ok(!view({}).includes('data-is="since"'));
  // In the list of the changes after a check they are not said twice.
  const both = view({ stale: { files: [changed("src/a")], checks: [3], since: [changed("src/b")] } }, { checks: [own] });
  assert.equal(both.split("src/a · ").length, 2);
  assert.equal(both.split("src/b · ").length, 2);
});

test("in the list of the commands it is said which one proves nothing, and which may be from elsewhere", () => {
  const gaps = [{ Proof: 0 }];
  const text = view({ gaps, runs: [ran(3, true, 9, { command: "dir", sure: false }), ran(2, false, 8), ran(1, true, 7)] }, { picking: 0 });
  const rows = text.split('data-is="runs"')[1].split("<li>").slice(1);
  assert.ok(rows[0].includes("it may have run in another folder") && rows[0].includes("prove-by"));
  assert.ok(!rows[1].includes("prove-by"));
  assert.ok(rows[2].includes("ended with an error later") && !rows[2].includes("prove-by"));
  // After a restart the list is empty, and the page says why.
  assert.ok(view({ gaps, forgot: true }).includes("Commands are remembered while the app is open."));
  assert.ok(!view({ gaps }).includes("Commands are remembered"));
});

test("a named command that was seen and is no check is not said to be unseen", () => {
  const gaps = [{ Proof: 0 }];
  assert.ok(view({ gaps }).includes("The command has not been seen to end yet."));
  assert.ok(view({ gaps, runs: [ran(1, true, 7, { command: "dir" })] }).includes("The command has not been seen to end yet."));
  for (const more of [{ sure: false }, { folder: "app" }]) {
    const text = view({ gaps, runs: [ran(1, true, 7, more)] });
    assert.ok(text.includes("The command was seen to end, but it may have run in another folder") && !text.includes("has not been seen"));
  }
});

test("what the session wrote after its result is named, and offered for it", () => {
  const text = view({ later: ["src/late"] });
  assert.match(text, /Written by the session after the result was saved, and not named in it:.*<li>src\/late<\/li>/s);
  assert.ok(!view({}).includes('data-is="later"'));
});

test("of an accepted task he sees each file for which his press speaks", () => {
  const stale = { files: [changed("src/a")], checks: [3], since: [changed("src/b")] };
  const done = view({ stale }, { checks: [own], state: "Done" });
  assert.ok(done.includes('data-is="since"') && done.includes("src/b"));
});

test("when the folder is not there, it is said that nothing is known of the files", () => {
  assert.ok(view({ follows: "NoFolder" }).includes("The project folder cannot be found"));
});

test("before he approves, he sees which commands the session will be asked to run", () => {
  const draft = { id: 1, line: 1, name: "Search", goal: "g", expected: "e", files: "", depends: "", accept: "`npm test` passes\nit reads well\n`cargo test`", session: null, ownCopy: false };
  const props = { project: 1, shown: { key: null, text: "", changed: true, drafts: [draft], ofText: [], ofDrafts: [] }, draft, at: 0, remove() {}, changed() {} };
  assert.ok(draw(Card, props, "en").includes("The session will be asked to run: `npm test`, `cargo test`"));
  assert.match(draw(Card, props, "bg"), /Сесията ще бъде помолена да пусне: `npm test`/);
  const two = { ...props, draft: { ...draft, accept: "`npm test` and `npm run lint` pass" } };
  assert.ok(draw(Card, two, "en").includes("The session will be asked to run: `npm test`, `npm run lint`"));
  assert.ok(!draw(Card, { ...props, draft: { ...draft, accept: "it reads well" } }, "en").includes('data-is="will-run"'));
});

test("one main button: that of where the task stands, or that of the form that is open", () => {
  const mains = (state, group, detail, doing = null) => {
    globalThis.deskGiven = { detail: { ...whole, ...detail }, row: null, picking: null };
    placeOf(1).doing = doing;
    try {
      const page = draw(View, { row: { ...row, state, group }, host: { changes() {} } }, "bg");
      return [...page.matchAll(/<button[^>]*data-control="main"[^>]*>/g)].map(([one]) => /data-do="([^"]*)"/.exec(one)[1]);
    } finally {
      placeOf(1).doing = null;
    }
  };
  // Before a result there is no text and no check: the next step is that of its state.
  const none = { task: { ...task, outcome: null }, gaps: ["Text", { Proof: 0 }] };
  assert.deepEqual(["handed", "works", "waits"].map((group) => mains(group === "handed" ? "Queued" : "Working", group, none)), [["go"], [], ["go"]]);
  assert.deepEqual([mains("Failed", "failed", none), mains("Interrupted", "failed", none)], [["again"], ["again"]]);
  assert.deepEqual(mains("Review", "review", { gaps: ["Text", { Proof: 0 }] }), ["result"]);
  // A form has a main button of its own.
  const says = { task: { ...task, outcome: { ...task.outcome, proofs: [{ accept: 0, text: "12 passed" }] } }, gaps: [{ Proof: 0 }] };
  const old = { stale: { files: [{ path: "src/a.txt", how: "Changed", hour: 5 }], checks: [2], since: [] } };
  assert.deepEqual([mains("Review", "review", says), mains("Review", "review", old)], [["confirm"], ["prove-again"]]);
  assert.deepEqual([mains("Review", "review", says, "again"), mains("Review", "review", old, "again")], [["again-now"], ["again-now"]]);
});
