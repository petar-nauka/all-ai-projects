<!-- The trial window: the list at the left as it will stand in the program, with the sessions that
  need the person above it or without them, and beside it what the program would be told after each
  press. The panel comes by the name of the package. The rows of the sessions are the real ones of
  the overview panel, drawn from made-up sessions. -->
<script lang="ts">
  import { type Project, ProjectsPanel } from "desk-projects-panel";
  import { formsSwitch } from "../../../files/trial/forms";
  import { lookSwitch } from "../../../terminal/trial/src/look";
  import SessionRows from "../../../overview/src/SessionRows.svelte";
  import { made } from "./made.svelte";
  import Numbers from "./Numbers.svelte";
  import { sessions } from "./sessions.svelte";

  let count = $state(5);
  let above = $state<"today" | "sessions">("sessions");
  /** The window keeps whether „Работят“ is open. */
  let worksOpen = $state(false);
  const rows = $derived(sessions.rows(made.nameOf));
  let width = $state(260);
  let speed = $state(0);
  const front = $derived(made.projects.find((one) => one.front));

  $effect(() => {
    if (!speed) return;
    // Thirty in a second are three at a time: not all at once, and not a timer for each.
    const every = speed > 3 ? 100 : 1000;
    const timer = setInterval(() => made.change(speed / (1000 / every)), every);
    return () => clearInterval(timer);
  });
  // For the script.
  Object.assign(window, { made, sessions });
</script>

{#snippet numbers(project: number)}<Numbers projects={[project]} />{/snippet}
{#snippet groupNumbers(_group: string, projects: readonly Project[])}<Numbers projects={projects.map((one) => one.id)} />{/snippet}

{#snippet waiting()}<SessionRows {rows} markOf={sessions.markOf} open={worksOpen} setOpen={(open) => (worksOpen = open)} go={made.goTo} chipOf={made.more ? made.chipOf : undefined} />{/snippet}

<nav {@attach (place) => (lookSwitch(place), formsSwitch(place))}>
  <label>Списъкът: <select data-do="above" bind:value={above}>
    <option value="today">Както сега</option><option value="sessions">С чакащите отгоре</option>
  </select></label>
  <button data-control="quiet" data-do="asks" onclick={() => made.turn("works", "waits")}>Една сесия пита</button>
  <button data-control="quiet" data-do="answer" onclick={() => made.turn("waits", "works")}>Отговорено е на първата</button>
  <button data-control="quiet" data-do="ends" onclick={() => made.turn("works", "over")}>Една приключва</button>
  <label>Проекти: <select data-do="count" bind:value={count} onchange={() => made.use(count)}>
    <option value={5}>5 с девет сесии</option><option value={12}>12</option><option value={60}>60 в осем групи</option><option value={300}>300</option>
  </select></label>
  <label>Числата: <select data-do="speed" bind:value={speed}>
    <option value={0}>стоят</option><option value={1}>едно в секунда</option><option value={30}>30 в секунда</option>
  </select></label>
  <label>Групите: <select data-do="groups" value={made.shut ? "folded" : "open"} onchange={(e) => made.foldAll(e.currentTarget.value === "folded")}>
    <option value="open">отворени</option><option value="folded">сгънати</option>
  </select></label>
  <label>Ширина: <input type="range" data-do="width" min="180" max="420" bind:value={width} /> {width}</label>
</nav>
<main>
  <aside style:width="{width}px">
    {#key made.round}
    <ProjectsPanel projects={made.shown} folded={made.folded} {numbers} above={above === "sessions" ? waiting : undefined} groupNumbers={made.sums ? groupNumbers : undefined} {...made.host} moveFavourite={made.orders ? made.host.moveFavourite : undefined} />
    {/key}
  </aside>
  <article>
    <h2>{front ? front.name : "Никой проект не е отпред"}</h2>
    <p>Тук в програмата са сесиите и файловете му. Всички проекти в този прозорец са измислени.</p>
    <h3>Какво щеше да чуе прозорецът</h3>
    <p data-is="told">{made.told.at(-1) ?? "Още нищо. Натисни сесия горе вляво или проект в списъка."}</p>
    <ol reversed>
      {#each made.told.slice(-12, -1).toReversed() as one, n (made.told.length - n)}<li>{one}</li>{/each}
    </ol>
    <label><input type="checkbox" data-do="refuses" bind:checked={made.refuses} /> Прозорецът отказва всичко</label>
    <label><input type="checkbox" data-do="slow" bind:checked={made.slow} /> Прозорецът се бави</label>
  </article>
</main>

<style>
  :global(#app) {
    display: flex;
    flex-direction: column;
  }

  nav {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 14px;
    padding: 6px 10px;
    border-bottom: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    font-size: 13px;
  }

  nav :global(select) {
    padding: 1px 5px;
    border: 1px solid var(--line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 5px;
    background: var(--card, light-dark(#ffffff, #1f1f1f));
    color: inherit;
  }

  nav label {
    display: flex;
    align-items: center;
    gap: 5px;
  }

  main {
    display: flex;
    flex: 1;
    min-height: 0;
  }

  aside {
    flex: none;
    border-right: 1px solid var(--side-line, light-dark(#e5e5e5, #2b2b2b));
  }

  article {
    flex: 1;
    min-width: 0;
    padding: 12px 18px;
    overflow: auto;
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  article label {
    display: block;
  }

  h2,
  h3 {
    margin: 0 0 6px;
    font-size: 1.15em;
    overflow-wrap: anywhere;
  }

  h3 {
    margin-top: 18px;
    font-size: 1em;
  }

  p {
    margin: 0 0 6px;
  }

  [data-is="told"] {
    padding: 6px 10px;
    border: 1px solid var(--line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 6px;
  }

  ol {
    margin: 0 0 12px;
    color: var(--soft, light-dark(#616161, #a6a6a6));
    font-size: 13px;
  }
</style>
