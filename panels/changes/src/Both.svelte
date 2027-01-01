<!-- One text, or two compared: beside each other with the lines that differ marked, and in a narrow
     place one under the other, as one text with the changes in it. Only to read. The look of a text
     is that of the files panel (`compared`), and so are the numbers for the comparison. -->
<script module lang="ts">
  /** Under this width, in points, each of two columns would hold only a few words on a line. */
  const NARROW = 640;
</script>

<script lang="ts">
  import { MergeView, unifiedMergeView } from "@codemirror/merge";
  import { EditorState } from "@codemirror/state";
  import { EditorView } from "@codemirror/view";
  import { compared } from "../../files/src/look";
  import type { Shown } from "./shown";
  import { W } from "./words";

  let { texts }: { texts: Shown["texts"] } = $props();

  /** Nothing until the place was measured. A place that is hidden has no width and changes nothing. */
  let narrow = $state<boolean>();
  const how = { collapseUnchanged: { margin: 3, minSize: 8 }, diffConfig: { scanLimit: 500, timeout: 1000 } };
  const looks = (label: string) => [compared(label), EditorState.tabSize.of(4)];

  const drawn = (texts: Shown["texts"], narrow: boolean) => (parent: HTMLElement) => {
    const [a, b] = texts;
    if (!a) return;
    const alone = ({ label, text }: typeof a, more: ReturnType<typeof unifiedMergeView> = []) => new EditorView({ doc: text, extensions: [looks(label), more], parent });
    const side = ({ label, text }: typeof a) => ({ doc: text, extensions: looks(label) });
    const view = !b
      ? alone(a)
      : narrow
        ? alone({ ...b, label: `${a.label}, ${b.label}` }, [unifiedMergeView({ ...how, original: a.text, mergeControls: false }), EditorState.phrases.of({ "$ more lines": W.moreLines })])
        : new MergeView({ ...how, a: side(a), b: side(b), parent });
    return () => view.destroy();
  };
  const draw = $derived(narrow === undefined ? undefined : drawn(texts, narrow));
</script>

{#if texts.length}
  <div class={["heads", texts.length > 1 && (narrow ? "one" : "two")]}>{#each texts as { label } (label)}<b>{label}</b>{/each}</div>
  <div class="both" data-both={texts.length} bind:offsetWidth={null, (now) => now && (narrow = now < NARROW)} {@attach draw}></div>
{/if}

<style>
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
