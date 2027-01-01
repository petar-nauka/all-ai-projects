// Works with the sessions of five generated projects: `npm run trial:sessions`. Claude Code
// and Codex are stand-ins here: copies of the test client, in a folder that is the only one
// in PATH with programs in it. Neither real program is started.
import { copyFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { built, call, check, front, middleOf, named, open, place, prepare, standing, text, trial } from "./window.mjs";

const inFront = `document.querySelector(".sessions-row .chosen .name")?.innerText`;
// In a folded part, so not by what is seen.
const plan = (what) => `document.querySelector("dd[data-what=${what}]")?.textContent`;
const field = (name, value) => `input[name=${name}][value=${value}]`;
const offered = `[...document.querySelectorAll("input[name=account]")].map(i=>i.value)`;
const ask = (command, given) =>
  `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(given)}).then(()=>"allowed",String)`;

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const [some, both] = ["само Claude", "двете програми"].map((n) => join(place, n));
  for (let n = 1; n <= 5; n++) mkdirSync(join(folders, `Проект ${n}`), { recursive: true });
  const standIn = join(built, "desk-test-client.exe");
  for (const [folder, names] of [[some, ["claude"]], [both, ["claude", "codex"]]]) {
    mkdirSync(folder);
    for (const name of names) copyFileSync(standIn, join(folder, `${name}.exe`));
  }
  prepare(data, folders);
  // Windows calls it Path, and a second PATH beside it would be a second variable.
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const openWith = (programs) => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });

  console.log("A computer with Claude Code only");
  let w = await openWith(some);
  await w.key("KeyN", "N", 78, 10);
  check("Ctrl+Shift+N does nothing in Общ преглед", await w.js(`!!document.querySelector(".sessions-row, dialog")`), false);
  await w.click(`[data-tab="1"] .name`);
  check("a project with no sessions says so", (await w.js(text(".sessions > p"))).startsWith("Още няма сесии."));
  await w.picture("1-no-sessions");
  await w.key("KeyN", "Н", 78, 10);
  await w.until(`document.querySelector("dd[data-what=arguments]")`);
  check("Ctrl+Shift+N opens a tab, the default account first and chosen", await w.js(`[${named}, ${offered}, document.querySelector("input[name=account]:checked").value]`), [["Сесия 1"], ["claude-personal", "claude-work"], "claude-personal"]);
  check("nothing is started, and Enter would start", [await w.js(standing(1)), await w.js(`document.activeElement.innerText`)], ["не е пусната · още няма разговор", "Пусни"]);
  await w.picture("2-new-session");
  await w.click(field("program", "codex"));
  await w.until(`document.querySelector("article [role=alert]")`);
  check("a sentence for a program that is not there, and the session stays as it was", [await w.js(text("article [role=alert]")), await w.js(`document.querySelector("input[name=program]:checked").value`)], ["Codex не е намерен на този компютър.", "claude-code"]);
  await w.click("[data-new=codex]");
  await w.until(`document.querySelector("[data-what=row-problem]")`);
  check("its sign says the same, and makes no tab", [await w.js(text("[data-what=row-problem] span")), await w.js(named)], ["Codex не е намерен на този компютър.", ["Сесия 1"]]);
  check("the Rust side refuses it too", await w.js(ask("add_session", { project: 1, profile: "codex-work", way: "terminal" })), "Codex не е намерен на този компютър.");
  await w.click(field("account", "claude-work"));
  await w.until(`document.querySelector("${field("account", "claude-work")}").checked`);
  check("another account in the same tab", (await w.js(`document.querySelector("[data-session='1']").title`)).split("\n")[1], "Claude Code · Служебен");
  check("what would be started", await w.js(plan("arguments")), `--session-id "‹нов номер›" --settings "‹какво прави сесията, за знака ѝ›"`);
  check("the names of its own variables", await w.js(plan("own")), "CLAUDE_CONFIG_DIR, ANTHROPIC_CONFIG_DIR, DISABLE_UPDATES, DISABLE_AUTOUPDATER");
  await w.close();

  console.log("A computer with both programs");
  w = await openWith(both);
  check("the session is there after a restart", [await w.js(front), await w.js(inFront)], ["Проект 1", "Сесия 1"]);
  await w.make("codex-personal", "terminal");
  await w.make("codex-work", "terminal");
  check("three sessions, the last one chosen", [await w.js(named), await w.js(inFront)], [["Сесия 1", "Сесия 2", "Сесия 3"], "Сесия 3"]);
  await w.until(`${plan("arguments")}?.startsWith("--no-daemon")`);
  check("Codex would start alone, ask the user and not look for updates", await w.js(plan("arguments")), "--no-daemon -c approvals_reviewer=user --ask-for-approval on-request -c check_for_update_on_startup=false");

  await w.menu("rename");
  await w.type("Преглед на кода");
  await w.key("Enter", "Enter", 13);
  await w.until(`!document.querySelector("[name=session-name]")`);
  check("renamed", await w.js(inFront), "Преглед на кода");
  await w.menu("lead");
  await w.until(`document.querySelector(".lead")`);
  check("the lead one stands first", await w.js(named), ["Преглед на кода", "Сесия 1", "Сесия 2"]);
  await w.choose(2);
  await w.menu("lead");
  await w.until(`document.querySelector("[data-session='2'] .lead")`);
  check("one lead session at most", await w.js(`[${named}, document.querySelectorAll(".sessions-row .lead").length]`), [["Сесия 2", "Сесия 1", "Преглед на кода"], 1]);
  await w.menu("close");
  await w.until(`document.querySelector("[data-do=closed]")`);
  check("a closed one leaves the row, and the one beside it takes its place", [await w.js(named), await w.js(inFront), await w.js(text("[data-what=closed]"))], [["Сесия 1", "Преглед на кода"], "Сесия 1", "1"]);
  await w.click("[data-do=closed]");
  await w.picture("3-closed");
  await w.click("[data-do=reopen]");
  await w.until(`${named}.length===3`);
  check("and comes back, chosen and still the lead one", [await w.js(named), await w.js(inFront)], [["Сесия 2", "Сесия 1", "Преглед на кода"], "Сесия 2"]);
  await w.menu("ask");
  await w.click(".ask [data-do=remove]");
  await w.until(`${named}.length===2`);
  check("removed from the program", await w.js(named), ["Сесия 1", "Преглед на кода"]);

  console.log("Allowed accounts");
  await w.click("#tab-overview");
  await w.click(`li[data-project="1"] [data-do=change]`);
  check("the default account cannot be taken away", await w.js(`document.querySelector("${field("allowed", "claude-personal")}").disabled`));
  await w.click(field("allowed", "claude-work"));
  await w.click(field("allowed", "codex-personal"));
  await w.picture("4-allowed");
  await w.click("form [data-control=main]");
  await w.until(`!document.querySelector("form")`);
  await w.click(`[data-tab="1"] .name`);
  await w.click("[data-new=claude-code]");
  await w.until(`${named}.length===3 && document.querySelector("input[name=account]")`);
  check("only the allowed account is offered", await w.js(offered), ["claude-personal"]);
  await w.menu("close"); // it has never been started
  await w.until(`${named}.length===2`);
  const no = "Отказано: проектът не разрешава този акаунт.";
  check("the Rust side refuses the other", await w.js(ask("add_session", { project: 1, profile: "claude-work", way: "terminal" })), no);
  await w.choose(1);
  await w.until(`document.querySelector("article .bad")`);
  check("an earlier session with it would not start", await w.js(text("article .bad")), no);
  await w.picture("5-refused");

  console.log("What the window may not do");
  for (const [what, command, given] of [
    ["a session in a project that is not there", "add_session", { project: 99, profile: "claude-work", way: "terminal" }],
    ["choose a removed session", "choose_session", { id: 2 }],
    ["an empty name", "rename_session", { id: 1, name: " " }],
    ["leave the default account out", "change_project", { id: 1, name: "a", group: "", profile: "codex-work", allowed: ["claude-work"] }],
    ["say that a session was started", "started", { id: 1 }],
    ["start any program", "plugin:desk-terminal|open", { name: "powershell", columns: 80, rows: 25, output: "__CHANNEL__:1" }],
    ["start a session that is not allowed", "plugin:desk-terminal|open", { name: "session-1", columns: 80, rows: 25, output: "__CHANNEL__:1" }],
  ]) {
    check(what, await w.js(call(command, given)), "refused");
  }

  console.log("Seven sessions in each of five projects");
  await w.js(`(async()=>{
    const accounts=["claude-personal","codex-work"];
    for(let project=1;project<=5;project++) for(let n=project===1?2:0;n<7;n++)
      await window.__TAURI_INTERNALS__.invoke("add_session",{project,profile:accounts[n%2],way:"terminal"});
  })()`);
  await w.close();
  // As a start writes it: one conversation with a number and one without.
  const db = new DatabaseSync(join(data, "project-desk.sqlite"));
  const of2 = db.prepare("SELECT id FROM sessions WHERE project_id = 2 ORDER BY id").all().map((r) => r.id);
  db.prepare("UPDATE sessions SET started_at = 1, conversation = ? WHERE id = ?").run("0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10", of2[0]);
  db.prepare("UPDATE sessions SET started_at = 1 WHERE id = ?").run(of2[1]);
  db.close();
  w = await openWith(both);
  const all = {};
  for (let n = 1; n <= 5; n++) {
    await w.click(`[data-tab="${n}"] .name`);
    await w.click(`.sessions-row .tab:nth-child(${n}) [role=tab]`);
    all[n] = [await w.js(named), await w.js(inFront)];
  }
  check("seven in each", Object.values(all).map((a) => a[0].length), [7, 7, 7, 7, 7]);
  await w.click(`[data-tab="2"] .name`);
  check("nothing runs after a restart, and a conversation is told apart", await w.js(`[...document.querySelectorAll(".sessions-row [data-session]")].slice(0,3).map(t=>t.dataset.stands)`), [
    "не е пусната · започнат разговор",
    "не е пусната · разговорът е в списъка на Codex",
    "не е пусната · още няма разговор",
  ]);
  await w.choose(of2[0]);
  await w.until(`document.querySelector("dd[data-what=arguments]")?.textContent.startsWith("--resume")`);
  all[2][1] = await w.js(inFront);
  await w.picture("6-seven");
  await w.picture("7-seven-dark", true);
  await w.close();

  w = await openWith(both);
  const again = {};
  for (let n = 1; n <= 5; n++) {
    await w.click(`[data-tab="${n}"] .name`);
    again[n] = [await w.js(named), await w.js(inFront)];
  }
  check("the same sessions and the same one chosen after a restart", again, all);
  await w.close();

  console.log("Measured: to another project tab, seven sessions in each");
  for (let run = 1; run <= 3; run++) {
    w = await openWith(both);
    const [drawn, planned] = await w.js(`(async()=>{
      const names=[...document.querySelectorAll("[data-tab] .name")]; const drawn=[],planned=[];
      for(let i=0;i<100;i++){
        const t=performance.now(); names[(i*2+3)%5].click();
        await new Promise(r=>requestAnimationFrame(()=>setTimeout(r)));
        drawn.push(performance.now()-t);
        while(!document.querySelector("article dl, article .bad")) await new Promise(r=>setTimeout(r));
        planned.push(performance.now()-t);
        await new Promise(r=>setTimeout(r,30));
      } return [drawn,planned]})()`);
    console.log(`     ${run}. until the list is drawn:  ${middleOf(drawn)}`);
    console.log(`        until the plan is there:  ${middleOf(planned)}`);
    await w.close();
  }
});
