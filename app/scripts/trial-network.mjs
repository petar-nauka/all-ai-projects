// A proxy and certificates that are set in Windows, in the window: `npm run trial:network`. All values
// are made up and nothing goes out: the test client says only the names that it sees.
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { check, family, left, open, place, prepare, screen, text, trial } from "./window.mjs";

const q = JSON.stringify;
const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
const SECRET = "http://user:made-up-password@proxy.example:8080";

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const programs = join(place, "програми");
  mkdirSync(join(folders, "Проект 1"), { recursive: true });
  let w;
  const start = async (where) =>
    (w = await open(where, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, HTTPS_PROXY: SECRET, HTTP_PROXY: undefined, NO_PROXY: "localhost", CLAUDE_CODE_CERT_STORE: "system" }));
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|powershell)\.exe$/i.test(p.name));
  /** What works is asked about before it is stopped. */
  const closes = async () => {
    w.cross();
    await appears("dialog[aria-labelledby=closing]").then(() => w.click("[data-do=close-all]")).catch(() => {});
    await w.gone();
  };
  const goes = () => w.js(`document.querySelector("[data-do=network-goes]").checked`);
  const diagnostics = async () => {
    await w.click("#tab-overview");
    if (!(await w.js(`!!document.querySelector("[data-what=network]")`))) await w.click("#diagnostics");
    await appears("[data-what=network]");
  };
  /** What a new session with Claude Code and a new terminal see. */
  const seen = async (n) => {
    await w.click(`[data-tab="1"] .name`);
    await w.make("claude-work", "terminal");
    await w.click("article [data-do=start]");
    await w.until(`${screen}.some(r=>r.startsWith("[updates off"))`);
    const families = await w.js(`${screen}.join("")`);
    await w.click("[data-new=terminal]");
    await w.until(`/PS .*>$/.test(${screen}.join(""))`);
    await w.line(`"<$n:$([bool]$env:HTTPS_PROXY):$([bool]$env:NO_PROXY)>"`.replace("$n", n));
    await w.until(`${screen}.some(r=>r.startsWith("<${n}:"))`);
    return [families.includes("CLAUDE_CODE_CERT_STORE"), await w.js(`${screen}.find(r=>r.startsWith("<${n}:")).trim()`)];
  };

  console.log("Empty data");
  await start(join(place, "празно"));
  await diagnostics();
  check("they go along, and only the names are shown", [await goes(), await words("[data-what=network-names]")], [true, "Зададени в Windows: CLAUDE_CODE_CERT_STORE, HTTPS_PROXY, NO_PROXY"]);
  check("no value is on the page", await w.js(`document.documentElement.outerHTML.includes("made-up-password")`), false);
  await w.picture("1-network");
  await w.close();

  console.log("Data from before the choice");
  prepare(data, folders, programs);
  await start(data);
  check("neither a session nor a terminal gets them", await seen(1), [false, "<1:False:False>"]);
  await diagnostics();
  check("the tick is off", await goes(), false);
  await w.click("[data-do=network-goes]");
  await w.until(`document.querySelector("[data-do=network-goes]").checked`);
  check("the next ones get them", await seen(2), [true, "<2:True:True>"]);
  const first = agents();
  await closes();
  check("closed, and nothing is left", await left(first), []);
  await start(data);
  await diagnostics();
  check("the choice is kept", [await goes(), readFileSync(join(data, "network.txt"), "utf8")], [true, "yes"]);
  const last = agents();
  await w.close();
  check("closed, and nothing is left", await left(last), []);
});
