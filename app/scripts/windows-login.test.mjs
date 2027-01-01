// The tick for the login that is set in Windows, without a window: node --test scripts/windows-login.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { createServer } from "vite";
import { faultsOf } from "../../words/faults.mjs";
import { T } from "../src/lib/windowsLoginWords.ts";

const app = join(import.meta.dirname, "..");
let said = "bg";
let vite, render, Field, models;
before(async () => {
  globalThis.deskLanguage = () => said;
  vite = await createServer({
    root: app, configFile: join(app, "vite.config.ts"), logLevel: "error", appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
    // Of its own: the tests of the window run beside each other.
    cacheDir: "node_modules/.vite-windows-login",
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  Field = (await vite.ssrLoadModule("/src/lib/WindowsLogin.svelte")).default;
  models = await vite.ssrLoadModule("/src/lib/otherModels.ts");
});
after(async () => {
  delete globalThis.deskLanguage;
  await vite?.close();
});
const draw = (language, on, names, isLogin = names.length > 0) => {
  said = language;
  try {
    return render(Field, { props: { on, names, isLogin, busy: false, change: async () => {} } }).body.replace(/<!--.*?-->/gs, "").trim();
  } finally {
    said = "bg";
  }
};

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(T), []));

test("who has set nothing in Windows does not see it, unless it is on", () => {
  assert.equal(draw("bg", false, []), "");
  assert.match(draw("bg", true, []), /няма зададен вход/);
  // An address that some other tool has left is no login: nothing is offered, and it is said why.
  assert.equal(draw("bg", false, ["ANTHROPIC_BASE_URL"], false), "");
  const half = draw("bg", true, ["ANTHROPIC_BASE_URL"], false);
  assert.match(half, /Зададени в Windows: ANTHROPIC_BASE_URL/);
  assert.match(half, /Само адрес или модел не стига/);
});

test("who is paid goes by what works now, and before a start by the account", () => {
  const paid = (tick, works, started, service = false) => models.paidTo({ service, tick, works, with: started });
  // Nothing runs: the next start decides, whatever the one before it was.
  assert.deepEqual([paid(true, false, false), paid(false, false, true)], ["windows", null]);
  assert.equal(paid(true, true, true), "windows");
  // The tick was taken away while it works, or put while the login in the folder works.
  assert.equal(paid(false, true, true), "windows");
  assert.equal(paid(true, true, false), null);
  for (const [tick, works, started] of [[true, true, true], [false, false, false]]) assert.equal(paid(tick, works, started, true), "service");
});

test("nothing on the page asks the account for who is paid now", () => {
  const read = (name) => readFileSync(join(app, "src/lib", name), "utf8");
  assert.match(read("SessionView.svelte"), /byWindows = \$derived\(room\.paidTo\(session\) === "windows"\)/);
  assert.match(read("SessionView.svelte"), /:else if byWindows\}\s*<p class="pays"/);
  assert.match(read("LimitsField.svelte"), /room\.paidTo\(session\)/);
  assert.match(read("Accounts.svelte"), /parts\(account\.confirmed, p\.fromWindows \? OfWindows\.paysHow : undefined\)/);
  // The numbers of the login in the folder say nothing of the one that is used.
  assert.match(read("AllLimits.svelte"), /:else if p\.fromWindows\}[^{]*<td[^>]*>\{OfWindows\.noLimits\}/);
  assert.match(read("SessionView.svelte"), /!p\.fromWindows && short\(p\.id\)/);
  for (const name of ["HourBox", "HourLine", "MessageMenu", "SeveralBox"]) assert.match(read(`messages/${name}.svelte`), /room\.pays\(session\)/);
  for (const name of ["messages", "hours"]) assert.match(read(`messages/${name}.svelte.ts`), /room\.paysOn\(session\)/);
  assert.doesNotMatch(read("messages/several.svelte.ts"), /payment/);
});

test("the names, that it is paid by use, and off until it is ticked", () => {
  const off = draw("bg", false, ["ANTHROPIC_API_KEY"]);
  assert.match(off, /Зададени в Windows: ANTHROPIC_API_KEY/);
  assert.match(off, /плаща според ползването, не от абонамента/);
  assert.doesNotMatch(off, /<input[^>]*checked/);
  const on = draw("en", true, ["ANTHROPIC_API_KEY"]);
  assert.match(on, /<input[^>]*checked/);
  assert.match(on, /billed by usage, not from your subscription/);
  // A token of a subscription is not billed by usage: the line over every session holds for both.
  assert.match(on, /setup-token uses the subscription/);
  said = "en";
  assert.doesNotMatch(T.paysHow + T.trial, /usage|subscription/);
  said = "bg";
  assert.doesNotMatch(T.paysHow + T.trial, /според|абонамент/);
  assert.doesNotMatch(on, /[Ѐ-ӿ]/);
});

test("the button says who is paid, and a start without a login says what to do", () => {
  const { payWords, freshWords, reason } = models;
  assert.equal(payWords(T.payer, { why: "not-pressed" }, false), "Пусни с входа от Windows, плаща се");
  assert.equal(payWords(T.payer, null, true), "Продължи с входа от Windows, плаща се");
  assert.equal(freshWords(T.payer), "Нов разговор с входа от Windows, плаща се");
  const none = reason({ why: "nothing-in-windows" }, T.payer, "Claude · Личен");
  assert.equal(none.what, T.nothing);
  assert.match(none.todo, /не е пусната и нищо не е изпратено/);
  assert.equal(none.to, "accounts");
  const beside = reason({ why: "login-beside-address" }, T.payer, "Claude · Личен");
  assert.deepEqual([beside.what, beside.to], [T.beside, "accounts"]);
});
