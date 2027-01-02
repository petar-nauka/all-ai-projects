// The tasks in the window, measured: `node scripts/measure-tasks.mjs`. From a word of a
// stand-in to the row of its task; the place of the tasks opened with 1,000 of them; and the
// start of the window with 1,000 tasks and with none, by turns. About three minutes.
import { copyFileSync, mkdirSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";
import { check, middleOf, open, place, prepare, screen, sleep, standing, trial } from "./window.mjs";

const COUNT = 1000;
/** So many go in one proposal. */
const MOST = 50;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const n of [1, 2]) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const variables = { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` };
  const add = async (account) => {
    await w.make(account);
  };
  const ask = (name, given) => w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-tasks|${name}",${JSON.stringify(given)})`);
  const approve = async (from, to, session) => {
    let text = "=== ЗАДАЧИ ===\n";
    for (let n = from; n <= to; n++)
      text += `Задача: Страница ${n}\nЦел: Провери текста на страница ${n} и поправи каквото е сбъркано в него.\n  Остави подредбата каквато е.\nРезултат: Списък с поправките\nФайл: pages/${n}.md\nПриемане: Няма грешки\n`;
    const read = await ask("read", { project: 1, text: `${text}=== КРАЙ ===` });
    if (!read.key || read.problems.length) throw new Error(JSON.stringify(read.problems[0]));
    const orders = read.drafts.map(({ line: _, ...draft }) => ({ draft, session, ownCopy: false }));
    return ask("approve", { key: read.key, project: 1, orders });
  };

  /** With a program in it the window would ask first. */
  const end = async () => {
    await w.click(".xterm-screen");
    await w.line("exit 0");
    await w.until(`${standing(2)}.startsWith("приключи")`);
    await w.close();
  };

  let w = await open(data, variables);
  await w.click("[data-tab='1'] .name");
  await add("claude-work"); // 1, the lead session
  await w.menu("lead");
  await add("claude-personal"); // 2
  await w.click("article [data-do=start]");
  await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
  await end();
  const none = join(place, "без задачи");
  // `cpSync` of Node 24 ends the process when there is a Cyrillic letter in the path.
  for (const f of readdirSync(data, { recursive: true, withFileTypes: true })) {
    const to = join(none, relative(data, f.parentPath), f.name);
    if (f.isDirectory()) mkdirSync(to, { recursive: true });
    else {
      mkdirSync(join(to, ".."), { recursive: true });
      copyFileSync(join(f.parentPath, f.name), to);
    }
  }

  w = await open(data, variables);
  await w.click("[data-tab='1'] .name");
  await w.click("[data-session='2'] button");
  await w.click("article [data-do=start]");
  await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
  for (let at = 1; at < COUNT; at += MOST) await approve(at, at + MOST - 1, 2);
  await w.beside("tasks");
  await w.until(`document.querySelectorAll("[data-task]").length===${COUNT}`);
  await w.picture("measure-1000");

  console.log(`From a word of the stand-in to the row of its task, among ${COUNT}`);
  await ask("take", { number: 1 });
  await w.until(`document.querySelector("[data-task='1']")?.dataset.group==="handed"`);
  await w.click(".xterm-screen");
  await w.line("work");
  await w.until(`document.querySelector("[data-task='1']")?.dataset.group==="works"`);
  for (let round = 1; round <= 3; round++) {
    await w.js(`(()=>{const all=window.at=[];const look=()=>{const g=document.querySelector("[data-task='1']")?.dataset.group;if(g&&g!==all.at(-1)?.[0])all.push([g,Date.now()])};look();
      window.o?.disconnect();window.o=new MutationObserver(look);window.o.observe(document.querySelector(".tasks"),{subtree:true,childList:true,attributes:true})})()`);
    const times = [];
    for (let i = 0; i < 20; i++) {
      const [word, group] = i % 2 ? ["answer", "works"] : ["ask", "waits"];
      await w.line(word);
      await w.until(`window.at.length>${i + 1}`);
      const [got, at] = await w.js(`window.at[${i + 1}]`);
      if (got !== group) check(`${word} gives ${group}`, got, group);
      await sleep(120);
      times.push(at - Number(/\d+/.exec(await w.js(`${screen}.findLast(r=>r.startsWith("<${word} "))`))[0]));
    }
    console.log(`     ${round}. ${middleOf(times)}`);
  }

  console.log(`The place of the tasks opened, ${COUNT} in it: from the press to the next drawn picture`);
  for (let round = 1; round <= 3; round++) {
    const times = [];
    for (let i = 0; i < 10; i++) {
      await w.beside("tasks");
      await w.until(`!document.querySelector(".tasks")`);
      await w.click(".wide [data-do=together]");
      times.push(
        await w.js(`new Promise(done=>{const at=performance.now();document.querySelector("[role=menu]:popover-open [data-do=tasks]").click();
          const look=()=>document.querySelectorAll("[data-task]").length===${COUNT}?requestAnimationFrame(()=>setTimeout(()=>done(performance.now()-at))):setTimeout(look);look()})`),
      );
    }
    console.log(`     ${round}. ${middleOf(times)}`);
  }
  await end();

  console.log("The start of the program, to the moment when it can be used");
  const both = [["1,000 tasks", data], ["no tasks", none]];
  await sleep(3000);
  for (let round = 1; round <= 3; round++) {
    const times = both.map(() => []);
    for (let i = 0; i < 5; i++)
      for (const [n, [, where]] of both.entries()) {
        w = await open(where, variables);
        times[n].push(w.usable);
        await w.close();
        await sleep(1500);
      }
    for (const [n, [what]] of both.entries()) console.log(`     ${round}. ${what}: ${middleOf(times[n])}`);
  }
});
