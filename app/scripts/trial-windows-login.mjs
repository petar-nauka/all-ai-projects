// A login that is set in Windows, for one account: `npm run trial:windows-login`. The key is made up,
// Claude Code is a stand-in and nothing asks a model: the stand-in writes only the names that it sees.
import { copyFileSync, mkdirSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { built, check, family, left, open, place, prepare, screen, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const KEY = "example-windows-key-not-real";
const START = "article [data-do=start]";
const TICK = "[data-account-of=claude-work] [data-do=windows-login]";
const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
const filesIn = (at) => readdirSync(at, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? filesIn(join(at, e.name)) : [join(at, e.name)]));

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  mkdirSync(join(folders, "Проект 1"), { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "desk-claude-stand-in.exe"));
  let w;
  const start = async (key, address) =>
    (w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, ANTHROPIC_API_KEY: key, ANTHROPIC_BASE_URL: address, CLAUDE_CODE_SESSION_ID: "made-up" }));
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|desk-claude-.*)\.exe$/i.test(p.name));
  /** What works is asked about before it is stopped. */
  const closes = async () => {
    w.cross();
    await appears("dialog[aria-labelledby=closing]").then(() => w.click("[data-do=close-all]")).catch(() => {});
    await w.gone();
  };
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const tick = async (yes) => {
    await w.click("#tab-overview");
    if (await w.js(`!!document.querySelector("#accounts")`)) await w.click("#accounts");
    await appears(TICK);
    await press(TICK);
    await w.until(`document.querySelector(${q(TICK)}).checked===${yes}`);
  };
  /** A new session with this account in a terminal, up to the button. */
  const fresh = async () => {
    await w.click(`[data-tab="1"] .name`);
    await w.make("claude-work", "terminal");
    await appears(START);
    return words(START);
  };
  const sees = async () => {
    await w.until(`${screen}.some(r=>r.startsWith("[updates off"))`);
    return w.js(`${screen}.join("")`);
  };
  /** A message to the session in front, for a minute that comes. */
  const LINE = "[data-what=message-hour]";
  const BOX = "dialog[data-what=hour]";
  const forAnHour = async () => {
    await w.key("KeyG", "G", 71, 10);
    await press("dialog[data-what=messages] [data-do=at-hour]");
    await appears(BOX);
    const at = new Date(Math.ceil((Date.now() + 30_000) / 60_000) * 60_000);
    const hour = [at.getHours(), at.getMinutes()].map((n) => `${n}`.padStart(2, "0")).join(":");
    await w.js(`(()=>{const e=document.querySelector(${q(BOX)}+" input[type=time]");e.value=${q(hour)};e.dispatchEvent(new Event("input",{bubbles:true}))})()`);
    await sleep(100);
    await press(`${BOX} [data-do=save]`);
    await appears(LINE);
    return at.getTime();
  };
  const past = (at) => sleep(Math.max(0, at + 12_000 - Date.now()));
  const why = () => w.js(`document.querySelector(${q(LINE)})?.dataset.why ?? null`);
  const everywhere = async () => [
    await w.js(`document.documentElement.outerHTML.includes(${q(KEY)})`),
    filesIn(data).filter((file) => { try { return readFileSync(file).includes(KEY) || readFileSync(file).includes(Buffer.from(KEY, "utf16le")); } catch { return false; } }),
  ];

  await start(KEY);
  console.log("Without the tick");
  check("the button is the usual one", await fresh(), "Пусни");
  await press(START);
  check("the session does not see the key", (await sees()).includes("ANTHROPIC_API_KEY"), false);
  const unpaid = await forAnHour();
  check("a message waits for its hour here", await why(), null);

  console.log("With it");
  await tick(true);
  check("the names are there, and no value", await words("[data-account-of=claude-work] [data-what=windows-login-names]"), "Зададени в Windows: ANTHROPIC_API_KEY");
  const row = () => w.js(`[...document.querySelectorAll("[data-account-of=claude-work] dt")].find(e=>e.innerText==="Плащане").nextElementSibling.innerText`);
  check("the account no longer says that a subscription pays", await row(), "по входа, зададен в Windows");
  await w.picture("1-tick");
  await w.click(`[data-tab="1"] .name`);
  await past(unpaid);
  check("the message set before the tick did not go: the way of paying is another", await why(), "other");
  const before = agents().length;
  check("the button says that it is paid", await fresh(), "Пусни с входа от Windows, плаща се");
  check("nothing starts by itself", agents().length, before);
  await w.picture("2-before");
  await press(START);
  const seen = await sees();
  check("it sees the key, and nothing of another session", [seen.includes("ANTHROPIC_API_KEY"), seen.includes("CLAUDE_CODE_SESSION_ID")], [true, false]);
  check("the line above says it", (await words("[data-what=pays]")).startsWith("Вход от Windows плаща се"));
  check("the key is in no page and in no file", await everywhere(), [false, []]);

  console.log("The tick is taken away");
  await tick(false);
  check("the account says it again", await row(), "абонамент");
  // The terminal from above still works, with the key that it was given.
  await w.click(`[data-tab="1"] .name`);
  await appears("[data-what=pays-on]");
  check("the terminal that runs is still called paid", (await words("[data-what=pays]")).startsWith("Вход от Windows плаща се"));
  check("and it says until when", (await words("[data-what=pays-on]")).includes("докато не спреш програмата"));
  const paid = await forAnHour();
  await past(paid);
  check("a message for an hour does not go into it by itself", await why(), "pays");
  check("and it says why", (await words(LINE)).includes("още се плаща по входа от Windows"));
  await w.picture("3-goes-on");
  check("a new session is a login again", await fresh(), "Пусни");
  await tick(true);
  const first = agents();
  await closes();
  check("closed, and nothing is left", await left(first), []);

  console.log("The tick is there and nothing is set in Windows");
  await start(undefined);
  await fresh();
  const now = agents().length;
  await press(START);
  await appears("[data-what=other-model-held][data-why=nothing-in-windows]");
  check("nothing has started", agents().length, now);
  await w.picture("4-nothing-set");
  const second = agents();
  await w.close();
  check("closed, and nothing is left", await left(second), []);

  console.log("Only an address is set in Windows");
  await start(undefined, "https://example.invalid");
  await fresh();
  const then = agents().length;
  await press(START);
  await appears("[data-what=other-model-held][data-why=nothing-in-windows]");
  check("nothing has started with the login in the folder", agents().length, then);
  await w.picture("5-only-an-address");
  await w.close();
});
