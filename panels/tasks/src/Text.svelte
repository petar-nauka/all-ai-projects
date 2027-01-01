<!-- A text that goes to a session, whole and as it will arrive, with the one who gets it and
  with what its client may take for something else than words. -->
<script lang="ts">
  import type { Session } from "./bridge";
  import { look, type Mark } from "./marks";
  import { linesWords, markWords, sessionWords, troubleWords, W, withMarks } from "./words";

  /** `waits`: a newer text is on its way, and this one does not go. */
  type Props = { text: string; to: Session | undefined; hint: string; action: string; waits: boolean; refused?: string; give: (text: string) => Promise<void>; cancel: () => void };
  let { text, to, hint, action, waits, refused, give, cancel }: Props = $props();
  let busy = $state(false);
  let problem = $state("");

  const looked = $derived(look(text, to?.program ?? ""));
  const words = (mark: Mark) => markWords(mark, to?.program ?? "");
  /** The same thing in several places is said once, with its lines. */
  const said = $derived(
    [...Map.groupBy(looked.marks, (mark) => `${mark.kind} ${mark.text}`).values()].map((all) => ({ mark: all[0]!, lines: all.map((one) => one.line) })),
  );

  async function press() {
    busy = true;
    problem = "";
    // What stands here is what goes, also when the task has changed since.
    await give(text).catch((why) => (problem = troubleWords(why)));
    busy = false;
  }
</script>

{#snippet signs(names: string, hidden: string)}<span class="sign" title={W.signTitle} data-sign={names}><span>{hidden}</span></span>{/snippet}

<section class="give">
  <p>{W.handTo}: <b data-is="to">{sessionWords(to)}</b></p>
  {#if said.length}
    <p>{W.marksHint}</p>
    <ul data-is="marks">
      {#each said as { mark, lines } (mark)}
        <li data-kind={mark.kind} data-known={mark.known}>
          <mark class={{ known: mark.known }}>{mark.text.length > 60 ? `${mark.text.slice(0, 60)}…` : mark.text}</mark>
          ({linesWords(lines)}): {words(mark)}
        </li>
      {/each}
    </ul>
  {/if}
  {#if looked.signs}<p data-is="signs">{W.signsHint}</p>{/if}
  <!-- Its content is the text and nothing else: the marks and the names of signs are drawn. -->
  <pre data-is="text">{#each looked.pieces as { text: part, mark, sign }, n (n)}{#if mark !== null}<mark
        class={{ known: looked.marks[mark]!.known }} title={words(looked.marks[mark]!)}
      >{#if sign}{@render signs(sign, part)}{:else}{part}{/if}</mark>{:else if sign}{@render signs(sign, part)}{:else}{part}{/if}{/each}</pre>
  <p class="soft">{hint}</p>
  <p class="actions">
    {#if problem || refused}<span role="alert">{problem || refused}</span>{/if}
    <button data-control="main" data-do="give" disabled={busy || waits || !to} onclick={press}>{withMarks(action, looked.marks.length, looked.signs)}</button>
    <button data-control="quiet" data-do="cancel" onclick={cancel}>{W.cancel}</button>
  </p>
</section>

<style>
  pre {
    margin: 6px 0;
    padding: 8px 10px;
    border: 1px solid var(--l);
    border-radius: 6px;
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  p {
    margin: 4px 0;
  }

  ul {
    margin: 4px 0;
    padding-left: 1.3em;
    overflow-wrap: anywhere;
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
    color: var(--bad, light-dark(#b01011, #f88070));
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
</style>
