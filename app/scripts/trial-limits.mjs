// The account and its limits under the files: `npm run trial:limits`. Claude Code and Codex are
// stand-ins and every number is made up. Real are the window, the small program of the status line,
// `desk-claude-limits`, and the two shells to which Claude Code would give it: Git Bash and PowerShell.
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { began, built, check, family, left, mayBeGone, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";
import { NAME } from "../../words/both.ts";

const q = JSON.stringify;
const START = "article [data-do=start]";
const FIELD = "[data-what=limits]";
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];
const LOOKS = ["modern", "2026", "islands", "thin-line", "warm-paper", "project", "glass", "console", "colour-islands"];
const BASH = join(process.env.ProgramFiles, "Git/bin/bash.exe");

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  mkdirSync(join(folders, "Проект 1"), { recursive: true });
  for (let n = 1; n <= 30; n++) writeFileSync(join(folders, "Проект 1", `бележка ${n}.md`), "Ред\n");
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, STAND_IN));
  copyFileSync(join(built, STAND_IN), join(programs, PLAYS));
  const home = (account) => join(data, "profiles", account);
  writeFileSync(join(home("claude-work"), "stand-in.txt"), "started commands remembers");
  writeFileSync(join(home("codex-personal"), "stand-in.txt"), "started tells-limits");
  // Where the finished program has it: alone in a folder, which goes on the PATH of the session.
  mkdirSync(join(data, "tools"), { recursive: true });
  copyFileSync(join(built, "desk-claude-limits.exe"), join(data, "tools/desk-claude-limits.exe"));
  const choice = () => (existsSync(join(data, "limits-line.json")) ? JSON.parse(readFileSync(join(data, "limits-line.json"), "utf8")) : null);

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w;
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const press = async (selector) => {
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const says = (what) => w.until(`document.querySelector(${q(FIELD)})?.innerText.replace(/\\s+/g," ").includes(${q(what)})`);
  /** Waits for it, and the last look says what stood there when it never came. */
  const becomes = async (what, ...expected) => {
    for (const one of expected) await says(one).catch(() => {});
    const now = await words(FIELD);
    check(what, expected.filter((one) => !now.includes(one)).map((one) => `not there: ${one} in ${now}`), []);
  };
  const works = () => w.until(`${began} && document.querySelector("[data-front] .xterm-rows, .xterm-rows")?.innerText.includes("[events:")`);
  const type = async (line, answer) => {
    await w.click(".xterm-screen");
    await w.line(line);
    await w.until(`${screen}.some(r=>r.includes(${q(answer)}))`);
  };
  const end = async (id) => {
    await w.line("exit 0");
    await w.until(`${standing(id)}.startsWith("приключи с код 0")`);
  };
  const again = async (id) => {
    await w.click(".xterm-screen");
    await end(id);
    await press(START);
    await works();
  };
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|desk-.*)\.exe$/i.test(p.name) && !/quiet/.test(p.name));

  console.log("Claude Code in a terminal: not until the user says so");
  w = await start();
  await w.size(1500, 900);
  await w.click(`[data-tab="1"] .name`);
  check("with no session in front there is no field", await has(FIELD), false);
  await w.make("claude-work"); // 1
  await becomes("the account, and why there is no number", "Claude · Служебен", "Claude Code в терминал не казва лимита.");
  check("no number is made up", /\d/.test(await words(FIELD)), false);
  await press(START);
  await works();
  await type("limits bash 42 12", "<limits: no status line>");
  check("the start has no status line of ours", await words("[data-what=limits-none]"), "Claude Code в терминал не казва лимита.");
  await press("[data-do=limits-on]");
  check("first the price, and nothing is written yet", [(await words("[data-what=limits-price]")).includes("няма да се вижда"), choice()], [true, null]);
  await w.picture("1-price");
  await press("[data-do=limits-no]");
  check("a no changes nothing", [await has("[data-what=limits-price]"), choice()], [false, null]);
  await press("[data-do=limits-on]");
  await press("[data-do=limits-yes]");
  await becomes("yes: it holds from the next start", "след като пуснеш тази сесия отново");
  check("kept for this account alone", choice(), ["claude-work"]);

  console.log("The program does not answer the question");
  await w.js(`(()=>{const real=window.fetch;window.fetch=(to,...more)=>new URL(to?.url??to,location.href).pathname.includes("limits_of")?Promise.resolve(new Response('"refused by the trial"',{headers:{"Tauri-Response":"error","Content-Type":"application/json"}})):real(to,...more);window.asksAgain=()=>{window.fetch=real}})()`);
  await w.js(`window.dispatchEvent(new Event("desk-limits"))`);
  await becomes("it says so in words of its own", `Лимитът не можа да се прочете от ${NAME}.`);
  await w.picture("1-not-read");
  await w.js(`(window.asksAgain(),window.dispatchEvent(new Event("desk-limits")))`);
  await w.until(`!document.querySelector("[data-what=limits-failed]")`);

  console.log("The number comes through both shells");
  await again(1);
  await becomes("started again: it waits for the first answer", "Още не е казан.");
  if (existsSync(BASH)) {
    await type("limits bash 42 12", "<limits told []>");
    await becomes("through Git Bash", "5 часа: остават 58% (използвани 42%), отначало", "Седмица: остават 88% (използвани 12%), отначало", "Казано току-що.");
  } else console.log("skip Git Bash: it is not on this computer");
  await type("limits powershell 55.5 13", "<limits told []>");
  await becomes("through PowerShell", "5 часа: остават 44% (използвани 56%)", "Седмица: остават 87%");
  await w.picture("2-numbers");
  await type("limits powershell - 14", "<limits told []>");
  await becomes("one window alone leaves the other as it was", "5 часа: остават 44%", "Седмица: остават 86%");
  await type("limits powershell - -", "<limits told []>");
  await type("limits powershell 91 14", "<limits told []>");
  await becomes("near the end", "5 часа: остават 9%");
  check("and it is marked", await w.js(`[...document.querySelectorAll("${FIELD} [data-limit]")].map(p=>p.dataset.mark??"")`), ["little", ""]);

  console.log("Another account in front");
  await w.make("claude-personal"); // 2
  await becomes("nothing of the first stays, and its choice is its own", "Claude · Личен", "Claude Code в терминал не казва лимита.");
  check("not one number", /\d/.test(await words(FIELD)), false);
  await w.choose(1);
  await becomes("back: the numbers are of this one", "Claude · Служебен", "остават 9%");

  console.log("Codex in a terminal");
  await w.make("codex-work", "terminal"); // 3
  await becomes("before a start nothing is read", "Codex · Служебен", "Още не е прочетен.");
  await press(START);
  await w.until(`${began} && ${screen}.length`);
  await becomes("read beside the check of the account", "5 часа: остават 63% (използвани 37%)", "Седмица: остават 88% (използвани 12%)");
  const now = Math.floor(Date.now() / 1000);
  const limit = { limitId: "codex", primary: { usedPercent: 70, resetsAt: now + 4000, windowDurationMins: 300 }, secondary: { usedPercent: 20, resetsAt: now - 60, windowDurationMins: 10080 } };
  writeFileSync(join(home("codex-work"), "limits.json"), q({ rateLimits: limit, rateLimitsByLimitId: { codex: limit } }));
  await sleep(1500);
  check("no clock reads it", (await words(FIELD)).includes("остават 63%"));
  await press("[data-do=limits-read]");
  await becomes("„Прочети пак“ does, and a window that has passed shows no number", "5 часа: остават 30%", "Седмица: започна отначало");
  check("no percent for it", /%/.test(await words(`${FIELD} [data-limit=Седмица]`)), false);
  await w.picture("3-codex");
  writeFileSync(join(home("codex-work"), "limits.json"), "{}");
  await press("[data-do=limits-read]");
  await becomes("a reading that fails keeps the number and says so", "остават 30%", "Последното четене на лимита не успя.");

  console.log("A conversation with Claude Code");
  await w.make("claude-work", "conversation"); // 4
  await becomes("the same account, so the same numbers", "Claude · Служебен", "остават 9%");
  check("the way of the terminal is not offered in it", [await has("[data-do=limits-on]"), await has("[data-do=limits-off]")], [false, false]);
  await press(START);
  await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
  if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  const say = async (line, how, id = 4) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
    // The mark of the turn before can stand there for a moment.
    await sleep(500);
    await w.until(`document.querySelector('[data-session="${id}"] [data-mark][data-class="${how}"]')`);
  };
  await say("limit-near", "over");
  await becomes("what it says is of the account", "5 часа: остават 9% (използвани 91%)", "Казано току-що.");
  await say("limit-hit", "failed");
  await becomes("the limit is reached", "5 часа: стигнат е");
  await w.choose(1);
  await becomes("also in front of its terminal", "5 часа: стигнат е");

  console.log("A chat that is told how it stands without a number, as on a plan of a team");
  const PRIVATE = "98765.25";
  const later = (hours) => new Date(Date.now() + hours * 3_600_000).toISOString();
  const usage = (five, week, fable) => q({
    session: { total_cost_usd: 98765.25 }, subscription_type: PRIVATE, rate_limits_available: true, behaviors: null,
    rate_limits: {
      five_hour: { utilization: five, resets_at: later(4) }, seven_day: { utilization: week, resets_at: later(90) },
      model_scoped: [{ display_name: "Fable", utilization: fable, resets_at: later(90) }], extra_usage: { is_enabled: true, used_credits: 98765.25 },
    },
  });
  const answers = (words) => writeFileSync(join(home("claude-personal"), "usage.json"), words);
  const questions = () => readFileSync(join(home("claude-personal"), "record.jsonl"), "utf8").split("\n").filter((line) => line.includes('"get_usage"')).length;
  const word = { type: "rate_limit_event", rate_limit_info: { status: "allowed", rateLimitType: "five_hour", resetsAt: Math.floor(Date.parse(later(4)) / 1000) } };
  writeFileSync(join(home("claude-personal"), "stand-in.txt"), "started remembers");
  writeFileSync(join(home("claude-personal"), "say.jsonl"), `${q(word)}\n`);
  const button = () => w.js(`(b=>b&&[b.innerText.trim(),b.disabled])(document.querySelector("[data-do=limits-read]"))`);
  await w.make("claude-personal", "conversation"); // 5
  await becomes("before the start: what brings the numbers", "Claude · Личен", "Claude Code още не е казал нищо за лимита.", "Процентите идват, след като пуснеш разговора.");
  check("and no button that can do nothing", await button(), null);
  await press(START);
  await w.until(`document.querySelector("[data-session='5']")&&(document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]"))`);
  if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  await becomes("started: it was asked by itself, and this version refuses", "Този път Claude Code не даде проценти. Виж ги с /usage в сесия в терминал.");
  check("once", questions(), 1);
  await say("say", "over", 5);
  await becomes("only the words", "5 часа: няма процент. Claude Code каза само, че лимитът не е стигнат. Започва отначало", "Седмица: Claude Code още не е казал нищо.", "Този път Claude Code не даде проценти.");
  check("not one percent", /\d%/.test(await words(FIELD)), false);
  check("and it was not asked again so soon", questions(), 1);
  await w.picture("3-no-percent");
  await w.click("[data-do=limits-fold]");
  check("folded", await words(FIELD), "Claude · Личен 5 часа: без процент");
  await w.click("[data-do=limits-fold]");
  answers("mute");
  await press("[data-do=limits-read]");
  await w.until(`document.querySelector("[data-do=limits-read]")?.disabled`);
  check("while it waits the button says so", await button(), ["Чета…", true]);
  await w.until(`document.querySelector("[data-do=limits-read]")?.disabled===false`);
  await becomes("no answer in ten seconds", "5 часа: няма процент.", "Този път Claude Code не даде проценти.");

  console.log("Then with a number");
  answers(usage(21, 8, 2));
  await press("[data-do=limits-read]");
  await becomes("the same as beside /usage", "5 часа: остават 79% (използвани 21%), отначало", "Седмица: остават 92% (използвани 8%), отначало", "Седмица за Fable: остават 98% (използвани 2%), отначало", "Казано току-що.");
  check("no step is asked of the user any more", await has("[data-what=limits-step]"), false);
  await w.picture("3-percent");
  const before = questions();
  await say("say", "over", 5);
  await becomes("the words of the next turn do not hide it", "5 часа: остават 79%", "Седмица: остават 92%");
  check("and a number of now is not asked for again", questions(), before);
  await w.click(".panel .write textarea");
  await w.type("allow");
  await w.key("Enter", "Enter", 13);
  await w.until(`document.querySelector("[data-request] [data-do=accept]")`);
  await press("[data-do=limits-read]");
  await becomes("in the middle of a turn it is not asked, and that is said", "Claude Code работи. Процентите се искат, след като свърши.");
  check("really not", questions(), before);
  await press("[data-request] [data-do=accept]");
  await w.until(`document.querySelector('[data-session="5"] [data-mark][data-class="over"]')`);
  await w.choose(2);
  await becomes("in front of a terminal of the same account too", "Claude · Личен", "5 часа: остават 79%", "Седмица за Fable: остават 98%");
  check("what else is in the answer is nowhere: not on the page", (await w.js("document.documentElement.outerHTML")).includes(PRIVATE), false);
  const wrote = (folder) => readdirSync(folder, { recursive: true, withFileTypes: true }).filter((one) => one.isFile() && one.name !== "usage.json").map((one) => join(one.parentPath, one.name));
  const holds = (file) => { try { return readFileSync(file).includes(PRIVATE) || readFileSync(file).includes("total_cost_usd"); } catch { return false; } };
  check("and in no file of the data", wrote(data).filter(holds), []);

  console.log("A conversation with Codex: a number that it tells by itself, in the middle of a turn");
  const MARK = `[data-session="6"] [data-mark][data-class="works"]`;
  await w.make("codex-personal", "conversation"); // 6
  await press(START);
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  await becomes("read after the opening, with nobody asking", "Codex · Личен", "5 часа: остават 63% (използвани 37%)", "Седмица: остават 88%");
  await w.click(".panel .write textarea");
  await w.type("wait");
  await w.key("Enter", "Enter", 13);
  await w.until(`document.querySelector(${q(MARK)})`);
  await becomes("the new number is there while it still works", "5 часа: остават 39% (използвани 61%)", "Седмица: остават 88%");
  check("and it does still work", await has(MARK));
  await press(".panel [data-do=stop]");
  await w.until(`!document.querySelector(${q(MARK)})`);
  await w.choose(1);

  console.log("It folds, and leaves room");
  await w.size(720, 420);
  check("while the first note stands it is in sight in the lowest window, and nothing scrolls as a whole", await w.js(`(()=>{const f=document.querySelector("${FIELD}"),s=f.closest(".places > section");return [s.scrollHeight<=s.clientHeight,f.getBoundingClientRect().bottom<=s.getBoundingClientRect().bottom+1]})()`), [true, true]);
  await w.picture("4-note-720x420");
  await w.size(1500, 900);
  await w.click("[data-do=files-noted]");
  const sizes = () => w.js(`(()=>{const f=document.querySelector("${FIELD}"),t=document.querySelector(".tree");return [t.offsetHeight,f.scrollWidth<=f.clientWidth,t.getBoundingClientRect().bottom<=f.getBoundingClientRect().top+1]})()`);
  for (const [wide, high] of [[1500, 900], [1100, 700], [720, 700], [720, 560], [720, 420]]) {
    await w.size(wide, high);
    const [tree, fits, apart] = await sizes();
    check(`${wide} by ${high}: the files keep their room, and nothing is cut or covered`, [tree >= 120, fits, apart], [true, true, true]);
    console.log(`     the files have ${tree} points`);
    await w.picture(`4-${wide}x${high}`);
  }
  await w.size(1500, 900);
  await w.click("[data-do=limits-fold]");
  check("folded it says it in one row", [await words(FIELD), await has(`${FIELD} [data-limit]`)], ["Claude · Служебен 5 часа: стигнат · Седмица: още 86%", false]);
  await w.picture("5-folded");
  await w.click("[data-do=limits-fold]");

  console.log("In the nine looks");
  const opened = `document.querySelector("#look-choice")?.matches(":popover-open")`;
  const look = async (what, value) => {
    if (!(await w.js(opened))) await w.click("[data-do=look]");
    await w.until(opened);
    await w.click(`#look-choice input[name=${what}][value="${value}"]`);
    await w.until(`document.querySelector('#look-choice input[name=${what}][value="${value}"]').checked`);
    await sleep(150);
  };
  for (const theme of ["light", "dark"]) {
    await look("theme", theme);
    for (const colours of LOOKS) {
      await look("colours", colours);
      await w.key("Escape", "Escape", 27);
      await w.until(`!${opened}`);
      const seen = await w.js(`[document.querySelector("style[data-colours]").dataset.colours,...(f=>[f.scrollWidth<=f.clientWidth,[...f.querySelectorAll("button")].filter(b=>b.scrollWidth>b.clientWidth+1).length])(document.querySelector("${FIELD}"))]`);
      check(`${colours}, ${theme}: its colours are on the page, and nothing in the field is cut`, seen, [colours, true, 0]);
      await w.picture(`look-${colours}-${theme}`);
    }
  }
  await look("theme", "system");
  await look("colours", "modern");
  await w.key("Escape", "Escape", 27);

  console.log("Another login in the same account");
  const env = { ...process.env, CLAUDE_CONFIG_DIR: home("claude-work") };
  execFileSync(join(built, "desk-test-client.exe"), ["--log-in", "ana"], { env, stdio: "ignore" });
  await w.js(`window.__TAURI_INTERNALS__.invoke("check_account",{id:1,moment:"look"}).then(()=>1)`);
  await w.until(`!document.querySelector("${FIELD} [data-limit]")`).catch(() => {});
  check("all that was told before is forgotten", /\d/.test(await words(FIELD)), false);
  execFileSync(join(built, "desk-test-client.exe"), ["--log-in", "boris"], { env, stdio: "ignore" });

  console.log("After a restart");
  await w.choose(3);
  const running = agents();
  w.cross();
  await w.until(`document.querySelector("dialog[aria-labelledby=closing]")`);
  await press("dialog[aria-labelledby=closing] [data-do=close-all]").catch(mayBeGone);
  await w.gone();
  check("nothing is left", await left(running), []);
  w = await start();
  await w.size(1500, 900);
  await w.choose(1);
  await becomes("the choice is kept, the numbers are not", "след като пуснеш тази сесия отново");
  await press("[data-do=limits-off]");
  await becomes("switched off in the same place", "Claude Code в терминал не казва лимита.");
  check("and that is written down", choice(), []);
  await w.close();
});
