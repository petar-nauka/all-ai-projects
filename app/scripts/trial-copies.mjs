// „Отделни копия“ in the window: `npm run trial:copies`. Two sessions of a made-up project work each in a copy of its
// own and change one file in common. What a session would write is written by the trial, in the folder in which its
// stand-in was started. Git is the real one, without the settings of this computer. Nothing real is started.
//   node scripts/trial-copies.mjs [folder for pictures]
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmdirSync, unlinkSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { built, check, open, place, prepare, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];

/** Each file below a folder with the sum of its bytes. */
const whole = (folder) =>
  Object.fromEntries(
    readdirSync(folder, { recursive: true, withFileTypes: true })
      .filter((e) => e.isFile())
      .map((e) => join(e.parentPath, e.name))
      .sort()
      .map((file) => [relative(folder, file).replaceAll("\\", "/"), createHash("sha1").update(readFileSync(file)).digest("hex")]),
  );

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const [one, two] = [1, 2].map((n) => join(folders, `Проект ${n}`));
  for (const folder of [one, two]) mkdirSync(folder, { recursive: true });
  const own = { GIT_CONFIG_GLOBAL: join(place, "празни настройки"), GIT_CONFIG_NOSYSTEM: "1" };
  writeFileSync(own.GIT_CONFIG_GLOBAL, "");
  const git = (...what) => execFileSync("git", ["-C", one, "-c", "user.name=Проба", "-c", "user.email=proba@example.invalid", ...what], { env: { ...process.env, ...own }, encoding: "utf8" });
  const write = (folder, path, words) => (mkdirSync(dirname(join(folder, path)), { recursive: true }), writeFileSync(join(folder, path), words));
  const read = (folder, path) => (existsSync(join(folder, path)) ? readFileSync(join(folder, path), "utf8") : null);
  write(one, "меню.php", "меню\r\n");
  write(one, "стари/план.md", "план\n");
  write(one, ".gitignore", "пакети/\n");
  write(one, "CLAUDE.md", `Работи в ${one}\n`);
  write(one, "пакети/а.js", "1\n");
  git("init", "-q", "-b", "главен");
  git("add", "-A");
  git("commit", "-q", "-m", "Начало");
  // Either of them would leave a file behind.
  write(one, ".git/hooks/post-checkout", `#!/bin/sh\necho 1 > "${place.replaceAll("\\", "/")}/hook-ran"\n`);
  write(one, ".env", "ПРОБЕН=измислен\n");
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
  const copies = join(data, "copies");
  const ofCopies = () => (existsSync(copies) ? readdirSync(copies, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => join(copies, e.name)).sort() : []);
  const page = async () => {
    await w.click("#tab-overview");
    if (await has(".copies")) await w.click(".copies [data-do=back]");
    await w.ofProject(1, "copies");
    await appears(".copies [data-what=choice]");
  };
  const toProject = () => w.click('[data-tab="1"] .name, li[data-project="1"] .open');
  const from = async (session) => {
    await page();
    await press(`.copies [data-session="${session}"] [data-do=compare]`);
    await appears(".copies [data-what=before-taking]");
  };
  const before = whole(one);

  console.log("Off until he switches it on");
  await toProject();
  const plain = await w.make("claude-work", "conversation");
  await sleep(500);
  check("a new session is not asked where it works", await has("[data-what=works-in]"), false);
  await page();
  check("the switch is off", await w.js(`document.querySelector(".copies [data-do=on]").checked`), false);
  await w.click(".copies [data-do=on]");
  await appears('.copies [data-with=".env"]');
  check(".env is offered and not ticked", await w.js(`document.querySelector('.copies [data-with=".env"]').checked`), false);
  await w.picture("1-page");
  // In the left edge the menu is of the panel, which has to ask the window for this page.
  await w.click(".copies [data-do=back]");
  const [x, y] = await w.js(`(()=>{const b=document.querySelector('#edge [data-project="1"]').getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
  for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "right", buttons: type === "mousePressed" ? 2 : 0, clickCount: 1 });
  await appears("#edge [data-menu=copies]");
  await w.click("#edge [data-menu=copies]");
  check("the menu in the left edge opens the page too", await w.until(`document.querySelector(".copies [data-what=choice]")`).then(() => true, () => false));

  console.log("Before the start");
  const start = async () => {
    await toProject();
    const session = await w.make("claude-work", "conversation");
    await appears("[data-what=works-in]");
    check("the project is the first choice", await w.js(`document.querySelector("[name=works-in]:checked").value`), "project");
    await w.click("[name=works-in][value=copy]");
    await appears("[data-do=make-copy]");
    check("nothing can be started before the copy is there", await has("article [data-do=start]"), false);
    return session;
  };
  const made = async () => {
    const was = ofCopies();
    await press("[data-do=make-copy]");
    await appears("[data-what=works-in-copy]");
    return ofCopies().find((folder) => !was.includes(folder));
  };
  const first = await start();
  const words = await said("[data-what=before-copy]");
  check("it says what is missing and where the instructions lead", [".env", "пакети/", "CLAUDE.md"].map((name) => words.includes(name)), [true, true, true]);
  await w.picture("2-before");
  const a = await made();
  check("the copy has the files, without the key and the packages", readdirSync(a).sort(), [".git", ".gitignore", "CLAUDE.md", "меню.php", "стари"].sort());
  check("byte for byte, also the ends of the lines", read(a, "меню.php"), "меню\r\n");
  // The plan from before the copy stands there until the new one is read.
  await w.until(`[...document.querySelectorAll("article details dd")].some(d=>d.textContent===${q(a)})`);
  check("the plan starts in the copy, and nowhere else", await w.js(`[...document.querySelectorAll("article details dd")].some(d=>d.textContent===${q(one)})`), false);
  await w.picture("3-copy");
  const second = await start();
  const b = await made();
  check("each has a folder of its own", a !== b && !!a && !!b);
  check("the project and its Git are as they were, and no hook ran", [whole(one), existsSync(join(place, "hook-ran"))], [before, false]);

  console.log("The session starts in its copy");
  await w.js(`(()=>{const now=window.fetch;window.asksChoice=0;window.fetch=(to,...more)=>{if(String(to?.url??to).includes("copies_choice"))window.asksChoice++;return now(to,...more)}})()`);
  await press("article [data-do=start]");
  await appears("[data-is=trust], .panel[data-ready=true]");
  if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
  await appears(".panel[data-ready=true]");
  check("nothing of the project changed", whole(one), before);
  check("the start does not walk through the project once more", await w.js("window.asksChoice"), 0);

  console.log("The first one is taken");
  write(a, "меню.php", "меню с плащане\r\n");
  write(a, "плащане.php", "ново\n");
  // Node 24.12.0 on Windows: rmSync leaves a path with Cyrillic letters where it is, without an error.
  unlinkSync(join(a, "стари/план.md"));
  rmdirSync(join(a, "стари"));
  // The project has an .env of its own, and no .env.local.
  for (const name of [".env", ".env.local"]) write(a, name, "ДРУГ=измислен\n");
  write(b, "меню.php", "поправено меню\r\n");
  await from(first);
  check("the three lists", [await paths("gone"), await paths("changed"), await paths("come")], [["стари/план.md"], ["меню.php"], ["плащане.php"]]);
  check("both files with keys that it wrote are named, and none is offered", [(await said("[data-list=named]"))?.match(/\.env\b[.\w]*/g)?.sort(), await w.js(`document.querySelectorAll('[data-take^=".env"]').length`)], [[".env", ".env.local"], 0]);
  check("looking changes nothing", whole(one), before);
  check("the page has room at both sides", await w.js(`(([e,p])=>e.left-p.left>=24&&p.right-e.right>=24)([".copies h1",".copies"].map(s=>document.querySelector(s).getBoundingClientRect()))`));
  await w.picture("4-take");
  await w.click('[data-take="стари/план.md"]');
  await press(".copies [data-do=take-now]");
  await appears(".copies [data-what=went]");
  check("only what was ticked came", [read(one, "меню.php"), read(one, "плащане.php"), read(one, "стари/план.md"), read(one, ".env"), read(one, ".env.local")], ["меню с плащане\r\n", "ново\n", "план\n", "ПРОБЕН=измислен\n", null]);
  await w.picture("5-went");

  console.log("The second one changed the same file");
  await from(second);
  check("it is in both, and has no tick", [await paths("both"), await paths("changed"), await w.js(`document.querySelector('[data-take="меню.php"]').checked`)], [["меню.php"], [], false]);
  await w.picture("6-both");
  await w.picture("6-both-dark", true);
  // The session that works in this copy runs: its field comes up with the sentence, and nothing was sent.
  await press('[data-gather="меню.php"]');
  await w.until(`document.querySelector(".panel .write textarea")?.value.includes("меню.from-project.php")`);
  const record = join(data, "profiles/claude-work/record.jsonl");
  check("the sentence waits for him in the field of the session", existsSync(record) && readFileSync(record, "utf8").includes("from-project"), false);
  await from(second);
  check("and it stands under the file too", (await said('.copies [data-what="gather-text"]')).includes("меню.from-project.php"));
  check("the file of the project is laid beside that of the copy, and nothing in the project", [read(b, "меню.from-project.php"), read(one, "меню.from-project.php")], ["меню с плащане\r\n", null]);
  check("it says that the session did nothing, and the tick waits", [await w.js(`document.querySelector(".copies [data-what=asked]").dataset.changed`), await w.js(`document.querySelector('[data-take="меню.php"]').disabled`)], ["false", true]);
  write(b, "меню.php", "поправено меню с плащане\r\n");
  await press(".copies [data-do=cancel]");
  await from(second);
  check("the session changed it: still in both, and still no tick", [await paths("both"), await w.js(`document.querySelector(".copies [data-what=asked]").dataset.changed`), await w.js(`document.querySelector('[data-take="меню.php"]').checked`)], [["меню.php"], "true", false]);
  await w.click('.copies [data-path="меню.php"]');
  await appears(".copies .texts .cm-content");
  check("after he has looked the tick opens", await w.js(`document.querySelector('[data-take="меню.php"]').disabled`), false);
  const over = await w.js(`(()=>{const at=(q)=>[...document.querySelectorAll(".copies .texts "+q)].map(e=>e.getBoundingClientRect());const h=at(".heads b"),t=at(".cm-editor");return [h.length,...h.map((r,n)=>r.bottom<=t[Math.min(n,t.length-1)].top+1)]})()`);
  check("each name stands over its text", over, [2, true, true]);
  await w.picture("6-gathered");
  write(one, "меню.php", "трето\r\n");
  await w.click('[data-take="меню.php"]');
  await press(".copies [data-do=take-now]");
  await appears(".copies [data-what=changed-since]");
  check("what was asked is over, and the laid file is gone", [await has(".copies [data-what=asked]"), existsSync(join(b, "меню.from-project.php"))], [false, false]);
  check("the project changed meanwhile: nothing is done and the tick is gone", [read(one, "меню.php"), await w.js(`document.querySelector('[data-take="меню.php"]').checked`)], ["трето\r\n", false]);
  await w.click('[data-take="меню.php"]');
  await press(".copies [data-do=take-now]");
  await appears(".copies [data-what=went]");
  check("his choice is done", read(one, "меню.php"), "поправено меню с плащане\r\n");

  console.log("Undone in „Версии“");
  await press(".copies [data-do=undo]");
  await appears(".versions [data-kind=beforeTaking] [data-do=compare]");
  check("what belongs to a copy is not among the versions", await has(".versions [data-kind=forCopy], .versions [data-kind=fromCopy]"), false);
  await press(".versions [data-kind=beforeTaking] [data-do=compare]");
  await press(".versions [data-do=go-back]");
  await appears(".versions [data-what=went]");
  check("the file is as before the taking", read(one, "меню.php"), "трето\r\n");
  await from(second);
  check("and the copy offers it again, as a file that both changed", [await paths("both"), await paths("changed")], [["меню.php"], []]);

  console.log("English, and a narrow window");
  await w.size(720, 520);
  check("nothing goes out of the smallest window", await w.js(`[document.documentElement.scrollWidth, [...document.querySelectorAll(".copies *")].filter(e=>!e.closest(".texts")&&e.getBoundingClientRect().right>721).length]`), [720, 0]);
  await w.size();
  await press(".copies [data-do=cancel]");
  await w.wear({ language: "en" });
  await page();
  const names = /Проект \d|Сесия \d|меню|плащане|стари|план|пакети/g;
  check("no Bulgarian word is left but the names", (await w.js(`document.querySelector(".copies").innerText`)).replaceAll(names, "").match(/[а-я]{2,}/gi) ?? [], []);
  await w.wear({ language: "bg" });

  console.log("Removing");
  await page();
  await press(`.copies [data-session="${first}"] [data-do=remove]`);
  await appears(".copies [data-what=sure]");
  const sure = await said(".copies [data-what=sure]");
  check("it says what was not taken, and which files with keys go with it", ["стари/план.md", ".env", ".env.local"].map((name) => sure.includes(name)), [true, true, true]);
  await w.picture("7-remove");
  await press(".copies [data-do=remove-yes]");
  await goes(".copies [data-what=sure]");
  check("the folder is gone, and the other one is there", [existsSync(a), existsSync(b)], [false, true]);
  check("what was not taken can still be taken", await has('.copies [data-do=forget]'));
  await press(`.copies [data-session="${second}"] [data-do=remove]`);
  await appears(".copies [data-what=sure], .copies [data-said]");
  if (await has(".copies [data-do=remove-yes]")) await press(".copies [data-do=remove-yes]");
  await appears(".copies [data-said]");
  check("one in which a session works is not removed", existsSync(join(b, "меню.php")));
  check("the session that works in the project has no copy", await has(`.copies [data-session="${plain}"]`), false);
  // It asks only when a session is in the middle of something.
  w.cross();
  const asks = `document.querySelector("dialog[aria-labelledby=closing] [data-do=close-all]")`;
  for (let i = 0; i < 40; i++) {
    if (await w.js(`!!${asks}`).catch(() => false)) {
      void w.js(`${asks}.click()`).catch(() => {});
      break;
    }
    await sleep(50);
  }
  await w.gone();
});
