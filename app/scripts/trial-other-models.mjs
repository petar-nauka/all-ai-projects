// „Други модели“, the whole way: from nothing to the first answer, with every place, and then what he can do with
// what is connected. `npm run trial:other-models`. OpenCode is played by `desk-opencode-play`, the places by
// made-up-places.mjs, each on a port of this computer, and every key is made up. The window, its relay, its data and
// „Тайни“ are real. Nothing leaves the computer and nothing is paid.
import { copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { SEVEN } from "./contrast.mjs";
import { atOther, atPlatform, atRouter, inCloud, inHere, LABEL, leftAtRouter, leftInCloud, places } from "./made-up-places.mjs";
import { built, check, family, open, place, prepare, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const START = "article [data-do=start]";
const PAGE = "[data-what=other-models]";
const CHOICE = "[data-what=model-choice]";
/** What is not paid from an account of his at the service. */
const PAID = { "ollama-here": "Безплатно. Моделът работи на този компютър.", "other-1": "Ако платформата е платена, плащаш на нея." };
const at = (id, more = "") => `${PAGE} [data-place="${id}"] ${more}`.trim();

/** With the beginning that each platform gives its keys, where it is known. */
const KEYS = {
  "ollama-cloud": "example-ollama-key-not-real",
  openrouter: "sk-or-v1-example-not-real-openrouter",
  huggingface: "hf_exampleNotRealHuggingFace",
  together: "tgp_v1_example-not-real-together",
  fireworks: "fw_exampleNotRealFireworks",
  deepinfra: "example-deepinfra-key-not-real",
};
/** The model that each is asked for. */
const MODEL = {
  "ollama-cloud": "kimi-k3", "ollama-here": "qwen3.5:8b", openrouter: "maker-3/model-103", huggingface: "maker/face-one",
  together: "maker/together-one", fireworks: "accounts/fireworks/models/glm-5", deepinfra: "maker/infra-one", "other-1": "own-one",
};
const all = await places({ ...KEYS, "ollama-here": null, own: null });
all.at("ollama-cloud").models = ["glm-5.3-flash", "kimi-k3", "made-up-large", "qwen3-coder:480b", "a-new-one:7b"].map((n) => inCloud(n)).concat(inCloud("made-up-words", { tools: false }));
all.at("ollama-cloud").left = leftInCloud();
all.at("ollama-here").models = [inHere("qwen3.5:8b", { set: 65536 }), inHere("unsaid:4b"), inHere("words:7b", { tools: false }), inHere("short:3b", { set: 4096 }), inHere("far:cloud", { elsewhere: true })];
all.at("openrouter").models = Array.from({ length: 320 }, (_, i) => atRouter(`maker-${i % 20}/model-${i}`, i % 9 ? {} : { tools: false }));
all.at("openrouter").left = leftAtRouter(10, 7.5);
all.at("huggingface").models = [atPlatform("maker/face-one"), atPlatform("maker/face-two", { input: null })];
all.at("together").models = [atPlatform("maker/together-one")];
all.at("fireworks").models = [atPlatform("accounts/fireworks/models/glm-5")];
all.at("deepinfra").models = [atPlatform("maker/infra-one")];
all.at("own").models = [atOther("own-one"), atOther("own-two")];
for (const id of [...Object.keys(KEYS), "ollama-here", "own"]) all.at(id).says = () => ({ text: `Тук е ${id}.` });
const played = (id) => all.at(id === "other-1" ? "own" : id);
const quiet = () => [...Object.keys(KEYS), "ollama-here", "own"].filter((id) => all.at(id).times());
const forget = () => [...Object.keys(KEYS), "ollama-here", "own"].forEach((id) => (all.at(id).asked.length = 0));

await trial(async () => {
  const [data, folders, programs, stick] = ["данни", "Моите проекти", "програми", "флашка"].map((n) => join(place, n));
  for (const name of ["Проект 1", "Проект 2"]) {
    mkdirSync(join(folders, name), { recursive: true });
    writeFileSync(join(folders, name, "план.md"), "# План\n\n1. Купи семена\n");
  }
  mkdirSync(stick);
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "opencode.exe"));
  copyFileSync(join(built, "desk-opencode-play.exe"), join(programs, "desk-opencode-play.exe"));
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");

  let w;
  const start = async (of = data) => {
    w = await open(of, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, PROJECT_DESK_MODEL_PORTS: all.ports });
    await w.size(1500, 900);
  };
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const count = (selector) => w.js(`document.querySelectorAll(${q(selector)}).length`);
  const mark = (selector, name) => w.js(`document.querySelector(${q(selector)})?.getAttribute(${q(name)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  /** How often he has pressed since this was 0. */
  let presses = 0;
  const press = async (selector) => {
    await w.until(`(b=>b&&!b.disabled)(document.querySelector(${q(selector)}))`).catch(async (e) => {
      await w.picture("where-it-stopped").catch(() => {});
      throw e;
    });
    presses++;
    await w.click(selector);
  };
  const fill = async (selector, value) => {
    await press(selector);
    await w.js(`document.querySelector(${q(selector)}).select()`);
    if (value) await w.type(value);
    else await w.key("Delete", "Delete", 46);
  };
  const is = (id, state) => w.until(`document.querySelector(${q(at(id))})?.dataset.state===${q(state)}`);
  const why = async (id) => {
    await appears(at(id, "[data-what=problem]"));
    return mark(at(id, "[data-what=problem]"), "data-why");
  };
  const overview = async () => {
    await press("#tab-overview");
    await appears("section.overview");
  };
  const toPage = async () => {
    await overview();
    await w.page("#models");
    await appears(`${PAGE} .rest`);
    await w.until(`!document.querySelector('${PAGE} [aria-busy=true]')`);
  };
  const toProject = (n) => press(`[data-tab="${n}"] .name`);
  const another = async (n) => {
    await toProject(n);
    await press("[data-new=opencode]");
    await appears(CHOICE);
  };
  const front = () => w.js(`Number(document.querySelector(".sessions-row [role=tab][aria-selected=true]")?.closest("[data-session]")?.dataset.session)`);
  const choose = async (id, name) => {
    if (await has(`${CHOICE} [data-field=find]`)) await fill(`${CHOICE} [data-field=find]`, name);
    const row = `${CHOICE} [data-group="${id}"] [data-model="${name}"]`;
    await appears(row);
    await press(row);
    await w.until(`(c=>c?.place===${q(id)}&&c.chosen===${q(name)})(document.querySelector("[data-what=chosen]")?.dataset)`);
  };
  const ready = () => w.until(`document.querySelector(".panel")?.dataset.ready==="true"`);
  const reads = (part) => w.until(`document.querySelector(".panel .list")?.innerText.includes(${q(part)})`);
  const say = async (said) => {
    await press(".panel .write textarea");
    await w.type(said);
    await w.key("Enter", "Enter", 13);
  };
  /** A message, and who was asked for its answer: each place, with which key and which model. */
  const answered = async (said) => {
    forget();
    await say(said);
    await reads(`Получих: „${said}“`);
    await ready();
    const asked = quiet().flatMap((id) => all.at(id).asked.filter((one) => one.kind === "talk").map((one) => `${id} ${one.key} ${one.model}`));
    return [...new Set(asked)];
  };
  const close = async () => {
    w.cross();
    await sleep(700);
    if (await has("[data-do=close-all]").catch(() => false)) void w.click("[data-do=close-all]").catch(() => {});
    await w.gone();
  };
  const fits = async (name) => check(`${name}: nothing goes past the edge`, await w.js("document.documentElement.scrollWidth<=innerWidth"));

  console.log("Before he opens the page");
  await start();
  await sleep(3000);
  check("the program has asked no place", quiet(), []);
  await toPage();
  check("with the page open only Ollama on this computer is asked", quiet(), ["ollama-here"]);
  check("the platforms that can be connected", (await w.js(`[...document.querySelectorAll("[data-adds]")].map(b=>b.dataset.adds)`)).sort(), ["deepinfra", "fireworks", "huggingface", "openrouter", "other", "together"]);
  const can = (of) => w.js(`Object.fromEntries([...document.querySelectorAll(${q(`${of} [data-model]`)})].map(e=>[e.dataset.model,e.dataset.can]))`);
  const here = await can(at("ollama-here"));
  check("of the models here: which one works, and why another does not", [here["qwen3.5:8b"], here["unsaid:4b"], here["words:7b"], here["short:3b"], "far:cloud" in here], ["yes", "length-unknown", "no-tools", "length-set-short", false]);
  await w.picture("01-nothing");
  await w.picture("01-nothing-dark", true);

  console.log("A key that is not good");
  forget();
  await fill(at("ollama-cloud", "[data-field=key]"), KEYS.openrouter);
  await press(at("ollama-cloud", "[data-do=connect]"));
  check("the key of another platform is known by its beginning, and nobody is asked", [await why("ollama-cloud"), quiet()], ["keyOfAnother", []]);
  await fill(at("ollama-cloud", "[data-field=key]"), "example-wrong-key");
  await press(at("ollama-cloud", "[data-do=connect]"));
  await w.until(`document.querySelector(${q(at("ollama-cloud", "[data-what=problem]"))})?.dataset.why==="wrongKey"`);
  check("one that Ollama does not know connects nothing", await mark(at("ollama-cloud"), "data-state"), "refused");
  await w.picture("02-wrong-key");
  const secrets = () => w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-secrets|list").then(a=>a.secrets.map(s=>s.name))`);
  check("and is not in „Тайни“", await secrets(), []);

  console.log("Each place: a pasted key, and the first answer");
  const ways = {};
  for (const id of [...Object.keys(KEYS), "other-1", "ollama-here"]) {
    await toPage();
    forget();
    presses = 2; // „Общ преглед“ and „Други модели“
    if (KEYS[id]) {
      if (id !== "ollama-cloud") await press(`[data-adds="${id}"]`);
      check(`${id}: to whom the text goes stands there before the key`, !!(await words(at(id, "[data-what=to-whom]"))));
      await fill(at(id, "[data-field=key]"), KEYS[id]);
      await press(at(id, "[data-do=connect]"));
    } else if (id === "other-1") {
      await press("[data-adds=other]");
      const address = `http://127.0.0.1:${all.at("own").port}/v1`;
      await fill(at("other", "[data-field=name]"), "Моя");
      await fill(at("other", "[data-field=address]"), address);
      await fill(at("other", "[data-field=key]"), "example-key-for-nobody");
      await press(at("other", "[data-do=connect]"));
      check("a key for an address on this computer goes nowhere", [await why("other"), quiet()], ["noKeyHere", []]);
      await w.picture("03-own");
      await fill(at("other", "[data-field=key]"), "");
      await press(at("other", "[data-do=connect]"));
    }
    await is(id, "connected");
    await w.picture(`04-${id}`);
    check(`${id}: nobody else was asked`, quiet().filter((one) => one !== (id === "other-1" ? "own" : id)), []);
    await another(1);
    await choose(id, MODEL[id]);
    await w.picture(`05-${id}`);
    check(`${id}: from what it is paid is said the same in the field below`, (await words("[data-what=credit]"))?.startsWith(PAID[id] ?? "Плаща се от сметката ти в "), true);
    if (id === "openrouter" || id === "ollama-cloud") check(`${id}: and that the rest stands in „Други модели“`, (await words("[data-what=credit]")).includes("пише в „Други модели“"));
    await press(START);
    await ready();
    ways[id] = { presses, session: await front() };
    check(`${id}: the answer comes from there, with its own key and the model that he chose`, await answered(`първо ${id}`), [`${played(id).name} ${KEYS[id] ? "right" : "none"} ${MODEL[id]}`]);
    console.log(`     ${presses} presses before the first message, those into a field with them`);
    await press("article [data-do=end]");
    await press(".panel [data-do=end-yes]");
    await w.until(`(b=>b&&!b.disabled)(document.querySelector(${q(START)}))`);
  }
  check("no key came to a place that is not its own", all.strays(), []);
  check("each key is in „Тайни“ under the name of its platform", (await secrets()).sort(), ["DeepInfra", "Fireworks AI", "Hugging Face", "Ollama", "OpenRouter", "Together AI"]);

  console.log("What is left, and what each costs");
  await toPage();
  check("what is left stands on the card of Ollama and of OpenRouter", [await count(at("ollama-cloud", "[data-what=left]")), await count(at("openrouter", "[data-what=left]"))].map((n) => n > 0), [true, true]);
  check("the two ends of the key of OpenRouter are nowhere on the page", await w.js(`document.body.innerText.includes(${q(LABEL)})`), false);
  const times = all.at("ollama-cloud").times("left");
  for (let i = 0; i < 4; i++) {
    await press(at("ollama-cloud", "[data-do=refresh]"));
    await w.until(`document.querySelector(${q(at("ollama-cloud"))}).getAttribute("aria-busy")==="false"`);
  }
  check("„Обнови“ four times asks for the balance at most once more", all.at("ollama-cloud").times("left") - times <= 1);
  await press(at("openrouter", "[data-do=models]"));
  check("all 320 models of OpenRouter are in its list", await count(at("openrouter", "[data-model]")), 320);
  await fill(at("openrouter", "[data-field=find]"), "model-31");
  await w.until(`document.querySelectorAll(${q(at("openrouter", "[data-model]"))}).length===11`);
  await w.picture("06-openrouter-list");
  await press(at("huggingface", "[data-do=models]"));
  check("a price that is not said is not known, and not 0", await mark(at("huggingface", `[data-model="maker/face-two"]`), "data-price"), "unknown");

  console.log("A model by its name, and one that cannot work");
  await another(1);
  await w.until(`document.querySelector("[data-what=chosen]")`);
  check("the one that was used last stands chosen", await mark("[data-what=chosen]", "data-place"), "ollama-here");
  await fill(`${CHOICE} [data-field=find]`, "made-up-words");
  const mute = `${CHOICE} [data-model="made-up-words"]`;
  await appears(mute);
  check("without tools it is there, and cannot be chosen", [await mark(mute, "data-can"), await mark(mute, "aria-disabled")], ["no-tools", "true"]);
  await w.click(mute);
  await sleep(500);
  check("a press on it changes nothing", await mark("[data-what=chosen]", "data-chosen"), MODEL["ollama-here"]);
  await fill(`${CHOICE} [data-field=find]`, "not-in-the-list:9b");
  await press(`${CHOICE} [data-do=use-name][data-place=ollama-cloud]`);
  await w.until(`document.querySelector("[data-what=chosen]")?.dataset.chosen==="not-in-the-list:9b"`);
  await press(START);
  await ready();
  check("a name that he types is asked for as it stands", await answered("по име"), ["ollama-cloud right not-in-the-list:9b"]);

  console.log("Every project has it at once");
  await another(2);
  await choose("ollama-cloud", "glm-5.3-flash");
  await press(START);
  await ready();
  const inSecond = await front();
  check("one that was there before the key, with no tick", await answered("във втория"), ["ollama-cloud right glm-5.3-flash"]);

  console.log("A project that comes after the key, from a file of another computer");
  await close();
  const [second, there] = [join(place, "данни на другия"), join(place, "Другият компютър")];
  mkdirSync(join(there, "Проект 3"), { recursive: true });
  writeFileSync(join(there, "Проект 3", "план.md"), "# План\n\n1. Купи саксии\n");
  prepare(second, there, programs);
  await start(second);
  await toPage();
  await fill(at("ollama-cloud", "[data-field=key]"), KEYS["ollama-cloud"]);
  await press(at("ollama-cloud", "[data-do=connect]"));
  await is("ollama-cloud", "connected");
  await overview();
  await another(1);
  await choose("ollama-cloud", MODEL["ollama-cloud"]);
  await press(START);
  await ready();
  check("there a session works", await answered("на другия компютър"), [`ollama-cloud right ${MODEL["ollama-cloud"]}`]);
  await press("article [data-do=end]");
  await press(".panel [data-do=end-yes]");
  const step = (name) => w.until(`document.querySelector("dialog")?.dataset.step===${q(name)}`);
  const act = (what) => press(`dialog [data-do=${q(what)}]`);
  const answer = (path, of = data) => writeFileSync(join(of, "dialogs.txt"), `${path}\n`);
  await overview();
  await w.ofProject(1, "save");
  await step("choose");
  answer(stick, second);
  await act("act");
  await step("done");
  await act("close");
  await goes("dialog");
  const [file] = readdirSync(stick);
  const inside = readFileSync(join(stick, file));
  check("no key goes with it", Object.values(KEYS).filter((key) => inside.includes(key)), []);
  await close();
  await start();
  await overview();
  await press("#bring");
  await step("file");
  answer(join(stick, file));
  await act("check");
  await step("checked");
  await act("bring");
  const third = join(folders, "Проект 3");
  mkdirSync(third);
  answer(third);
  await act("folder");
  await step("choices");
  await w.picture("07-from-a-file");
  await act("take");
  await step("done");
  await act("open");
  await goes("dialog,[data-folded]");
  await appears(".sessions-row [data-session]");
  await press(".sessions-row [data-session] [role=tab]");
  await appears(CHOICE);
  forget();
  check("the session in it does not start before he has chosen", await w.js(`(b=>!b||b.disabled)(document.querySelector(${q(START)}))`));
  check("and its account and model are not taken by the name alone", await has("[data-what=chosen]"), false);
  await w.picture("08-session-of-a-file");
  await press("[data-new=opencode]");
  await appears(CHOICE);
  await choose("ollama-cloud", "glm-5.3-flash");
  await press(START);
  await ready();
  check("a new session in it works, with no tick", await answered("в третия"), ["ollama-cloud right glm-5.3-flash"]);

  console.log("After the next start");
  await close();
  forget();
  await start();
  await sleep(3000);
  check("nobody is asked by the start alone", quiet(), []);
  await another(2);
  await choose("deepinfra", MODEL.deepinfra);
  await press(START);
  await ready();
  check("what was connected is connected", await answered("след пускане"), [`deepinfra right ${MODEL.deepinfra}`]);

  console.log("Taken away in one project");
  const tick = async (n) => {
    await overview();
    await press(`[data-project="${n}"] [data-do=change]`);
    await press(`[data-project="${n}"] input[name=place][value=ollama-cloud]`);
    await press(`[data-project="${n}"] form button[type=submit]`);
    await goes(`[data-project="${n}"] form`);
  };
  await tick(1);
  await another(1);
  await w.until(`document.querySelector('${CHOICE} [data-group]')`);
  check("its models are not offered there", await has(`${CHOICE} [data-group="ollama-cloud"]`), false);
  await toProject(1);
  await w.choose(ways["ollama-cloud"].session);
  await appears("[data-what=other-model-held]");
  check("its old conversation there is held", await mark("[data-what=other-model-held]", "data-why"), "not-allowed-here");
  await w.picture("09-not-here");
  await toProject(2);
  await w.choose(inSecond);
  await press(".panel [data-do=go-on]");
  await ready();
  check("in the other project it works as before", await answered("още работи"), ["ollama-cloud right glm-5.3-flash"]);
  await tick(1);

  console.log("Taken away from all");
  await toPage();
  await press(at("ollama-cloud", "[data-do=remove]"));
  await press(at("ollama-cloud", "[data-do=remove-yes]"));
  await appears(at("ollama-cloud", "[data-what=not-removed]"));
  check("not while a session works with it, and he reads which", (await words(at("ollama-cloud", "[data-what=not-removed]"))).includes("Проект 2"));
  await w.picture("10-still-works");
  await toProject(2);
  await w.choose(inSecond);
  await press("article [data-do=end]");
  await press(".panel [data-do=end-yes]");
  await toPage();
  await press(at("ollama-cloud", "[data-do=remove]"));
  await press(at("ollama-cloud", "[data-do=remove-yes]"));
  await is("ollama-cloud", "none");
  forget();
  for (const n of [1, 2]) {
    await another(n);
    await w.until(`document.querySelector('${CHOICE} [data-group]')`);
    check(`project ${n} has it no more`, await has(`${CHOICE} [data-group="ollama-cloud"]`), false);
  }
  check("and it is asked nothing", all.at("ollama-cloud").times(), 0);
  check("its key stays in „Тайни“", (await secrets()).includes("Ollama"));
  await toPage();
  await press(at("ollama-cloud", "[data-do=take-key]"));
  await is("ollama-cloud", "connected");
  check("and with one press it is connected again, without a second key", (await secrets()).filter((name) => name.startsWith("Ollama")), ["Ollama"]);

  console.log("Another key, and what does not answer");
  all.at("deepinfra").does = "silent";
  await press(at("deepinfra", "[data-do=refresh]"));
  await sleep(500);
  check("while one is waited for, the page can be used", await w.js(`document.querySelector(${q(at("openrouter", "[data-do=refresh]"))}).disabled`), false);
  all.at("fireworks").does = "breaks";
  await press(at("fireworks", "[data-do=refresh]"));
  check("a fault of the service is said, and its list of before stays", [await why("fireworks"), await has(at("fireworks", "[data-do=models]"))], ["serviceDown", true]);
  all.at("together").does = "refuses";
  await press(at("together", "[data-do=refresh]"));
  await is("together", "refused");
  await w.picture("11-troubles");
  for (const id of ["deepinfra", "fireworks", "together"]) all.at(id).does = "answers";

  console.log("The looks, a low window and English");
  const look = async (input) => {
    const [, name, value] = /\[name=(\w+)\]\[value="?([^"\]]+)"?\]/.exec(input);
    await w.wear({ [name]: value });
  };
  const inBothViews = async (name) => {
    await toPage();
    await fits(`${name}, the page`);
    await w.picture(`${name}-page`);
    await w.picture(`${name}-page-dark`, true);
    await another(1);
    await w.until(`document.querySelector('${CHOICE} [data-group]')`);
    await appears(START);
    await fits(`${name}, a new session`);
    if (!name.startsWith("14")) check(`${name}: the button that starts is in sight, by how many pixels not`, await w.js(`Math.max(0,Math.ceil(document.querySelector(${q(START)}).getBoundingClientRect().bottom-document.querySelector("article").getBoundingClientRect().bottom))`), 0);
    await w.picture(`${name}-session`);
    await w.picture(`${name}-session-dark`, true);
  };
  for (const name of ["modern", "2026", ...SEVEN]) {
    await look(`[name=colours][value="${name}"]`);
    await w.until(`document.querySelector("style[data-colours]").dataset.colours===${q(name)}`);
    await inBothViews(`12-${name}`);
  }
  await look("[name=language][value=en]");
  await w.until(`document.documentElement.lang==="en"`);
  await inBothViews("13-english");
  const cyrillic = `(document.querySelector(${q(CHOICE)}).innerText.match(/[А-Яа-я]{2,}/g)??[])`;
  check("no Bulgarian word in the choice, but for the name that he gave", await w.js(cyrillic), ["Моя"]);
  await w.size(720, 520);
  await inBothViews("14-low");
  await w.js(`document.querySelector(${q(START)}).scrollIntoView({block:"nearest"})`);
  check("also in a low window the button that starts can be reached", await w.js(`(r=>r.top>=0&&r.bottom<=innerHeight)(document.querySelector(${q(START)}).getBoundingClientRect())`));

  console.log("Where the keys are");
  await close();
  check("no key came to a place that is not its own", all.strays(), []);
  check("no program is left", family(w.pid).map((p) => p.name), []);
  const shapes = Object.values(KEYS).flatMap((key) => [Buffer.from(key), Buffer.from(key, "utf16le"), Buffer.from(Buffer.from(key).toString("base64").slice(0, -4))]);
  const files = (of) => readdirSync(of, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(join(of, e.name)) : [join(of, e.name)]));
  const unread = [];
  const holds = files(place).filter((one) => {
    try {
      const bytes = readFileSync(one);
      return shapes.some((shape) => bytes.includes(shape));
    } catch {
      unread.push(one);
      return false;
    }
  });
  check("no key is in a file, in three forms of writing", holds, []);
  check("and every file could be read", unread, []);
});
await all.close();
