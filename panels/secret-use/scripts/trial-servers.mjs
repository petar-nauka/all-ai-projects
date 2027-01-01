// Works on the page of the MCP servers in the built trial window as a person would, on a desktop of Windows that
// nobody sees. The library is the real one; projects, keys and servers are made up, and no server is started.
//   npm run trial:servers -- [folder for pictures]
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { colours } from "../../terminal/scripts/colours.mjs";
import { checks } from "../../terminal/scripts/wait.mjs";
import { S } from "../src/serverWords.ts";
import { leftOver, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
if (pictures) mkdirSync(pictures, { recursive: true });
const all = checks();
const { check } = all;
const part = (name) => console.log(`\n${name}`);
const q = JSON.stringify;

const w = await open(pictures);
const js = (what) => w.js(what);
const text = (selector) => js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim() ?? null`);
const texts = (selector) => js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
const has = (selector) => js(`!!document.querySelector(${q(selector)})`);
const value = (selector) => js(`document.querySelector(${q(selector)}).value`);
const states = () => js(`[...document.querySelectorAll("[data-server]")].map(e=>[e.querySelector("strong").innerText,e.querySelector("[data-state]").dataset.state])`);
const press = (what) => w.click(`.servers [data-do=${what}]`);
const pick = (selector, option) => js(`(()=>{const e=document.querySelector(${q(selector)});e.value=${q(option)};e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
const write = async (field, words) => {
  await js(`(()=>{const e=document.querySelector(${q(`.servers [name=${field}]`)});e.value="";e.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await w.type(`.servers [name=${field}]`, words);
};
const wide = async (width, height = 800) => {
  await w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  await w.until(`innerWidth===${width}`);
  await w.drawn();
};
const sticksOut = () => js(`(()=>{const p=document.querySelector(".servers"),r=p.getBoundingClientRect();return [...p.querySelectorAll("*")].filter(e=>e.getBoundingClientRect().right>r.right+1&&!e.closest(".inside")).map(e=>e.tagName+"."+e.className)})()`);
const c = colours(w, check);
/** Light and dark. */
const both = async (name) => {
  await w.picture(name);
  await c.choose("modern", "dark");
  await w.picture(`${name}-dark`);
  await c.choose("modern", "light");
};
/** With the second tick, where a file of a project gets a key. */
const yes = async () => {
  if (await has(".servers [name=sure]")) await w.click(".servers [name=sure]");
  await press("yes");
};
const problem = () => text(".servers [data-problem]");
const script = join(w.place, "projects", "Магазин", "server.mjs");
writeFileSync(script, "one");
// The path of the trial has no npx, and it is only looked for: nothing is started.
writeFileSync(join(w.place, "tools", "npx.cmd"), "exit 1");

try {
  part("An empty list, and a new program");
  await pick("#page", "servers");
  await w.until(`!!document.querySelector(".servers [data-empty]")`);
  await both("servers-01-empty");
  await press("add");
  await write("name", "Склад");
  await check("a short name is proposed out of it", () => value(".servers [name=short]"), "sklad");
  await write("line", "npx -y shop-server");
  await press("next");
  await check("without a project it goes no further, and says why", problem, S.trouble.noProject);
  await check("what he wrote is still there", () => value(".servers [name=line]"), "npx -y shop-server");
  await w.click('.servers [data-project="1"]');
  await press("next");
  await check("a package without an exact version is not taken", async () => (await problem())?.includes("shop-server"), true);
  await write("line", "shop server.mjs --name \"Два склада\"");
  await check("only the keys of this project are offered", () => texts(".servers [name=key] option"), [S.noKeyChosen, "Ключ за магазина", "Парола за сайта"]);
  await js(`(()=>{const e=document.querySelector(".servers [name=key]");e.selectedIndex=1;e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await write("into", "SHOP_KEY");
  await both("servers-02-form");
  await press("next");

  part("What he sees before „Да“");
  await w.until(`!!document.querySelector("[data-open=look]")`);
  await check("the program with its full path, and each argument by itself", async () => {
    const [program, ...rest] = await texts("[data-line] .word");
    return [/^[A-Z]:\\.*\\tools\\shop\.exe$/i.test(program), rest];
  }, [true, [script, "--name", "Два склада"]]);
  await check("that it starts in an empty folder", () => js(`document.querySelector("[data-folder]").dataset.folder`), "empty");
  await check("where the key goes, and not its value", () => text("[data-key]"), S.goesAs("Ключ за магазина", "SHOP_KEY"));
  await check("for whom", () => text("[data-for]"), S.forWhom("Claude Code", "Магазин"));
  await check("which files are watched", async () => (await text("[data-watched]")).includes("server.mjs"));
  await check("the keyboard is at the question, not on „Да“", () => js(`document.activeElement.tagName`), "H2");
  await check("the file is in the project and gets a key: „Да“ waits for a second tick", async () => [await has(".servers [name=sure]"), await js(`document.querySelector("[data-do=yes]").disabled`)], [true, true]);
  await both("servers-03-look");
  await check("nothing is in the list yet", () => has("[data-server]"), false);
  writeFileSync(script, "two");
  await yes();
  await check("a file that changed while he read takes the „Да“ away", async () => [await problem(), await has("[data-do=yes]")], [S.trouble.changed, false]);
  await press("next");
  await w.until(`!!document.querySelector("[data-open=look]")`);
  await yes();
  await check("then it stands in the list, seen", states, [["Склад", "good"]]);

  part("It changes later");
  writeFileSync(script, "three");
  await press("back");
  await pick("#page", "servers");
  await check("it does not start", states, [["Склад", "bad"]]);
  await both("servers-04-changed");
  await press("look");
  await check("he is told that it is another one now", () => text("[data-again]"), S.again);
  await yes();
  await check("and after his „Да“ it does", states, [["Склад", "good"]]);

  part("An address with a key");
  await press("add");
  await write("name", "n8n");
  await w.click(".servers [value=address]");
  await write("line", "http://n8n.example.com/mcp-server/http");
  await w.click('.servers [data-project="1"]');
  await check("Codex can be chosen, and what it cannot do with an address is said", async () => [await js(`document.querySelector(".servers [name=codex]").disabled`), (await text(".servers")).includes(S.codexNoLogin)], [false, true]);
  await press("next");
  await check("http to another computer is not taken", problem, S.trouble.openAddress);
  await write("line", "https://n8n.example.com/mcp-server/http");
  await js(`(()=>{const e=document.querySelector(".servers [name=key]");e.selectedIndex=2;e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await check("the usual header is there already", async () => [await value(".servers [name=into]"), await js(`document.querySelector(".servers [name=bearer]").checked`)], ["Authorization", true]);
  await check("that one key opens all that is ticked in n8n", () => has("[data-n8n]"), true);
  await both("servers-05-address");
  await press("next");
  await check("he is told that he will be asked once", async () => (await text("[data-key]")).includes(S.eachTime("Парола за сайта")));
  await both("servers-06-address-look");
  await yes();
  await check("both are in the list", async () => (await states()).map(([name]) => name), ["Склад", "n8n"]);

  part("The look of it");
  for (const width of [1000, 560]) {
    await wide(width);
    await check(`nothing sticks out at ${width}`, sticksOut, []);
    await w.picture(`servers-07-list-${width}`);
  }
  await press("change");
  await check("nor in the form", sticksOut, []);
  await both("servers-08-form-560");
  await press("cancel");
  await wide(1000);

  part("In the folder of the project");
  await press("change");
  await w.click(".servers [name=in-project]");
  await press("next");
  await w.until(`!!document.querySelector("[data-open=look]")`);
  await check("with a key „Да“ waits for the second one", () => js(`document.querySelector("[data-do=yes]").disabled`), true);
  await both("servers-09-in-project");
  await yes();
  await check("then it is kept", states, [["Склад", "good"], ["n8n", "good"]]);

  part("In English");
  await press("back");
  await js(`globalThis.deskLanguage=()=>"en"`);
  await pick("#page", "servers");
  // His names, and the way back, which is of this trial window.
  const own = /Ключ за магазина|Парола за сайта|Сайт на списанието|Магазин|Склад|← Терминалът|[A-Z]:\\[^\s,]*|Два склада/g;
  const bulgarian = async () => (await text(".servers")).replaceAll(w.place, "").replace(own, "").match(/[а-я]+/gi);
  await w.until(`document.querySelector(".servers h1")?.innerText==="MCP servers"&&!!document.querySelector("[data-server]")`);
  await check("the list has no Bulgarian but his own names", bulgarian, null);
  await both("servers-10-english-list");
  await w.click('[data-server]:nth-child(2) [data-do=change]');
  await check("nor the form of an address", bulgarian, null);
  await both("servers-11-english-form");
  await press("next");
  await w.until(`!!document.querySelector("[data-open=look]")`);
  await check("nor what he reads before “Yes”", bulgarian, null);
  await both("servers-12-english-look");
  await press("to-form");
  await press("cancel");
  await check("nothing was changed by looking", states, [["Склад", "good"], ["n8n", "good"]]);
  await press("back");
  await js(`globalThis.deskLanguage=()=>"bg"`);
  await pick("#page", "servers");
  await w.until(`document.querySelector(".servers h1")?.innerText===${q(S.page)}&&!!document.querySelector("[data-server]")`);

  part("It is removed");
  await w.click('[data-server]:nth-child(1) [data-do=remove]');
  await check("he is asked first", () => text("[data-leaving] .strong"), S.removeAsk("Склад"));
  await press("remove-no");
  await check("„Откажи“ leaves it", async () => (await states()).length, 2);
  await w.click('[data-server]:nth-child(1) [data-do=remove]');
  await press("remove-yes");
  await check("then it is gone", async () => (await states()).map(([name]) => name), ["n8n"]);
  check("no fault in the page", w.problems, []);
} catch (why) {
  all.failed++;
  console.log(`FAIL ${why.stack ?? why}\n${w.problems.join("\n")}`);
} finally {
  await w.close().catch((why) => check("the window closes", `${why.message}`));
}
await check("nothing of the window is left", leftOver, []);
check("nor its folder", existsSync(w.place), false);
process.exitCode = all.finish(39);
