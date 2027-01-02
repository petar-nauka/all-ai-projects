// „Версии“ in the window: `npm run trial:versions`. A made-up project under Git is kept, changed, put back and put
// forward again; a stand-in of Claude Code works in it meanwhile. Git is the real one, without the settings of this
// computer. Nothing real is started.
//   node scripts/trial-versions.mjs [folder for pictures]
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmdirSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { built, check, open, place, prepare, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];

/** Each file below a folder with the sum of its bytes, without the folders that are named. */
const whole = (folder, without = []) =>
  Object.fromEntries(
    readdirSync(folder, { recursive: true, withFileTypes: true })
      .filter((e) => e.isFile())
      .map((e) => join(e.parentPath, e.name))
      .map((file) => [relative(folder, file).replaceAll("\\", "/"), file])
      .filter(([path]) => !without.some((one) => path.startsWith(`${one}/`)))
      .sort(([a], [b]) => (a < b ? -1 : 1))
      .map(([path, file]) => [path, createHash("sha1").update(readFileSync(file)).digest("hex")]),
  );

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const [one, two] = [1, 2].map((n) => join(folders, `Проект ${n}`));
  for (const folder of [one, two]) mkdirSync(folder, { recursive: true });
  const own = { GIT_CONFIG_GLOBAL: join(place, "празни настройки"), GIT_CONFIG_NOSYSTEM: "1" };
  writeFileSync(own.GIT_CONFIG_GLOBAL, "");
  const git = (...what) => execFileSync("git", ["-C", one, "-c", "user.name=Проба", "-c", "user.email=proba@example.invalid", ...what], { env: { ...process.env, ...own }, encoding: "utf8" });
  const write = (path, words) => (mkdirSync(dirname(join(one, path)), { recursive: true }), writeFileSync(join(one, path), words));
  const read = (path) => (existsSync(join(one, path)) ? readFileSync(join(one, path), "utf8") : null);
  write("начало.md", "# Начало\n\nвходът работи\n");
  write("стари/план.md", "план\n");
  write("package.json", "{}\n");
  write(".gitignore", "пакети/\n");
  write("пакети/а.js", "1\n");
  git("init", "-q", "-b", "главен");
  git("add", "-A");
  git("commit", "-q", "-m", "Начало");
  // Made up, and never in a version.
  write(".env", "ПРОБЕН=измислен\n");
  write("данни.db", "база 1");
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, STAND_IN));
  copyFileSync(join(built, STAND_IN), join(programs, PLAYS));
  writeFileSync(join(data, "profiles/claude-work/stand-in.txt"), "started commands remembers");
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { ...own, [nameOfPath]: `${programs};${process.env[nameOfPath]}` });

  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const goes = (s) => w.until(`!document.querySelector(${q(s)})`);
  const has = (s) => w.js(`!!document.querySelector(${q(s)})`);
  const said = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const press = async (s) => {
    await w.until(`document.querySelector(${q(s)})?.disabled===false`);
    await w.click(s);
  };
  const paths = (list) => w.js(`[...document.querySelectorAll('[data-list="${list}"] .file')].map(b=>b.dataset.path)`);
  const numbers = () => w.js(`[...document.querySelectorAll(".versions [data-version]")].map(l=>l.dataset.version)`);
  const page = async () => {
    await w.click("#tab-overview");
    if (await has(".versions")) await w.click(".versions [data-do=back]");
    await w.ofProject(1, "versions");
    await appears(".versions form, .versions [data-what=stopped], .versions [data-what=trouble]");
  };
  const keep = async (name) => {
    await w.click("#version-name");
    await w.type(name);
    await press(".versions [data-do=keep]");
    await appears(".versions [data-what=kept]");
  };
  const compare = async (number) => {
    await press(`[data-version="${number}"] [data-do=compare]`);
    await appears(".versions [data-what=before-back]");
  };

  console.log("Keeping");
  await page();
  check("there is none at first", await said(".versions [data-what=empty]"), "Още няма запазена версия на този проект.");
  const before = whole(one);
  await keep("работи входът");
  check("it says what was kept", await said(".versions [data-what=kept] strong"), "Запазено: „работи входът“, 4 файла.");
  check("the keys, the database and the packages are named as left out", await w.js(`[...document.querySelectorAll(".versions [data-what=left-out] li")].map(l=>l.dataset.why)`), ["key", "database", "ignored"]);
  check("the project and its Git are as they were", whole(one), before);
  await w.picture("1-kept");
  const [first] = await numbers();

  const sorted = (files) => Object.entries(files).sort(([a], [b]) => (a < b ? -1 : 1));
  console.log("What a return would do");
  const then = whole(one, [".git"]);
  write("начало.md", "# Начало\n\nвходът е счупен\n");
  // Node 24.12.0 on Windows: rmSync leaves a path with Cyrillic letters where it is, without an error.
  unlinkSync(join(one, "стари/план.md"));
  rmdirSync(join(one, "стари"));
  write("нови/идея.md", "ново\n");
  write("данни.db", "база 2");
  const later = whole(one, [".git"]);
  const ofGit = whole(join(one, ".git"));
  await compare(first);
  check("the three lists", [await paths("gone"), await paths("changed"), await paths("come")], [["нови/идея.md"], ["начало.md"], ["стари/план.md"]]);
  await press('[data-list="changed"] .file');
  await appears(".versions .texts .cm-content");
  const texts = await w.js(`[...document.querySelectorAll(".versions .texts .cm-content")].map(e=>e.innerText).join("|")`);
  check("a file is shown as it is and as it was", [texts.includes("счупен"), texts.includes("работи")], [true, true]);
  const over = await w.js(`(()=>{const at=(q)=>[...document.querySelectorAll(".versions .texts "+q)].map(e=>e.getBoundingClientRect());const h=at(".heads b"),t=at(".cm-editor");return [h.length,t.length,...h.map((r,n)=>r.bottom<=t[n].top+1&&r.left>=t[n].left-1&&r.left<t[n].right)]})()`);
  check("each name stands over its text", over, [2, 2, true, true]);
  await w.picture("2-list");
  await w.picture("2-list-dark", true);
  check("looking changes nothing", whole(one, [".git"]), later);

  console.log("The project changes while he reads");
  write("нови/втора.md", "и това\n");
  await press(".versions [data-do=go-back]");
  await appears(".versions [data-what=changed-since]");
  check("nothing is done, and the new list has it", [await paths("gone"), read("начало.md").includes("счупен")], [["нови/втора.md", "нови/идея.md"], true]);

  console.log("The return");
  await press(".versions [data-do=go-back]");
  await appears(".versions [data-what=went]");
  check("the files are as in the version, and the database as it is now", [read("начало.md").includes("работи"), read("стари/план.md"), existsSync(join(one, "нови")), read("данни.db")], [true, "план\n", false, "база 2"]);
  check("all but the database is as then", { ...whole(one, [".git"]), "данни.db": 0 }, { ...then, "данни.db": 0 });
  check("Git has not changed", whole(join(one, ".git")), ofGit);
  check("no hidden folder is left", readdirSync(one).filter((name) => name.startsWith(".desk-versions")), []);
  check("what was there is a version of its own", (await numbers()).length, 2);
  await w.picture("3-went");

  console.log("The way back from it");
  await press(".versions [data-do=undo]");
  await appears(".versions [data-what=before-back]");
  await press(".versions [data-do=go-back]");
  await appears(".versions [data-what=went]");
  check("the files are as before the return", sorted({ ...whole(one, [".git"]), "нови/втора.md": 0 }), sorted({ ...later, "нови/втора.md": 0 }));
  check("with the one that came last", read("нови/втора.md"), "и това\n");

  console.log("While a session works");
  await w.click("#tab-overview");
  await w.click('li[data-project="1"] .open, [data-tab="1"] .name');
  const talk = await w.make("claude-work", "conversation");
  await press("article [data-do=start]");
  await appears("[data-is=trust]");
  await press("[data-do=trust-yes]");
  await appears(".panel[data-ready=true]");
  await w.click(".panel .write textarea");
  await w.type("long");
  await w.key("Enter", "Enter", 13);
  await appears(".panel [data-do=stop]");
  await page();
  await compare(first);
  check("the press is not offered, and it says who works", [await has(".versions [data-do=go-back]"), /Изчакай я или я затвори/.test(await said(".versions [data-what=in-the-way]"))], [false, true]);
  await w.picture("4-works");
  await w.click('[data-tab="1"] .name');
  await w.choose(talk);
  await press(".panel [data-do=stop]");
  await goes(".panel [data-do=stop]");
  await sleep(500);
  await page();
  await compare(first);
  check("after a stop it says to close the session", /Последният ход беше спрян/.test(await said(".versions [data-what=in-the-way]")));
  await w.picture("5-stopped");
  await w.click('[data-tab="1"] .name');
  await w.choose(talk);
  await w.menu("close");
  // It asks first when the program still runs.
  await sleep(500);
  if (await has(".ask [data-do=close], .ask [data-do=yes]")) await w.click(".ask [data-do=close], .ask [data-do=yes]");
  await goes(`[data-at="session-${talk}"]`);
  await page();
  await compare(first);
  check("once it is closed the press is offered", await has(".versions [data-do=go-back]"));
  await press(".versions [data-do=cancel]");

  console.log("From „Промени“");
  await w.click('[data-tab="1"] .name');
  await w.click("[data-do=changes]");
  await press(".changes [data-do=versions]");
  await appears(".versions h1");
  check("its button leads to the page of this project", await said(".versions h1"), "Версии на „Проект 1“");

  console.log("A narrow window, and English");
  await page();
  await compare(first);
  await w.size(720, 520);
  check("nothing goes out of the smallest window", await w.js(`[document.documentElement.scrollWidth, [...document.querySelectorAll(".versions *")].filter(e=>!e.closest(".texts")&&e.getBoundingClientRect().right>721).length]`), [720, 0]);
  await w.picture("6-narrow");
  await w.size();
  await press(".versions [data-do=cancel]");
  await w.wear({ language: "en" });
  await page();
  const names = /Проект \d|работи входът|главен|Служебен|Личен/g;
  check("no Bulgarian word is left but the names", (await w.js(`document.querySelector(".versions").innerText`)).replaceAll(names, "").match(/[а-я]{2,}/gi) ?? [], []);
  await w.picture("7-english");
  await w.wear({ language: "bg" });

  console.log("Removing");
  await page();
  const all = await numbers();
  await press(`[data-version="${first}"] [data-do=remove]`);
  await press(".versions [data-do=remove-no]");
  check("his no removes nothing", await numbers(), all);
  await press(`[data-version="${first}"] [data-do=remove]`);
  await press(".versions [data-do=remove-yes]");
  await goes(`[data-version="${first}"]`);
  check("the others stay", (await numbers()).length, all.length - 1);
  check("its folder is as it was", statSync(join(one, "начало.md")).isFile() && read("начало.md").includes("счупен"));
  const kept = join(data, "versions/project-1");
  check("what is kept lies in the data of the program", existsSync(kept));
  await w.click(".versions [data-do=back]");
  await w.ofProject(1, "remove");
  await appears("li[data-project='1'] [data-what=versions]");
  await w.picture("8-remove-project");
  await w.click("li[data-project='1'] [data-do=remove]");
  await goes("li[data-project='1']");
  for (let i = 0; i < 50 && existsSync(kept); i++) await sleep(100);
  check("with the project its versions go, and its files do not", [existsSync(kept), read("начало.md").includes("счупен")], [false, true]);
  await w.close();
});
