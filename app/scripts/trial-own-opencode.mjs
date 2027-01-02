// The OpenCode that the program fetches for itself, in „Други модели“: `npm run trial:own-opencode`. In place of the
// registry a server on 127.0.0.1 gives the package of 2.6.7 that npm has kept on this computer, or spoils it. The
// package is only read. Nothing comes from the web, and no OpenCode is started. Needs 131 MB of npm and 600 MB free.
import { createHash } from "node:crypto";
import { createReadStream, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { check, family, left, open, place, prepare, sleep, text, trial } from "./window.mjs";

// From the source, so that a new version needs no change here.
const source = readFileSync(join(import.meta.dirname, "../../crates/desk-opencode/src/own.rs"), "utf8");
const of = (name) => source.match(new RegExp(`${name}:\\s*"([^"]+)"`))[1];
const [path, packedSum, programSum] = [of("path"), of("packed_sha_512"), of("sha_256")];
const version = path.match(/-([\d.]+)\.tgz$/)[1];
const kept = join(process.env.LOCALAPPDATA, "npm-cache/_cacache/content-v2/sha512", packedSum.slice(0, 2), packedSum.slice(2, 4), packedSum.slice(4));
if (!existsSync(kept)) throw new Error(`npm has not kept the package of ${version} on this computer, so there is nothing to try with`);

const good = readFileSync(kept);
const PIECE = 1 << 20;
let [how, asked] = ["good", []];
const server = createServer(async (request, answer) => {
  asked.push([request.method, request.url, request.headers.authorization ?? null]);
  if (how === "none") return void answer.writeHead(404).end("no");
  answer.writeHead(200, { "content-length": good.length });
  for (let at = 0; at < good.length && !answer.destroyed; at += PIECE) {
    let piece = good.subarray(at, at + PIECE);
    if (how === "spoiled" && at === 0) (piece = Buffer.from(piece))[500_000] ^= 1;
    if (!answer.write(piece)) await new Promise((r) => (answer.once("drain", r), answer.once("close", r)));
    if (how === "slow") await sleep(200);
  }
  answer.end();
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  mkdirSync(join(folders, "Проект 1"), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, PROJECT_DESK_NPM_PORT: String(server.address().port) });
  const CARD = "[data-what=own-opencode]";
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  /** As `until`, and up to two minutes: 400 MB are written and compared. */
  const comes = async (expression) => {
    for (const end = Date.now() + 120_000; !(await w.js(`!!(${expression})`)); await sleep(200)) if (Date.now() > end) throw new Error(`waited too long for ${expression}`);
  };
  const stands = (state) => comes(`document.querySelector(${JSON.stringify(CARD)})?.dataset.state===${JSON.stringify(state)}`);
  const press = async (name) => {
    await w.until(`document.querySelector("[data-do=${name}]")?.disabled===false`);
    await w.click(`[data-do=${name}]`);
  };
  const own = join(data, "opencode", "own");
  const lies = (folder = own) => (existsSync(folder) ? readdirSync(folder) : []);
  const fails = async (why, sentence) => {
    await press("own-fetch");
    await comes(`document.querySelector("${CARD} [data-why=${why}]")`);
    check(why, [await words(`${CARD} [data-why]`), lies()], [sentence, []]);
  };

  console.log("Before the press");
  await w.click("#tab-overview");
  await w.page("#models");
  await stands("none");
  const from = await words(`${CARD} [data-what=from]`);
  check("from where and how much", ["registry.npmjs.org", "131 MB", "273 MB"].filter((one) => !from.includes(one)), []);
  check("the folder", (await words(`${CARD} [data-what=place]`)).endsWith(join("opencode", "own", version)));
  check("nobody was asked", asked, []);
  await w.picture("1-before");

  console.log("What does not come well");
  how = "none";
  await fails("notReached", "Не се изтегли. Провери връзката с интернет и опитай пак.");
  how = "spoiled";
  await fails("anotherFile", "Дойде друг файл, а не очакваният. Нищо от него не е запазено.");
  how = "slow";
  await press("own-fetch");
  await stands("comes");
  await w.until(`document.querySelector("${CARD} progress")?.value>3e6`);
  await w.picture("2-comes");
  await press("own-stop");
  await stands("none");
  check("a stop leaves nothing, and is no fault", [lies(), await w.js(`!!document.querySelector("${CARD} [data-why]")`)], [[], false]);

  console.log("The whole of it");
  [how, asked] = ["good", []];
  const began = Date.now();
  await press("own-fetch");
  await stands("here");
  console.log(`     ${((Date.now() - began) / 1000).toFixed(1)} s with the unpacking, from this computer`);
  check("asked once, for this file, with no key", asked, [["GET", path, null]]);
  check("it lies alone", [lies(), lies(join(own, version))], [[version], ["opencode.exe"]]);
  const sum = createHash("sha256");
  for await (const piece of createReadStream(join(own, version, "opencode.exe"))) sum.update(piece);
  check("and is the one that was tried", sum.digest("hex"), programSum);
  let closed = false;
  try {
    writeFileSync(join(own, version, "version.dll"), "x");
  } catch {
    closed = true;
  }
  check("nothing can be put beside it", closed);
  await w.picture("3-here");

  console.log("„Премахни“");
  await press("own-remove");
  await press("own-remove-yes");
  await stands("none");
  check("it is gone", lies(join(own, version)), []);
  const last = family(w.pid);
  await w.close();
  check("closed, and nothing is left", await left(last), []);
});
server.close();
