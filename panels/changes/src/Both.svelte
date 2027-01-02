<!-- One text, or two compared: beside each other with the lines that differ marked, and in a narrow
     place one under the other, as one text with the changes in it. Only to read; where
     notes are kept, lines are chosen in it. The look of a text is that of the files panel
     (`compared`), and so are the numbers for the comparison. -->
<script module lang="ts">
  /** Under this width, in points, each of two columns would hold only a few words on a line. */
  const NARROW = 640;
</script>

<script lang="ts">
  import { MergeView, unifiedMergeView } from "@codemirror/merge";
  import { EditorState, Text } from "@codemirror/state";
  import { EditorView } from "@codemirror/view";
  import { compared } from "../../files/src/look";
  import { type Beside, type Chosen, choosing, drawBeside, goTo, isRemoved, removedAt } from "./lines";
  import { besideLine, linesOf, linesWords, MOST_LINES, type Place, type Which } from "./notes";
  import type { Shown } from "./shown";
  import { W } from "./words";

  interface Given {
    texts: Shown["texts"];
    /** What stands beside the lines. */
    beside?: Beside[];
    /** A note is begun for these lines; answers why it is not. Without it no lines are chosen. */
    begin?: (place: Omit<Place, "path">) => string;
    /** The line to be brought into sight, once. */
    aim?: { side: Which; line: number } | null;
  }
  let { texts, beside = [], begin, aim = $bindable(null) }: Given = $props();

  /** What is drawn now; `old`: the last commit, where one text has both. */
  let views = $state.raw<{ all: { side: Which; view: EditorView }[]; old?: Text } | null>(null);
  let chosen = $state.raw<Chosen | null>(null);
  let removed = $state.raw<{ from: number; to: number } | null>(null);
  let why = $state("");

  function pick(now: Chosen) {
    [chosen, why] = [now, ""];
    const old = views?.old;
    removed = old ? removedAt(views!.all[0]!.view.state, old) : null;
  }
  function write(now: Chosen | null) {
    const view = views?.all.find(({ side }) => side === now?.side)?.view ?? views?.all[0]?.view;
    if (!now || !view || !begin) return false;
    const doc = now.side === "old" && views?.old ? views.old : view.state.doc;
    const lines = Array.from({ length: Math.min(now.to - now.from, MOST_LINES) + 1 }, (_, n) => doc.line(now.from + n).text);
    const line = (n: number) => besideLine(n >= 1 && n <= doc.lines ? doc.line(n).text : undefined);
    const disk = views!.all.find(({ side }) => side === "new")?.view.state.doc;
    const removed = now.side === "old" && (!disk || isRemoved(view.state, doc, disk, now));
    why = begin({ side: now.side, from: now.from, lines, before: line(now.from - 1), after: line(now.to + 1), removed });
    return true;
  }
  /** The keyboard goes back to the text, where it was. */
  export const back = () => (views?.all.find(({ side }) => side === chosen?.side) ?? views?.all[0])?.view.focus();

  $effect(() => {
    if (views) drawBeside(views.all, beside, views.old);
  });
  $effect(() => {
    if (!views || !aim) return;
    goTo(views.all, aim.side, aim.line, views.old);
    aim = null;
  });

  /** Nothing until the place was measured. A place that is hidden has no width and changes nothing. */
  let narrow = $state<boolean>();
  const how = { collapseUnchanged: { margin: 3, minSize: 8 }, diffConfig: { scanLimit: 500, timeout: 1000 } };
  const looks = ({ label, side }: Shown["texts"][number]) => [compared(label), EditorState.tabSize.of(4), choosable ? choosing(side, pick, write) : []];
  // svelte-ignore state_referenced_locally (a panel has notes or has none)
  const choosable = !!begin;

  const drawn = (texts: Shown["texts"], narrow: boolean) => (parent: HTMLElement) => {
    const [a, b] = texts;
    if (!a) return;
    const alone = (one: typeof a, more: ReturnType<typeof unifiedMergeView> = []) => new EditorView({ doc: one.text, extensions: [looks(one), more], parent });
    const side = (one: typeof a) => ({ doc: one.text, extensions: looks(one) });
    const view = !b
      ? alone(a)
      : narrow
        ? alone({ ...b, label: `${a.label}, ${b.label}` }, [unifiedMergeView({ ...how, original: a.text, mergeControls: false }), EditorState.phrases.of({ "$ more lines": W.moreLines })])
        : new MergeView({ ...how, a: side(a), b: side(b), parent });
    const all = view instanceof MergeView ? [{ side: a.side, view: view.a }, { side: b!.side, view: view.b }] : [{ side: (b ?? a).side, view }];
    chosen = removed = null;
    views = { all, old: b && narrow ? Text.of(linesOf(a.text)) : undefined };
    return () => {
      views = null;
      view.destroy();
    };
  };
  const draw = $derived(narrow === undefined ? undefined : drawn(texts, narrow));
</script>

{#if texts.length}
  {#if begin}
    <div class="choose">
      {#if chosen}
        {const words = (from: number, to: number) => linesWords(from, to - from + 1)}
        <button data-control="quiet" data-do="note" onclick={() => write(chosen)}>{W.notes.add(words(chosen.from, chosen.to))}</button>
        {#if removed}
          <button data-control="quiet" data-do="note-removed" onclick={() => removed && write({ side: "old", ...removed })}>{W.notes.addRemoved(words(removed.from, removed.to))}</button>
        {/if}
      {:else}<span>{W.notes.pick}</span>{/if}
      {#if why}<span class="bad" role="alert">{why}</span>{/if}
    </div>
  {/if}
  <div class={["heads", texts.length > 1 && (narrow ? "one" : "two")]}>{#each texts as { label } (label)}<b>{label}</b>{/each}</div>
  <div class="both" data-both={texts.length} bind:offsetWidth={null, (now) => now && (narrow = now < NARROW)} {@attach draw}></div>
{/if}

<style>
  .choose {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--control-space);
    min-height: 30px;
    padding: 0 14px 4px;
    font-size: 13px;
  }
  .choose span {
    color: var(--soft);
  }
  .choose .bad {
    color: var(--bad);
  }
  .heads {
    display: grid;
    padding: 5px 14px;
    border-block: 1px solid var(--line);
    font-size: 13px;
  }
  .two {
    grid-template-columns: 1fr 1fr;
  }
  .one {
    display: flex;
    flex-wrap: wrap;
    gap: 0 16px;
  }
  /* The strip that stands beside the lines of each, in the colours that the package gives it. */
  .one b {
    padding-left: 7px;
    border-left: 3px solid #22bb22;
  }
  .one b:first-child {
    border-color: #ee4433;
  }
  .both {
    flex: 1;
    min-height: 0;
    overflow: auto;
    background: var(--editor);
  }
</style>
