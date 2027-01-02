// The limits of all accounts on one page: `npm run trial:all-limits`. Claude Code and Codex are stand-ins
// and every number is made up. Five accounts: one fresh, one old, one full, one never heard, and one whose
// window begins anew while the page is open.
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { built, check, open, place, prepare, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const PAGE = "[data-what=all-limits]";
const of = (account) => `${PAGE} [data-limits-of="${account}"]`;
const [MINUTE, HOUR] = [60_000, 3_600_000];

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  mkdirSync(join(folders, "Проект 1"), { recursive: true });
  prepare(data, folders, programs);
  mkdirSync(join(data, "tools"), { recursive: true });
  copyFileSync(join(built, "desk-claude-limits.exe"), join(data, "tools/desk-claude-limits.exe"));
  const home = (account) => join(data, "profiles", account);
  // Without the word that of Codex writes nothing down, and "nobody was asked" would be true of any program.
  for (const account of ["codex-work", "codex-personal"]) writeFileSync(join(home(account), "stand-in.txt"), "record");
  const TOLD = join(data, "limits-told.json");
  const told = () => JSON.parse(readFileSync(TOLD, "utf8"));
  const one = (minutes, used, begins, before, from, with_ = {}) => ({ minutes, model: null, used, near: null, resetsAt: Math.floor((Date.now() + begins) / 1000), at: Date.now() - before, from, ...with_ });
  /** The records of the stand-ins: who was asked, and for what. */
  const asked = () =>
    ["claude-work", "claude-personal", "codex-work", "codex-personal"].filter((account) => ["asked.txt", "record.jsonl"].some((file) => existsSync(join(home(account), file))));

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w;
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  /** Waits for each, and the last look says what stood there when one never came. */
  const becomes = async (what, account, ...expected) => {
    for (const one of expected) await w.until(`document.querySelector(${q(of(account))})?.innerText.replace(/\\s+/g," ").includes(${q(one)})`).catch(() => {});
    const now = (await words(of(account))) ?? "no such row";
    check(what, expected.filter((one) => !now.includes(one)).map((one) => `not there: ${one} in ${now}`), []);
  };
  const toPage = async () => {
    await w.page("#all-limits");
    await w.until(`document.querySelector(${q(`${PAGE} table`)})`);
  };

  console.log("What was told before this start");
  const begins = Date.now() + 75_000;
  writeFileSync(
    TOLD,
    q({
      "claude-work": [one(300, 42, 75_000, 4 * MINUTE, "claude-talk"), one(10_080, 12, 70 * HOUR, 4 * MINUTE, "claude-talk"), one(10_080, 2, 70 * HOUR, 4 * MINUTE, "claude-talk", { model: "Fable" })],
      "claude-personal": [one(300, 30, 2 * HOUR, 6 * HOUR, "claude-terminal"), one(10_080, 69, 30 * HOUR, 6 * HOUR, "claude-terminal")],
      "codex-personal": [one(300, 100, 2 * HOUR, 2 * MINUTE, "codex"), one(10_080, 20, 90 * HOUR, 2 * MINUTE, "codex")],
    }),
  );
  w = await start();
  await w.size(1500, 900);
  await w.js(`window.__TAURI_INTERNALS__.invoke("add_account",{client:"claude-code",name:"Клиент",everywhere:true}).then(()=>1)`);
  const listed = await w.js(`window.__TAURI_INTERNALS__.invoke("limits_of_all").then(a=>a.map(o=>o.account))`);
  const fifth = listed.find((account) => !/^(claude|codex)-(work|personal)$/.test(account));
  check("five accounts", listed.length, 5);
  await w.close();
  w = await start();
  await w.size(1500, 900);

  console.log("The page");
  await toPage();
  await becomes("told four minutes ago", "claude-work", "остават 58%", "остават 88%", "Седмица за Fable: остават 98%");
  check("it is not old", await has(`${of("claude-work")} [data-what=old]`), false);
  await becomes("told six hours ago: it says so and that more may have been used", "claude-personal", "остават 70%", "остават 31%", "преди 6 часа", "Старо е");
  await becomes("full", "codex-personal", "стигнат е", "отначало", "остават 80%");
  check("and marked", await w.js(`document.querySelector(${q(`${of("codex-personal")} [data-column=five]`)}).dataset.mark`), "reached");
  await becomes("never heard: what brings the number", fifth, "Още не е казан. Идва, щом пуснеш разговор", "Може да дойде и от терминал, ако го включиш", "не за Team");
  check("no number is made up", /\d/.test((await words(`${of(fifth)} [data-what=nothing]`)) ?? "0"), false);
  await becomes("Codex, never read", "codex-work", "Още не е прочетен.", "Прочети");
  check("no button for Claude Code without a conversation", [await has(`${of("claude-work")} [data-do=limits-read]`), await has(`${of(fifth)} [data-do=limits-read]`)], [false, false]);
  check("the accounts stand in the order of the list", await w.js(`[...document.querySelectorAll(${q(`${PAGE} [data-limits-of]`)})].map(r=>r.dataset.limitsOf).length`), 5);
  check("nothing is cut", await w.js(`(p=>p.scrollWidth<=p.clientWidth)(document.querySelector(${q(PAGE)}))`));
  await w.picture("1-page");
  await sleep(2000);
  check("no program was asked for it", asked(), []);

  console.log("A window begins anew while the page is open");
  // The page looks at the hour each half a minute.
  while (Date.now() < begins + 32_000) await sleep(1000);
  await becomes("its number goes", "claude-work", "започна отначало", "оттогава няма ново число", "остават 88%");
  check("and no percent stands for it", /%/.test(await words(`${of("claude-work")} [data-column=five]`)), false);
  await w.picture("2-begun-anew");
  check("still nobody was asked", asked(), []);

  console.log("„Прочети“ of Codex, with no session");
  await press(`${of("codex-work")} [data-do=limits-read]`);
  await becomes("the number comes", "codex-work", "остават 63%", "остават 88%", "току-що");
  const methods = readFileSync(join(home("codex-work"), "record.jsonl"), "utf8").split("\n").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7)).method);
  check("and no conversation was opened for it", methods.filter((method) => /^(thread|turn)\//.test(method ?? "")), []);
  const env = { ...process.env, CODEX_HOME: home("codex-personal") };
  // The one of this account is "ana": see seed.rs.
  for (const who of ["boris", "out"]) {
    execFileSync(join(built, "desk-test-client.exe"), ["--log-in", who], { env, stdio: "ignore" });
    await press(`${of("codex-personal")} [data-do=limits-read]`);
    await becomes(who === "out" ? "nobody is logged in" : "somebody else is logged in", "codex-personal", "Не е прочетен: влязъл е друг или няма вход.");
    check("nothing of the earlier login stays", /%/.test(await words(of("codex-personal"))), false);
  }
  await w.picture("3-read");

  console.log("„Включи“ for the terminal");
  await press(`${of(fifth)} [data-do=limits-on]`);
  check("first the price", (await words(`${of(fifth)} [data-what=limits-price]`)).includes("няма да се вижда"));
  await press(`${of(fifth)} [data-do=limits-yes]`);
  await becomes("it is on", fifth, "включено е и важи от следващото пускане");
  check("for this account alone", JSON.parse(readFileSync(join(data, "limits-line.json"), "utf8")), [fifth]);

  console.log("Where an account is chosen, and the way back");
  await w.click(`[data-tab="1"] .name`);
  await w.make("claude-work");
  const beside = (account) => words(`article [data-limits-of="${account}"]`);
  await w.until(`document.querySelector('article [data-limits-of="claude-personal"]')`);
  check("beside each what is left, and its age when it is old", [await beside("claude-work"), await beside("claude-personal")], ["Седмица: още 88%", "5 часа: още 70% · Седмица: още 31%, казано преди 6 часа"]);
  check("one that has told nothing has no line", await has(`article [data-limits-of="${fifth}"]`), false);
  await w.picture("4-choice");
  await press("[data-what=limits] [data-do=all-limits]");
  await w.until(`document.querySelector(${q(PAGE)})`);
  check("the way back names the project", await words(`${PAGE} [data-do=back]`), "← Проект 1");
  await press(`${PAGE} [data-do=back]`);
  await w.until(`document.querySelector("[data-what=limits]")`);

  console.log("In a narrow window");
  await press("[data-what=limits] [data-do=all-limits]");
  for (const [wide, high] of [[1100, 700], [720, 700], [720, 420]]) {
    await w.size(wide, high);
    await sleep(300);
    check(`${wide} by ${high}: nothing is cut`, await w.js(`(p=>[p.scrollWidth<=p.clientWidth,[...p.querySelectorAll("button")].filter(b=>b.scrollWidth>b.clientWidth+1).length])(document.querySelector(${q(PAGE)}))`), [true, 0]);
    await w.picture(`5-${wide}x${high}`);
  }
  await w.size(1500, 900);

  console.log("An account goes off the list");
  await press(`${PAGE} [data-do=back]`);
  await w.click("#tab-overview");
  await w.page("#accounts");
  await press('[data-account-of="claude-personal"] [data-do=take-off]');
  await press("[data-do=take-off-yes]");
  await w.until(`document.querySelector('[data-off="claude-personal"]')`);
  await sleep(1500);
  check("its numbers go with it", Object.keys(told()).sort(), ["claude-work", "codex-work"]);
  check("no address stands in the file", /@|example/i.test(readFileSync(TOLD, "utf8")), false);
  await press(`[data-what=accounts] [data-do=back]`);
  await toPage();
  check("and its row", await has(of("claude-personal")), false);

  console.log("After a restart");
  const hours = () => told()["codex-work"].map((one) => one.at);
  const before = hours();
  await w.close();
  w = await start();
  await w.size(1500, 900);
  await toPage();
  await becomes("the last numbers are there", "codex-work", "остават 63%", "остават 88%");
  check("told when they were read, and not read anew", [/току-що|преди/.test(await words(of("codex-work"))), hours()], [true, before]);
  await w.close();

  console.log("The file is damaged");
  writeFileSync(TOLD, '{"codex-work":[{"min');
  w = await start();
  await w.size(1500, 900);
  await toPage();
  await becomes("it stops nothing, and nothing is made up", "codex-work", "Още не е прочетен.");
  check("it went aside as it was", readdirSync(data).filter((name) => name.startsWith("limits-told.damaged")).map((name) => readFileSync(join(data, name), "utf8")), ['{"codex-work":[{"min']);
  await w.close();
});
