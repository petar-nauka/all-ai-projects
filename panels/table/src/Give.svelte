<!-- „Ход“: the text for a seat, whole and as it will arrive, with what its client may take for
  something else than words. Nothing goes before the press. -->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { number } from "../../../words/both.ts";
  // What a client may take as something of its own: the rules and the words of the tasks panel.
  import { look, type Mark } from "../../tasks/src/marks";
  import { linesWords, markWords, withMarks } from "../../tasks/src/words";
  import { at, type Prepared, type View } from "./bridge";
  import Dialog from "./Dialog.svelte";
  import type { Host } from "./tables.svelte";
  import { notNow, seatWords, troubleWords, W } from "./words";

  type Props = { project: number; view: View; seat: number; host: Host; close: () => void };
  let { project, view, seat, host, close }: Props = $props();
  const here = $derived(at(project, view.file));
  const to = $derived(view.seats[seat]!);
  const stand = $derived(to.session === null ? null : host.stands?.(to.session));
  /** It can begin to wait for an answer while this question is open. */
  const not = $derived(notNow(stand));
  let note = $state("");
  let news = $state(false);
  let ready = $state.raw<Prepared | null>(null);
  let problem = $state("");
  let open = true;
  onDestroy(() => (open = false));

  // Again when the note changes, and when the table does: what stands here is what goes.
  let latest = 0;
  $effect(() => {
    const [mine, file, wanted] = [++latest, here, [seat, note, news] as const];
    void view.version;
    file.prepare(...wanted).then(
      (it) => {
        if (mine !== latest) return;
        [ready, problem] = [it, ""];
      },
      (why) => mine === latest && ([ready, problem] = [null, troubleWords(why)]),
    );
  });

  const looked = $derived(look(ready?.text ?? "", to.program));
  /** The same thing in several places is said once, with its lines. */
  const said = $derived([...Map.groupBy(looked.marks, (mark) => `${mark.kind} ${mark.text}`).values()].map((all) => ({ mark: all[0]!, lines: all.map((one) => one.line) })));
  const words = (mark: Mark) => markWords(mark, to.program);

  async function give() {
    // Before anything is written.
    if (not) throw new Error(not);
    const { text, version } = ready!;
    const { number, session } = await here.give(seat, version);
    // The heading stands in the file from here on, so a refusal says that too.
    await host.handOver({ session, text, waits: () => open }).catch((why) => {
      throw new Error(W.notHanded(why instanceof Error ? why.message : `${why}`));
    });
    await here.handed(number);
  }
</script>

{#snippet signs(names: string, hidden: string)}<span class="sign" title={W.signTitle} data-sign={names}><span>{hidden}</span></span>{/snippet}

<Dialog name="give" title={W.giveTitle(ready?.number ?? view.turn?.number ?? view.turns + 1, to.name)} action={withMarks(view.turn ? W.giveAgain : W.giveNow, looked.marks.length, looked.signs)} ready={!!ready && !not} act={give} {close}>
  <p class="soft">{seatWords(to)}{to.writes ? "" : ` · ${W.readOnly}`}</p>
  <label>{W.note}<textarea rows="2" data-field="note" bind:value={note}></textarea></label>
  {#if ready && ready.news !== null}
    <label class="check"><input type="checkbox" data-do="news" bind:checked={news} /> {W.news(number(ready.news))}</label>
  {/if}
  {#if problem}<p role="alert">{problem}</p>{/if}
  {#if said.length}
    <p>{W.marksHint}</p>
    <ul data-is="marks">
      {#each said as { mark, lines } (mark)}
        <li data-kind={mark.kind}>
          <mark class={{ known: mark.known }}>{mark.text.length > 60 ? `${mark.text.slice(0, 60)}…` : mark.text}</mark>
          ({linesWords(lines)}): {words(mark)}
        </li>
      {/each}
    </ul>
  {/if}
  {#if looked.signs}<p class="soft">{W.signsHint}</p>{/if}
  {#if ready}
    <p class="soft">{W.exact}</p>
    <!-- Its content is the text and nothing else: the frames and the names of signs are drawn. -->
    <pre data-is="text">{#each looked.pieces as { text: part, mark, sign }, n (n)}{#if mark !== null}<mark
          class={{ known: looked.marks[mark]!.known }}
          title={words(looked.marks[mark]!)}>{#if sign}{@render signs(sign, part)}{:else}{part}{/if}</mark>{:else if sign}{@render signs(sign, part)}{:else}{part}{/if}{/each}</pre>
  {/if}
  <p class="soft">{W.giveHint}</p>
  {#if not}<p role="alert" data-is="not-now">{not}</p>{:else if stand === "works"}<p data-is="works-now">{W.worksNow}</p>{/if}
</Dialog>

<style>
  pre {
    margin: 4px 0;
    padding: 8px 10px;
    border: 1px solid var(--field-line, var(--l));
    border-radius: var(--f-table-field, 6px);
    corner-shape: var(--f-table-curve, round);
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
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
