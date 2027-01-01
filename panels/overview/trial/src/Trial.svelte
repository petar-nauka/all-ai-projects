<!-- The trial window: tabs of projects, a list of sessions, „Общ преглед“ and a strip of
  made-up events. The parts of the panel come by the name of the package, as in the real window. -->
<script lang="ts">
  import { Channel, invoke } from "@tauri-apps/api/core";
  import {
    colourOf,
    Diagnostic,
    NoticesSwitch,
    OverviewPanel,
    projectColour,
    ProjectNumbers,
    SessionMark,
    showWaiting,
    WaitingSessions,
    waitingInAll,
    whenNoticePressed,
    type Where,
  } from "desk-overview-panel";
  import look2026 from "../../../../theme/colours-2026.css?inline";
  import lookModern from "../../../../theme/colours-modern.css?inline";
  import { formsSwitch } from "../../../files/trial/forms";
  import { chooseTheme } from "../../../../theme/theme.js";
  import { names } from "./names.svelte";

  const EVENTS = {
    plan: "Картината от плана (5 × 5)",
    begin: "Сесия започва работа",
    ask: "Иска разрешение",
    answer: "Отговорено е",
    fail: "Грешка",
    end: "Приключва",
    stop: "Спирам хода ѝ",
    close: "Програмата ѝ спира",
    account: "Акаунтът я задържа",
    codex: "Codex: две искания",
    ten: "Десет проекта, нищо не чака",
    four: "Четири чакат",
    many: "1000 сесии",
    long: "Дълги имена",
  };
  const LOOKS = { modern: lookModern, "2026": look2026, none: "" };

  type Written = { session: number; text: string; takenBack: boolean };
  let view = $state<"overview" | "session">("overview");
  let project = $state(1);
  let session = $state<number | null>(null);
  let said = $state("Всичко тук е измислено. Започни с „Картината от плана“.");
  let written = $state.raw<Written[]>([]);
  let real = $state("");
  let look = $state<keyof typeof LOOKS>("modern");
  let theme = $state<"system" | "light" | "dark">("system");
  let diagnostic = $state(false);
  /** The projects whose numbers are shown together, as they are typed. */
  let group = $state("1 2 3");
  const grouped = $derived((group.match(/\d+/g) ?? []).map(Number));
  /** The list of projects stands in the overview, as in the real window. */
  let together = $state(true);
  /** The part for the left edge, beside the overview. The window keeps whether „Работят“ is open. */
  let left = $state(true);
  let leftWidth = $state(260);
  let worksOpen = $state(false);

  const style = document.head.appendChild(document.createElement("style"));
  $effect(() => void (style.textContent = LOOKS[look]));
  $effect(() => chooseTheme(theme));
  // Which session the person has in front: only one that is really on the screen.
  $effect(() => void invoke("front", { session: view === "session" ? session : null }));

  const page = new Channel<Written[]>();
  page.onmessage = (all) => (written = all);
  void invoke("paper", { page });
  $effect(() => whenNoticePressed(go));

  void names.ask();
  const here = $derived(names.sessionsOf(project));

  function go(where: Where) {
    project = where.project;
    session = where.session;
    view = "session";
  }

  function toWaiting() {
    view = "overview";
    showWaiting();
  }

  async function happen(name: string) {
    said = await invoke<string>("event", { name }).catch(String);
    await names.ask();
    if (!names.projects.includes(project)) project = 1;
    if (session !== null && !names.sessionsOf(project).includes(session)) session = names.sessionsOf(project)[0] ?? null;
  }

  async function showReal() {
    real = await invoke("real_notice").then(
      () => "Windows прие известието. Ако не го виждаш, погледни в центъра за известия до часовника.",
      String,
    );
  }

  async function takeRealBack() {
    await invoke("real_notice_back");
    real = "Известието е махнато.";
  }

  function keys(e: KeyboardEvent) {
    if (e.ctrlKey && e.shiftKey && e.code === "KeyJ") {
      e.preventDefault();
      toWaiting();
    }
  }
</script>

<svelte:window onkeydown={keys} />

{#snippet projects()}
  <div class="projects">
    <h3>
      Проекти
      <label>Заедно: <input data-do="group" aria-label="Кои проекти заедно" bind:value={group} /></label>
      <span data-together={grouped.join(" ")}><ProjectNumbers projects={grouped} /></span>
      <span class="all">Всички: <span data-together={names.projects.join(" ")}><ProjectNumbers projects={names.projects} /></span></span>
    </h3>
    <ul>
      {#each names.projects as one (one)}
        <li data-project={one}>
          <span>
            <button class="name-of" data-name data-do="open" onclick={() => go({ project: one, session: names.sessionsOf(one)[0] ?? 0, task: null })}>{names.project(one)}</button>
            <small>C:\Проба\{names.project(one)}</small>
          </span>
          <ProjectNumbers project={one} />
          <input aria-label="Бележка" placeholder="бележка" />
        </li>
      {/each}
    </ul>
  </div>
{/snippet}
{#snippet actions()}<button data-control="quiet" data-do="add">Добави проект</button>{/snippet}

<nav>
  <button data-tab="overview" class={{ tab: true, front: view === "overview" }} onclick={() => (view = "overview")}>
    Общ преглед{#if waitingInAll()}{" "}<b data-all>{waitingInAll()}</b>{/if}
  </button>
  {#each names.projects as one (one)}
    <button
      data-tab={one}
      data-colour={projectColour(one)}
      class={{ tab: true, front: view === "session" && project === one }}
      style:border-top-color={projectColour(one) ? colourOf(projectColour(one)) : undefined}
      onclick={() => go({ project: one, session: names.sessionsOf(one)[0] ?? 0, task: null })}
    >
      <span class="name" title={names.project(one)}>{names.project(one)}</span>
      <ProjectNumbers project={one} />
    </button>
  {/each}
</nav>

<div class="strip">
  {#each Object.entries(EVENTS) as [name, title] (name)}<button data-control="quiet" data-event={name} onclick={() => happen(name)}>{title}</button>{/each}
  <p role="status" data-is="said">{said}</p>
</div>

<main>
  {#if left}
    <div class="left" style:width="{leftWidth}px"><WaitingSessions {go} open={worksOpen} setOpen={(open) => (worksOpen = open)} /></div>
  {/if}
  {#if view === "overview"}
    <OverviewPanel {go} projects={together ? projects : undefined} actions={together ? actions : undefined} />
  {:else}
    <aside>
      {#each here as one (one)}
        <button data-session={one} class={{ session: true, front: one === session }} onclick={() => (session = one)}>
          <b>{names.session(one)}</b><SessionMark session={one} />
        </button>
      {/each}
    </aside>
    <article data-open={session}>
      <h2>{names.project(project)} · {session === null ? "" : names.session(session)}</h2>
      {#if session !== null}<SessionMark {session} more />{/if}
      <p>В програмата тук е самата сесия. Докато е отворена, за нея няма известия.</p>
      <button data-control="quiet" data-do="back" onclick={() => (view = "overview")}>Обратно към общия преглед</button>
    </article>
  {/if}
</main>

<footer>
  <details open>
    <summary>Какво щеше да покаже Windows: {written.length}</summary>
    <ol data-is="written">
      {#each written.toReversed() as one, at (at)}
        <li class={{ gone: one.takenBack }} data-back={one.takenBack}>
          <button class="notice" data-notice={one.session} onclick={() => invoke("press", { session: one.session })}>{one.text}</button>
          {#if one.takenBack}<span>(махнато: вече не е вярно)</span>{/if}
        </li>
      {/each}
    </ol>
  </details>
  <div class="settings" {@attach formsSwitch}>
    <NoticesSwitch />
    <button data-control="quiet" data-do="real" onclick={showReal}>Покажи едно истинско известие</button>
    <button data-control="quiet" data-do="real-back" onclick={takeRealBack}>Махни го</button>
    {#if real}<span data-is="real">{real}</span>{/if}
    <button data-control="quiet" data-do="waiting" title="Ctrl+Shift+J" onclick={toWaiting}>Към чакащите</button>
    <label>Вид: <select data-do="look" bind:value={look}>
      <option value="modern">Modern</option><option value="2026">2026</option><option value="none">без файл с цветове</option>
    </select></label>
    <label>Тема: <select data-do="theme" bind:value={theme}>
      <option value="system">като Windows</option><option value="light">светла</option><option value="dark">тъмна</option>
    </select></label>
    <label><input type="checkbox" data-do="together" bind:checked={together} /> Проектите са в общия преглед</label>
    <label><input type="checkbox" data-do="left" bind:checked={left} /> Частта за левия край</label>
    {#if left}<label>Ширина: <input type="range" data-do="left-width" min="180" max="420" bind:value={leftWidth} /> {leftWidth}</label>{/if}
    <label><input type="checkbox" data-do="diagnostic" bind:checked={diagnostic} /> Диагностичен изглед</label>
    {#if diagnostic}<Diagnostic />{/if}
  </div>
</footer>

<style>
  :global(#app) {
    display: flex;
    flex-direction: column;
  }

  nav,
  .strip,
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

  nav {
    flex: none;
    max-height: 30%;
    overflow-y: auto;
    background: var(--bar, light-dark(#f8f8f8, #181818));
  }

  nav .tab {
    display: inline-flex;
    gap: 6px;
    max-width: 14em;
    border-top: 3px solid transparent;
    background: var(--tab, transparent);
  }

  nav .front {
    background: var(--tab-front, light-dark(#ffffff, #1f1f1f));
    font-weight: 600;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tab,
  .session,
  .name-of,
  .notice,
  .settings :global(select) {
    padding: 2px 8px;
    border: 1px solid var(--line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 5px;
    background: var(--card, light-dark(#ffffff, #1f1f1f));
    color: inherit;
    cursor: pointer;
  }

  .strip {
    border-block: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  .strip p {
    flex-basis: 100%;
    margin: 0;
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }

  main {
    display: flex;
    flex: 1;
    min-height: 0;
  }

  main > :global(.overview) {
    flex: 1;
  }

  /* As high as the window, so that the part gets only what it needs of it. */
  .left {
    display: flex;
    flex: none;
    flex-direction: column;
    min-height: 0;
    border-right: 1px solid var(--side-line, light-dark(#e5e5e5, #2b2b2b));
    background: var(--side, light-dark(#f8f8f8, #181818));
  }

  .projects {
    max-width: 1080px;
    margin: 0 auto;
    padding: 8px 12px 16px;
  }

  h3 {
    margin: 0 0 6px;
    font-size: 1em;
  }

  .projects h3 {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 14px;
    min-height: 28px;
  }

  h3 label,
  h3 span {
    font-weight: 400;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: 8px;
  }

  .projects li {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 9px 14px;
  }

  .projects li + li {
    border-top: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  .projects li > span:first-child {
    display: grid;
    flex: 1;
    justify-items: start;
    min-width: 0;
  }

  .projects small {
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }

  .projects .name-of {
    max-width: 100%;
    padding: 0;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .projects input {
    width: 7em;
  }

  aside {
    width: 45%;
    overflow-y: auto;
    border-right: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  aside .session {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    width: 100%;
    border: 0;
    border-radius: 0;
    background: none;
    text-align: left;
  }

  aside .front {
    background: var(--chosen, light-dark(#e4e6f1, #37373d));
  }

  article {
    flex: 1;
    min-width: 0;
    padding: 8px 14px;
    overflow: auto;
    overflow-wrap: anywhere;
  }

  h2 {
    margin: 0 0 6px;
    font-size: 1.1em;
  }

  footer {
    flex: none;
    border-top: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    font-size: 0.9em;
  }

  footer details {
    padding: 2px 8px;
  }

  ol {
    max-height: 5.5em;
    margin: 0;
    padding-left: 1.4em;
    overflow-y: auto;
  }

  li .notice,
  li .name-of {
    border: 0;
    background: none;
  }

  .gone .notice {
    text-decoration: line-through;
  }

  @media (max-height: 640px) {
    ol {
      max-height: 2em;
    }
  }
</style>
