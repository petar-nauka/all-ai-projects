<!--
  „Маса“: several sessions of a project think in one file over one question of the user's, one after
  the other. It fills its parent, which must have a height. Whatever goes to a session goes
  through `host.handOver`, at the user's press.
-->
<script lang="ts">
  import { allow, type Project, type Told, type Trouble, type View, watch } from "./bridge";
  import NewTable from "./NewTable.svelte";
  import OpinionsForm from "./OpinionsForm.svelte";
  import OpinionsView from "./OpinionsView.svelte";
  import { O, overIn } from "./opinionWords";
  import { listOf, type Row as Question } from "./opinions";
  import { type Host, placeOf } from "./tables.svelte";
  import TableView from "./TableView.svelte";
  import { troubleWords, turnsWords, W } from "./words";

  let { project, ...host }: { project: number } & Host = $props();
  const place = $derived(placeOf(project));
  $effect(() => {
    const [mine, of] = [place, project];
    void mine.begin(host.kept && (() => host.kept!(of)));
  });
  $effect(() => {
    const [mine, of] = [place, project];
    if (mine.ready && host.keep) mine.keep((what) => host.keep!(of, what));
  });
  let about = $state.raw<{ of: number; it: Project }>();
  let view = $state.raw<{ of: string; it: View }>();
  let trouble = $state.raw<Trouble>();
  let problem = $state("");

  $effect(() => {
    const [mine, file] = [project, place.file];
    if (!place.ready) return;
    trouble = undefined;
    problem = "";
    return watch(mine, file, (told: Told) => {
      if ("project" in told) about = { of: mine, it: told.project };
      else if ("table" in told) [view, trouble] = [{ of: `${mine} ${file}`, it: told.table }, undefined];
      else trouble = told.trouble;
    });
  });
  let questions = $state.raw<{ of: number; rows: Question[]; unread: number }>({ of: 0, rows: [], unread: 0 });
  /** Again when one of them has moved, and when he comes back to the list. */
  const moved = $derived(questions.rows.map(({ id }) => { const one = host.opinions?.view(id); return one ? overIn(one) : ""; }).join());
  $effect(() => {
    const of = project;
    void [moved, place.asked, now];
    if (!host.opinions) return;
    let here = true;
    void listOf(of).then(([rows, unread]) => here && (questions = { of, rows, unread }), (why) => here && (problem = troubleWords(why)));
    return () => (here = false);
  });
  const asked = $derived(place.asked === null ? undefined : host.opinions?.view(place.asked));
  $effect(() => {
    const [mine, id] = [place, place.asked];
    // One that is gone, or was kept only while the program ran.
    if (id !== null && place.ready) void host.opinions?.look(id).catch((why) => mine.asked === id && ((mine.asked = null), (problem = troubleWords(why))));
  });
  const now = $derived(about?.of === project ? about.it : undefined);
  const table = $derived(!trouble && view?.of === `${project} ${place.file}` ? view.it : undefined);
</script>

<section class="tables" aria-label={W.tables}>
  <header>
    {#if place.file || place.making || place.asked !== null}
      <button data-control="quiet" data-do="back" onclick={() => Object.assign(place, { file: null, asked: null, making: false })}>{W.back}</button>
    {:else}
      <b>{W.tables}</b>
      <button data-control="main" data-do="new" disabled={!now} onclick={() => (place.making = true)}>{W.make}</button>
    {/if}
    {#if now?.allowed}
      <span class="soft right" data-is="allowed">{W.allowedNow}
        <button data-control="quiet" data-do="forbid" onclick={() => allow(project, false).catch((why) => (problem = troubleWords(why)))}>{W.makersOff}</button>
      </span>
    {/if}
  </header>
  {#if trouble || problem || place.problem}<p role="alert">{problem || (trouble ? troubleWords(trouble) : place.problem)}</p>{/if}
  {#if place.file}
    {#if table && now}{#key `${project} ${place.file}`}<TableView {project} view={table} about={now} {host} />{/key}{/if}
  {:else if place.asked !== null && host.opinions}
    {#if asked && now}{#key place.asked}<OpinionsView view={asked} about={now} {host} opinions={host.opinions} gone={() => (place.asked = null)} />{/key}{/if}
  {:else if place.making && now}
    <div class="scroll">
      {#key project}
        {#if host.opinions}
          <div class="new">
            <h2>{W.make}</h2>
            <fieldset>
              <legend>{O.how}</legend>
              <label class="way"><input type="radio" name="how" data-how="together" checked={!place.alone} onchange={() => (place.alone = false)} /> {O.together}</label>
              <label class="way"><input type="radio" name="how" data-how="alone" checked={place.alone} onchange={() => (place.alone = true)} /> {O.alone}</label>
            </fieldset>
            {#if place.alone}<OpinionsForm {project} about={now} {host} opinions={host.opinions} />{:else}<NewTable {project} about={now} {host} titled={false} />{/if}
          </div>
        {:else}
          <div class="new"><NewTable {project} about={now} {host} /></div>
        {/if}
      {/key}
    </div>
  {:else if now}
    <div class="scroll">
      {#if questions.of === project}
        {#each questions.rows as one (one.id)}
          <button class="row" data-question={one.id} onclick={() => (place.asked = one.id)}>
            <b>{one.title}</b>
            <span class="soft">{O.isAlone} · {one.open ? O.isOpen : O.came(one.over, one.asked)}</span>
          </button>
        {/each}
        {#if questions.unread}<p class="soft none">{O.unread(questions.unread)}</p>{/if}
      {/if}
      {#each now.tables as one (one.file)}
        <button class="row" data-table={one.file} onclick={() => (place.file = one.file)}>
          <b>{one.title}</b>
          <span class="soft">{one.file.slice(0, 10)} · {turnsWords(one.turns)}{one.closed ? ` · ${W.closed}` : one.waits ? ` · ${W.waits}` : ""}</span>
        </button>
      {:else}
        {#if questions.of !== project || !questions.rows.length}<p class="soft none">{W.none}</p>{/if}
      {/each}
    </div>
  {/if}
</section>

<style>
  /* The colours of the window by their names, and the same ones here in case it has none. */
  .tables {
    --l: var(--line, light-dark(#e5e5e5, #2b2b2b));
    --s: var(--soft, light-dark(#616161, #a6a6a6));
    --c: var(--card, light-dark(#ffffff, #1f1f1f));
    --a: var(--accent, light-dark(#005fb8, #4daafc));
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background: var(--c);
    color: var(--text, light-dark(#3b3b3b, #cccccc));
  }

  .tables > :global(:last-child) {
    flex: 1;
    min-height: 0;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
    padding: 6px 16px;
    border-bottom: 1px solid var(--l);
  }

  .right {
    margin-left: auto;
    font-size: 0.93em;
  }

  .scroll {
    overflow-y: auto;
    scrollbar-color: var(--f-table-scroll, auto);
  }

  .new {
    max-width: 720px;
    padding: 12px 16px;
  }

  .new h2 {
    margin: 0 0 8px;
    font-family: var(--f-table-title-family, inherit);
    font-size: 1.2em;
    font-weight: var(--f-table-title-weight, bold);
  }

  .new > fieldset {
    margin: 0 0 8px;
    padding: 0;
    border: 0;
  }

  .way {
    display: inline-block;
    margin-right: 16px;
    cursor: pointer;
  }

  .none {
    max-width: 60ch;
    padding: 12px 16px;
  }

  .row {
    display: block;
    width: 100%;
    padding: 7px 16px;
    border: 0;
    border-bottom: 1px solid var(--l);
    border-radius: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    overflow-wrap: anywhere;
    cursor: pointer;
  }

  .row b {
    display: block;
  }

  .row:hover {
    background: var(--hover, light-dark(#f2f2f2, #2a2d2e));
  }

  /* The same for all parts inside, and weaker than what each of them says for itself. */
  :global(:where(.tables) :where(input, select, textarea)) {
    border: 1px solid var(--field-line, var(--l));
    border-radius: var(--f-table-field, 6px);
    corner-shape: var(--f-table-curve, round);
    background: var(--field, var(--c));
    color: inherit;
    font: inherit;
  }

  :global(:where(.tables) :where(input)) {
    accent-color: var(--a);
  }

  :global(:where(.tables) :where(:focus-visible)) {
    outline: 2px solid var(--focus, var(--a));
    outline-offset: -1px;
  }

  :global(:where(.tables) :where(label)) {
    display: block;
    margin: 6px 0;
  }

  :global(:where(.tables) :where(textarea)) {
    display: block;
    width: 100%;
    min-height: 2.2em;
    padding: 4px 8px;
    resize: vertical;
  }

  :global(:where(.tables) :where(.actions)) {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--control-space);
    margin: 8px 0;
  }

  :global(:where(.tables) :where(.actions > [role="alert"])) {
    flex-basis: 100%;
  }

  :global(:where(.tables) :where(p)) {
    margin: 4px 0;
  }

  :global(:where(.tables) :where(.soft)) {
    color: var(--s);
  }

  :global(:where(.tables) :where([role="alert"]:not(section))) {
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .tables > [role="alert"] {
    padding: 0 16px;
  }
</style>
