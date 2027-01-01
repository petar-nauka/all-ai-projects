<!-- The page „Идеи“: by project, what the program keeps and what stands in the file of the project,
  which is read anew each time. Nothing goes to a session but into its field, at his press. -->
<script lang="ts">
  import { onMount } from "svelte";
  import Menu, { type Item as Choice } from "../../projects/src/Menu.svelte";
  import IdeasFile from "./IdeasFile.svelte";
  import { type Fault, type Group, type IdeasDesk, type Project, type Row } from "./ideas.svelte.ts";
  import { faultWords, hourWords, W, whyWords } from "./words.ts";

  type Session = { id: string; name: string; about: string };
  type Props = {
    ideas: IdeasDesk;
    projects: Project[];
    /** Which project is shown; `undefined` is all of them, null is „Без проект“. */
    only: number | null | undefined;
    back: { words: string; go: () => void };
    /** The key that opens the field, as it is told; empty when it has none. */
    key: string;
    add: (project: number | null) => void;
    /** The running sessions that can take a text: of this project, or of all for an idea without one. */
    sessions: (project: number | null) => Session[];
    /** Puts the text in the field of the session and shows it. Throws why not. */
    give: (session: string, text: string) => Promise<void>;
    /** Opens the proposal for a task with this text. Answers with why it did not, or with nothing. */
    task: (project: number, text: string) => Promise<string>;
    openFile: (project: number, file: string) => void;
  };
  let { ideas, projects, only = $bindable(), back, key, add, sessions, give, task, openFile }: Props = $props();

  const ALL = "all";
  const NONE = "none";
  const groups = $derived(ideas.groups(projects, only));
  let now = $state(new Date());
  let menu = $state.raw<{ at: { x: number; y: number }; label: string; items: Choice[]; choose: (id: string) => void } | null>(null);
  let asks = $state.raw<Project | null>(null);
  let edits = $state<{ key: string; text: string } | null>(null);
  /** By the key of a row, or of a group, what was not done there. */
  let problem = $state.raw<{ at: string; words: string } | null>(null);
  let works = $state(false);

  const look = () => ((now = new Date()), void ideas.open());
  onMount(look);

  async function act(at: string, what: () => Promise<unknown>) {
    if (works) return;
    [works, problem] = [true, null];
    await what().catch((fault: unknown) => (problem = { at, words: faultWords(fault) }));
    works = false;
  }

  const under = (e: MouseEvent) => {
    const { left, bottom } = (e.currentTarget as HTMLElement).getBoundingClientRect();
    return { x: left, y: bottom + 2 };
  };

  function toSession(e: MouseEvent, row: Row) {
    const all = sessions(row.project);
    const project = projects.find((p) => p.id === row.project);
    if (!all.length) return void (problem = { at: row.key, words: project ? W.noSessions(project.name) : W.noSessionsAtAll });
    const choose = (id: string) =>
      act(row.key, async () => {
        await give(id, row.text);
        ideas.gave(row, all.find((one) => one.id === id)?.name ?? "");
      });
    menu = { at: under(e), label: W.toSession, items: all.map(({ id, name, about }) => ({ id, words: name, hint: about })), choose };
  }

  function move(e: MouseEvent, row: Row) {
    const items = projects.map(({ id, name }) => ({ id: `${id}`, words: name }));
    menu = { at: under(e), label: W.move, items, choose: (id) => act(row.key, () => ideas.moveTo(row.number!, Number(id))) };
  }

  function pick(id: string) {
    const { choose } = menu!;
    menu = null;
    choose(id);
  }

  const toTask = (row: Row) =>
    act(row.key, async () => {
      const words = await task(row.project!, row.text);
      if (words) problem = { at: row.key, words };
    });

  const remove = (row: Row) =>
    act(row.key, () =>
      ideas.remove(row).catch((fault: Fault) => {
        // What stands there now is another text than the one on the page.
        throw fault.kind === "changed" && row.number === null ? { kind: "changedInFile" } : fault;
      }),
    );

  function save(row: Row) {
    void act(row.key, async () => {
      await ideas.rewrite(row.number!, edits!.text);
      edits = null;
    });
  }

  const groupKey = (group: Group) => `g${group.project?.id ?? NONE}`;
  const whyNotRead = (why: unknown) => ((why as Fault)?.kind === "file" ? whyWords((why as Fault & { kind: "file" }).why) : faultWords(why).replace(/\.$/, ""));
  const nothing = $derived(!groups.some((group) => group.rows.length));
</script>

<!-- What he or a session has written in the file meanwhile. -->
<svelte:window onfocus={look} />

<section class="ideas" data-ideas="page" aria-busy={works}>
  <header>
    <button class="back" data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{W.page}</h1>
    <select
      aria-label={W.show}
      data-field="only"
      value={only === undefined ? ALL : only === null ? NONE : `${only}`}
      onchange={(e) => (only = e.currentTarget.value === ALL ? undefined : e.currentTarget.value === NONE ? null : Number(e.currentTarget.value))}
    >
      <option value={ALL}>{W.all}</option>
      {#each projects as project (project.id)}<option value={`${project.id}`}>{project.name}</option>{/each}
      <option value={NONE}>{W.none}</option>
    </select>
    <button data-control="main" data-do="new" onclick={() => add(only ?? null)}>{W.add}</button>
  </header>

  <div class="list">
    {#if ideas.fault}
      <p class="bad" role="alert">
        {faultWords(ideas.fault)}
        {#if ideas.fault.kind === "damaged"}
          <button data-control="quiet" data-do="aside" onclick={() => act("fault", () => ideas.putAside())}>{W.aside}</button> <span class="soft">{W.asideHint}</span>
        {/if}
      </p>
      {@render said("fault")}
    {:else if nothing}
      <p>{only === undefined ? (key ? W.emptyKey(key) : W.empty) : W.emptyHere}</p>
    {/if}
    {#if ideas.removed}
      <p role="status" data-what="removed">{W.removed} <button data-control="quiet" data-do="undo" onclick={() => act("undo", () => ideas.undo())}>{W.undo}</button></p>
    {/if}
    {@render said("undo")}

    {#each groups as group (groupKey(group))}
      <section data-group={group.project?.id ?? NONE}>
        <div class="head">
          <h2>{group.project?.name ?? W.none}</h2>
          <span class="soft">{group.file ?? W.onlyHere}</span>
          {#if group.project && group.file}
            <button data-control="quiet" data-do="open-file" onclick={() => openFile(group.project!.id, group.file!)}>{W.openFile}</button>
            <button data-control="quiet" data-do="stop" onclick={() => act(groupKey(group), () => ideas.keepHere(group.project!.id))}>{W.stop}</button>
          {:else if group.project && !ideas.fault}
            <button data-control="quiet" data-do="to-file" onclick={() => (asks = group.project)}>{W.toFile}</button>
          {/if}
        </div>
        {#if group.waits}
          <p class="bad" data-what="waits">
            {W.waits(group.waits, whyWords(group.why))}
            <button data-control="quiet" data-do="again" onclick={() => act(groupKey(group), () => ideas.again(group.project!.id))}>{W.again}</button>
          </p>
        {/if}
        {@render said(groupKey(group))}
        {#if group.read === "reading"}<p class="soft">{W.reading}</p>
        {:else if group.read && "why" in group.read}<p class="bad" data-what="not-read">{W.notRead(whyNotRead(group.read.why))}</p>{/if}
        <ul>
          {#each group.rows as row (row.key)}
            <li data-idea={row.number ?? "file"}>
              <time datetime={row.at.replace(" ", "T")}>{hourWords(row.at, now)}</time>
              <div class="one">
                {#if edits?.key === row.key}
                  <textarea aria-label={W.text} rows="2" bind:value={edits.text} {@attach (field) => field.focus()}></textarea>
                  <div class="actions">
                    <button data-control="main" data-do="save" onclick={() => save(row)}>{W.save}</button>
                    <button data-control="quiet" onclick={() => (edits = null)}>{W.cancel}</button>
                  </div>
                {:else}
                  <p class="text">{row.text}</p>
                  <div class="actions">
                    <button data-control="quiet" data-do="session" onclick={(e) => toSession(e, row)}>{W.toSession}</button>
                    {#if row.project !== null}<button data-control="quiet" data-do="task" onclick={() => toTask(row)}>{W.toTask}</button>{/if}
                    {#if row.number !== null}
                      <button data-control="quiet" data-do="change" disabled={row.goes} onclick={() => (edits = { key: row.key, text: row.text })}>{W.change}</button>
                      {#if projects.length}<button data-control="quiet" data-do="move" disabled={row.goes} onclick={(e) => move(e, row)}>{W.move}</button>{/if}
                    {/if}
                    <button data-control="quiet" data-do="remove" disabled={row.goes} onclick={() => remove(row)}>{W.remove}</button>
                  </div>
                {/if}
                {#if ideas.given.has(row.key)}
                  <p class="soft" data-what="given">
                    {W.given(ideas.given.get(row.key)!)} <button data-control="quiet" data-do="remove-given" disabled={row.goes} onclick={() => remove(row)}>{W.removeGiven}</button>
                  </p>
                {/if}
                {@render said(row.key)}
              </div>
            </li>
          {/each}
        </ul>
        {#if group.read && typeof group.read === "object" && "other" in group.read && group.read.other}<p class="soft" data-what="other">{W.other}</p>{/if}
      </section>
    {/each}
  </div>
</section>

{#snippet said(at: string)}
  {#if problem?.at === at}<p class="bad" role="alert">{problem.words}</p>{/if}
{/snippet}

{#if menu}
  <Menu {...menu} choose={pick} close={() => (menu = null)} />
{/if}
{#if asks}<IdeasFile {ideas} project={asks} close={() => (asks = null)} />{/if}

<style>
  .ideas {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    color: var(--text);
    font-size: 14px;
  }
  header,
  .list {
    width: 100%;
    max-width: 1080px;
    margin: 0 auto;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
    padding: 24px 24px 8px;
    border-bottom: 1px solid var(--line);
  }
  .back,
  h1 {
    flex-basis: 100%;
  }
  .back {
    text-align: left;
  }
  h1 {
    margin: 8px 0 4px;
    font-size: 24px;
    font-weight: 600;
  }
  header select {
    margin-right: auto;
  }
  select,
  textarea {
    border: 1px solid var(--field-line);
    border-radius: var(--f-ideas-field, 6px);
    background: var(--field);
    color: var(--on-field);
    font: inherit;
  }
  select {
    max-width: 320px;
    min-height: 26px;
    padding: 2px 6px;
  }
  textarea {
    field-sizing: content;
    width: 100%;
    max-height: 45vh;
    padding: 6px 8px;
    resize: none;
  }
  :is(textarea, select):focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }
  .list {
    flex: 1;
    min-height: 0;
    display: grid;
    align-content: start;
    gap: 18px;
    padding: 16px 24px;
    overflow: auto;
  }
  p,
  h2 {
    margin: 0;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
  }
  h2 {
    font-size: 16px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  ul {
    margin: 6px 0;
    padding: 0;
    list-style: none;
    border: 1px solid var(--line);
    border-radius: var(--f-ideas-note, 8px);
    background: var(--card);
  }
  ul:empty {
    display: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
    padding: 8px 12px;
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  time {
    flex: 0 0 104px;
    color: var(--soft);
  }
  .one {
    flex: 1 1 320px;
    min-width: 0;
    display: grid;
    gap: 4px;
  }
  .text {
    max-height: 16em;
    overflow: auto;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
  .soft {
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
</style>
