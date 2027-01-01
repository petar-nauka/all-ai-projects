<!-- The page „Съобщения“: the texts of the user, in his order. What he has begun to write stays also when he
  looks at a session meanwhile. -->
<script lang="ts">
  import { tick } from "svelte";
  import { room } from "../room.svelte";
  import HourLine from "./HourLine.svelte";
  import { hours } from "./hours.svelte";
  import { inWords, messages } from "./messages.svelte";
  import type { Ready } from "./rules";
  import { M } from "./words";

  let { back }: { back: { words: string; go: () => void } } = $props();

  let page: HTMLElement;
  let problem = $state("");
  let removing = $state<number | null>(null);
  const draft = $derived(messages.draft);
  const off = $derived(!!messages.broken);
  const timed = $derived(room.projects.flatMap((project) => project.sessions.filter((s) => hours.all.has(s.id)).map((session) => ({ project, session }))));

  const focusOn = async (what: string) => {
    await tick();
    page.querySelector<HTMLElement>(what)?.focus();
  };

  async function keep(ready: Ready[]): Promise<boolean> {
    problem = "";
    try {
      await messages.keep(ready);
      return true;
    } catch (e) {
      problem = M.notKept(inWords(e));
      return false;
    }
  }

  function write(at: number | null) {
    [problem, removing] = ["", null];
    const { name, text, sends } = at === null ? { name: "", text: "", sends: true } : messages.ready[at]!;
    messages.draft = { at, name, text, sends };
    void focusOn("[data-field=name]");
  }

  async function save(e: SubmitEvent) {
    e.preventDefault();
    if (!draft) return;
    const { at, name, text, sends } = draft;
    problem = messages.fault(draft, at === null);
    if (problem) return;
    const one = { name: name.trim(), text, sends };
    const ready = at === null ? [...messages.ready, one] : messages.ready.with(at, one);
    if (!(await keep(ready))) return;
    messages.draft = null;
    void focusOn(`[data-message="${at ?? ready.length - 1}"] [data-do=change]`);
  }

  function leave() {
    const at = draft?.at ?? null;
    [messages.draft, problem] = [null, ""];
    void focusOn(at === null ? "[data-do=add]" : `[data-message="${at}"] [data-do=change]`);
  }

  async function move(at: number, by: 1 | -1) {
    const ready = [...messages.ready];
    [ready[at], ready[at + by]] = [ready[at + by]!, ready[at]!];
    if (!(await keep(ready))) return;
    const way = by === 1 ? "down" : "up";
    const end = at + by === (by === 1 ? ready.length - 1 : 0);
    void focusOn(`[data-message="${at + by}"] [data-do=${end ? "change" : way}]`);
  }

  async function remove(at: number) {
    removing = null;
    if (await keep(messages.ready.toSpliced(at, 1))) void focusOn("[data-do=add]");
  }

  async function aside() {
    problem = "";
    await messages.putAside().catch((e) => (problem = inWords(e)));
  }
</script>

{#snippet form()}
  {#if draft}
    <form onsubmit={save}>
      <label>{M.name}<input type="text" data-field="name" maxlength="80" autocomplete="off" bind:value={draft.name} /></label>
      <label>{M.text}<textarea rows="5" data-field="text" bind:value={draft.text}></textarea></label>
      <label class="tick"><input type="checkbox" data-field="sends" bind:checked={draft.sends} /> <span>{M.sends}<small>{M.sendsHint}</small></span></label>
      {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
      <div class="buttons">
        <button type="submit" data-control="main" data-do="save" disabled={off}>{M.save}</button>
        <button type="button" data-control="quiet" data-do="cancel" onclick={leave}>{M.cancel}</button>
      </div>
    </form>
  {/if}
{/snippet}

<section class="messages" aria-label={M.page} bind:this={page}>
  <header>
    <div><button type="button" data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button></div>
    <h1>{M.page}</h1>
    <p>{M.about}</p>
    <p class="soft">{M.clear}</p>
    {#if messages.broken}
      <div class="problem" role="alert" data-what="broken">
        <p>{M.broken(inWords(messages.broken))}</p>
        <button type="button" data-control="main" data-do="aside" onclick={aside}>{M.aside}</button>
      </div>
    {/if}
    {#if problem && !draft}<p class="problem" role="alert">{problem}</p>{/if}
  </header>

  {#if timed.length}
    <div data-what="hours">
      <h2>{M.hour.list}</h2>
      {#each timed as { project, session } (session.id)}<HourLine {project} {session} named />{/each}
    </div>
  {/if}
  {#if !off && !messages.ready.length}<p class="soft">{M.none}</p>{/if}
  {#if !off && messages.ready.length}
    <ul>
      {#each messages.ready as one, i (one)}
        <li data-message={i}>
          {#if draft?.at === i}
            {@render form()}
          {:else}
            <div class="says"><b>{one.name}</b><small>{one.sends ? M.sends : M.how.put}</small><p>{one.text}</p></div>
            <div class="buttons">
              <button type="button" data-control="quiet" data-do="change" aria-label={`${M.change}: ${one.name}`} disabled={!!draft} onclick={() => write(i)}>{M.change}</button>
              <button type="button" data-control="quiet" data-do="up" aria-label={`${M.up}: ${one.name}`} disabled={!!draft || i === 0} onclick={() => move(i, -1)}>{M.up}</button>
              <button type="button" data-control="quiet" data-do="down" aria-label={`${M.down}: ${one.name}`} disabled={!!draft || i === messages.ready.length - 1} onclick={() => move(i, 1)}>{M.down}</button>
              <button type="button" data-control="quiet" data-do="remove" aria-label={`${M.remove}: ${one.name}`} disabled={!!draft} onclick={() => ((removing = i), void focusOn("[data-do=remove-no]"))}>{M.remove}</button>
            </div>
            {#if removing === i}
              <div class="asks" role="group" aria-label={M.askRemove(one.name)}>
                <p>{M.askRemove(one.name)}</p>
                <button type="button" data-control="main" data-tone="danger" data-do="remove-yes" onclick={() => remove(i)}>{M.remove}</button>
                <button type="button" data-control="quiet" data-do="remove-no" onclick={() => ((removing = null), void focusOn(`[data-message="${i}"] [data-do=remove]`))}>{M.cancel}</button>
              </div>
            {/if}
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if draft && draft.at === null}
    <div class="new">{@render form()}</div>
  {:else}
    <div><button type="button" data-control="main" data-do="add" disabled={off || !!draft} onclick={() => write(null)}>{M.add}</button></div>
  {/if}
</section>

<style>
  .messages {
    display: grid;
    align-content: start;
    gap: 14px;
    max-width: 1080px;
    height: 100%;
    margin: 0 auto;
    padding: 24px;
    overflow: auto;
  }
  header,
  form {
    display: grid;
    gap: 8px;
  }
  h1 {
    margin: 0;
    font-size: 24px;
    font-weight: 600;
  }
  h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }
  p {
    margin: 0;
    max-width: 75ch;
    overflow-wrap: anywhere;
  }
  ul {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li,
  .new {
    display: grid;
    gap: 8px;
    padding: 10px 14px;
    border: 1px solid var(--line);
    border-radius: var(--f-small-corner);
    background: var(--card);
  }
  .says b {
    margin-right: 10px;
    font-weight: 600;
  }
  .says p {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    white-space: pre-line;
  }
  .buttons,
  .asks {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--control-space);
  }
  label {
    display: grid;
    gap: 3px;
  }
  .tick {
    grid-template-columns: auto 1fr;
    align-items: start;
    gap: 8px;
  }
  .tick small {
    display: block;
  }
  input[type="text"],
  textarea {
    padding: 5px 8px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-small-corner);
    background: var(--field);
    color: var(--on-field, inherit);
    font: inherit;
  }
  textarea {
    resize: vertical;
  }
  .soft,
  small {
    color: var(--soft);
  }
  .problem {
    color: var(--bad);
  }
</style>
