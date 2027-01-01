<!-- The trial window: the tasks panel, a strip of made-up events, and the sessions of the
  example with the text that each holds and has not sent. The parts of the panel come by the
  name of the package, as in the real window. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { type HandOver, showAnswer, showProposal, TasksPanel, type Where } from "desk-tasks-panel";
  import look2026 from "../../../../theme/colours-2026.css?inline";
  import lookModern from "../../../../theme/colours-modern.css?inline";
  import { formsSwitch } from "../../../files/trial/forms";
  import { chooseTheme } from "../../../../theme/theme.js";

  const LOOKS = { modern: lookModern, "2026": look2026, none: "" };
  const SESSIONS = ["Водеща · Claude", "Каталог · Claude", "Класиране · Codex", "Проверка · Codex"];
  const SAYS = { works: "Enter: започва работа", asks: "Пита", answers: "Отговаря", fails: "Грешка" };

  let project = $state(1);
  let said = $state("Всичко тук е измислено. Започни с „Отговор на водещата“.");
  /** The line of each session that is not sent. */
  let lines = $state<Record<number, string>>({});
  let refuses = $state(false);
  let looked = $state<number | null>(null);
  let look = $state<keyof typeof LOOKS>("modern");
  let theme = $state<"system" | "light" | "dark">("system");

  const style = document.head.appendChild(document.createElement("style"));
  $effect(() => void (style.textContent = LOOKS[look]));
  $effect(() => chooseTheme(theme));

  // What the real window does with its terminals and its Codex panel.
  async function handOver({ session, text }: HandOver) {
    if (refuses) throw "програмата в нея още не е готова за текст.";
    // Beside what is there already, as a paste would.
    lines[session] = (lines[session] ?? "") + text;
    looked = session;
    said = "Текстът е в сесията и не е изпратен. Натисни Enter при нея долу.";
  }
  async function stopWork({ session }: Where) {
    if (refuses) throw "програмата в нея не отговаря.";
    lines[session] = "";
    said = "Сесията е прекъсната.";
  }
  function go({ session }: Where) {
    looked = session;
    said = `Тук би се отворила сесията „${SESSIONS[session - 1] ?? session}“.`;
  }

  let panel = $state<ReturnType<typeof TasksPanel>>();
  // For the script: a proposal for a project that has no button here, and what the window says after a turn.
  Object.assign(window, { desk: { showProposal, look: () => panel?.again() } });

  async function propose(which: string) {
    project = 1;
    await showProposal(1, await invoke("text", { which }));
    said = "Предложението е прочетено. Нищо още не е записано.";
  }
  async function say(session: number, what: string) {
    if (what === "works") lines[session] = "";
    looked = session;
    said = await invoke<string>("say", { session, what }).catch(String);
  }
  function giveMarked(session: number) {
    const text = String(getSelection()).trim() || "Само тази част от отговора е маркирана.";
    said = showAnswer(session, text) ? "Маркираният текст е пренесен." : "Тази сесия няма задача в работа.";
  }
  async function many() {
    said = "Записвам 1000 задачи…";
    await invoke("many");
    project = 2;
    said = "Хиляда задачи в отделен проект.";
  }
</script>

<nav>
  <button data-control="quiet" data-tab="1" aria-pressed={project === 1} onclick={() => (project = 1)}>Пробен магазин</button>
  <button data-control="quiet" data-tab="2" aria-pressed={project === 2} onclick={() => (project = 2)}>Голям проект</button>
  <span class="gap"></span>
  <button data-control="quiet" data-event="example" onclick={() => propose("example")}>Отговор на водещата (4 задачи)</button>
  <button data-control="quiet" data-event="faults" onclick={() => propose("faults")}>Отговор с грешки</button>
  <button data-control="quiet" data-event="many" onclick={many}>1000 задачи</button>
  <button data-control="quiet" data-event="restart" onclick={() => invoke("restart")}>Затвори и отвори отначало</button>
</nav>
<main><TasksPanel bind:this={panel} {project} {handOver} {stopWork} {go} changes={() => (said = "Тук биха се показали промените в проекта.")} /></main>
<footer>
  <p role="status" data-is="said">{said}</p>
  <div class="sessions">
    {#each SESSIONS.map((name, n) => ({ name, session: n + 1 })) as { name, session } (session)}
      <section data-session={session} class={{ looked: looked === session }}>
        <b>{name}</b>
        <pre data-line={session}>{lines[session] ?? ""}</pre>
        <div>
          {#each Object.entries(SAYS) as [what, words] (what)}<button data-control="quiet" data-say={what} onclick={() => say(session, what)}>{words}</button>{/each}
          {#if session === 1}<button data-control="quiet" data-say="aside" onclick={() => say(session, "aside")}>Изчаква другите</button>{/if}
          <button data-control="quiet" data-say="marked" title="Маркирай текст където и да е и натисни" onclick={() => giveMarked(session)}>Върни маркираното</button>
        </div>
      </section>
    {/each}
  </div>
  <div class="settings" {@attach formsSwitch}>
    <label><input type="checkbox" data-do="refuses" bind:checked={refuses} /> Сесиите отказват текста</label>
    <label>Вид: <select data-do="look" bind:value={look}>
      <option value="modern">Modern</option><option value="2026">2026</option><option value="none">без файл с цветове</option>
    </select></label>
    <label>Тема: <select data-do="theme" bind:value={theme}>
      <option value="system">като Windows</option><option value="light">светла</option><option value="dark">тъмна</option>
    </select></label>
  </div>
</footer>

<style>
  :global(#app) {
    display: flex;
    flex-direction: column;
  }

  nav,
  .settings {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px var(--control-space);
    padding: 4px 8px;
  }

  .settings {
    column-gap: 12px;
  }

  .gap {
    flex: 1;
  }

  main {
    flex: 1;
    min-height: 0;
    border-block: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  footer {
    max-height: 38%;
    overflow-y: auto;
    font-size: 0.93em;
  }

  footer p {
    margin: 4px 8px;
  }

  .sessions {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
    gap: 6px;
    padding: 0 8px;
  }

  section {
    padding: 4px 6px;
    border: 1px solid var(--line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 6px;
  }

  .looked {
    border-color: var(--accent, light-dark(#005fb8, #4daafc));
  }

  pre {
    height: 4.4em;
    margin: 2px 0 4px;
    overflow: auto;
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  footer :global(select) {
    padding: 1px 7px;
    border: 1px solid var(--line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 5px;
    background: var(--card, light-dark(#ffffff, #1f1f1f));
    color: inherit;
    cursor: pointer;
  }

  section div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
</style>
