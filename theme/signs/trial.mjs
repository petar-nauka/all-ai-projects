// Writes trial.html from the signs of this folder. Run it again after a sign was changed:
//   node project-desk/theme/signs/trial.mjs [another file]
// A page that is opened from the disk may not read files beside it as text, so the signs are put
// into it here. It is not a second copy: the check of the signs says when it is not current.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const here = import.meta.dirname;
const sign = (name) => readFileSync(join(here, `${name}.svg`), "utf8").trim();
const show = (name, size, more = "") => `<span class="sign" aria-hidden="true" style="width:${size}px;height:${size}px"${more}>${sign(name)}</span>`;

const PROGRAMS = [
  ["claude-code", "Claude Code"],
  ["codex", "Codex"],
  ["terminal", "Терминал"],
  ["opencode", "OpenCode"],
];
const SMALL = [
  ["new", "Нова сесия, програмата още не е избрана"],
  ["lead", "Водеща сесия"],
  ["login", "Сесията чака вход в акаунта"],
  ["menu", "Меню на таба"],
  ["closed", "Затворени сесии"],
  ["left", "Има още табове наляво"],
  ["right", "Има още табове надясно, или група, която е сгъната"],
  ["down", "Група, която е отворена"],
];
// The signs that stand alone in a button: the name, and what the button says under the mouse.
const TOOLS = [
  ["close", "Затвори"],
  ["add", "Добави"],
  ["fold", "Прибери"],
  ["new-file", "Нов файл"],
  ["new-folder", "Нова папка"],
  ["again", "Прочети отново"],
  ["search", "Търси"],
  ["preview", "Преглед"],
  ["copy", "Копирай"],
  ["projects", "Проекти"],
  ["overview", "Общ преглед"],
];

// The signs of the menu at the left, which stand before their words.
const MENU = [
  ["overview", "Общ преглед"],
  ["ideas", "Идеи"],
  ["day", "Денят"],
  ["messages", "Съобщения"],
  ["accounts", "Акаунти и лимити"],
  ["models", "Други модели"],
  ["secrets", "Тайни"],
  ["servers", "MCP сървъри"],
  ["settings", "Настройки"],
  ["help", "Помощ"],
  ["more", "Още"],
  ["together", "Заедно"],
];

const TABS = [
  { program: "claude-code", name: "План", account: "Личен", mark: ["works", "▶\uFE0E", "работи"], lead: true, front: true },
  { program: "codex", name: "Проверка", account: "Служебен", mark: ["waits", "?", "чака теб"] },
  { program: "codex", name: "Сесия 3", account: "Личен", mark: ["waits", null, "вход"] },
  { program: "claude-code", name: "Статия", account: "Служебен", mark: ["over", "✓", "готово"] },
  { program: "opencode", name: "Сесия 5", account: "Личен", mark: ["soft", "–", "затворена"] },
];
const row = `<div class="row">
<span class="end">${show("left", 16)}2</span>
${TABS.map(
  (t) => `<span class="tab${t.front ? " front" : ""}">${show(t.program, 16)}<span class="words"><span class="name">${t.lead ? show("lead", 14) : ""}${t.name}</span><span class="under">${t.account} · <span class="${t.mark[0]}">${t.mark[1] ?? show("login", 14)} ${t.mark[2]}</span></span></span>${t.front ? show("menu", 16) : ""}</span>`,
).join("\n")}
<span class="end">3${show("right", 16)}</span>
<span class="begin">${PROGRAMS.map(([n]) => show(n, 20)).join("")}<i></i>${show("new", 20)}<span class="many">${show("closed", 20)}4</span></span>
</div>`;

// The buttons take their form from controls.css beside this folder, in the variant that is the default there.
const button = (name, words, more = "") => `<button type="button" data-control="sign" aria-label="${words}" title="${words}"${more}>${show(name, 16)}</button>`;
const tools = `<div class="tree"><div class="tools"><b>Файлове</b>${TOOLS.filter(([n]) => ["new-file", "new-folder", "again", "search"].includes(n)).map(([n, words]) => button(n, words)).join("")}${button("menu", "Още", ' aria-haspopup="menu" aria-expanded="false"')}</div>
<div class="leaf">▾ бележки</div><div class="leaf in">план.md</div><div class="leaf in">въпроси.md</div></div>`;
// Four of the first eleven stand under the nine, to compare how heavy they look.
const STATES = [["в покой", ""], ["под мишката", ' data-show="mouse"'], ["избран", ' aria-pressed="true"'], ["изключен", " disabled"]];
const buttons = `<table><thead><tr><th></th>${STATES.map(([words]) => `<th>${words}</th>`).join("")}</tr></thead><tbody>
${[...TOOLS, ...SMALL.filter(([n]) => ["new", "menu", "closed", "left"].includes(n))].map(([n, words]) => `<tr><th scope="row">${words}</th>${STATES.map(([, more]) => `<td>${button(n, words, more)}</td>`).join("")}</tr>`).join("\n")}
</tbody></table>`;

const table = (rows) => `<table><thead><tr><th></th><th>14</th><th>16</th><th>20</th><th>отблизо</th></tr></thead><tbody>
${rows.map(([n, words]) => `<tr><th scope="row">${words}</th>${[14, 16, 20, 56].map((s) => `<td>${show(n, s)}</td>`).join("")}</tr>`).join("\n")}
</tbody></table>`;

const frame = (scheme, title) => `<section class="frame" data-scheme="${scheme}"><h2>${title}</h2>
<div data-part="rows"><h3>Редът с табовете</h3>${row}</div>
<div data-part="table"><div class="tables"><div><h3>Програмите</h3>${table(PROGRAMS)}</div>
<div><h3>Малките знаци на реда</h3>${table(SMALL)}</div>
<div><h3>Знаците, които стоят сами в бутон</h3>${table(TOOLS)}</div>
<div><h3>Менюто вляво</h3>${table(MENU)}</div></div></div>
<div data-part="tools"><h3>Над дървото с файлове (само картина)</h3>${tools}</div>
<div data-part="buttons"><h3>В бутон</h3>${buttons}</div></section>`;

const page = `<!doctype html>
<html lang="bg">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Project Desk: проба на знаците</title>
<!-- Written by trial.mjs from the signs beside it: change those and run it again. It opens from the
  disk and asks nothing of the network. The rows are pictures of the signs in use; they do nothing.
  For pictures: trial.html?look=modern|2026&theme=both|light|dark&part=rows|table|tools|buttons -->
<link id="set-modern" rel="stylesheet" href="../colours-modern.css">
<link id="set-2026" rel="stylesheet" href="../colours-2026.css">
<link rel="stylesheet" href="../controls.css">
<style>
  :root { font: 14px/1.4 "Segoe UI", system-ui, sans-serif; color: var(--text); background: var(--page); }
  * { box-sizing: border-box; }
  body { margin: 0; }
  .top { display: flex; flex-wrap: wrap; gap: 6px 26px; align-items: center; padding: 10px 16px; background: var(--card); border-bottom: 1px solid var(--line); }
  h1 { margin: 0; font-size: 16px; }
  h2 { margin: 0 0 4px; font-size: 16px; }
  h3 { margin: 14px 0 6px; font-size: 13px; font-weight: 400; color: var(--soft); }
  .frame { padding: 14px 16px 20px; background: var(--page); color: var(--text); }
  .frame[data-scheme="light"] { color-scheme: light; }
  .frame[data-scheme="dark"] { color-scheme: dark; }
  .sign { display: inline-block; flex: none; vertical-align: middle; line-height: 0; }
  .sign svg { width: 100%; height: 100%; }

  .row { display: flex; width: max-content; height: 46px; background: var(--bar); color: var(--on-bar-soft); box-shadow: inset 0 -1px 0 var(--bar-line); white-space: nowrap; font-size: 13px; }
  .row > * { display: flex; align-items: center; }
  .end { gap: 2px; padding: 0 7px; font-size: 12px; }
  .tab { gap: 8px; padding: 0 11px; border-right: 1px solid var(--tab-line); background: var(--tab); }
  .tab.front { background: var(--tab-front); color: var(--on-bar); box-shadow: inset 0 2px 0 var(--bar-mark); }
  .words { display: grid; line-height: 1.25; }
  .name { display: flex; align-items: center; gap: 4px; }
  .under { font-size: 11.5px; color: var(--soft); }
  .works { color: var(--accent); }
  .waits { color: var(--wait); }
  .over { color: var(--good); }
  .begin { gap: 12px; padding: 0 12px; }
  .begin i { width: 1px; height: 20px; background: var(--on-bar-soft); opacity: 0.4; }
  .many { display: flex; align-items: center; gap: 4px; }

  .tree { width: 280px; padding: 6px; background: var(--side); border: 1px solid var(--line); border-radius: 6px; }
  .tools { display: flex; align-items: center; gap: var(--control-space); }
  .tools b { flex: 1; padding-left: 4px; font-size: 13px; font-weight: 600; }
  .leaf { padding: 3px 8px; font-size: 13px; }
  .leaf.in { padding-left: 26px; }

  .tables { display: flex; flex-wrap: wrap; gap: 0 40px; }
  table { border-collapse: collapse; background: var(--card); }
  th, td { padding: 5px 12px; border: 1px solid var(--line); text-align: center; }
  thead th { font-weight: 400; color: var(--soft); }
  tbody th { text-align: left; font-weight: 400; }
</style>
</head>
<body>
<header class="top"><h1>Знаците на Project Desk</h1>
<label>Облик <select id="look"><option value="modern">Modern</option><option value="2026">2026</option></select></label>
<label>Тема <select id="theme"><option value="both">двете</option><option value="light">светла</option><option value="dark">тъмна</option></select></label></header>
${frame("light", "Светла тема")}
${frame("dark", "Тъмна тема")}
<script>
  const asked = new URLSearchParams(location.search);
  const look = document.getElementById("look"), theme = document.getElementById("theme");
  look.value = asked.get("look") === "2026" ? "2026" : "modern";
  theme.value = ["light", "dark"].includes(asked.get("theme")) ? asked.get("theme") : "both";
  const draw = () => {
    document.getElementById("set-modern").disabled = look.value !== "modern";
    document.getElementById("set-2026").disabled = look.value !== "2026";
    for (const one of document.querySelectorAll(".frame")) one.hidden = theme.value !== "both" && one.dataset.scheme !== theme.value;
  };
  look.onchange = theme.onchange = draw;
  draw();
  // For pictures: one part only, without the switches.
  if (asked.has("part")) {
    document.querySelector(".top").hidden = true;
    document.querySelector(".top").style.display = "none";
    for (const one of document.querySelectorAll("[data-part]")) one.hidden = one.dataset.part !== asked.get("part");
  }
  document.documentElement.dataset.size = document.documentElement.scrollWidth + "x" + Math.ceil(document.body.getBoundingClientRect().height);
</script>
</body>
</html>
`;
writeFileSync(process.argv[2] ?? join(here, "trial.html"), page);
