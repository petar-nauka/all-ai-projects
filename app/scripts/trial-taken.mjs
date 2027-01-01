// Who approves in a conversation that came with the file of a project: `npm run trial:taken`. The file
// is made by the program itself on a made-up computer, where „Claude сам“ was chosen, so its kept text
// says that. On another computer nobody chose it: „Нов разговор“ from the menu of the tab, without the
// session being opened first, must start Claude Code so that it asks. The arguments are read from the
// stand-in, which writes down with what it was started. The real Claude Code is not started.
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { crc32, inflateRawSync } from "node:zlib";
import { built, check, open, place, prepare, standing, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const ACC = "claude-personal", WHO = ".panel [data-do=who]", START = "article [data-do=start]";
const [OWN, ITS] = ["Разрешава: ти ▾", "Разрешава: Claude сам ▾"];
const [SHOP, TOLD, HERE, LATER] = ["Магазин", "кимион-41", "равнец-73", "чубрица-97"];

/** The parts of a file of a project, as they stand in it; the form is in crates/desk-parcel/src/zip.rs. */
function partsOf(file) {
  const all = readFileSync(file);
  const end = all.lastIndexOf(Buffer.from("PK\x05\x06", "latin1"));
  const parts = [];
  for (let at = all.readUInt32LE(end + 16), n = all.readUInt16LE(end + 10); n--; ) {
    const [packed, name, extra] = [all.readUInt32LE(at + 20), all.readUInt16LE(at + 28), all.readUInt16LE(at + 30)];
    const from = all.readUInt32LE(at + 42);
    const body = from + 30 + all.readUInt16LE(from + 26) + all.readUInt16LE(from + 28);
    parts.push({ central: Buffer.from(all.subarray(at, at + 46)), name: all.toString("utf8", at + 46, at + 46 + name), raw: all.subarray(body, body + packed) });
    at += 46 + name + extra;
  }
  return { parts, words: all.toString("utf8", end + 22) };
}
const read = (part) => (part.central.readUInt16LE(10) ? inflateRawSync(part.raw) : part.raw);
function put(part, bytes) {
  part.raw = bytes;
  part.central.writeUInt16LE(0, 10);
  part.central.writeUInt32LE(crc32(bytes), 16);
  part.central.writeUInt32LE(bytes.length, 20);
  part.central.writeUInt32LE(bytes.length, 24);
}
function write(file, { parts, words }) {
  const [before, list] = [[], []];
  let at = 0;
  for (const { central, name, raw } of parts) {
    const own = Buffer.from(name);
    central.writeUInt32LE(at, 42);
    const local = Buffer.concat([Buffer.from("PK\x03\x04", "latin1"), central.subarray(6, 32), own, raw]);
    before.push(local);
    list.push(central, own);
    at += local.length;
  }
  const size = list.reduce((n, b) => n + b.length, 0);
  const end = Buffer.alloc(22);
  end.write("PK\x05\x06", "latin1");
  for (const place of [8, 10]) end.writeUInt16LE(parts.length, place);
  end.writeUInt32LE(size, 12);
  end.writeUInt32LE(at, 16);
  end.writeUInt16LE(Buffer.byteLength(words), 20);
  writeFileSync(file, Buffer.concat([...before, ...list, end, Buffer.from(words)]));
}
const sha = (bytes) => createHash("sha256").update(bytes).digest("hex");
/** As the panels count the sum of a text: FNV-1a. */
const fnv = (body) => {
  let sum = 0xcbf29ce484222325n;
  for (const b of Buffer.from(body)) sum = ((sum ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn;
  return sum.toString(16).padStart(16, "0");
};
/** The same file, made by hand: the first line of the conversation has no word „who“. All the sums are
 * right, as somebody who can read this repository would make them. */
function byHand(from, to) {
  const all = partsOf(from);
  const sums = all.parts.find((p) => p.name === "sums.json");
  const told = JSON.parse(read(sums).toString("utf8"));
  let changed = 0;
  for (const part of all.parts.filter((p) => p.name.startsWith("kept/"))) {
    const [first, head, ...said] = read(part).toString("utf8").split("\n");
    if (!first.startsWith("desk-claude-kept ") || !head.includes('"approves":"claude"')) continue;
    const { who, ...rest } = JSON.parse(head);
    const body = [JSON.stringify(rest), ...said].join("\n");
    put(part, Buffer.from(`${first.slice(0, first.lastIndexOf(" "))} ${fnv(body)}\n${body}`));
    Object.assign(told.parts.find((p) => p.name === part.name), { len: part.raw.length, sum: sha(part.raw) });
    changed++;
  }
  put(sums, Buffer.from(JSON.stringify(told)));
  all.words = all.words.replace(/[0-9a-f]{64}$/, sha(sums.raw));
  write(to, all);
  return changed;
}

let w;
const work = async () => {
  const programs = join(place, "програми"), stick = join(place, "флашка");
  mkdirSync(stick);
  const computer = (name, projects) => {
    const of = { name, data: join(place, name, "данни"), projects: join(place, name, "Проекти") };
    for (const project of projects) mkdirSync(join(of.projects, project), { recursive: true });
    prepare(of.data, of.projects, programs);
    writeFileSync(join(of.data, "profiles", ACC, "stand-in.txt"), "started commands remembers");
    return of;
  };
  const one = computer("ПЪРВИ", [SHOP]), two = computer("ВТОРИ", ["Друг проект"]);
  writeFileSync(join(one.projects, SHOP, "план.md"), "# План\n");
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(programs, "desk-claude-plays.exe"));

  let on;
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const turnOn = async (of) => {
    on = of;
    w = await open(of.data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, COMPUTERNAME: of.name });
    await w.size(1400, 900);
  };
  const has = (s) => w.js(`!!document.querySelector(${q(s)})`);
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const goes = (s) => w.until(`!document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const press = async (s) => {
    await w.until(`document.querySelector(${q(s)})?.disabled===false`);
    await w.click(s);
  };
  const act = (what) => press(`dialog [data-do=${q(what)}]`);
  const at = (step) => w.until(`document.querySelector("dialog")?.dataset.step===${q(step)}`);
  const answer = (path) => writeFileSync(join(on.data, "dialogs.txt"), `${path}\n`);
  const turnOff = async () => {
    w.cross();
    await sleep(700);
    if (await has("[data-do=close-all]").catch(() => false)) void w.click("[data-do=close-all]").catch(() => {});
    await w.gone();
  };
  const project = (n) => w.click(`[data-tab="${n}"] .name`);
  const ready = () => w.until(`document.querySelector(".panel[data-ready=true]") && !document.querySelector(".panel [data-do=stop]")`);
  const begin = async (selector) => {
    await press(selector);
    await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
    if (await has("[data-is=trust]")) await press("[data-do=trust-yes]");
    await ready();
  };
  const say = async (line) => {
    await w.click(".panel .write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
    await w.until(`document.querySelector(".panel .list")?.innerText.includes(${q(line)})`);
    await ready();
  };
  const pick = async (who, name) => {
    if ((await words(WHO)) === name) return;
    await press(WHO);
    await w.click(`.panel [data-menu=who] [data-who="${who}"]`);
    await w.until(`document.querySelector(${q(WHO)})?.innerText.replace(/\\s+/g," ").trim()===${q(name)}`);
    await ready();
  };
  const startedFile = (of) => join(of.data, "profiles", ACC, "started.json");
  /** The mode with which the next start is made; what stood there of an earlier one goes first. */
  const modeOf = async (how) => {
    const file = startedFile(on);
    if (existsSync(file)) unlinkSync(file);
    await how();
    for (let i = 0; i < 200 && !(existsSync(file) && readFileSync(file, "utf8").endsWith("}")); i++) await sleep(50);
    const all = JSON.parse(readFileSync(file, "utf8")).arguments;
    return all[all.indexOf("--permission-mode") + 1];
  };
  /** What the kept texts on this computer say of who approves. */
  const kept = (of) =>
    readdirSync(of.data, { recursive: true, withFileTypes: true })
      .filter((e) => e.isFile() && !/webview|profiles/.test(e.parentPath) && !/\.(zip|sqlite.*|exe)$/.test(e.name))
      .filter((e) => { try { return readFileSync(join(e.parentPath, e.name), "utf8").includes('"approves":"claude"'); } catch { return false; } }).length;
  const save = async () => {
    await w.click("#tab-overview");
    await press(`li[data-project="1"] [data-do=save]`);
    await at("choose");
    const before = readdirSync(stick);
    answer(stick);
    await act("act");
    await at("done");
    await act("close");
    await goes("dialog,[data-folded]");
    return readdirSync(stick).find((f) => !before.includes(f));
  };
  const takes = async (name) => {
    await w.click("#tab-overview");
    await press("#bring");
    await at("file");
    answer(join(stick, name));
    await act("choose");
    await at("checked");
  };
  const intoNew = async (of, name) => {
    await takes(name);
    mkdirSync(join(of.projects, SHOP));
    answer(join(of.projects, SHOP));
    await act("folder");
    await at("choices");
    await act("take");
    await at("done");
    await act("open");
    await goes("dialog,[data-folded]");
  };
  const idOf = (name) => w.js(`Number([...document.querySelectorAll(".sessions-row [data-session]")].find(t=>t.querySelector(".name")?.innerText===${q(name)})?.dataset.session)`);
  const front = `document.querySelector(".sessions-row [role=tab][aria-selected=true]")?.closest("[data-session]")?.dataset.session`;
  /** „Нов разговор“ from the menu of a tab that is not in front and was not opened since the start. */
  const fresh = async (id) => {
    check("  another session is in front, and this one was not opened", (await w.js(front)) !== String(id));
    await w.menu("", `session-${id}`);
    if (!(await has("[role=menu] [data-do=fresh]"))) return false;
    await w.click("[role=menu] [data-do=fresh]");
    await press(".ask [data-do=yes]");
    await goes(".ask");
    await w.choose(id);
    await w.until(`document.querySelector(${q(START)})?.disabled===false`);
    return true;
  };

  console.log("The first computer: a conversation, and beside it a session that will be in front");
  await turnOn(one);
  await project(1);
  const talk = await w.make(ACC, "conversation");
  await begin(START);
  await say(TOLD);
  const name = await w.js(`document.querySelector('.sessions-row [data-session="${talk}"] .name').innerText`);
  await w.make("claude-work", "terminal");
  const first = await save();
  await project(1);
  await w.choose(talk);
  await pick("claude", ITS);
  await say(LATER);
  check("„Claude сам“ is chosen here, and the kept text says so", [await words(WHO), kept(one)], [ITS, 1]);
  await w.click(`.sessions-row [data-session]:not([data-session="${talk}"]) [role=tab]`);
  const second = await save();
  await turnOff();

  /** The project comes for the first time, and the conversation goes on there with „ти“. */
  const goesOn = async (of) => {
    await turnOn(of);
    await intoNew(of, first);
    const mine = await idOf(name);
    await w.choose(mine);
    await begin(".panel [data-do=go-on]");
    await say(HERE);
    check("it goes on here, and asks the person", await words(WHO), OWN);
    await w.click(`.sessions-row [data-session]:not([data-session="${mine}"]) [role=tab]`);
    await turnOff();
    return mine;
  };
  /** A newer file for the project that is there: he takes what is in the file. */
  const comesOver = async (of, file) => {
    await turnOn(of);
    await takes(file);
    await act("differences");
    await at("choices");
    for (let i = 0; i < 20 && (await has('[data-group="both"] [data-take=none]')); i++) await w.click('[data-group="both"] [data-take=none] [data-way=there]');
    await act("take");
    await at("done");
    await act("close");
    await goes("dialog,[data-folded]");
    await turnOff();
    check("the kept texts here do not say that Claude approves", kept(of), 0);
  };
  /** „Нов разговор“ without a look at it, and with what Claude Code is then started. */
  const anew = async (what, id, picture) => {
    check("  „Нов разговор“ is in its menu", await fresh(id));
    check("  the page before the start says that it asks", (await words("[data-what=asks]"))?.includes("пита теб"));
    await w.picture(`${picture}-before`);
    check(`${what}, never opened, „Нов разговор“: started so that it asks`, await modeOf(() => begin(START)), "manual");
    check("  and the line says the same", await words(WHO), OWN);
    await w.picture(picture);
  };
  /** The session is opened, and goes on or begins with the button that is there. */
  const opens = async (what, id, picture) => {
    await w.choose(id);
    await appears(WHO);
    check(`${what}, opened: the line says that the person approves`, await words(WHO), OWN);
    await w.picture(picture);
    const button = `.panel [data-do=go-on], ${START}`;
    check(`${what}, opened, then the button: started so that it asks`, await modeOf(async () => {
      // First the account is confirmed and the folder is trusted, each with its own button. A number
      // that Claude Code does not have leaves „Нов разговор“ alone on the page.
      for (let i = 0; i < 30 && !existsSync(startedFile(on)); i++) {
        const next = ["[data-do=account-yes]", "[data-do=trust-yes]", ...button.split(", "), ".panel [data-do=fresh]"];
        const there = await w.js(`${q(next)}.find((s)=>document.querySelector(s)?.disabled===false)??null`);
        if (there) await w.click(there).catch(() => {});
        await sleep(1000); // each press checks the account anew
      }
    }), "manual");
  };

  console.log("A project that is here, and a newer file in which „Claude сам“ is written");
  const mine = await goesOn(two);
  await comesOver(two, second);
  await turnOn(two);
  await project(2);
  await anew("A newer file", mine, "1-newer");
  await turnOff();

  // The mark of a computer goes out in every file that is made on it, so whoever got one can write it
  // into a file of theirs.
  console.log("A file that says that it is of this very computer");
  const three = computer("ТРЕТИ", ["Друг проект"]);
  mkdirSync(join(three.data, "carried"), { recursive: true });
  copyFileSync(join(one.data, "carried", "computer.json"), join(three.data, "carried", "computer.json"));
  await turnOn(three);
  await intoNew(three, second);
  const theirs = await idOf(name);
  check("the kept texts here do not say that Claude approves", kept(three), 0);
  await anew("The mark of this computer", theirs, "2-own-mark");
  await turnOff();

  console.log("A file made by hand: its conversation has no word „who“");
  const HAND = "на ръка.zip";
  check("one conversation is changed in it", byHand(join(stick, second), join(stick, HAND)), 1);
  const four = computer("ЧЕТВЪРТИ", ["Друг проект"]);
  await turnOn(four);
  await intoNew(four, HAND);
  check("the kept texts here do not say that Claude approves", kept(four), 0);
  await opens("By hand, for the first time", await idOf(name), "3-by-hand");
  await turnOff();

  const BOTH = "By hand, over a project that is here";
  const five = computer("ПЕТИ", ["Друг проект"]);
  const ours = await goesOn(five);
  await comesOver(five, HAND);
  await turnOn(five);
  await project(2);
  await opens(BOTH, ours, "4-by-hand-over");
  await turnOff();
  const six = computer("ШЕСТИ", ["Друг проект"]);
  const once = await goesOn(six);
  await comesOver(six, HAND);
  await turnOn(six);
  await project(2);
  await anew(BOTH, once, "5-by-hand-anew");
  await turnOff();
};

await trial(async () => {
  try {
    await work();
  } catch (e) {
    await w?.picture("stopped-here").catch(() => {});
    throw e;
  }
});
