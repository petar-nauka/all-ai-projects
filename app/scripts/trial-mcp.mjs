// The MCP servers in the main window: `npm run trial:mcp`. The list, the key, `desk-mcp` and the window are the
// real ones. In place of Claude Code stands `desk-secret-stand-in`, as in trial-helpers.mjs, and it plays the
// server too. The server that is an address is made up and listens on this computer. No real program is started and
// nothing goes out. The window is on a desktop that nobody sees.
//   node scripts/trial-mcp.mjs [folder for pictures]
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { measureHere } from "./contrast.mjs";
import { began, built, check, family, left, open, place, prepare, screen, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const KEY = "example-stock-key-not-real";
const START = "article [data-do=start]";
const QUESTION = "[data-question]";
const shapes = [Buffer.from(KEY), Buffer.from(KEY, "utf16le"), Buffer.from(Buffer.from(KEY).toString("base64").slice(0, -4))];
const LOOK = "[data-open=look]";
const filesIn = (at) => readdirSync(at, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? filesIn(join(at, e.name)) : [join(at, e.name)]));

await trial(async () => {
  const [data, folders, programs, notes] = ["данни", "Моите проекти", "програми", "бележки"].map((n) => join(place, n));
  const shop = join(folders, "Магазин");
  for (const name of ["Магазин", "Списание"]) mkdirSync(join(folders, name), { recursive: true });
  // Before `prepare`, which confirms the account that it finds.
  const home = join(data, "profiles", "codex-work");
  mkdirSync(home, { recursive: true });
  writeFileSync(join(home, "account.json"), q({ account: { type: "chatgpt", email: "codex-work@example.com", planType: "plus", workspaceName: "Проба" }, requiresOpenaiAuth: true }));
  writeFileSync(join(home, "stand-in.txt"), "record");
  prepare(data, folders, programs);
  const real = join(programs, "real");
  for (const folder of [real, notes, join(data, "tools")]) mkdirSync(folder);
  for (const name of ["claude.exe", "codex.exe", "desk-codex-stand-in.exe"]) renameSync(join(programs, name), join(real, name));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(real, "desk-claude-stand-in.exe"));
  for (const name of ["claude.exe", "codex.exe", "desk-claude-stand-in.exe", "stock.exe"]) copyFileSync(join(built, "desk-secret-stand-in.exe"), join(programs, name));
  for (const name of ["desk-secret.exe", "desk-mcp.exe"]) copyFileSync(join(built, name), join(data, "tools", name));
  // npm is not on this PATH. What stands here is only looked for and never runs.
  writeFileSync(join(programs, "npx.cmd"), "@exit /b 1");
  const script = join(shop, "stock.mjs");
  writeFileSync(script, "one");
  const before = filesIn(shop);

  // ---------------------------------------------------------------- a server that is an address
  const heard = [];
  const service = createServer((asked, answer) => {
    let body = "";
    asked.setEncoding("utf8").on("data", (some) => (body += some));
    asked.on("end", () => {
      const it = body ? JSON.parse(body) : {};
      heard.push({ verb: asked.method, method: it.method, key: asked.headers.authorization });
      answer.writeHead(200, { "content-type": "application/json" });
      answer.end(JSON.stringify({ jsonrpc: "2.0", id: it.id, result: { key: asked.headers.authorization } }));
    });
  });
  await new Promise((ready) => service.listen(0, "127.0.0.1", ready));
  const ADDRESS = `http://127.0.0.1:${service.address().port}/mcp`;

  // ---------------------------------------------------------------- the session, from inside
  const asks = join(programs, "asks");
  const known = new Set();
  const comes = async () => {
    for (let i = 0; i < 400; i++) {
      const all = existsSync(asks) ? readdirSync(asks).filter((n) => /^\d+\.json$/.test(n) && !known.has(n)) : [];
      if (all.length) {
        await sleep(50);
        known.add(all[0]);
        return { pid: parseInt(all[0]), orders: 0, ...JSON.parse(readFileSync(join(asks, all[0]), "utf8")) };
      }
      await sleep(50);
    }
    throw new Error(`no session with a word came; the page says: ${await w.js(`document.querySelector("article")?.innerText`)} ${await w.js(screen).catch(() => "")}`);
  };
  /** What the start gave it: null without `--mcp-config`. */
  const givenTo = (session) => {
    const at = session.arguments.indexOf("--mcp-config");
    return at < 0 ? null : JSON.parse(session.arguments[at + 1]).mcpServers;
  };
  let written = 0;
  /** Starts the server as Claude Code would and says these lines to it. */
  const speaks = (session, server, ...lines) => {
    const input = join(notes, `${++written}.txt`);
    writeFileSync(input, lines.map((line) => `${line}\n`).join(""));
    return orders(session, server, { input });
  };
  /** One that runs until somebody ends it. */
  const stays = (session, server) => orders(session, server, { open: true });
  const orders = (session, { command, args }, more) => {
    const name = join(asks, `${session.pid}-${++session.orders}`);
    writeFileSync(`${name}.new`, q({ program: command, arguments: args, ...more }));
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

  // ---------------------------------------------------------------- the window, from outside
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const press = async (selector) => {
    await w.until(`(e=>e&&!e.disabled&&e.getAttribute("aria-disabled")!=="true")(document.querySelector(${q(selector)}))`);
    await w.click(selector);
  };
  const type = async (selector, value) => {
    await w.click(selector);
    await w.js(`document.querySelector(${q(selector)}).select()`);
    await w.type(value);
  };
  const pick = (selector, place) => w.js(`(s=>{s.selectedIndex=${place};s.dispatchEvent(new Event("change",{bubbles:true}))})(document.querySelector(${q(selector)}))`);
  const say = async (what) => {
    await w.until(`document.querySelector("${QUESTION}")?.dataset.ready==="true"`);
    await w.js(`document.querySelector("${QUESTION} [data-end-of-command]").scrollIntoView({block:"nearest"})`);
    if (what !== "no") await w.until(`document.querySelector("${QUESTION}").dataset.read==="true"`);
    await press(`${QUESTION} [data-do=${what}]`);
    await goes(QUESTION);
  };
  const both = async (name) => {
    await w.picture(name);
    await w.picture(`${name}-dark`, true);
  };
  const readable = async (name) => {
    const { window, panels } = await measureHere(w, name);
    check(`every text has a contrast of 4.5 or more: ${name}`, [...window, ...panels], []);
  };
  const out = () => w.js(`(()=>{const p=document.querySelector(".servers"),edge=p.getBoundingClientRect().right;return [...p.querySelectorAll("*")].filter(e=>e.checkVisibility()&&e.getBoundingClientRect().right>edge+1).map(e=>e.className||e.tagName)})()`);
  const wasStarted = () => existsSync(asks) && readdirSync(asks).length > 0;
  const go = (n) => w.click(n ? `[data-tab="${n}"] .name` : "#tab-overview");
  const inTerminal = (id) => w.until(`${standing(id)}.startsWith("пусната") && ${began} && ${screen}.length>0`);
  const states = () => w.js(`[...document.querySelectorAll("[data-server]")].map(e=>[e.querySelector("strong").innerText,e.querySelector("[data-state]").dataset.state])`);
  /** `files`: a key goes to what runs a file of a project, so „Да, може“ wants his tick first. */
  /** The list is read anew after each change of it. */
  const list = async (expected) => {
    for (let i = 0; i < 60 && q(await states()) !== q(expected); i++) await sleep(50);
    return states();
  };
  const yes = async (files = false) => {
    await appears(LOOK);
    check("a tick is asked for only where a file of a project gets a key", [await has(".servers [name=sure]"), await w.js(`document.querySelector(".servers [data-do=yes]").disabled`)], [files, files]);
    if (files) await w.click(".servers [name=sure]");
    await press(".servers [data-do=yes]");
    await goes(LOOK);
  };

  console.log("A key and a server");
  await w.click("#secrets");
  for (const [name, value, always, project] of [["Ключ за склада", KEY, false, 1], ["Пазен ключ", `${KEY}-2`, true, 1], ["Ключ за адреса", `${KEY}-3`, false, 2]]) {
    await press(".secrets [data-do=add]");
    await w.click("dialog [data-field=name]");
    await w.type(name);
    await w.click("dialog [data-field=value]");
    await w.type(value);
    await w.click(`dialog [data-project="${project}"]`);
    if (always) await w.click("dialog [data-field=ask]");
    await w.click("dialog [data-do=act]");
    await goes("dialog");
  }
  await press(".secrets [data-do=servers]");
  const write = async (name, line, project = 1, address = false) => {
    await press(".servers [data-do=add]");
    await type(".servers [name=name]", name);
    if (address) await w.click(".servers [value=address]");
    await type(".servers [name=line]", line);
    await w.click(`.servers [data-project="${project}"]`);
  };
  const add = async (name, line, key, files) => {
    await write(name, line);
    await pick(".servers [name=key]", key);
    await type(".servers [name=into]", "SHOP_KEY");
    await press(".servers [data-do=next]");
    await yes(files);
  };
  await both("00-empty");
  await write("Склад", "npx -y stock-server");
  await press(".servers [data-do=next]");
  await appears(".servers [data-problem]");
  check("what npx would fetch without an exact version is refused, and says why", [(await words(".servers [data-problem]")).includes("stock-server"), await has(LOOK)], [true, false]);
  await both("00-refused");
  await readable("a refused line");
  await type(".servers [name=line]", `"${process.env.SystemRoot}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe" -Command whoami`);
  await press(".servers [data-do=next]");
  await appears(LOOK);
  check("a line with a shell in it is told in red", await has(`${LOOK} [data-code]`));
  await both("00-shell");
  await readable("a line with a shell");
  await press(".servers [data-do=to-form]");
  await press(".servers [data-do=cancel]");
  await appears(".servers [data-empty]");
  check("without his „Да“ nothing is kept, and nothing was started", [await states(), wasStarted()], [[], false]);
  await add("Склад", "stock serves stock.mjs", 1, true);
  await add("Пазен", "stock serves --safe", 2);
  const BOTH = [["Склад", "good"], ["Пазен", "good"]];
  check("both stand in the list, seen", await list(BOTH), BOTH);
  await both("01-list");

  console.log("A session in a terminal");
  await go(1);
  await w.make("claude-work", "terminal"); // session 1
  await appears("[data-what=servers]");
  check("before the start it says which go with it", await words("[data-what=servers]"), "С нея тръгват MCP сървърите „Склад“ и „Пазен“.");
  check("and nothing stays behind", await has("[data-what=servers-stay]"), false);
  await both("02-before-start");
  await readable("before the start");
  check("before the press no server runs and no key is asked for", [wasStarted(), await has(QUESTION)], [false, false]);
  await press(START);
  await appears(QUESTION);
  const its = await words('[data-session="1"] .name');
  check("the key that is asked for each time is asked for before the start", await words(`${QUESTION} [data-title]`), `Сесия „${its}“ пуска MCP сървъра „Пазен“ с „Пазен ключ“`);
  check("there is no „До края на сесията“", await has(`${QUESTION} [data-do=until-the-end]`), false);
  check("the session says that it waits, and has not started", [await has("[data-what=asks-key]"), wasStarted()], [true, false]);
  const free = (selector) => w.js(`(e=>{const r=e.getBoundingClientRect();return e.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2))})(document.querySelector(${q(selector)}))`);
  check("nothing covers „Не я пускай“", await free("[data-do=no-start]"));
  await both("03-question");
  // With letters and an Enter, as from a keyboard: none of them may be an answer.
  const EARLY = "article [data-what=early] textarea";
  for (const letter of "да\r") {
    const k = letter === "\r" ? { key: "Enter", code: "Enter", windowsVirtualKeyCode: 13 } : { key: letter, code: "KeyZ", windowsVirtualKeyCode: 90 };
    await w.send("Input.dispatchKeyEvent", { type: "keyDown", text: letter, ...k });
    await w.send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
  }
  const typed = () => w.js(`document.querySelector(${q(EARLY)})?.value`);
  check("what he types meanwhile is for the session, and answers nothing", [await typed(), await has(QUESTION), wasStarted()], ["да\n", true, false]);
  await appears("[data-what=early][data-seen=true]");
  check("nor does that text cover „Не я пускай“", await free("[data-do=no-start]"));
  await both("03-typed");
  await w.size(900, 560);
  // The question hangs over the right side, and a line begins on the left.
  const begins = await w.js(`(e=>{const r=e.getBoundingClientRect();return e===document.elementFromPoint(r.x+12,r.y+12)})(document.querySelector(${q(EARLY)}))`);
  check("nor in a low window, and the beginning of what he typed is seen", [await free("[data-do=no-start]"), begins], [true, true]);
  await w.picture("03-typed-low");
  await w.size();
  await press("[data-do=no-start]");
  await goes(QUESTION);
  check("„Не я пускай“ starts nothing and says nothing more", [wasStarted(), await has("[data-what=no-key]")], [false, false]);
  check("and what he typed stays", await typed(), "да\n");
  await press(START);
  await appears(QUESTION);
  await say("once");
  await inTerminal(1);
  // This stand-in never says that it understands a paste.
  check("after the start it still waits for the program", await typed(), "да\n");
  await press("[data-do=early-drop]");
  const first = await comes();
  const own = givenTo(first);
  check("it gets the two by their short names", Object.keys(own).sort(), ["desk-pazen", "desk-sklad"]);
  check("and only our program with a number", Object.values(own).map(({ command, args, ...rest }) => [command.endsWith("\\tools\\desk-mcp.exe"), args.length, /^\d+$/.test(args[0]), rest]), Array(2).fill([true, 1, true, { type: "stdio" }]));
  let got = await done(speaks(first, own["desk-sklad"], "hello", "key", "arguments"));
  const lines = got.output.trim().split(/\r?\n/);
  check("the server answers, with the name of the key in place of the key", [got.code, lines[0], JSON.parse(lines[1]).key, lines[2]], [0, "hello", "[Ключ за склада]", JSON.stringify([script])]);
  check("nobody was asked", await has(QUESTION), false);

  console.log("A key that is asked for each time");
  for (const time of ["it comes without a second question", "and again, when the server is started again"]) {
    got = await done(speaks(first, own["desk-pazen"], "key"));
    check(time, [got.output.includes("[Пазен ключ]"), await has(QUESTION)], [true, false]);
  }

  console.log("A file of the server is changed");
  writeFileSync(script, "two");
  got = await done(speaks(first, own["desk-sklad"], "hello"));
  check("it does not start", [got.code, got.output, got.errors.includes("changed since the user saw it")], [125, "", true]);
  await appears(".corner [data-note]");
  await both("04-changed");
  await press(".corner [data-note] [data-do=read]");
  await w.make("claude-work", "conversation"); // session 2
  await appears("[data-what=servers-stay]");
  check("a new session says that it stays behind", [await words("[data-what=servers]"), (await words("[data-what=servers-stay]")).startsWith("MCP сървърът „Склад“ няма да тръгне.")], ["С нея тръгва MCP сървърът „Пазен“.", true]);
  await both("05-stays");
  await press("[data-do=to-servers]");
  await appears(".servers [data-server]");
  await press('.servers [data-server]:nth-child(1) [data-do=look]');
  await yes(true);
  check("after his „Да“ it is good again", await list(BOTH), BOTH);

  console.log("A conversation, and another project");
  await go(1);
  await w.click('[data-session="2"] .name');
  await w.until(`document.querySelector("[data-what=servers]")?.innerText.includes("Склад")`);
  await press(START);
  await appears(QUESTION);
  await say("no");
  // Nobody was asked about this folder yet: a terminal shows the question of Claude Code itself.
  await press("[data-do=trust-yes]");
  const talk = await comes();
  check("what he said about the key holds over the question for the folder", await has(QUESTION), false);
  check("the conversation gets the two", Object.keys(givenTo(talk)).sort(), ["desk-pazen", "desk-sklad"]);
  got = await done(speaks(talk, givenTo(talk)["desk-sklad"], "hello"));
  check("and the server answers there", got.output.trim(), "hello");
  got = await done(speaks(talk, givenTo(talk)["desk-pazen"], "key"));
  check("„Без този сървър“ holds: it does not start and asks nothing", [got.code, got.errors.includes("said no"), await has(QUESTION)], [125, true, false]);
  await go(2);
  await w.make("claude-work", "terminal"); // session 3
  await appears(START);
  check("in another project nothing is said of them", [await has("[data-what=servers]"), await has("[data-what=servers-stay]")], [false, false]);
  await press(START);
  check("and nothing is given", givenTo(await comes()), null);

  console.log("Those that run now");
  const RUNS = ".servers [data-runs]";
  const toServers = async () => {
    await go();
    await w.click("#secrets");
    await press(".secrets [data-do=servers]");
    await appears(RUNS);
  };
  let runs = stays(first, own["desk-sklad"]);
  await toServers();
  check("the page names the server and its session", [(await words(RUNS)).includes("Склад"), (await words(RUNS)).includes(its)], [true, true]);
  await both("06-running");
  await press(`${RUNS} [data-do=stop]`);
  got = await done(runs);
  check("„Спри“ ends it", [got.code, got.errors.includes("stopped")], [125, true]);
  await goes(RUNS);
  runs = stays(first, own["desk-sklad"]);
  await appears(RUNS);
  await press(".servers [data-server]:nth-child(1) [data-do=remove]");
  check("before it goes from the list he reads that it will stop", (await words("[data-leaving]")).includes("ще спре веднага"));
  await press(".servers [data-do=remove-yes]");
  got = await done(runs);
  check("taken off the list it is ended at once, and the session is told why", [got.code, got.errors.includes("the user removed or changed this MCP server")], [125, true]);
  // Over the pages the corner has only questions. The word waits for him beside the sessions.
  await go(1);
  await appears(".corner [data-note]");
  check("beside the sessions he reads that it has stopped", (await words(".corner [data-note]")).includes("е махнат от списъка и спря"));
  await both("07-removed");
  await go();
  await w.click("#secrets");
  await press(".secrets [data-do=servers]");
  await appears(".servers [data-server]");

  console.log("An address with a key");
  await write("Адрес", ADDRESS, 2, true);
  await pick(".servers [name=key]", 1);
  await both("08-address");
  await press(".servers [data-do=next]");
  await appears(LOOK);
  check("he reads which program listens there", (await words(`${LOOK} [data-listens]`)).toLowerCase().includes("node.exe"));
  await both("09-address-look");
  await readable("an address");
  await yes();
  await go(2);
  await w.make("claude-work", "terminal"); // session 4
  await w.until(`document.querySelector("[data-what=servers]")?.innerText.includes("Адрес")`);
  await press(START);
  const far = await comes();
  const given = givenTo(far)["desk-adres"];
  check("the session gets our program and not the address or the key", [Object.keys(givenTo(far)), given.command.endsWith("\\tools\\desk-mcp.exe"), q(given).includes("127.0.0.1")], [["desk-adres"], true, false]);
  check("the address was asked nothing until now", heard, []);
  got = await done(speaks(far, given, '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}'));
  check("the address gets the key, once", heard.filter((one) => one.verb === "POST"), [{ verb: "POST", method: "initialize", key: `Bearer ${KEY}-3` }]);
  check("and the session its name in place of it", [JSON.parse(got.output.trim()).result, got.output.includes(KEY)], [{ key: "Bearer [Ключ за адреса]" }, false]);

  console.log("Codex");
  /** What the start gave to Codex, by the short name of the server. */
  const settingsOf = (session) => {
    const all = {};
    session.arguments.forEach((one, i, list) => {
      const [, name, what, how] = (one === "-c" && list[i + 1]?.match(/^mcp_servers\.([^.]+)\.([^=]+)=(.*)$/s)) || [];
      if (name) (all[name] ??= {})[what] = JSON.parse(how);
    });
    return all;
  };
  await go();
  await w.click("#secrets");
  await press(".secrets [data-do=servers]");
  await write("За Codex", "stock serves --codex");
  await w.click(".servers [name=claude]");
  await w.click(".servers [name=codex]");
  await pick(".servers [name=key]", 1);
  await type(".servers [name=into]", "SHOP_KEY");
  await both("14-codex-form");
  await press(".servers [data-do=next]");
  await yes();
  await go(1);
  const ONLY_IN_TALK = "[data-what=servers-only-in-talk]";
  const notHere = "MCP сървърът „За Codex“ не тръгва тук: Codex го получава само в „Разговор“.";
  await w.make("codex-work", "terminal");
  await appears(ONLY_IN_TALK);
  check("in a terminal Codex gets none, and one line says so", [await words(ONLY_IN_TALK), await has("[data-what=servers]"), await has("[data-what=servers-stay]")], [notHere, false, false]);
  await both("17-codex-in-terminal");
  await readable("Codex in a terminal, with a server that it does not get");
  await press(START);
  const inTerminalOfCodex = await comes();
  check("and its command line has none", settingsOf(inTerminalOfCodex), {});
  await w.make("codex-work", "conversation");
  await appears("[data-what=servers]");
  check("nothing of that stands at a conversation", await has(ONLY_IN_TALK), false);
  check("only the one that is ticked for Codex goes with it", await words("[data-what=servers]"), "С нея тръгва MCP сървърът „За Codex“.");
  await press(START);
  const codex = await comes();
  const settings = settingsOf(codex);
  const only = settings[Object.keys(settings)[0]];
  const { command, args: [number, mark, ...more], ...rest } = only;
  const nameOf = (all) => Object.keys(all)[0];
  check("Codex gets our program with a number, a word of this start and the name of a variable", [Object.keys(settings).length, command.endsWith("\\tools\\desk-mcp.exe"), /^\d+$/.test(number), /^[0-9a-f]{40}$/.test(mark), more, rest],
    [1, true, true, true, [], { env_vars: ["PROJECT_DESK_SESSION"], startup_timeout_sec: 630, default_tools_approval_mode: "prompt" }]);
  check("in its command line there is no key, no word and no command of the server", [KEY, "stock", "--codex"].filter((one) => q(codex.arguments).includes(one)), []);
  got = await done(speaks(codex, only, "hello", "key"));
  check("the server answers it, with the name of the key in place of the key", [got.code, got.output.includes("hello"), got.output.includes("[Ключ за склада]"), got.output.includes(KEY)], [0, true, true, false]);
  check("the name of the server ends with what nobody knew before", [nameOf(settings).startsWith("desk-"), nameOf(settings).endsWith(`-${mark.slice(0, 8)}`)], [true, true]);
  got = await done(speaks(codex, { command, args: [number] }, "key"));
  check("without the word of this start, as from a file of the project, it does not start", [got.code, got.output], [125, ""]);
  got = await done(speaks(codex, own["desk-pazen"], "key"));
  check("one that is ticked for Claude Code only does not start for it", [got.code, got.output], [125, ""]);
  got = await done(speaks(first, only, "key"));
  check("nor that of Codex for Claude Code", [got.code, got.output], [125, ""]);
  got = await done(speaks(inTerminalOfCodex, only, "key"));
  check("nor for Codex in a terminal, if it learns the line", [got.code, got.output], [125, ""]);

  const LINE = ".panel .write textarea";
  const CARD = "[data-request]";
  const tells = async (line) => {
    await w.until(`document.querySelector(".panel[data-ready=true]")`);
    await w.click(LINE);
    await w.type(line);
    await w.key("Enter", "Enter", 13);
    await appears(CARD);
  };
  const answers = () => readFileSync(join(home, "record.jsonl"), "utf8").split("\n").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7))).filter((m) => !m.method && m.result).map((m) => m.result);
  const talks = await w.make("codex-work", "conversation");
  await press(START);
  const other = await comes();
  const [theirs] = Object.values(settingsOf(other));
  check("the next conversation gets it too, before `app-server`", [theirs.args[0], other.arguments.at(-1)], [number, "app-server"]);
  check("under another name", nameOf(settingsOf(other)) === nameOf(settings), false);
  got = await done(speaks(other, theirs, "hello"));
  check("and the server answers there", got.output.trim(), "hello");
  got = await done(speaks(other, only, "hello"));
  check("the word of another session is not good there", [got.code, got.output], [125, ""]);
  await tells("ask-tool");
  const card = await words(CARD);
  check("before a tool he reads the server, the tool, its words and what it is given", ["склад", "order", "Поръчва стока от склада.", '"брой": 3'].filter((one) => !card.includes(one)), []);
  await both("15-codex-tool");
  await readable("a tool of an MCP server");
  await press(`${CARD} [data-do=accept]`);
  await goes(CARD);
  check("his yes is for this once", answers().at(-1), { action: "accept", content: {} });
  await tells("ask-form");
  check("what wants something written has no yes, and says so", [await has(`${CARD} [data-do=accept]`), await has(`${CARD} .warn`)], [false, true]);
  await both("16-codex-form");
  await press(`${CARD} [data-do=decline]`);
  await goes(CARD);
  check("and is refused", answers().at(-1).action, "decline");
  await press("article [data-do=end]");
  await w.until(`!document.querySelector("article [data-do=end]") || document.querySelector(".panel [data-do=end-yes]")`);
  if (await has(".panel [data-do=end-yes]")) await press(".panel [data-do=end-yes]");
  await goes("article [data-do=end]");
  await w.menu("way");
  await appears(ONLY_IN_TALK);
  check("a conversation that goes to a terminal says it there", [await words(ONLY_IN_TALK), await has("[data-what=servers]")], [notHere, false]);
  await press(START);
  check("and goes on there without one", settingsOf(await comes()), {});

  await go();
  await w.click("#secrets");
  await press(".secrets [data-do=servers]");
  await write("Asked", "stock serves --asked");
  await w.click(".servers [name=claude]");
  await w.click(".servers [name=codex]");
  await pick(".servers [name=key]", 2);
  await type(".servers [name=into]", "SHOP_KEY");
  await press(".servers [data-do=next]");
  await yes();
  await go(1);
  const second = await w.make("codex-work", "conversation");
  await press(START);
  await appears(QUESTION);
  await sleep(500);
  check("a key that is asked for each time is asked for before Codex starts too", [(await words(`${QUESTION} [data-title]`)).includes("„Asked“ с „Пазен ключ“"), readdirSync(asks).some((n) => /^\d+\.json$/.test(n) && !known.has(n))], [true, false]);
  await say("once");
  const third = settingsOf(await comes());
  check("and then it goes with both", Object.keys(third).map((name) => name.slice(0, -9)).sort(), ["desk-asked", "desk-za-codex"]);

  console.log("In English");
  await w.click("[data-do=look]");
  await w.until(`document.querySelector("#look-choice:popover-open")`);
  await w.click("#look-choice input[name=language][value=en]");
  await w.until(`document.documentElement.lang==="en"`);
  await w.key("Escape", "Escape", 27);
  await go();
  await w.click("#secrets");
  await press(".secrets [data-do=servers]");
  await appears(".servers [data-server]");
  // A path can have a space in it; the folder of the made-up programs is in it.
  const bulgarian = () => w.js(`[...document.querySelectorAll(".servers *")].flatMap(e=>[...e.childNodes].filter(n=>n.nodeType===3).map(n=>n.data)).join(" ").replace(/\\\\програми\\\\/g,"").replace(/[A-Z]:\\\\[^\\s,]*/g,"").replace(/Пазен ключ|Ключ за адреса|Ключ за склада|За Codex|Пазен|Адрес|Магазин|Списание/g,"").match(/[а-я]+/gi)`);
  check("on the page only the names of the user are not in English", await bulgarian(), null);
  await both("10-english-list");
  await press(".servers [data-server]:nth-child(1) [data-do=change]");
  await both("11-english-form");
  check("nor in the form", await bulgarian(), null);
  await press(".servers [data-do=next]");
  await appears(LOOK);
  await both("12-english-look");
  check("nor in what he reads before “Yes”", await bulgarian(), null);
  await press(".servers [data-do=to-form]");
  await press(".servers [data-do=cancel]");
  for (const [width, height] of [[1100, 820], [900, 700]]) {
    await w.size(width, height);
    check(`${width} wide: nothing goes out at the side`, await out(), []);
  }
  await w.size();
  await go(1);
  await w.choose(second);
  await tells("ask-tool");
  await both("17-english-tool");
  const english = (await words(CARD)).replace(/склад(а)?|Поръчка|Поръчва стока от|брой|стока|чай/g, "").match(/[а-я]+/gi);
  check("on the card only the words of the server are not in English", english, null);
  await press(`${CARD} [data-do=cancel]`);
  await goes(CARD);
  await w.make("claude-work", "terminal");
  await appears("[data-what=servers]");
  check("the line before the start", await words("[data-what=servers]"), "It starts with the MCP server “Пазен”.");
  await press(START);
  await appears(QUESTION);
  check("nothing covers “Do not start it”, with a word under the question too", [await has(".corner [data-note]"), await free("[data-do=no-start]")], [true, true]);
  await both("13-english-question");
  await press("[data-do=no-start]");
  await goes(QUESTION);
  await go(2);

  console.log("The end");
  check("the folder of the project is as it was", filesIn(shop), before);
  const all = family(w.pid);
  w.cross();
  await appears("dialog [data-do=close-all]");
  void w.click("[data-do=close-all]").catch(() => {});
  await w.gone();
  service.close();
  check("no program is left", await left(all, 60_000), []);
  check("the key is in no file", filesIn(place).filter((file) => {
    const bytes = readFileSync(file);
    return shapes.some((shape) => bytes.includes(shape));
  }), []);
});
