<!-- „Отделни копия“ of a project: whether they are offered, what goes into them, and the list of those that are there.
  Nothing is removed by itself, and no file of the project is changed without the list that stands before the press. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { named, sizeOf } from "../versions/versions";
  import { hourOf } from "../versions/words";
  import { beforeRemoving, type Copy } from "./copies";
  import { CopiesDesk } from "./desk.svelte";
  import Take from "./Take.svelte";
  import { K } from "./words";

  interface Given {
    project: { number: number; name: string };
    back: { words: string; go: () => void };
    /** The sessions that work in the project itself: a text can go into the field of each. He sends it. */
    sessions: { id: string; name: string }[];
    give: (session: string, text: string) => unknown;
    toVersions: () => void;
  }
  let { project, back, sessions, give, toVersions }: Given = $props();

  // svelte-ignore state_referenced_locally: the page is made anew for another project
  const desk = new CopiesDesk(project.number);
  const busy = $derived(!!desk.doing);
  let forgets = $state<number | null>(null);

  onMount(() => {
    void desk.read();
    void desk.readChoice();
  });

  const progress = $derived(desk.step ? K.compares(sizeOf(desk.step.done), sizeOf(desk.step.all)) : K.begins);

  function turn(path: string, on: boolean) {
    const { with: files } = desk.chosen!;
    void desk.choose(desk.chosen!.on, on ? [...files, path] : files.filter((one) => one !== path));
  }
  /** Also one that is chosen and is not there now: else he could not take it out. */
  const offered = $derived(desk.chosen ? [...new Set([...desk.chosen.offered.map((one) => one.path), ...desk.chosen.with])] : []);
  async function compare(copy: Copy) {
    await desk.compare(copy);
    await tick();
    document.querySelector<HTMLElement>(".copies [data-what=before-taking] h2")?.focus();
  }
  /** While files come into the project nothing else in the window can be pressed. */
  const modal = (dialog: HTMLDialogElement) => {
    dialog.showModal();
    return () => dialog.close();
  };
</script>

{#snippet going(words: string)}
  <p role="status">{words}</p>
  <progress max={desk.step?.all || 1} value={desk.step ? desk.step.done : undefined} aria-label={words}></progress>
{/snippet}

<div class="page copies" data-what="copies">
  <header>
    <button data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{K.title(project.name)}</h1>
    <p class="soft">{K.about}</p>
  </header>

  {#if desk.failed}<p class="bad" role="alert" data-what="not-read">{desk.failed}</p>{/if}
  {#if desk.said}<p class={{ bad: desk.said.bad }} role={desk.said.bad ? "alert" : "status"} data-said>{desk.said.words}</p>{/if}

  {#if desk.went}
    {const { went, name } = $derived(desk.went)}
    <section class="block" role="status" data-what="went">
      <p><strong>{K.went(name)}</strong> {K.counts(went.changed, went.gone, went.come)}</p>
      <div class="row">
        <button data-control="quiet" data-do="undo" onclick={toVersions}>{K.undo}</button>
        {#each sessions as one (one.id)}
          <button data-control="quiet" data-do="tell" data-session-to={one.id} onclick={() => give(one.id, K.toSession(name))}>{K.tell(one.name)}</button>
        {/each}
      </div>
    </section>
  {/if}

  {#if desk.doing === "compare" || desk.doing === "look"}
    <section class="block" data-what="progress">
      {@render going(progress)}
      <div class="row"><button data-control="quiet" data-do="stop" onclick={desk.stop}>{K.stop}</button></div>
    </section>
  {:else if desk.from}
    <Take {desk} {give} />
  {:else}
    {#if desk.chosen}
      {const now = $derived(desk.chosen)}
      <section class="block" data-what="choice">
        <label><input type="checkbox" data-do="on" checked={now.on} disabled={busy} onchange={(e) => desk.choose(e.currentTarget.checked, now.with)} /> {K.on}</label>
        <p class="soft">{K.onAbout}</p>
        <p class="soft" data-what="trial">{K.trial}</p>
        {#if now.on && offered.length}
          <fieldset disabled={busy}>
            <legend>{K.with}</legend>
            <p class="soft">{K.withAbout}</p>
            {#each offered as path (path)}
              <label><input type="checkbox" data-with={path} checked={now.with.includes(path)} onchange={(e) => turn(path, e.currentTarget.checked)} /> {path}</label>
            {/each}
            {#if now.with.length}<p class="warn" data-what="same-data">{K.sameData} {K.stays}</p>{/if}
          </fieldset>
        {/if}
      </section>
    {/if}

    {#if desk.copies}
      <h2>{K.list}</h2>
      {#if desk.copies.length}
        <ul class="all">
          {#each desk.copies as one (one.number)}
            {const size = $derived(desk.sizes.get(one.number))}
            <li data-copy={one.number} data-session={one.session}>
              <p><strong>{K.ofSession(one.sessionName ?? one.name)}</strong></p>
              <p class="soft">
                {hourOf(one.number * 1000)}{#if size !== undefined}{" · "}{K.size(sizeOf(size))}{/if}
                {#if one.folder === null}{K.removed}{:else if one.session === null}{K.noSession}{/if}
              </p>
              <div class="row">
                <button data-control="main" data-do="compare" disabled={busy} onclick={() => compare(one)}>{K.take}</button>
                {#if one.folder === null}
                  <button data-control="quiet" data-do="forget" disabled={busy} onclick={() => (forgets = one.number)}>{K.forget}</button>
                {:else}
                  {#if size === undefined}<button data-control="quiet" data-do="size" onclick={() => desk.size(one.number)}>{K.howLarge}</button>{/if}
                  <button data-control="quiet" data-do="remove" disabled={busy} onclick={() => desk.askRemove(one)}>{K.remove}</button>
                {/if}
              </div>
              {#if desk.away?.copy === one.number}
                <div data-what="sure">
                  {#if desk.away.isNew}<p class="warn" role="alert">{K.otherNow}</p>{/if}
                  {#each beforeRemoving(desk.away.read) as line (line)}<p>{line}</p>{/each}
                  <div class="row">
                    <button data-control="main" data-do="remove-yes" disabled={busy || desk.unread.is} onclick={() => desk.remove()}>{K.removeYes}</button>
                    <button data-control="quiet" data-do="remove-no" disabled={busy} onclick={() => (desk.away = null)}>{K.cancel}</button>
                  </div>
                </div>
              {/if}
              {#if forgets === one.number}
                <div data-what="sure">
                  <p>{K.forgetSure}</p>
                  <div class="row">
                    <button data-control="main" data-do="forget-yes" disabled={busy} onclick={() => ((forgets = null), desk.forget(one.number))}>{K.forgetYes}</button>
                    <button data-control="quiet" data-do="forget-no" onclick={() => (forgets = null)}>{K.cancel}</button>
                  </div>
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      {:else}
        <p data-what="empty">{desk.chosen?.on ? K.noneYet : K.none}</p>
      {/if}
      {#if desk.damaged.length}<p class="bad" data-what="damaged">{K.damaged(named(desk.damaged))}</p>{/if}
    {/if}
  {/if}
</div>

{#if desk.doing === "take"}
  <dialog {@attach modal} oncancel={(e) => e.preventDefault()} data-what="taking">{@render going(K.takes)}</dialog>
{/if}

<style>
  .copies {
    max-width: 980px;
    margin: 0 auto;
    padding: 24px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-content: start;
    gap: 14px;
  }
  header {
    display: grid;
    justify-items: start;
    gap: 6px;
  }
  h1,
  h2,
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  h1 {
    font-size: 24px;
    font-weight: 600;
  }
  h2 {
    font-size: 16px;
    font-weight: 600;
  }
  .block,
  .all li {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    padding: 12px 14px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  .all {
    display: grid;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  fieldset {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    border: 0;
  }
  legend {
    padding: 0;
    font-weight: 600;
  }
  label {
    overflow-wrap: anywhere;
  }
  progress {
    width: 100%;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
  .warn {
    padding-inline-start: 10px;
    border-inline-start: 3px solid var(--wait);
  }
</style>
