// A key that ends in a new line, as one gets it by copying: `npm run trial:key-line`. It is put in
// „Тайни“ through the page, a session asks a helper with it, and the made-up service on this computer
// answers. Up to 0.5.0 nothing went out, and the session read that the key cannot be used. The key is
// made up and nothing is sent to Ollama, see trial-helpers.mjs. The window is on a desktop that nobody sees.
//   node scripts/trial-key-line.mjs [folder for pictures]
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { began, built, check, family, left, open, place, prepare, screen, sleep, standing, trial } from "./window.mjs";

const q = JSON.stringify;
const KEY = "example-helper-key-not-real";
const FLASH = "mimo-v2.6-flash";
const START = "article [data-do=start]";
const QUESTION = "[data-question]";
const REFUSED = 125;
const ANSWER = "Готово: добави(a, b) връща сбора.";

await trial(async () => {
  // ---------------------------------------------------------------- the made-up service
  const heard = [];
  const service = createServer((asked, answer) => {
    let body = "";
    asked.setEncoding("utf8").on("data", (some) => (body += some));
    asked.on("end", () => {
      heard.push({ path: asked.url, key: asked.headers.authorization, ...(body ? JSON.parse(body) : {}) });
      answer.writeHead(200, { "content-type": "application/x-ndjson" });
      const line = (what) => answer.write(`${JSON.stringify(what)}\n`);
      line({ message: { content: ANSWER }, done: false });
      line({ message: { content: "" }, done: true, done_reason: "stop", prompt_eval_count: 40, eval_count: 20 });
      answer.end();
    });
  });
  await new Promise((ready) => service.listen(0, "127.0.0.1", ready));

  // ---------------------------------------------------------------- the data and the programs
  const [data, folders, programs, tasks] = ["данни", "Моите проекти", "програми", "задачи"].map((n) => join(place, n));
  for (const name of ["Магазин", "Списание"]) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  const real = join(programs, "real");
  for (const folder of [real, tasks, join(data, "tools")]) mkdirSync(folder);
  for (const name of ["claude.exe", "codex.exe", "desk-codex-stand-in.exe"]) renameSync(join(programs, name), join(real, name));
  copyFileSync(join(built, "desk-test-client.exe"), join(real, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(real, "desk-claude-plays.exe"));
  for (const name of ["claude.exe", "codex.exe", "desk-claude-stand-in.exe"]) copyFileSync(join(built, "desk-secret-stand-in.exe"), join(programs, name));
  for (const name of ["desk-secret.exe", "desk-helper.exe"]) copyFileSync(join(built, name), join(data, "tools", name));
  writeFileSync(join(data, "profiles/claude-work/stand-in.txt"), "started commands remembers");
  // With it the stand-in in a terminal says that it takes a paste: then it reads.
  writeFileSync(join(data, "profiles/claude-work/received.txt"), "");

  // ---------------------------------------------------------------- the session, from inside
  const asks = join(programs, "asks");
  const known = new Set();
  const comes = async () => {
    for (let i = 0; i < 400; i++) {
      const all = existsSync(asks) ? readdirSync(asks).filter((n) => /^\d+\.json$/.test(n) && !known.has(n)) : [];
      if (all.length) {
        await sleep(50);
        known.add(all[0]);
        return { pid: parseInt(all[0]), orders: 0 };
      }
      await sleep(50);
    }
    throw new Error("no session with a word came");
  };
  const order = (session, ...given) => {
    const name = join(asks, `${session.pid}-${++session.orders}`);
    writeFileSync(`${name}.new`, JSON.stringify({ program: "desk-helper", arguments: given }));
    renameSync(`${name}.new`, `${name}.order`);
    return `${name}.done`;
  };
  const done = async (file) => {
    for (let i = 0; i < 600; i++) {
      if (existsSync(file)) return JSON.parse(readFileSync(file, "utf8"));
      await sleep(50);
    }
    throw new Error(`no answer: ${file}`);
  };
  let written = 0;
  const wants = (session, task, ...more) => {
    const file = join(tasks, `${++written}.md`);
    writeFileSync(file, task);
    return order(session, "ask", "--model", FLASH, "--task", file, "--most", "1000", ...more);
  };

  // ---------------------------------------------------------------- the window, from outside
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const openIt = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, PROJECT_DESK_TRIAL_HELPER_PORT: String(service.address().port) });
  let w;
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const press = async (selector) => {
    await w.until(`(e=>e&&!e.disabled&&e.getAttribute("aria-disabled")!=="true")(document.querySelector(${q(selector)}))`);
    await w.click(selector);
  };
  /** Reads the task to the end of what is shown, as he must, and answers. */
  const say = async (what) => {
    await w.until(`document.querySelector("${QUESTION}")?.dataset.ready==="true"`);
    await w.js(`document.querySelector("${QUESTION} [data-end-of-command]").scrollIntoView({block:"nearest"})`);
    if (what !== "no") await w.until(`document.querySelector("${QUESTION}").dataset.read==="true"`);
    await press(`${QUESTION} [data-do=${what}]`);
    await goes(QUESTION);
  };
  const go = (n) => w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  const inTerminal = (id) => w.until(`${standing(id)}.startsWith("пусната") && ${began} && ${screen}.some(r=>r.includes("[takes a paste]"))`);
  const type = async (selector, value) => {
    await w.click(selector);
    await w.js(`document.querySelector(${q(selector)}).select()`);
    await w.type(value);
  };
  const HELPERS = 'li[data-project="1"] [data-do=helpers]';
  const toPage = async () => {
    await go();
    if (!(await has(".helpers"))) await press(HELPERS);
    await appears(".helpers [data-form=choice]");
  };
  const chats = () => heard.filter((one) => one.path === "/api/chat");

  console.log("A key with a new line after it");
  w = await openIt();
  await w.click("#secrets");
  await press(".secrets [data-do=add]");
  await w.click("dialog [data-field=name]");
  await w.type("Ключ за помощници");
  const VALUE = `document.querySelector("dialog [data-field=value]")`;
  await w.js(`(f=>{f.value=${q(`${KEY}\n`)};f.dispatchEvent(new Event("input",{bubbles:true}))})(${VALUE})`);
  check("the field holds the new line", await w.js(`${VALUE}.value===${q(`${KEY}\n`)}`));
  await appears("dialog [data-edges]");
  check("the page says that something stands around the key", await has("dialog [data-edges] [data-do=trim]"));
  await w.click('dialog [data-project="1"]');
  await w.click("dialog [data-do=act]");
  await goes("dialog");
  await w.click(".secrets [data-do=back]");
  await go(1);
  await w.make("claude-work", "terminal"); // session 1
  await press(START);
  await inTerminal(1);
  const first = await comes();
  await toPage();
  await w.click(`[data-model="${FLASH}"] input`);
  await w.js(`(s=>{s.selectedIndex=1;s.dispatchEvent(new Event("change",{bubbles:true}))})(document.querySelector("[name=key]"))`);
  await press("[data-do=keep]");
  await w.until(`document.querySelector("[data-said=choice]")?.innerText==="Запазено."`);
  await type("[name=day]", "0.05");
  await press("[data-do=keep-day]");
  await w.until(`document.querySelector("[data-said=day]")?.innerText==="Запазено."`);
  await w.click(".helpers [data-do=back]");
  await goes(".helpers");

  console.log("A session asks with it");
  await go(1);
  const TASK = "Напиши функция, която събира две числа.";
  const answer = wants(first, TASK);
  // A refusal comes at once and without a question.
  const refused = await Promise.race([appears(QUESTION).then(() => false, () => true), done(answer).then(() => true)]);
  check("he is asked whether it may go out", refused, false);
  if (!refused) await say("once");
  let got = await done(answer);
  check("the answer comes to the session", [got.code, got.output.trim()], [0, ANSWER]);
  if (got.code) console.log(`     the session reads: ${got.errors.trim()}`);
  check("the service got the key without what was around it, once", chats().map((one) => one.key), [`Bearer ${KEY}`]);
  got = await done(wants(first, `Провери този ключ: ${KEY}`));
  check("the key in a task is still found, and that task stays here", [got.code, got.errors.includes("from the secrets"), chats().length], [REFUSED, true, refused ? 0 : 1]);
  await w.picture("01-asked");

  const again = family(w.pid);
  w.cross();
  await sleep(500);
  if (await has("dialog").catch(() => false)) void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  check("nothing of that window is left", await left(again, 60_000), []);
  service.close();
});
