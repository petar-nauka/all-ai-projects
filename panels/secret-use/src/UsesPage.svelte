<!-- The page of the uses: which session worked with which secret, when and with which command, what
  runs and is allowed now, what was refused, and the text that a session gets at its start.
  The corner over it has only the question. -->
<script lang="ts">
  import { tick } from "svelte";
  import * as bridge from "./bridge";
  import type { Kept, Permission } from "./bridge";
  import Command from "./Command.svelte";
  import { told } from "./now.svelte";
  import { allowedWords, endWords, namesWords, permissionWords, plainPieces, shortCommand, troubleWords, usedWords, W, when } from "./words";

  type Props = {
    /** The sessions that he can choose between, and what one of them is told at its start: the window makes
     * it. Null: that one cannot ask. */
    sessions: { id: number; name: string }[];
    tells: (session: number) => Promise<string | null>;
    /** The way to where he came from, when the page is one of a window. */
    back?: { words: string; go: () => void };
    /** He comes for that text: it is open, whatever is in the list. */
    line?: boolean;
  };
  let { sessions, tells, back, line = false }: Props = $props();

  const MANY = 50;
  let count = $state(MANY);
  let kept = $state.raw<Kept>();
  let trouble = $state("");
  /** Whose text is shown, and the text. */
  // svelte-ignore state_referenced_locally
  let whose = $state(sessions[0]?.id);
  let text = $state.raw<string | null>();
  /** Until he opens or folds it himself. */
  // svelte-ignore state_referenced_locally
  let how = $state<boolean | undefined>(line || undefined);
  told.begin();

  let asked = 0;
  async function load(many: number) {
    const mine = ++asked;
    const [now, why] = await bridge.uses(many).then((kept) => [kept, ""] as const, (why) => [undefined, troubleWords(why)] as const);
    // An answer that a later one has passed is an old one.
    if (mine !== asked) return;
    how ??= now && !now.past.length;
    const at = document.activeElement as HTMLElement | null;
    [kept, trouble] = [now, why];
    await tick();
    // A row that went to another place in the list has lost the keyboard on its way.
    if (at?.isConnected && document.activeElement === document.body) at.focus({ preventScroll: true });
  }
  // Again when something was asked, answered, begun or ended.
  $effect(() => {
    void told.now;
    void load(count);
  });

  /** What he has not read, and for as long as it lasts that a session may not ask. */
  const notes = $derived(told.now.notes.filter((note) => note.closed || !note.read));
  const letGo = (one: Permission) => bridge.takeBack(one.session, [one.secret]).then(() => load(count));
  /** The button goes away with the command, so the keyboard goes to what stays of its row. */
  function stop(e: MouseEvent, number: number) {
    (e.currentTarget as Element).closest("li")?.querySelector("summary")?.focus();
    void bridge.stop(number);
  }
  $effect(() => {
    if (!how || whose === undefined) return;
    let here = true;
    text = undefined;
    void tells(whose).catch(() => null).then((now) => here && (text = now));
    return () => (here = false);
  });
</script>

<section class="uses" aria-label={W.page}>
  <header>
    {#if back}<div class="back"><button type="button" data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button></div>{/if}
    <h1>{W.page}</h1>
    <p class="soft">{W.what}</p>
  </header>

  <div class="all">
    <!-- Above the list, which is long. Open by itself while there is nothing in it. -->
    <details class="how" bind:open={how} data-how>
      <summary>{W.howTitle}</summary>
      <p>{W.howText}</p>
      <p>{W.howLater}</p>
      <p>{W.whoCan}</p>
      {#if sessions.length}
        <label>{W.whose} <select data-field="whose" bind:value={whose}>{#each sessions as one (one.id)}<option value={one.id}>{one.name}</option>{/each}</select></label>
        {#if text}<pre lang="en" data-line>{text}</pre>{:else if text === null}<p data-told-nothing>{W.toldNothing}</p>{/if}
      {/if}
    </details>

    {#if kept?.why}<div class="trouble" data-why><p>{kept.why}</p></div>{/if}

    {#if kept?.allowed.length || notes.length}
      <ul class="now" aria-label={W.now}>
        {#each kept?.allowed ?? [] as one (`${one.session} ${one.secret}`)}
          <li data-allowed={one.secret}>
            <p>{permissionWords(one)}</p>
            <button type="button" data-control="quiet" data-do="take-back" onclick={() => void letGo(one)}>{W.takeBack}</button>
          </li>
        {/each}
        {#each notes as note (`${note.names} ${note.session}`)}
          <li data-note={note.session} data-closed={note.closed || undefined}>
            <p>{note.words}</p>
            <div class="ways">
              {#if note.closed}<button type="button" data-control="quiet" data-do="again" onclick={() => void bridge.letAskAgain(note.session)}>{W.again}</button>{/if}
              {#if !note.read}<button type="button" data-control="quiet" data-do="read" onclick={() => void bridge.dismiss(note.session)}>{W.read}</button>{/if}
            </div>
          </li>
        {/each}
      </ul>
    {/if}

    {#if trouble}
      <div class="trouble" role="alert" data-trouble>
        <p>{W.notRead} ({trouble})</p>
        <button type="button" data-control="quiet" data-do="retry" onclick={() => void load(count)}>{W.retry}</button>
      </div>
    {:else if !kept}
      <p class="soft">{W.loading}</p>
    {:else if !kept.past.length}
      <p class="soft" data-empty>{W.empty}</p>
    {:else}
      <ul aria-label={W.page} data-past>
        {#each kept.past as one (one.number)}
          <li data-use={one.number}>
            <p><strong>{namesWords(one.secrets)}</strong> <small data-who>{usedWords(one)}</small></p>
            <time data-when datetime={new Date(one.at).toISOString()}>{when(one.at)}</time>
            <details>
              <summary><code data-short>{shortCommand(one.command)}</code></summary>
              <Command command={plainPieces(one.command)} />
            </details>
            <p class="soft end" data-end>{[allowedWords(one.allowed), endWords(one.end)].filter(Boolean).join(" ")}</p>
            {#if one.end === "runs"}<button type="button" data-control="quiet" data-do="stop" aria-label={`${W.stop}: ${shortCommand(one.command)}`} onclick={(e) => stop(e, one.number)}>{W.stop}</button>{/if}
          </li>
        {/each}
      </ul>
      {#if kept.more}<button type="button" data-control="quiet" data-do="older" onclick={() => (count += MANY)}>{W.older}</button>{/if}
    {/if}

  </div>
</section>

<style>
  .uses {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    font-size: 14px;
  }

  /* As wide as the other pages of the window. */
  header,
  .all {
    width: 100%;
    max-width: 1080px;
    margin: 0 auto;
  }

  header {
    padding: 24px 24px 12px;
    border-bottom: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  h1 {
    margin: 0 0 6px;
    font-size: 24px;
    font-weight: 600;
  }

  .back {
    margin-bottom: 8px;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .soft,
  small,
  time {
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }

  .all {
    flex: 1;
    min-height: 0;
    padding: 14px 24px 24px;
    overflow: auto;
  }

  ul {
    display: grid;
    gap: 8px;
    margin: 0 0 14px;
    padding: 0;
    list-style: none;
  }

  li,
  .how {
    padding: 10px 12px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-secret-use-note, 6px);
    corner-shape: var(--f-secret-use-curve, round);
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 3px 12px;
  }

  .now li {
    padding-block: 5px;
  }

  .ways {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 2px var(--control-space);
  }

  small,
  time {
    font-size: 0.93em;
  }

  time {
    font-variant-numeric: tabular-nums;
  }

  strong {
    font-weight: 600;
  }

  li details,
  .end {
    grid-column: 1 / -1;
    min-width: 0;
  }

  .end {
    font-size: 0.93em;
  }

  .end:has(+ button) {
    grid-column: 1;
  }

  summary {
    border-radius: 3px;
    cursor: pointer;
  }

  summary:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }

  summary code {
    font: 12.5px/1.5 Consolas, "Cascadia Mono", monospace;
    overflow-wrap: anywhere;
  }

  details:not([open]) summary {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .trouble p {
    margin-bottom: 6px;
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .how {
    margin-bottom: 14px;
  }

  .how p {
    margin-top: 6px;
  }

  pre {
    margin: 6px 0;
    padding: 6px 10px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-secret-use-word, 4px);
    corner-shape: var(--f-secret-use-curve, round);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: 12.5px/1.5 Consolas, "Cascadia Mono", monospace;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }
</style>
