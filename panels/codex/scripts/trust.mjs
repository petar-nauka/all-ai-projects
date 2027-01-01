// What a project has set for Codex, in the built trial window and with the stand-in: `npm run trial:trust`.
// Nothing is started before the answer, "yes" and "no" reach Codex as they were said, and an answer can be
// taken back. With a folder as an argument the pictures of the window are kept there.
import { existsSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { family, left, open, sleep } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
let [failed, checks, tab] = [0, 0, 0];
function check(what, seen, expected = true) {
  checks++;
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

let w;
const q = JSON.stringify;
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const ready = () => appears(".panel[data-ready=true]");
const press = async (name) => {
  await w.until(`document.querySelector("[data-do=${name}]")?.disabled===false`);
  await w.click(`[data-do=${name}]`);
};
async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
}
/** The folder of the tab that was opened last. */
const home = () => {
  const plays = join(w.place, "plays");
  return join(plays, readdirSync(plays)[0], `${tab}`);
};
const started = () => join(home(), "started.json");
/** The word for Codex about the project at the last start. */
function word() {
  const { arguments: all } = JSON.parse(readFileSync(started(), "utf8"));
  const said = all.find((one) => one.startsWith("projects=")) ?? "";
  return [...new Set(said.match(/trust_level = '\w+'/g))];
}
const dark = (on) => w.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: on ? "dark" : "light" }] });
async function both(name) {
  for (const on of [false, true]) {
    await dark(on);
    await sleep(200);
    await w.picture(`${name}-${on ? "dark" : "light"}`);
  }
  await dark(false);
}

try {
  w = await open(pictures);
  console.log("The question");
  await begin("trust");
  await appears("[data-is=trust]");
  const card = await text("[data-is=trust]");
  for (const words of ["shop: npx -y made-up-shop-server", "search: https://example.com/mcp", "SessionStart: py .codex/start.py", "default_tools_approval_mode = approve", 'prefix_rule(pattern = ["git", "push"], decision = "allow")', "SHOP_TOKEN", "start.py", "AGENTS.md"])
    check(`the card names ${words}`, card.includes(words));
  check("no value of a variable is on the page", await w.js(`document.body.innerText.includes('"made-up"')`), false);
  check("the state says that the person is waited for", await text("[data-is=state]"), "Чака теб");
  await sleep(1000);
  check("nothing was started, and nothing can be sent", [existsSync(started()), await has(".panel[data-ready=true]")], [false, false]);
  check("one thing scrolls and not two", await w.js(`[...document.querySelectorAll("[data-is=trust] *")].filter(e=>e.scrollHeight>e.clientHeight+1&&getComputedStyle(e).overflowY==="auto").length`), 0);
  check("the card and its buttons are in the window", await w.js(`(()=>{const b=document.querySelector("[data-do=trust-no]").getBoundingClientRect();return b.top>0&&b.bottom<innerHeight&&b.right<innerWidth})()`));
  await both("1-asks");
  await w.js(`document.querySelector("[data-is=trust]").scrollIntoView({block:"end"})`);
  await sleep(200);
  await w.picture("1-asks-below");

  console.log("Yes");
  await press("trust-yes");
  await ready();
  check("Codex was told that it may use them", word(), ["trust_level = 'trusted'"]);
  await press("details");
  await appears("[data-is=uses-project]");
  check("the details say it", (await text("[data-is=uses-project]")).includes("Codex ползва настройките на проекта"));
  await w.picture("2-details");

  console.log("Decide again: the content has changed too");
  rmSync(started());
  writeFileSync(join(home(), "Моят проект", ".codex", "hooks.json"), "{}");
  await press("trust-again");
  await appears("[data-is=trust]");
  await sleep(500);
  check("nothing was started, and the hook is no longer there", [existsSync(started()), (await text("[data-is=trust]")).includes("SessionStart")], [false, false]);
  await press("trust-no");
  await ready();
  check("Codex was told that it may not", word(), ["trust_level = 'untrusted'"]);
  check("the details say that too", (await text("[data-is=uses-project]")).includes("без настройките на проекта"));

  console.log("What cannot be read");
  await begin("trust-unread");
  await appears("[data-is=trust]");
  check("only „Не“ is offered", [await has("[data-do=trust-yes]"), await has("[data-do=trust-no]"), await has("[data-is=folder-unread]")], [false, true, true]);
  await w.picture("3-not-all-is-read");
  await press("trust-no");
  await ready();
  check("and it holds", word(), ["trust_level = 'untrusted'"]);

  console.log("In English");
  await w.js(`globalThis.deskLanguage=()=>"en"`);
  await begin("trust");
  await appears("[data-is=trust]");
  check("the card has no Bulgarian letter but those of the folder", await w.js(`/[а-я]/i.test(document.querySelector("[data-is=trust]").innerText.replaceAll("Моят проект",""))`), false);
  await both("4-english");
  await w.js(`delete globalThis.deskLanguage`);

  console.log("Nothing is set there");
  await begin("echo");
  await ready();
  check("nobody is asked", await has("[data-is=trust]"), false);
  check("no error on the page", w.problems, []);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack ?? e}`);
  await w?.picture("failed").catch(() => {});
} finally {
  if (w) {
    const its = family(w.pid);
    await w.close();
    check("nothing is left running", (await left(its)).length, 0);
  }
}
console.log(`${checks} checks, ${failed} failed`);
process.exitCode = failed ? 1 : 0;
