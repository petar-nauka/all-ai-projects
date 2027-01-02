// The question whether to look for a newer version, its notice and its place in „Диагностика“:
// `npm run trial:newer`. GitHub is a server of this script on 127.0.0.1, which writes down each
// request. On data of its own the program asks nobody else, and nobody at all without that server.
//   node scripts/trial-newer.mjs [folder for pictures]
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { check, family, left, open, place, prepare, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const ASK = "[data-what=newer-ask]";
const NOTICE = "[data-what=newer]";
const LAST = "[data-what=newer-last]";
const NEWS = `По-бързо отваряне. <b>Не е удебелено</b> и [не е връзка](https://b.example).\nВтори ред.`;
const release = (tag, news = NEWS) => q({ tag_name: tag, draft: false, prerelease: false, html_url: "https://b.example/", body: `# Нова\n<!-- program:bg -->${news}<!-- /program:bg -->\n<!-- program:en -->Faster.<!-- /program:en -->` });

await trial(async () => {
  const [asked, npm] = [[], []];
  let answer = (res) => res.end(release("v99.0.1"));
  const server = createServer((req, res) => {
    const lines = Array.from({ length: req.rawHeaders.length / 2 }, (_, i) => `${req.rawHeaders[2 * i]}: ${req.rawHeaders[2 * i + 1]}`);
    if (req.url.startsWith("/-/package/")) {
      npm.push([`${req.method} ${req.url}`, ...lines.sort()]);
      return void res.end(q({ latest: "99.1.0" }));
    }
    asked.push([`${req.method} ${req.url}`, ...lines.sort()]);
    answer(res);
  });
  await new Promise((r) => server.listen(0, "127.0.0.1", r));
  const { port } = server.address();

  const [data, folders] = ["данни", "Моите проекти"].map((n) => join(place, n));
  for (const n of ["Магазин", "Блог"]) mkdirSync(join(folders, n), { recursive: true });
  prepare(data, folders);
  const file = join(data, "newer-version.json");
  const kept = () => JSON.parse(readFileSync(file, "utf8"));
  const links = () => (existsSync(join(data, "links.txt")) ? readFileSync(join(data, "links.txt"), "utf8").trim().split("\n") : []);

  let w;
  const start = async (more = { PROJECT_DESK_NEWER_PORT: `${port}` }) => {
    w = await open(data, more);
    await w.until(`document.querySelector("li[data-project]")`);
  };
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const says = (what) => w.until(`${text(LAST)}?.includes(${q(what)})`);
  /** Many looks at the clock: in a trial the program takes one each 300 ms. */
  const aWhile = () => sleep(1500);
  const diagnostics = async () => {
    await w.page("#diagnostics");
    await appears("[data-what=heard]");
  };
  const overview = async () => {
    await w.click("#tab-overview");
    await appears("li[data-project]");
  };
  /** With Tab alone, as without a mouse. */
  const tabTo = async (what) => {
    for (let i = 0; i < 80; i++) {
      if (await w.js(`document.activeElement?.dataset.do===${q(what)}`)) return true;
      await w.key("Tab", "Tab", 9);
    }
    return false;
  };

  console.log("Nobody to ask");
  await start({});
  await aWhile();
  check("Общ преглед has neither a question nor a notice", [await has(ASK), await has(NOTICE)], [false, false]);
  await diagnostics();
  check("Диагностика has only the number of the program", [await has("[data-what=version]"), await has("[data-what=newer-field]")], [true, false]);
  await w.close();
  check("nobody was asked and no file was made", [asked.length, existsSync(file)], [0, false]);

  console.log("The question");
  await start();
  await appears(ASK);
  check("it stands in the part below what waits, before the projects", await w.js(`(e=>[!!e.closest("[data-part=projects]"),!!(e.compareDocumentPosition(document.querySelector("li[data-project]"))&4)])(document.querySelector(${q(ASK)}))`), [true, true]);
  check("it says what GitHub sees", (await words(ASK)).includes("GitHub и npm виждат интернет адреса ти, GitHub и че питаш за тази програма, а npm, че питаш за OpenCode."));
  await aWhile();
  check("before the answer nobody is asked", [asked.length, npm.length], [0, 0]);
  await w.picture("1-question");
  await w.picture("1-question-dark", true);
  await w.size(720, 520);
  check("in the smallest window nothing is cut off at the side", await w.js("document.documentElement.scrollWidth<=720"));
  await w.js(`document.querySelector(${q(ASK)}).scrollIntoView(),0`);
  await w.picture("2-question-narrow");
  await w.size();

  console.log("Да");
  check("the button is reached with the keyboard", await tabTo("newer-yes"));
  await w.key("Enter", "Enter", 13);
  await appears(NOTICE);
  check("one request, with these lines and no other", asked, [[
    "GET /repos/trial/some-program/releases/latest",
    "Accept: application/vnd.github+json", "Connection: Close", `Host: 127.0.0.1:${port}`, "User-Agent: some-program", "X-GitHub-Api-Version: 2026-03-10",
  ]]);
  for (let i = 0; i < 100 && !npm.length; i++) await sleep(50);
  check("and one to npm, for the names of the versions alone", npm, [["GET /-/package/@opencode%2fcli-windows-x64/dist-tags", "Accept: application/json", "Connection: Close", `Host: 127.0.0.1:${port}`, "User-Agent: desktop-client"]]);
  check("the question is gone and the number is there", [await has(ASK), (await words(`${NOTICE} h3`)).startsWith("Има нова версия: 99.0.1. Сега ползваш ")], [false, true]);
  check("what is new is a text: no sign of it is a page", [await w.js(text("[data-what=newer-news]")), await w.js(`document.querySelector("[data-what=newer-news]").children.length`)], [NEWS, 0]);
  await w.picture("3-notice");
  await w.picture("3-notice-dark", true);
  await w.click("[data-do=newer-open]");
  for (let i = 0; i < 100 && !links().length; i++) await sleep(50);
  check("the button opens our own address, not that of the answer", links(), ["https://github.com/trial/some-program/releases/latest"]);
  await aWhile();
  check("nobody is asked again", asked.length, 1);

  console.log("Hidden, and after a new start");
  await w.click("[data-do=newer-hide]");
  await goes(NOTICE);
  await w.close();
  await start();
  await aWhile();
  check("it stays hidden, and a new start asks nobody", [await has(NOTICE), await has(ASK), asked.length], [false, false, 1]);
  await diagnostics();
  check("Диагностика still says it", (await words("[data-what=newer-number]")).startsWith("Има нова версия: 99.0.1."));
  check("and the newer OpenCode", await words("[data-what=newer-opencode]"), "OpenCode: има 99.1.0, още не е изпитана тук.");
  check("and when it was checked", (await words(LAST)).startsWith("Последна проверка: "));
  await w.js(`document.querySelector("[data-what=newer-field]").scrollIntoView(),0`);
  await w.picture("4-diagnostics");
  await w.picture("4-diagnostics-dark", true);

  console.log("Провери сега");
  answer = (res) => res.end(release("v99.0.2"));
  await w.click("[data-do=newer-check]");
  await w.until(`${text("[data-what=newer-number]")}?.includes("99.0.2")`);
  check("one press is one request", asked.length, 2);
  await overview();
  await appears(NOTICE);
  check("a newer one than the hidden is told", (await words(`${NOTICE} h3`)).includes("99.0.2"));
  await diagnostics();
  answer = (res) => res.end("<html>");
  await w.click("[data-do=newer-check]");
  await says("GitHub не отговори както се очаква.");
  answer = (res) => res.writeHead(403).end();
  await w.click("[data-do=newer-check]");
  await w.until(`!document.querySelector("[data-do=newer-check]").disabled`);
  check("a refusal is told in the same words", (await words(LAST)).startsWith("GitHub не отговори както се очаква."));
  await w.picture("5-strange");

  console.log("What GitHub has is older, or is this one");
  const ours = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8")).version;
  for (const tag of ["v0.6.1", `v${ours}`]) {
    const before = asked.length;
    answer = (res) => res.end(release(tag));
    await w.click("[data-do=newer-check]");
    await w.until(`!document.querySelector("[data-do=newer-check]").disabled`);
    const said = await words("[data-what=newer-field]");
    await overview();
    check(`${tag} is not offered to ${ours}`, [asked.length - before, await has(NOTICE), said.includes("Има нова версия"), said.includes("99.0.2")], [1, false, false, false]);
    await diagnostics();
  }
  await w.picture("6-nothing-newer");

  console.log("Не after Да");
  answer = (res) => res.end(release("v99.0.3"));
  const before = asked.length;
  await w.click("[data-do=newer-lets]");
  await says("Още не е проверявано.");
  check("nothing is left of it but the Не", kept(), { lets: false, npm: null, opencode: null, asked: null, end: null, told: null, found: null, hidden: null });
  await aWhile();
  await overview();
  check("no question, no notice, no request", [await has(ASK), await has(NOTICE), asked.length - before], [false, false, 0]);
  await w.close();
  await start();
  await aWhile();
  check("the same after a new start", [await has(ASK), await has(NOTICE), asked.length - before], [false, false, 0]);

  console.log("The server is silent");
  await diagnostics();
  answer = () => {};
  await w.click("[data-do=newer-check]");
  await says("Проверява се…");
  for (let i = 0; i < 100 && asked.length === before; i++) await sleep(50);
  check("the request is on its way, and the button waits", [asked.length - before, await w.js(`document.querySelector("[data-do=newer-check]").disabled`)], [1, true]);
  const own = family(w.pid);
  const at = Date.now();
  w.cross();
  await w.gone();
  check("the window does not wait for it when it closes", Date.now() - at < 8000);
  check("nothing of it is left", await left(own), []);

  console.log("Nobody answers");
  server.closeAllConnections();
  await new Promise((r) => server.close(r));
  await start();
  await diagnostics();
  await w.click("[data-do=newer-check]");
  await says("Не успях да се свържа с GitHub.");
  await w.picture("6-no-network");
  await w.close();
  writeFileSync(file, q({ lets: true }));
  await start();
  for (let i = 0; i < 400 && kept().end !== "noNetwork"; i++) await sleep(50);
  check("with Да it was asked by itself, and nobody answered", kept().end, "noNetwork");
  check("with Да and no network the program says nothing", [await has(ASK), await has(NOTICE), await has("[data-part=projects] [role=alert]")], [false, false, false]);
  check("the browser was opened once in all", links().length, 1);
  await w.close();
});
