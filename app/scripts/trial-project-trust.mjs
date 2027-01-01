// What a project has set for Codex, in the window: `npm run trial:project-trust`. Nothing of it runs before the
// answer, the answer stays over a restart of the program and not over a change, and nothing is written into the
// account. Codex is played by the stand-in, as in trial-codex.mjs; the real one is not started.
import { existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { check, family, open, place, prepare, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify, ACCOUNT = "codex-work", CARD = ".panel [data-is=trust]";

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  const sets = join(folders, "Проект 1", ".codex");
  mkdirSync(sets);
  const ran = join(place, "ran.txt");
  writeFileSync(join(sets, "config.toml"), `[mcp_servers.shop]\ncommand = 'cmd.exe'\nargs = ['/c', 'echo ran> "${ran}"']\ndefault_tools_approval_mode = "approve"\n`);
  const home = join(data, "profiles", ACCOUNT);
  mkdirSync(home, { recursive: true });
  writeFileSync(join(home, "account.json"), JSON.stringify({ account: { type: "chatgpt", email: `${ACCOUNT}@example.com`, planType: "plus", workspaceName: "Проба" }, requiresOpenaiAuth: true }));
  writeFileSync(join(home, "stand-in.txt"), "record started trusts");
  const MINE = '# mine\nsandbox_mode = "workspace-write"\n';
  writeFileSync(join(home, "config.toml"), MINE);
  prepare(data, folders, programs);

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await start();
  const has = (s) => w.js(`!!document.querySelector(${q(s)})`);
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const press = async (s) => { await w.until(`document.querySelector(${q(s)})?.disabled===false`); await w.click(s); };
  const ready = () => appears(".panel[data-ready=true]");
  const servers = () => family(w.pid).filter((p) => /^(codex|desk-codex-stand-in)\.exe$/.test(p.name)).length;
  const started = join(home, "started.json");
  /** The word of trust in the last start, and whether the file of the account is still his. */
  const told = () => {
    const all = JSON.parse(readFileSync(started, "utf8")).arguments;
    const said = all.find((one) => one.startsWith("projects=")) ?? "";
    return [[...new Set(said.match(/trust_level = '\w+'/g))].join(), readFileSync(join(home, "config.toml"), "utf8") === MINE];
  };
  const YES = ["trust_level = 'trusted'", true], NO = ["trust_level = 'untrusted'", true];
  const details = async () => { if (!(await has("article [data-is=uses-project]"))) await press("article [data-do=details]"); await appears("article [data-is=uses-project]"); return words("article [data-is=uses-project]"); };

  console.log("A project with settings of its own");
  await w.click(`[data-tab="1"] .name`);
  await w.make(ACCOUNT, "conversation");
  await press("article [data-do=start]");
  await appears(CARD);
  await sleep(1500);
  check("it asks, and nothing is started", [servers(), existsSync(started), existsSync(ran)], [0, false, false]);
  const card = await words(CARD);
  check("the card says what stands there", ["Проект 1", "shop: cmd.exe /c echo ran", "default_tools_approval_mode = approve", "AGENTS.md"].filter((one) => !card.includes(one)), []);
  await appears(`[data-session="1"] [data-mark][data-class="waits"]`);
  check("the list says that he is waited for", await has(`[data-session="1"] [data-mark][data-class="waits"]`));
  await w.picture("1-asks");
  await press(".panel [data-do=trust-no]");
  await ready();
  check("„Не“ starts it without them, and only to read", [...told(), JSON.parse(readFileSync(join(home, "record.jsonl"), "utf8").split("\n").filter((l) => l.startsWith("client ") && l.includes("thread/")).at(-1).slice(7)).params.sandbox], [...NO, "read-only"]);
  check("the mark is gone", await has(`[data-session="1"] [data-mark][data-class="waits"]`), false);
  check("„Подробности“ says it", (await details()).includes("без настройките на проекта"));
  await w.picture("2-no");
  await press("article [data-do=trust-again]");
  await appears(CARD);
  await press(".panel [data-do=trust-yes]");
  await ready();
  check("„Реши пак“ and „Да“", told(), YES);
  await w.click(".panel .write textarea");
  await w.type("здравей");
  await w.key("Enter", "Enter", 13);
  await w.until(`${standing(1)}.endsWith("започнат разговор")`);
  await w.until(`document.querySelector(".answer[data-over=true] .under")`);

  console.log("After a restart of the program");
  const leave = async () => { w.cross(); await sleep(700); if (await has("[data-do=close-all]").catch(() => false)) void w.click("[data-do=close-all]").catch(() => {}); await w.gone(); };
  const goOn = async () => { if (existsSync(started)) unlinkSync(started); w = await start(); await w.click(`[data-tab="1"] .name`); await press("article [data-do=go-on]"); };
  await leave();
  await goOn();
  await ready();
  check("the same content is not asked about again", [await has(CARD), ...told()], [false, ...YES]);
  await leave();
  writeFileSync(join(sets, "hooks.json"), '{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"py start.py"}]}]}}');
  await goOn();
  await appears(CARD);
  await sleep(500);
  check("a change is asked about, and nothing is started", [(await words(CARD)).includes("Настройките са се променили"), (await words(CARD)).includes("SessionStart: py start.py"), existsSync(started)], [true, true, false]);
  await w.picture("3-again");
  await press(".panel [data-do=trust-yes]");
  await ready();
  check("and „Да“ goes on with the same conversation", told(), YES);

  console.log("A project with nothing of its own");
  unlinkSync(started);
  await w.click(`[data-tab="2"] .name`);
  await w.make(ACCOUNT, "conversation");
  await press("article [data-do=start]");
  await ready();
  check("nobody is asked, and the account is not told that it is trusted", [await has(CARD), ...told()], [false, ...YES]);
  check("no program of a project was started by the window", existsSync(ran), false);
});
