<!-- A text of the board that is sent or copied, whole, and where it comes from when that is not the project. Or why
  it is not there. -->
<script lang="ts">
  import { type Copy, shown } from "./board";
  import { whyNot } from "./open";
  import { T } from "./words";

  interface Props {
    copy: Copy;
    /** „Прочети го“, for a file on another computer. */
    read: (file: string) => void;
    /** Before the text, in its line. */
    lead?: string;
  }
  let { copy, read, lead }: Props = $props();
</script>

{#if copy.fault}
  <p class="no" data-what="no-text">
    {whyNot(copy.fault, copy.from?.file ?? "")}
    {#if copy.fault.kind === "far"}<button data-control="quiet" data-do="read" onclick={() => read(copy.from!.file)}>{T.read}</button>{/if}
  </p>
{:else if copy.from && !copy.text.trim()}
  <p class="no" data-what="no-text">{T.empty(copy.from.file)}</p>
{:else}
  <p class={{ text: true, line: lead }}>{#if lead}<span>{lead}</span>{" "}{/if}{shown(copy.text)}</p>
  {#if copy.outside}<p class="soft" data-what="outside">{T.fromFile(copy.outside)}</p>{/if}
{/if}

<style>
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .text {
    white-space: pre-wrap;
  }
  .line,
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .no {
    color: var(--wait);
  }
</style>
