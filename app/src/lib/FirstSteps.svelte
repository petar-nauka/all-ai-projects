<!-- „Първи стъпки“: what stands between a new computer and a first session, all of it in sight. Each step can
  be passed over. It starts and installs nothing; the login is in the session itself. -->
<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import type { Client, Project } from "./desk";
  import { clientsHere, isHere, type Tool, TOOLS, type Here } from "./firstSteps";
  import { F } from "./firstWords";

  interface Props {
    /** The one in which the session will be; null while there is none. */
    project: Pick<Project, "name" | "folder"> | null;
    look: () => Promise<Here[]>;
    /** The page of a program, in the browser. */
    page: (address: string) => Promise<unknown>;
    add: () => void;
    bring: () => void;
    /** Answers with what is wrong, or with nothing. */
    begin: (program: Client | "terminal") => Promise<string>;
    problem?: string;
    /** Only when it was opened by its button: there is somewhere to go back to. */
    back?: { words: string; go: () => void };
    others?: Snippet;
  }
  let { project, look, page, add, bring, begin, problem = "", back, others }: Props = $props();

  let here = $state.raw<Here[] | null>(null);
  let wrong = $state("");
  let looking = $state(false);
  let working = $state(false);
  let all = $state(false);
  let wanted = $state<Exclude<Tool, "git"> | null>(null);

  const found = $derived(clientsHere(here));
  /** What was chosen can go from the computer while the page is open. */
  const client = $derived(wanted && found.includes(wanted) ? wanted : found[0]);
  const next = $derived(!found.length ? "programs" : project ? "session" : "project");
  const first = $derived(project ? F.noProgram : found.length ? F.noFolder : F.neither);

  /** Also when the window comes to the front: something may have been installed meanwhile. */
  async function check() {
    if (looking) return;
    looking = true;
    try {
      here = await look();
      wrong = "";
    } catch (e) {
      wrong = String(e);
    } finally {
      looking = false;
    }
  }
  onMount(() => void check());

  async function does(work: () => Promise<unknown>) {
    if (working) return;
    working = true;
    wrong = "";
    try {
      wrong = String((await work()) ?? "");
    } catch (e) {
      wrong = String(e);
    } finally {
      working = false;
    }
  }
  const problemOf = (id: string) => here?.find((one) => one.what === id)?.problem;
</script>

<svelte:window onfocus={() => void check()} />

{#snippet step(id: string, n: number, title: string, done: boolean, inside: Snippet)}
  <li data-step={id} class={{ done, now: next === id }} aria-current={next === id ? "step" : undefined}>
    <span class="number" aria-hidden="true">{done ? "✓" : n}</span>
    <section aria-labelledby={`step-${id}`}>
      <h2 id={`step-${id}`}>{title}{#if done}<span class="read">, {F.done}</span>{/if}</h2>
      {@render inside()}
    </section>
  </li>
{/snippet}

<div class="first" data-what="first-steps">
  {#if back}<button class="back" data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>{/if}
  <header>
    <h1>{F.title}</h1>
    {@render others?.()}
  </header>
  <p>{F.lead}</p>
  {#if problem || wrong}<p class="problem" role="alert">{problem || wrong}</p>{/if}
  <ol>
    {@render step("programs", 1, F.programs, found.length > 0, programs)}
    {@render step("project", 2, F.project, project !== null, ofProject)}
    {@render step("session", 3, F.session, false, session)}
  </ol>
</div>

{#snippet programs()}
  {#if found.length && !all}
    <div class="row" data-what="short">
      {#each TOOLS as { id, name } (id)}
        {#if isHere(here, id)}<span class="good">✓ {name}</span>{:else}<span class="soft">{F.not(name)}</span>{/if}
      {/each}
      <button data-control="quiet" data-do="all" onclick={() => (all = true)}>{F.all}</button>
    </div>
  {:else}
    <p class="soft">{F.needs}</p>
    <ul>
      {#each TOOLS as { id, name, page: address } (id)}
        <li data-tool={id}>
          <b>{name}</b>
          <span role="status" class={isHere(here, id) ? "good" : here && id !== "git" ? "wait" : "soft"}>
            {here ? (problemOf(id) ?? (isHere(here, id) ? F.found : F.notFound)) : wrong ? "" : F.looking}
          </span>
          {#if here && !isHere(here, id)}
            <button data-control="quiet" data-do="how" aria-label={F.howOf(name)} onclick={() => does(() => page(address))}>{F.how} <span aria-hidden="true">↗</span></button>
          {/if}
          <span class="soft about">{F.about[id]}</span>
        </li>
      {/each}
    </ul>
    {#if TOOLS.some(({ id }) => !isHere(here, id))}<p class="soft">{F.page}</p>{/if}
    <div class="row"><button data-control="quiet" data-do="again" disabled={looking} onclick={check}>{F.again}</button></div>
  {/if}
{/snippet}

{#snippet ofProject()}
  {#if project}
    <div class="row">
      <b>{project.name}</b>
      <span class="soft folder">{project.folder}</span>
      <button data-control="quiet" id="add" onclick={add}>{F.other}</button>
    </div>
  {:else}
    <p class="soft">{F.what}</p>
    <div class="row">
      <button data-control={next === "project" ? "main" : "quiet"} id="add" onclick={add}>{F.pick}</button>
      <button data-control="quiet" id="bring" onclick={bring}>{F.bring}</button>
    </div>
  {/if}
{/snippet}

{#snippet session()}
  {#if project && client}
    <fieldset disabled={working}>
      <legend class="read">{F.program}</legend>
      {#each TOOLS as { id, name } (id)}
        {#if id !== "git"}
          <label class={{ soft: !found.includes(id) }}>
            <input type="radio" name="first-program" value={id} checked={id === client} disabled={!found.includes(id)} onchange={() => (wanted = id)} />
            {name}
          </label>
        {/if}
      {/each}
    </fieldset>
    <p class="soft">{F.comes}</p>
  {:else}
    <p class="soft" data-what="needs">{first}</p>
  {/if}
  {#if project}
    <div class="row">
      {#if client}<button data-control="main" data-do="open" disabled={working} onclick={() => does(() => begin(client))}>{F.open}</button>{/if}
      <button data-control="quiet" data-do="terminal" disabled={working} onclick={() => does(() => begin("terminal"))}>{F.terminal}</button>
    </div>
  {/if}
{/snippet}

<style>
  .first {
    height: 100%;
    max-width: 808px;
    margin: 0 auto;
    padding: 16px 24px;
    display: grid;
    align-content: start;
    gap: 12px;
    overflow: auto;
  }
  .back {
    justify-self: start;
  }
  header,
  .row,
  fieldset {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
  }
  .row > :global(span),
  .row > b {
    margin-right: 8px;
  }
  h1 {
    margin: 0 auto 0 0;
    font-size: 18px;
    font-weight: 600;
  }
  h2 {
    margin: 2px 0 0;
    font-size: 14px;
    font-weight: 600;
  }
  p,
  ol,
  ul,
  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
    list-style: none;
  }
  ol {
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  ol > li {
    display: grid;
    grid-template-columns: 28px minmax(0, 1fr);
    gap: 12px;
    padding: 14px 16px;
  }
  li + li,
  ul > li {
    border-top: 1px solid var(--line);
  }
  section {
    display: grid;
    gap: 8px;
  }
  .number {
    width: 26px;
    height: 26px;
    display: grid;
    place-items: center;
    border: 1.5px solid var(--soft);
    border-radius: 50%;
    color: var(--soft);
    font-size: 13px;
    font-weight: 600;
  }
  .now > .number {
    border-color: var(--accent);
    color: var(--accent);
  }
  .done > .number {
    border-color: var(--good);
    color: var(--good);
  }
  ul > li {
    display: grid;
    grid-template-columns: 110px minmax(0, 1fr) auto;
    align-items: center;
    gap: 2px 12px;
    padding: 7px 0;
  }
  .about {
    grid-column: 2 / -1;
    grid-row: 2;
  }
  label {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-right: 10px;
  }
  .folder {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .good {
    color: var(--good);
  }
  .wait {
    color: var(--wait);
  }
  .problem {
    padding: 10px 14px;
    border: 1px solid var(--bad);
    border-radius: var(--f-note-corner);
    color: var(--bad);
  }
  /* For a reader of the screen alone. */
  .read {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
