// Accounts that the user adds, names anew, takes off the list and puts back: `npm run
// trial:more-accounts`. Claude Code and Codex are stand-ins, and those who log in do not exist.
// The real programs are not started and nobody logs in anywhere.
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { began, built, check, family, left, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";
import { NAME } from "../../words/both.ts";

const START = "article [data-do=start]";
const card = (id) => `[data-account-of="${id}"]`;
const offCard = (id) => `[data-off="${id}"]`;

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const programs = join(place, "програми");
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  // Ана is confirmed for both „Личен“ and Борис for both „Служебен“.
  prepare(data, folders, programs);
  // Claude Code outside a terminal is played by a program of its own: see `trial-claude.mjs`.
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(programs, "desk-claude-plays.exe"));

  const profiles = join(data, "profiles");
  /** Every file in the folders of the accounts, with its size. */
  const onDisk = (id) => {
    const all = [];
    const go = (folder) => {
      for (const e of readdirSync(folder, { withFileTypes: true })) {
        const path = join(folder, e.name);
        if (e.isDirectory()) go(path);
        else all.push([path.slice(data.length + 1), statSync(path).size]);
      }
    };
    for (const root of [profiles, join(data, "anthropic")]) if (existsSync(join(root, id))) go(join(root, id));
    return all.sort();
  };
  const marker = (id) => readFileSync(join(profiles, id, "project-desk-marker.txt"), "utf8").trim();

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w;
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|desk-(codex|claude)-.*)\.exe$/.test(p.name));
  const has = (selector) => w.js(`!!document.querySelector(${JSON.stringify(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${JSON.stringify(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${JSON.stringify(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const says = (selector, part) => w.until(`${text(selector)}?.includes(${JSON.stringify(part)})`);
  const press = async (selector) => {
    await w.until(`document.querySelector(${JSON.stringify(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const labels = () => w.js(`[...document.querySelectorAll("[data-account-of]")].map(s=>s.getAttribute("aria-label"))`);
  const offLabels = () => w.js(`[...document.querySelectorAll("[data-off] h2")].map(h=>h.innerText.trim())`);
  const offered = () => w.js(`[...document.querySelectorAll("input[name=account]")].map(i=>i.value)`);
  const toAccounts = async () => {
    await w.click("#tab-overview");
    if (await has("#accounts")) await w.click("#accounts");
    await appears("[data-what=accounts]");
  };
  const toProject = (n) => w.click(`[data-tab="${n}"] .name`);
  /** What stands in the field goes, and this comes. */
  const write = async (name) => {
    await appears("input[name=account-name]");
    await w.js(`document.querySelector("input[name=account-name]").select()`);
    await w.type(name);
  };
  const add = async (client, name, everywhere = true) => {
    await press("[data-do=add-account]");
    await write(name);
    await w.click(`input[name=client][value=${client}]`);
    if (!everywhere) await w.click("input[name=everywhere]");
    await press("[data-do=add-yes]");
  };
  const rename = async (id, name) => {
    await press(`${card(id)} [data-do=rename-account]`);
    await write(name);
    await press(`${card(id)} [data-do=rename-yes]`);
  };
  const takeOff = async (id) => {
    await press(`${card(id)} [data-do=take-off]`);
    await press(`${card(id)} [data-do=take-off-yes]`);
  };
  const putBack = async (id) => {
    await press(`${offCard(id)} [data-do=put-back]`);
    await appears(card(id));
  };
  const works = () => w.until(`${began} && ${screen}.some(r=>r.startsWith("[updates off"))`);
  const end = async (id) => {
    await w.click(".xterm-screen");
    await w.line("exit 0");
    await w.until(`${standing(id)}.startsWith("приключи с код 0")`);
  };
  const logsIn = async (who) => {
    await press("[data-do=account-visit]");
    await w.until(`${screen}.includes("Кой влиза?")`);
    await w.click(".xterm-screen");
    await w.line(who);
    await goes("[data-what=visit]");
  };

  w = await start();

  console.log("Adding");
  await toAccounts();
  check("the four, and nothing off the list", [await labels(), await offLabels()], [["Claude · Личен", "Claude · Служебен", "Codex · Личен", "Codex · Служебен"], []]);
  await w.picture("1-four");
  await press("[data-do=add-account]");
  check("the form: Claude Code first, the tick on, the keyboard in the name", await w.js(`[document.querySelector("input[name=client]:checked").value,document.querySelector("input[name=everywhere]").checked,document.activeElement.name]`), ["claude-code", true, "account-name"]);
  await w.picture("2-form");
  await w.picture("2-form-dark", true);
  await w.key("Escape", "Escape", 27);
  check("Escape closes it", await has("[data-what=new-account]"), false);
  await add("claude-code", "Фондация · Б");
  await appears(card("claude-3"));
  check("it stands after the others of its program, with the keyboard on it", [await labels(), await w.js(`document.activeElement.dataset.accountOf`)], [["Claude · Личен", "Claude · Служебен", "Claude · Фондация · Б", "Codex · Личен", "Codex · Служебен"], "claude-3"]);
  check("what is said of it", [await words(`${card("claude-3")} [role=status]`), (await words(card("claude-3"))).includes("За да влезеш: направи сесия, избери този акаунт и натисни „Пусни“.")], ["Добавен е и може да се ползва във всички проекти.", true]);
  check("a folder of its own beside the four, with no login in it", [onDisk("claude-3").map(([f]) => f), existsSync(join(data, "anthropic", "claude-3"))], [["profiles\\claude-3\\project-desk-marker.txt"], true]);
  await w.picture("3-added");

  await add("claude-code", "ФОНДАЦИЯ · б");
  await appears("[data-what=new-account] [role=status]");
  check("the same name in one program is refused, and what is typed stays", [await words("[data-what=new-account] [role=status]"), await w.js(`document.querySelector("input[name=account-name]").value`), (await labels()).length], ["Вече има акаунт на Claude Code с име „Фондация · Б“. Избери друго.", "ФОНДАЦИЯ · б", 5]);
  await w.picture("4-refused");
  await w.click("input[name=client][value=codex]");
  await press("[data-do=add-yes]");
  await appears(card("codex-3"));
  check("in the other program it is free", (await labels()).at(-1), "Codex · ФОНДАЦИЯ · б");
  await add("codex", "Преводи", false);
  await appears(card("codex-4"));
  check("without the tick it says where to allow it", await words(`${card("codex-4")} [role=status]`), "Добавен е. Отметни го в „Настройки“ на проекта, в който ще го ползваш.");

  console.log("Where it may be used");
  await toProject(1);
  await w.make("claude-3", "terminal"); // Сесия 1
  check("a new tab offers the one for every project", await offered(), ["claude-personal", "claude-work", "claude-3"]);
  await w.make("codex-3", "terminal"); // Сесия 2
  check("and not the one without the tick", await offered(), ["codex-3", "codex-personal", "codex-work"].sort((a, b) => ["codex-personal", "codex-work", "codex-3"].indexOf(a) - ["codex-personal", "codex-work", "codex-3"].indexOf(b)));
  await w.click("#tab-overview");
  if (!(await has("[data-project='1']"))) await w.click("[data-control=quiet]");
  await press(`[data-project="1"] [data-do=change]`);
  check("the settings of a project name them all", await w.js(`[...document.querySelectorAll("[data-project='1'] input[name=allowed]")].map(i=>[i.value,i.checked])`), [["claude-personal", true], ["claude-work", true], ["claude-3", true], ["codex-personal", true], ["codex-work", true], ["codex-3", true], ["codex-4", false]]);
  await w.click(`[data-project="1"] input[name=allowed][value=codex-4]`);
  await w.picture("5-project");
  await press(`[data-project="1"] form button[type=submit]`);
  await goes(`[data-project="1"] form`);
  await toProject(1);
  await w.choose(2);
  check("after the tick it is offered here", (await offered()).includes("codex-4"));
  await toProject(2);
  await w.make("codex-personal", "terminal"); // Сесия 3
  check("and not in the other project", (await offered()).includes("codex-4"), false);

  console.log("The login in the new one");
  await toProject(1);
  await w.choose(1);
  await press(START);
  await appears("[data-account=logged-out]");
  check("nobody is logged in it, whoever is in the others", (await w.js(`document.querySelector("[data-account]").dataset.say`)), "hold");
  await logsIn("boris");
  await appears("[data-account=never-confirmed]");
  await w.until(`!document.querySelector("[data-do=account-again][disabled]")`);
  check("a login that is confirmed for another account: the question says so", await words("[data-what=also]"), "Този вход вече е потвърден за „Claude · Служебен“. Ако за „Claude · Фондация · Б“ трябва да е друг човек или друг абонамент, натисни „Не е“.");
  await w.picture("6-also");
  await w.picture("6-also-dark", true);
  await press("[data-do=account-no]");
  await w.until(`document.querySelector("[data-account]")?.dataset.say==="hold"`);
  await logsIn("ana-org");
  await appears("[data-account=never-confirmed]");
  await w.until(`!document.querySelector("[data-do=account-again][disabled]")`);
  check("the same person in another organisation is another login", await has("[data-what=also]"), false);
  await press("[data-do=account-yes]");
  await works();
  const seen = await w.js(screen);
  check("it works in its own folder and with its own variables", [seen.some((r) => r.includes(`[${marker("claude-3")}]`)), seen.some((r) => r.includes("[ANTHROPIC_CONFIG_DIR CLAUDE_CONFIG_DIR]"))], [true, true]);
  check("and is called by its whole name", (await w.js(`document.querySelector("[data-session='1']").title`)).split("\n")[1], "Claude Code · Фондация · Б");

  console.log("While it works");
  await toAccounts();
  await takeOff("claude-3");
  await says(`${card("claude-3")} [role=status]`, "работи");
  check("it does not go off the list, and it is said where it works", [await words(`${card("claude-3")} [role=status]`), await offLabels()], ["„Claude · Фондация · Б“ работи в сесията „Сесия 1“ на проекта „Проект 1“. Спри я и опитай пак.", []]);
  await w.picture("7-works");
  await w.key("Escape", "Escape", 27);
  await rename("claude-3", "Фонд");
  await says(card("claude-3"), "Преименуван е.");
  check("another name, while it works", [await words(`${card("claude-3")} h2`), (await words(card("claude-3"))).includes("Example Press")], ["Claude · Фонд", true]);
  await rename("claude-3", "Служебен");
  await says(`${card("claude-3")} [role=status]`, "Вече има");
  check("a name that is taken", await words(`${card("claude-3")} [role=status]`), "Вече има акаунт на Claude Code с име „Служебен“. Избери друго.");
  await w.key("Escape", "Escape", 27);
  await rename("codex-work", "Лаборатория");
  await says(card("codex-work"), "Преименуван е.");
  check("one of the first four too", await words(`${card("codex-work")} h2`), "Codex · Лаборатория");
  await toProject(1);
  check("the session has the new name and goes on", [(await w.js(`document.querySelector("[data-session='1']").title`)).split("\n")[1], agents().map((p) => p.name)], ["Claude Code · Фонд", ["claude.exe"]]);
  await end(1);

  console.log("Open for a login");
  await w.make("claude-work", "terminal"); // Сесия 4
  await w.click("input[name=account][value=claude-3]");
  await w.until(`document.querySelector("input[name=account][value=claude-3]").checked`);
  await sleep(300);
  // The same account in a session of its own, with nobody logged in.
  await w.make("codex-4", "terminal"); // Сесия 5
  await press(START);
  await appears("[data-account=logged-out]");
  await press("[data-do=account-visit]");
  await w.until(`${screen}.includes("Кой влиза?")`);
  await toAccounts();
  await takeOff("codex-4");
  await says(`${card("codex-4")} [role=status]`, "вход");
  check("it does not go while it is open for a login", await words(`${card("codex-4")} [role=status]`), "„Codex · Преводи“ е отворен за вход. Затвори го и опитай пак.");
  await w.key("Escape", "Escape", 27);
  await toProject(1);
  await w.choose(5);
  await press("[data-do=visit-close]");
  await goes("[data-what=visit]");

  console.log("Off the list");
  await toAccounts();
  const before = onDisk("claude-3");
  await press(`${card("claude-3")} [data-do=take-off]`);
  check("the question says what stays, and where", await words(`${card("claude-3")} [role=alertdialog] p`), `Да се махне ли „Claude · Фонд“ от списъка? Няма да се предлага, а сесиите му ще чакат, докато го върнеш. Нищо не се трие: влизането и разговорите остават в ${join(profiles, "claude-3")}. ${NAME} не излиза от Claude Code.`);
  await w.picture("8-take-off");
  await w.picture("8-take-off-dark", true);
  await press(`${card("claude-3")} [data-do=take-off-no]`);
  check("a no changes nothing", (await labels()).includes("Claude · Фонд"));
  await takeOff("claude-3");
  await appears(offCard("claude-3"));
  check("it stands apart, with its folder", [await has(card("claude-3")), await offLabels(), await words(`${offCard("claude-3")} [data-what=folder]`), await words(`${offCard("claude-3")} [role=status]`)], [false, ["Claude · Фонд"], join(profiles, "claude-3"), "Махнат е от списъка. На диска всичко остава."]);
  check("on the disk everything is as it was, the login too", [onDisk("claude-3"), before.some(([f]) => f.endsWith("login.json"))], [before, true]);
  await w.picture("9-off");
  await add("claude-code", "фонд");
  await appears("[data-what=new-account] [role=status]");
  check("its name is still its own", await words("[data-what=new-account] [role=status]"), "Вече има акаунт на Claude Code с име „Фонд“, но е махнат от списъка. Върни го или избери друго име.");
  await w.key("Escape", "Escape", 27);
  await toProject(1);
  await w.choose(1);
  // Its terminal is still there with what it has shown; the reason comes at the press.
  await press("article .line [data-do=start]");
  await says("article", "махнат от списъка");
  check("its session does not start, and says why", [(await words("article")).includes("Акаунтът „Claude · Фонд“ е махнат от списъка. Върни го от „Акаунти“, за да продължиш."), agents().length], [true, 0]);
  await w.picture("10-session-waits");
  check("nor can the page start it by itself", await w.js(`(async()=>{const id=window.__TAURI_INTERNALS__.transformCallback(()=>{});
    return window.__TAURI_INTERNALS__.invoke("plugin:desk-terminal|open",{name:"session-1",columns:80,rows:25,output:"__CHANNEL__:"+id}).then(()=>"allowed",String)})()`), "Тази програма не е в списъка.");
  await w.choose(4);
  await says("article", "махнат от списъка");
  check("one that never started offers the others", [await offered(), await w.js(`document.querySelector("input[name=account]:checked")?.value??null`)], [["claude-personal", "claude-work"], null]);
  await w.click("input[name=account][value=claude-work]");
  await w.until(`document.querySelector("input[name=account][value=claude-work]")?.checked && document.querySelector("${START}")?.disabled===false`);
  check("and with one of them it can start", (await words("article")).includes("махнат от списъка"), false);

  console.log("After a restart");
  const running = agents();
  await w.close();
  check("closed, and nothing is left", await left(running), []);
  w = await start();
  await toAccounts();
  check("the list is as it was", [await labels(), await offLabels()], [["Claude · Личен", "Claude · Служебен", "Codex · Личен", "Codex · Лаборатория", "Codex · ФОНДАЦИЯ · б", "Codex · Преводи"], ["Claude · Фонд"]]);
  await toProject(1);
  await w.choose(1);
  await says("article", "махнат от списъка");
  check("its session waits and says why, before any press", await words("article [role=alert]"), "Акаунтът „Claude · Фонд“ е махнат от списъка. Върни го от „Акаунти“, за да продължиш.");
  await w.picture("10-session-waits-later");
  await toAccounts();
  await putBack("claude-3");
  check("back: it is said, and the record is there", [await words(`${card("claude-3")} [role=status]`), (await words(card("claude-3"))).includes("Example Press"), await offLabels()], ["Върнат е. Всичко му е каквото беше.", true, []]);
  await toProject(1);
  await w.until(`!${text("article")}?.includes("махнат от списъка")`);
  await press(START);
  await works();
  check("its session goes on where it was, and nobody is asked", [(await w.js(screen)).some((r) => r.includes("[--resume ")), await has("[data-account]")], [true, false]);
  await end(1);

  console.log("The default account of a project");
  await toAccounts();
  await takeOff("claude-personal");
  await appears(offCard("claude-personal"));
  await w.click("[data-what=accounts] header [data-control=quiet]");
  await appears("[data-project='2']");
  check("another one of the program stands in for it", await words("[data-project='2'] .profile"), "Claude · Служебен");
  await press(`[data-project="2"] [data-do=change]`);
  check("it is not in the settings", await w.js(`[...document.querySelectorAll("[data-project='2'] input[name=allowed]")].map(i=>i.value)`), ["claude-work", "claude-3", "codex-personal", "codex-work", "codex-3", "codex-4"]);
  await press(`[data-project="2"] form button[type=submit]`);
  await goes(`[data-project="2"] form`);
  await toAccounts();
  await putBack("claude-personal");
  await w.click("[data-what=accounts] header [data-control=quiet]");
  await appears("[data-project='2']");
  check("back, it is the default again, also after the settings were saved", await words("[data-project='2'] .profile"), "Claude · Личен");

  console.log("Nobody on the list");
  await toAccounts();
  for (const id of await w.js(`[...document.querySelectorAll("[data-account-of]")].map(s=>s.dataset.accountOf)`)) {
    await takeOff(id);
    await appears(offCard(id));
  }
  check("the page says so", [await words("[data-what=no-accounts]"), (await offLabels()).length], ["В списъка няма акаунт. Добави нов или върни махнат.", 7]);
  await w.picture("11-nobody");
  await w.click("[data-what=accounts] header [data-control=quiet]");
  await appears("[data-project='2']");
  check("and so does a project", await words("[data-project='2'] [data-what=no-account]"), "Няма разрешен акаунт. Отметни поне един в „Настройки“.");
  await toProject(2);
  await w.click("[data-new=claude-code]");
  await appears("[data-what=row-problem]");
  check("a new session says where one is made", await words("[data-what=row-problem] span"), "В списъка няма акаунт за Claude Code. Добави или върни такъв от „Общ преглед“, бутон „Акаунти“.");
  await toAccounts();
  for (const id of await w.js(`[...document.querySelectorAll("[data-off]")].map(s=>s.dataset.off)`)) await putBack(id);
  check("all are back, in their order", await labels(), ["Claude · Личен", "Claude · Служебен", "Claude · Фонд", "Codex · Личен", "Codex · Лаборатория", "Codex · ФОНДАЦИЯ · б", "Codex · Преводи"]);

  console.log("A conversation outside a terminal");
  await toProject(2);
  writeFileSync(join(profiles, "codex-work", "stand-in.txt"), "started holds");
  writeFileSync(join(profiles, "claude-work", "stand-in.txt"), "started commands remembers");
  const READY = ".panel[data-ready=true]";
  const asks = () => w.until(`document.querySelector("[data-is=trust]")||document.querySelector("${READY}")`);
  const OFF = "article [data-what=off-the-list]";
  for (const [account, name, word] of [["codex-work", "Codex · Лаборатория", "Щъркел"], ["claude-work", "Claude · Служебен", "Глухарче"]]) {
    const why = `Акаунтът „${name}“ е махнат от списъка. Върни го от „Акаунти“, за да продължиш.`;
    const id = await w.make(account, "conversation");
    const off = async () => {
      await toAccounts();
      await takeOff(account);
      await appears(offCard(account));
      await toProject(2);
    };
    const back = async () => {
      await toAccounts();
      await putBack(account);
      await toProject(2);
    };
    await press(START);
    await asks();
    if (account.startsWith("claude")) {
      await off();
      await press("[data-do=trust-yes]");
      await says("article", why);
      check(`${name}: off while it asks about the folder, and a yes starts nothing`, agents(), []);
      await w.picture("15-off-while-it-asks");
      await back();
      await press(START);
      await asks();
      if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
      await appears(READY);
    }
    await w.click(".panel .write textarea");
    await w.type(word);
    await w.key("Enter", "Enter", 13);
    await appears(`[data-session="${id}"] [data-mark][data-class="over"]`);
    await toAccounts();
    await takeOff(account);
    await says(`${card(account)} [role=status]`, "работи");
    check(`${name}: it does not go off the list while the conversation is open`, [(await words(`${card(account)} [role=status]`)).startsWith(`„${name}“ работи в сесията`), await has(offCard(account))], [true, false]);
    await w.key("Escape", "Escape", 27);
    await toProject(2);
    await press("article .line [data-do=end]");
    await press(".panel [data-do=end-yes]");
    await w.until(`${standing(id)}.startsWith("спрян")`);
    await off();
    await appears(OFF);
    check("  ended: what was said can be read, why it waits is said, and no button starts it", [(await words("article")).includes(word), await words(OFF), await has(START)], [true, why, false]);
    await w.picture(`16-ended-${account}`);
    await back();
    await goes(OFF);
    await press(START);
    await appears("article .line [data-do=end]");
    await appears(READY);
    check("  back: it goes on, with what was said", (await words("article")).includes(word));
    await press("article .line [data-do=end]");
    await press(".panel [data-do=end-yes]");
    await w.until(`${standing(id)}.startsWith("спрян")`);
  }
  check("nothing of them is left", agents(), []);
  await toAccounts();

  console.log("Twelve: small, and all at once");
  for (const [client, name, id] of [["claude-code", "Обучения", "claude-4"], ["claude-code", "Архив", "claude-5"], ["claude-code", "Преводи", "claude-6"], ["codex", "Обучения", "codex-5"], ["codex", "Архив", "codex-6"]]) {
    await add(client, name);
    await appears(card(id));
  }
  check("six of each program", await w.js(`Object.values(Object.groupBy([...document.querySelectorAll("[data-account-of]")],s=>s.dataset.accountOf.split("-")[0])).map(a=>a.length)`), [6, 6]);
  await w.picture("12-twelve");
  await w.size(720, 520);
  check("in the smallest window nothing is cut off at the side", await w.js(`document.documentElement.scrollWidth<=720 && [...document.querySelectorAll("[data-what=accounts] button")].every(b=>b.getBoundingClientRect().right<=720)`));
  await w.picture("13-small");
  await w.size();
  await w.click("[data-what=accounts] header [data-control=quiet]");
  await press("#diagnostics");
  await press("#four");
  await w.until(`document.querySelector("#four")?.disabled===false && document.querySelector(".summary")`);
  check("Диагностика starts every one that is on the list", [await words(".summary"), await w.js(`document.querySelectorAll("fieldset input[name=profile]").length`)], ["✓ Всички, 12 на брой, работиха едновременно и всеки видя само своя профил и папка.", 12]);
  check("  each with a folder of its own", await w.js(`new Set([...document.body.innerText.matchAll(/profiles\\\\([a-z]+-[a-z0-9]+)/g)].map(m=>m[1])).size`), 12);
  await w.picture("14-all-at-once");

  console.log("From the page where a session is started");
  {
    const NEW = "article [data-do=new-account]";
    const chosenOne = () => w.js(`document.querySelector("input[name=account]:checked")?.value`);
    const inName = `document.activeElement?.name==="account-name"`;
    await toProject(2);
    const mine = await w.make("codex-personal", "terminal");
    const title = await w.js(`document.querySelector("article").getAttribute("aria-label")`);
    const before = await offered();
    check("after the last account stands „Добави акаунт“", (await w.js(`document.querySelector("article input[name=account]").closest("fieldset").lastElementChild.innerText`)).replace(/\s+/g, " "), "+ Добави акаунт");
    await w.picture("17-from-a-session");
    await w.picture("17-from-a-session-dark", true);
    await w.js(`document.querySelector("${NEW}").focus()`);
    await w.key("Enter", "Enter", 13);
    await w.until(inName);
    check("by the keyboard: the form, with the program of the session, and the way back to it", [await w.js(`document.querySelector("input[name=client]:checked").value`), await words("[data-what=accounts] [data-do=back]")], ["codex", `← ${title}`]);
    await w.picture("18-form-from-a-session");
    await press("[data-do=add-no]");
    await appears(NEW);
    check("„Отказ“ brings him back, and nothing is changed", [await chosenOne(), await offered(), await w.js(`document.activeElement.dataset.do`)], ["codex-personal", before, "new-account"]);
    await w.click(NEW);
    await w.until(inName);
    await w.key("Escape", "Escape", 27);
    await appears(NEW);
    check("Escape too", await chosenOne(), "codex-personal");
    await w.click(NEW);
    await w.until(inName);
    await w.type("Трети");
    await w.key("Enter", "Enter", 13);
    await w.until(`document.querySelector("article input[name=account]:checked") && document.querySelector("article input[name=account]:checked").value!=="codex-personal"`);
    const third = await chosenOne();
    check("„Добави“ brings him back to the same session, with the new account chosen and the way as it was", [await w.js(`document.querySelector("article").getAttribute("aria-label")`), before.includes(third), third.startsWith("codex-"), await w.js(`document.querySelector("input[name=way]:checked").value`), await w.js(`document.activeElement.value`)], [title, false, true, "terminal", third]);
    check("and nothing has started", agents(), []);
    await w.picture("19-back-with-it");
    await w.click(NEW);
    await w.until(inName);
    await w.type("Трети");
    await press("[data-do=add-yes]");
    await says("[data-what=new-account] [role=status]", "Вече има");
    check("a name that is taken stays in the form", await w.js(`document.querySelector("input[name=account-name]").value`), "Трети");
    await write("Само тук");
    await w.click("input[name=everywhere]");
    check("without the tick it says for which project it is", await words("[data-what=only-here]"), "Ще се ползва само в „Проект 2“.");
    await press("[data-do=add-yes]");
    await w.until(`document.querySelector("article input[name=account]:checked") && document.querySelector("article input[name=account]:checked").value!==${JSON.stringify(third)}`);
    const here = await chosenOne();
    check("it is chosen here all the same", here !== third && !before.includes(here));
    await toProject(1);
    await w.make("codex-personal", "terminal");
    check("in the other project it is not offered, and why is said in one line", [(await offered()).includes(here), (await words("[data-what=not-allowed]")).includes("„Само тук“ не е разрешен в този проект. Настройки на проекта")], [false, true]);
    await w.picture("20-not-offered");
    await w.size(720, 520);
    check("at a width of 720 nothing is cut off", await w.js(`document.documentElement.scrollWidth<=720 && [...document.querySelectorAll("article fieldset *, article [data-what=not-allowed] *")].every(b=>b.getBoundingClientRect().right<=720)`));
    await w.picture("21-small");
    await w.size();
    await w.click("[data-what=not-allowed] [data-do=to-settings]");
    await appears(`[data-project="1"] input[name=allowed][value="${here}"]`);
    check("the way leads to the settings of this project", await w.js(`document.querySelectorAll("form input[name=allowed]").length>0 && document.querySelector("[data-project='1'] input[name=allowed][value='${here}']").checked`), false);
    await toAccounts();
    await takeOff(third);
    await appears(offCard(third));
    await toProject(2);
    await w.choose(mine);
    await appears(NEW);
    check("of one that he took off the list nothing is said here", (await words("article")).includes("Трети"), false);

    await w.click("#tab-overview");
    await toProject(2);
    await w.click(NEW);
    await w.until(inName);
    await w.type("Бавен");
    // The answer comes late, and he is in another project by then.
    await w.js(`(()=>{const now=window.fetch;window.fetch=async(to,...more)=>{const answer=await now(to,...more);if(String(to?.url??to).endsWith("add_account"))await new Promise((r)=>setTimeout(r,1500));return answer}})()`);
    await press("[data-do=add-yes]");
    await toProject(1);
    await sleep(2500);
    check("who has gone elsewhere stays there", await w.js(`document.querySelector("[data-tab][aria-selected=true], [data-tab] [aria-selected=true]")?.closest("[data-tab]").dataset.tab`), "1");
    await toProject(2);
    await w.until(`document.querySelector("article input[name=account]:checked")`);
    check("and the session that he asked for it has it", await w.js(`document.querySelector("article input[name=account]:checked").closest("label").innerText.trim()`), "Бавен");
    await w.click("#tab-overview");
    check("the overview is the list of projects again", [await has("[data-what=accounts]"), await has("[data-project='1']")], [false, true]);
  }
  await w.close();
});
