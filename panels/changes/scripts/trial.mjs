// Works in the built trial window as a person would, on made-up repositories in a folder of its
// own, and looks at their files before and after. The window opens on a desktop that is not shown.
//   npm run trial -- [folder for the pictures] [--no-times]
// Needs `npm test` before it: a Git that never answers comes from there.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { forms } from "../../files/scripts/forms.mjs";
import { colours, THEMES } from "../../terminal/scripts/colours.mjs";
import { ROWS, SIGNS } from "./signs.mjs";
import { family, left, open, sleep } from "./window.mjs";

let [failed, passed] = [0, 0];
function check(what, seen, expected = true) {
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  ok ? passed++ : failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}
const part = (name) => console.log(`\n${name}`);
const times = !process.argv.includes("--no-times");
const pictures = process.argv.slice(2).find((a) => !a.startsWith("--"));

const place = mkdtempSync(join(tmpdir(), "desk-changes-trial-"));
console.log(`folder: ${place}`);
// First in PATH and empty: a Git that never answers is put there for one part.
const slow = join(place, "bin", "git.exe");
mkdirSync(join(place, "bin"));
process.env.PATH = `${join(place, "bin")};${process.env.PATH}`;

const w = await open(pictures && resolve(pictures), place);
const { js, key, click, until } = w;
const q = JSON.stringify;
const has = (selector) => js(`!!document.querySelector(${q(selector)})`);
const text = (selector) => js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const still = () => until(`document.querySelector('[data-changes="still"]') && !document.querySelector("[data-do=sample]").disabled`, 40_000);
const kinds = () => js(`[...document.querySelectorAll("[data-kind]")].map(e=>e.innerText.trim().replace(/\\s+/g," "))`);
const paths = () => js(`[...document.querySelectorAll("[data-change]")].map(e=>e.dataset.change)`);
const row = (path) => `[data-change="${path}"]`;
const notes = () => js(`[...document.querySelectorAll("[data-note]")].map(e=>e.textContent)`);
const sides = () => js(`[...document.querySelectorAll("[data-both] .cm-content")].map(e=>e.cmTile?.view.state.doc.toString()??e.cmView?.view.state.doc.toString()??e.innerText)`);
const focus = () => js(`document.activeElement.getAttribute("role")??document.activeElement.dataset.do??document.activeElement.tagName`);
const here = () => js(`document.getElementById(document.querySelector("[role=listbox]")?.getAttribute("aria-activedescendant"))?.dataset.change??null`);
const chosen = () => js(`document.querySelector("[data-chosen]")?.textContent??null`);
const down = () => key("ArrowDown", "ArrowDown", 40);
const up = () => key("ArrowUp", "ArrowUp", 38);
const enter = () => key("Enter", "Enter", 13);
const escape = () => key("Escape", "Escape", 27);
const f5 = () => key("F5", "F5", 116);

const other = async (name) => {
  await js(`(()=>{const e=document.querySelector('[data-do="other"]');e.value="${name}";e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await until(`!document.querySelector("[data-do=sample]").disabled`, 120_000);
  await sleep(100);
  await still();
};
const sample = async () => {
  await click('[data-do="sample"]');
  await until(`document.querySelector("[data-is=folder]")`, 60_000);
  await sleep(100);
  await still();
};
const show = async (path) => {
  await click(row(path));
  await until(`document.querySelector("[data-chosen]")?.textContent===${q(path)} && (document.querySelector("[data-note]")||document.querySelector("[data-trouble]"))`);
};
/** Every file of a folder with `.git`: its bytes and its time. */
const whole = (folder) =>
  readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile())
    .map((e) => join(e.parentPath, e.name))
    .sort()
    .map((f) => `${f} ${statSync(f).mtimeMs} ${createHash("sha1").update(readFileSync(f)).digest("hex")}`);
const git = (folder, ...what) =>
  execFileSync("git", ["-C", folder, "-c", "user.name=Проба", "-c", "user.email=proba@example.invalid", ...what], {
    env: { ...process.env, GIT_CONFIG_GLOBAL: join(place, "празни настройки"), GIT_CONFIG_NOSYSTEM: "1" },
    encoding: "utf8",
  });
/** What the page asks of the Rust side: the names of the commands, as the browser sees them go. */
const asked = async () => {
  await js(`window.went ??= (()=>{const all=[];new PerformanceObserver(l=>all.push(...l.getEntries().filter(e=>e.name.includes("desk-changes")).map(e=>({name:decodeURIComponent(e.name).split("|").at(-1),from:e.startTime,to:e.responseEnd})))).observe({type:"resource",buffered:true});return all})()`);
  await sleep(200);
  return js(`went.map(e=>e.name)`);
};
const count = async () => (await asked()).length;
/** How many more than `before`, when there are `wanted`: the browser tells of a question after its answer. */
const more = async (before, wanted) => {
  for (const end = Date.now() + 60_000; (await count()) - before < wanted && Date.now() < end; ) await sleep(100);
  return (await count()) - before;
};

try {
  part("The made-up project");
  check("nothing is asked before a press", await has("[data-changes]"), false);
  await sample();
  const shop = await text("[data-is=folder]");
  const before = whole(shop);
  check("each kind with its number", await kinds(), ["В конфликт 1", "Променени 6", "Преименувани 1", "Добавени 1", "Изтрити 1", "Нови, още извън Git 3"]);
  check("the paths, as they are", await paths(), [
    "код/цени.js",
    ".env", "README.md", "картина.png", "код/търсене.js", "старо описание.txt", "стилове.css",
    "бележки/план за търсенето.md", "код/номера.js", "бележки/стари цени.md",
    "бележки/нови въпроси.md", "внос", "дневник.csv",
  ]);
  const top = await text("header p");
  check("the branch, the number and the commit on top", top, `главен 13 файла са различни от последния commit (${git(shop, "rev-parse", "--short", "HEAD").trim()})`);
  check("the marks of a row", [await text(`${row("README.md")} small`), await text(`${row("бележки/план за търсенето.md")} small`), await text(`${row(".env")} small`), await text(`${row("внос")} small`)], [
    "част е взета за commit", "беше бележки/план.md · взет за commit", "текстът не се показва", "отделно хранилище",
  ]);
  check("no file is chosen for the reader", await chosen(), null);
  await w.picture("list-light");

  part("What is shown for a file");
  await show("код/търсене.js");
  const [old, now] = await sides();
  check("two texts, the old one and the one on the disk", [old, now], [git(shop, "show", "HEAD:код/търсене.js"), readFileSync(join(shop, "код/търсене.js"), "utf8")]);
  check("the lines that differ are marked on both sides", await js(`["a","b"].map(s=>document.querySelectorAll(".cm-merge-"+s+" .cm-changedLine").length)`), [2, 2]);
  check("the heads say which is which", await js(`[...document.querySelectorAll(".heads b")].map(e=>e.textContent)`), ["В последния commit", "На диска сега"]);
  check("the equal lines between are folded, in Bulgarian", await js(`[...document.querySelectorAll(".cm-collapsedLines")].every(e=>/^\\d+ еднакви реда$/.test(e.textContent))`));
  await js(`document.querySelector(".cm-merge-b .cm-content").focus()`);
  await key("KeyA", "а", 65);
  check("a letter changes nothing in them", (await sides())[1], now);
  await w.picture("comparison-light");
  await show("бележки/стари цени.md");
  check("a deleted file shows what was there", [await sides(), await has('[data-do="open"]')], [[git(shop, "show", "HEAD:бележки/стари цени.md")], false]);
  await w.picture("deleted-light");
  await show("бележки/нови въпроси.md");
  check("a new file shows its text", await sides(), [readFileSync(join(shop, "бележки/нови въпроси.md"), "utf8")]);
  await show("стилове.css");
  check("only the ends of the lines differ: said in words", (await notes())[1], "Редовете са същите. Различават се само краищата им: в commit са LF, както в Linux; на диска са CRLF, както в Windows.");
  await show("код/цени.js");
  check("a conflict: what stands on the disk", [(await sides())[1].includes("<<<<<<<"), (await notes())[0].startsWith("В конфликт")], [true, true]);
  await show("бележки/план за търсенето.md");
  check("a renamed one: only the name", [(await notes())[1], (await sides()).length], ["Сменено е само името. Текстът е същият.", 1]);
  for (const [path, words] of [
    ["картина.png", "Не е текст"],
    ["старо описание.txt", "На диска сега: Не е в UTF-8"],
    ["дневник.csv", "На диска сега: Голям е 6 MB"],
    ["внос", "Папка с отделно хранилище"],
  ]) {
    await show(path);
    check(`${path}: named, not compared`, (await notes())[1]?.startsWith(words) || (await notes()), true);
  }
  await show(".env");
  check(".env: no text and nothing to open", [await has("[data-both]"), await has('[data-do="open"]'), (await notes())[1], await js(`document.body.innerText.includes("made-up")`)], [false, false, "Файл с ключове и пароли. Текстът му не се чете и не се показва.", false]);

  part("Keys and „Отвори“");
  await js(`document.querySelector('[data-do="close"]').focus()`); // it goes with the comparison
  await escape();
  check("Esc closes the comparison and gives the keys to the list", [await chosen(), await focus(), await here()], [null, "listbox", ".env"]);
  await key("Home", "Home", 36);
  await up();
  check("Home and the arrow stop at the first", await here(), "код/цени.js");
  await down();
  await down();
  check("the arrows move and choose nothing", [await here(), await chosen()], ["README.md", null]);
  await enter();
  await until(`document.querySelector("[data-both]")`);
  check("Enter shows, and the keys stay in the list", [await chosen(), await focus()], ["README.md", "listbox"]);
  await key("End", "End", 35);
  await down();
  check("End and the arrow stop at the last", await here(), "дневник.csv");
  check("the place is seen in the list", await js(`(()=>{const [r,l]=[document.getElementById(document.querySelector("[role=listbox]").getAttribute("aria-activedescendant")),document.querySelector(".list")].map(e=>e.getBoundingClientRect());return r.top>=l.top&&r.bottom<=l.bottom})()`));
  check("the comparison of the first stays", await chosen(), "README.md");
  await click('[data-do="open"]');
  check("„Отвори“ gives the path to the program", await text("[data-is=told]"), "Програмата щеше да отвори: README.md");

  part("Nothing by itself");
  const asks = await count();
  writeFileSync(join(shop, "бележки/нови въпроси.md"), "# Въпроси\n\nНов ред.\n");
  writeFileSync(join(shop, "още един.md"), "нов\n");
  await sleep(6000);
  check("six seconds after a change on the disk nothing was asked", [await count(), await has(row("още един.md"))], [asks, false]);
  await js(`document.querySelector("[role=listbox]").focus()`);
  await sleep(2000); // a question is counted when it is answered
  check("the list gets the keys, and nothing was asked", [await focus(), await count(), await has(row("още един.md"))], ["listbox", asks, false]);
  await f5();
  await until(`document.querySelector(${q(row("още един.md"))})`);
  await still();
  check("F5 asks: once for the list and once for the open file", [await more(asks, 2), await chosen(), await focus()], [2, "README.md", "listbox"]);
  await show("още един.md");
  writeFileSync(join(shop, "още един.md"), "нов и по-нов\n");
  await click('[data-do="refresh"]');
  await until(`document.querySelector("[data-both]")?.innerText.includes("по-нов")`);
  check("„Обнови“ reads the open text again", await sides(), ["нов и по-нов\n"]);
  unlinkSync(join(shop, "още един.md"));
  const earlier = await count();
  await js(`(()=>{for(let i=0;i<20;i++)trial.again()})()`);
  await until(`!document.querySelector(${q(row("още един.md"))})`);
  await sleep(300);
  await still();
  check("twenty calls at once are two questions", await more(earlier, 2), 2);
  check("the chosen one is gone from the list and from the page", await chosen(), null);
  const drawn = await count();
  await js(`trial.show(false)`);
  await sleep(200);
  check("a panel that is taken away says so and asks no more", [await more(drawn, 1), (await asked()).at(-1)], [1, "leave"]);
  await js(`trial.show(true)`);
  await sleep(100);
  await still();

  part("Nothing is changed");
  writeFileSync(join(shop, "бележки/нови въпроси.md"), "# Въпроси\n\n- Кои номера са непълни?\n- Кой ги поправя?\n");
  const line = (all) => all.filter((l) => !l.includes("нови въпроси.md"));
  check(`the ${before.length} files of the project and of its repository are the same, with their times`, line(whole(shop)), line(before));

  part("The other states");
  const state = async (name) => {
    await other(name);
    return [await js(`document.querySelector("[data-state]")?.dataset.state??null`), await text(".instead strong")];
  };
  check("no repository", await state("noRepository"), ["noRepository", "Тази папка не е под Git"]);
  await w.picture("no-repository-light");
  check("nothing changed", await state("clean"), ["clean", "Няма промени"]);
  await w.picture("nothing-changed-light");
  check("no Git", await state("noGit"), ["noGit", "На този компютър няма Git"]);
  check("Git answers with an error", await state("broken"), ["refused", "Git не даде отговор"]);
  check("its words are in the panel", (await text(".instead span")).startsWith("Git отговори с грешка 128: bad config line 1"));
  check("no commit yet: every file is new", [(await state("noCommit"))[0], await kinds(), await text("[data-count]")], [null, ["Нови, още извън Git 2"], "2 файла са различни (още няма commit)"]);
  await other("filter");
  await show("план.md");
  check("a program in the settings: not started, and said", [existsSync(join(place, "следа")), (await notes()).at(-1).startsWith("Git е настроен да прекарва този файл")], [false, true]);
  await other("many");
  check("too many: the first and the number of the rest", [(await paths()).length, await kinds(), (await text("[data-more]")).slice(0, 53)], [500, ["Променени 1", "Нови, още извън Git 2000"], "Показани са първите 500. Още 1501 не са в списъка. Ко"]);
  check("another project leaves nothing of the first", await chosen(), null);

  part("A Git that does not answer");
  await sample();
  copyFileSync(resolve(import.meta.dirname, "../target/debug/desk-changes-slow.exe"), slow);
  const rows = (await paths()).length;
  await f5();
  await js(`document.querySelector("[role=listbox]").focus()`);
  await f5();
  await until(`document.querySelector('[data-do="stop"]')`);
  check("the list stays while it is asked, and it is said", [(await paths()).length, await text("[data-asking]")], [rows, "Git отговаря…"]);
  check("Git runs", family(w.pid).filter((p) => p.name === "git.exe").length, 1);
  await click('[data-do="stop"]');
  await still();
  check("„Спри“ takes nothing off the page", [(await paths()).length, await has('[data-do="stop"]')], [rows, false]);
  check("and leaves no Git behind", family(w.pid).filter((p) => p.name === "git.exe").length, 0);
  await sleep(300);
  unlinkSync(slow);
  await click('[data-do="refresh"]');
  await still();
  check("after it Git is asked as before", (await paths()).length, rows);

  part("The looks, the themes and the forms");
  const c = colours(w, check);
  const f = forms(w, check, c.choose, "[data-changes]", SIGNS, ROWS);
  await show("код/търсене.js");
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await c.have("the panel", look, theme, [
      ["[data-changes]", "backgroundColor", "page"],
      ["[data-branch]", "color", "text"],
      ["[data-count]", "color", "soft"],
      [".left", "backgroundColor", "side"],
      [`${row("код/търсене.js")}`, "backgroundColor", "chosen"],
      [".cm-editor.cm-merge-b", "backgroundColor", "editor"],
    ]);
  }
  await f.place("a comparison", "[data-changes]");
  console.log(`     ${f.told()}`);
  await c.choose("modern", "dark");
  await w.picture("comparison-dark");
  await show("бележки/стари цени.md");
  await w.picture("deleted-dark");
  await escape();
  await w.picture("list-dark");
  for (const [name, picture] of [["noRepository", "no-repository-dark"], ["clean", "nothing-changed-dark"]]) {
    await other(name);
    await w.picture(picture);
  }
  await c.choose("modern", "system");
  await sample();
  await show("код/търсене.js");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 620, height: 760, deviceScaleFactor: 1, mobile: false });
  await sleep(200);
  check("in a narrow place the list stands over the texts, and nothing sticks out", await js(`(()=>{const [l,r,p]=[".left",".right","[data-changes]"].map(s=>document.querySelector(s).getBoundingClientRect());return [l.bottom<=r.top+1,l.right<=p.right+1&&r.right<=p.right+1,r.height>200]})()`), [true, true, true]);
  const lines = (kind) => js(`[...document.querySelectorAll("[data-both] ${kind}")].map(e=>e.innerText)`);
  const own = (text) => text.split("\n").filter((l, _, all) => l.trim() && all !== undefined);
  const [first, second] = [git(shop, "show", "HEAD:код/търсене.js"), readFileSync(join(shop, "код/търсене.js"), "utf8")];
  const only = (one, other) => own(one).filter((l) => !own(other).includes(l));
  check("and the comparison is one text, the new one", await sides(), [second]);
  check("with the lines that are gone above those that came, both marked", [await lines(".cm-deletedLine"), await lines(".cm-changedLine")], [only(first, second), only(second, first)]);
  check("the heads say which is which there too", await js(`[...document.querySelectorAll(".heads b")].map(e=>e.textContent)`), ["В последния commit", "На диска сега"]);
  check("the equal lines are folded there too, and there is nothing to press", [await js(`[...document.querySelectorAll("[data-both] .cm-collapsedLines")].map(e=>/^\\d+ еднакви реда$/.test(e.textContent))`), await has("[data-both] button")], [[true], false]);
  await w.picture("narrow");
  await w.send("Emulation.clearDeviceMetricsOverride");
  await until(`document.querySelectorAll("[data-both] .cm-content").length===2`);
  check("with room again there are two beside each other", (await sides()), [first, second]);

  if (times) {
    part("Times");
    const middle = (all) => all.sort((a, b) => a - b)[Math.floor(all.length / 2)];
    for (const name of ["every", "many"]) {
      if (name === "every") await sample();
      else await other(name);
      const [asks, draws] = [[], []];
      for (let i = 0; i < 7; i++) {
        await sleep(100);
        const [took, drawn] = await js(`(async()=>{const n=went.length;trial.again();
          for(;;){const e=went.slice(n).find(e=>e.name==="look");if(e){await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));return [e.to-e.from,performance.now()-e.to]}await new Promise(r=>setTimeout(r,1))}})()`);
        asks.push(took);
        draws.push(drawn);
      }
      console.log(`     ${name}: Git answers in ${middle(asks).toFixed(0)} ms (slowest ${Math.max(...asks).toFixed(0)}), the list is drawn ${middle(draws).toFixed(0)} ms after it (${Math.max(...draws).toFixed(0)})`);
    }
  }
  check("no error on the page", w.problems, []);
} catch (why) {
  failed++;
  console.log(`FAIL the trial stopped: ${why.stack}`);
  console.log(w.problems.join("\n"));
} finally {
  const processes = family(w.pid);
  await w.close();
  check("nothing of the window is left running", (await left(processes)).map((p) => p.name), []);
}
console.log(`\n${passed} ok, ${failed} failed`);
process.exitCode = failed ? 1 : 0;
