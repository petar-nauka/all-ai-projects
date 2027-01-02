<script lang="ts">
  import { onDestroy, tick } from "svelte";
  // What a client may take as something of its own: the rules and the words of the tasks panel.
  import { look, type Mark } from "../../tasks/src/marks";
  import { linesWords, markWords, W as OF_TASKS, withMarks } from "../../tasks/src/words";
  import type { Doc } from "./docs.svelte";
  import { excerptWaits } from "./giving";
  import type { ProjectFiles, Recipient } from "./index";
  import { offered } from "./recipient";
  import Recipients from "./Recipients.svelte";
  import { W } from "./words";

  interface Given {
    /** Who got the last one: it is offered again. */
    files: Pick<ProjectFiles, "recipient">;
    recipients: Recipient[];
    part: { doc: Pick<Doc, "unsaved">; text: string; dropped: number };
    /** What it is, where it is no excerpt. */
    title?: string;
    /** Files that hold keys by custom, by their names: said before the press. */
    keys?: string[];
    /** Answers why the window did not take it, or `null`. */
    hand: (to: Recipient, text: string) => Promise<string | null>;
    close: () => void;
  }
  let { files, recipients, part, title = W.excerpt.title, keys = [], hand, close }: Given = $props();

  /** Signs. About five pages: from here on it is better to name the file to the session. */
  const LONG = 10_000;
  /** So many different places are named above the text; in the text all are framed. */
  const NAMED = 100;

  // Only what is here when the window opens: a session that comes or goes changes no choice.
  // svelte-ignore state_referenced_locally
  let chosen = $state(offered(recipients, files.recipient));
  // svelte-ignore state_referenced_locally
  let text = $state(part.text);
  let sending = $state(false);
  let refused = $state("");
  let here = true;
  onDestroy(() => (here = false));
  const to = $derived(recipients.find((r) => r.id === chosen));
  const long = $derived(text.length > LONG);

  const program = $derived(to?.program ?? "");
  const looked = $derived(look(text, program));
  /** The same thing in several places is said once, with its lines. */
  const said = $derived(
    [...Map.groupBy(looked.marks, (mark) => `${mark.kind} ${mark.text}`).values()].map((all) => ({ mark: all[0]!, lines: all.map((one) => one.line) })),
  );
  const words = (mark: Mark) => markWords(mark, program);
  const found = $derived(looked.marks.length + looked.signs > 0);
  /** A field cannot frame a part of its text. So what has something to frame is shown first and
   * changed after a press; a field that is in use stays, whatever is typed into it. */
  let editing = $state(false);
  let field = $state<HTMLTextAreaElement>();
  async function edit() {
    editing = true;
    await tick();
    field?.focus();
    field?.setSelectionRange(0, 0);
    field?.scrollTo(0, 0);
  }

  async function send() {
    if (!to || sending) return;
    sending = true;
    refused = "";
    const { id } = to;
    const why = await hand(to, text);
    if (why === null) files.recipient = id;
    if (!here) return; // closed meanwhile; the editor says what became of it
    sending = false;
    if (why === null) close();
    else refused = why;
  }
</script>

{#snippet signs(names: string, hidden: string)}<span class="sign" title={OF_TASKS.signTitle} data-sign={names}><span>{hidden}</span></span>{/snippet}

<dialog {@attach (d) => d.showModal()} oncancel={close} aria-label={title}>
  <h2>{title}</h2>
  <Recipients {recipients} bind:chosen nobody={W.excerpt.nobody} />

  {#if keys.length}
    <p class="note" data-note="keys">
      {W.excerpt.keys(keys.join(", "))}
    </p>
  {/if}
  {#if part.doc.unsaved}
    <p class="note" data-note="unsaved">
      {W.excerpt.unsaved}
    </p>
  {/if}
  {#if part.dropped}
    <p class="note" data-note="dropped">
      {W.excerpt.dropped(part.dropped)}
    </p>
  {/if}

  {#if found && to && !program}
    <p class="note" data-note="program">
      {W.excerpt.noProgram}
    </p>
  {/if}
  {#if said.length}
    <p class="hint">{OF_TASKS.marksHint} {W.excerpt.linesFrom}</p>
    <ul data-is="marks">
      {#each said.slice(0, NAMED) as { mark, lines }, n (n)}
        <li data-kind={mark.kind} data-known={mark.known}>
          <mark class={{ known: mark.known }}>{mark.text.length > 60 ? `${mark.text.slice(0, 60)}…` : mark.text}</mark>
          ({linesWords(lines)}): {words(mark)}
        </li>
      {/each}
      {#if said.length > NAMED}<li data-is="more">{W.excerpt.more(said.length - NAMED)}</li>{/if}
    </ul>
  {/if}
  {#if looked.signs}<p class="hint" data-is="signs">{OF_TASKS.signsHint}</p>{/if}

  {#if found && !editing}
    <p class="exact">
      {excerptWaits()}
      <button data-control="quiet" data-do="edit" onclick={edit}>{W.excerpt.edit}</button>
    </p>
    <!-- Its content is the text and nothing else: the frames and the names of signs are drawn. -->
    <pre data-is="text">{#each looked.pieces as { text: piece, mark, sign }, n (n)}{#if mark !== null}<mark
          class={{ known: looked.marks[mark]!.known }}
          title={words(looked.marks[mark]!)}>{#if sign}{@render signs(sign, piece)}{:else}{piece}{/if}</mark>{:else if sign}{@render signs(sign, piece)}{:else}{piece}{/if}{/each}</pre>
  {:else}
    <p class="exact">
      <label for="excerpt">{excerptWaits()} {W.excerpt.canEdit}</label>
      {#if found}<button data-control="quiet" data-do="look" onclick={() => (editing = false)}>{W.excerpt.look}</button>{/if}
    </p>
    <textarea id="excerpt" bind:this={field} bind:value={text} onfocus={() => (editing = true)} spellcheck="false" rows="12"></textarea>
  {/if}
  <p class={["length", { long }]} data-length>
    {long ? W.excerpt.long(text.length) : W.excerpt.length(text.length)}
  </p>

  {#if refused}<p class="bad" role="alert">{W.excerpt.refused(refused)}</p>{/if}
  <div class="ways">
    <button data-control="main" data-do="hand" disabled={!to || sending || !text.trim()} onclick={send}>
      {sending ? W.excerpt.sending : withMarks(W.excerpt.send, looked.marks.length, looked.signs)}
    </button>
    <button data-control="quiet" data-do="cancel" onclick={close}>{sending ? W.excerpt.close : W.excerpt.cancel}</button>
  </div>
</dialog>

<style>
  dialog {
    width: min(720px, 92vw);
    padding: 16px 20px;
    border: 1px solid var(--float-line, var(--line));
    border-radius: 10px;
    color: var(--text);
    background: var(--float, var(--card));
    box-shadow: 0 4px 16px var(--shadow, transparent);
  }
  dialog::backdrop {
    background: var(--shadow, #0003);
  }
  h2 {
    margin: 0 0 10px;
    font-size: 18px;
  }
  .exact,
  .length {
    font-size: 13px;
    color: var(--soft);
  }
  .note {
    margin: 0 0 10px;
    padding: 6px 12px;
    border-radius: 6px;
    background: var(--chosen);
    color: var(--on-chosen, inherit);
  }
  .exact {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 10px;
    margin: 0 0 4px;
  }
  .hint {
    margin: 0 0 6px;
    font-size: 13px;
  }
  ul {
    max-height: 132px;
    margin: 0 0 10px;
    padding-left: 1.3em;
    overflow: auto;
    overflow-wrap: anywhere;
    font-size: 13px;
  }
  /* What the client is known to do has a whole line, what is only possible a broken one. */
  mark {
    padding: 0 2px;
    border: 1px dashed var(--wait, light-dark(#855f00, #cca700));
    border-radius: 4px;
    background: none;
    color: inherit;
    font-weight: 600;
    box-decoration-break: clone;
  }
  mark.known {
    border-style: solid;
  }
  .sign {
    color: var(--bad);
    font-weight: 600;
    /* It turns nothing of what stands beside it. */
    unicode-bidi: isolate;
  }
  .sign::before {
    content: attr(data-sign);
  }
  .sign > span {
    font-size: 0;
  }
  textarea,
  pre {
    display: block;
    width: 100%;
    margin: 0;
    padding: 8px 10px;
    border: 1px solid var(--field-line, var(--line));
    border-radius: 6px;
    font: 13px/1.5 "Cascadia Mono", Consolas, monospace;
    color: var(--on-field, var(--text));
    background: var(--field, var(--page));
  }
  textarea {
    resize: vertical;
  }
  /* As high as the twelve rows of the field. */
  pre {
    max-height: 252px;
    overflow: auto;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .length {
    margin: 4px 0 12px;
  }
  .long,
  .bad {
    color: var(--bad);
  }
  .bad {
    margin: 0 0 10px;
  }
  /* The button says how much is marked, so it stays in sight also where the rest is scrolled. */
  .ways {
    position: sticky;
    bottom: -16px;
    display: flex;
    gap: var(--control-space);
    margin: 0 -20px -16px;
    padding: 6px 20px 16px;
    background: var(--float, var(--card));
  }
</style>
