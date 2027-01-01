<!-- A command as it is: the program, then each argument in a frame of its own, so that a space inside
  one is not taken for its end. The lines of code are lines. A word of two alphabets is marked. -->
<script lang="ts">
  import type { Piece } from "./bridge";

  let { command }: { command: Piece[][] } = $props();
  /** The sign of the new line stays, and after it the line is new. */
  const lines = (text: string) => text.replaceAll("⏎", "⏎\n").replaceAll("⇥", "⇥\t");
</script>

<div class="command" data-command data-text>
  {#each command as word, place (place)}<code class={{ program: !place }} data-word={place}
      >{#each word as piece, i (i)}{#if piece.mixed}<mark data-mixed>{piece.text}</mark>{:else}{lines(piece.text)}{/if}{:else}<i>""</i>{/each}</code
    >{" "}{/each}
</div>

<style>
  .command {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    font: 12.5px/1.45 Consolas, "Cascadia Mono", monospace;
    user-select: text;
  }

  /* One frame for one argument, also when it goes on the next line: two would look like two. */
  code {
    max-width: 100%;
    padding: 1px 5px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-secret-use-word, 4px);
    corner-shape: var(--f-secret-use-curve, round);
    background: var(--card, light-dark(#ffffff, #1f1f1f));
    font: inherit;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
    tab-size: 4;
  }

  .program {
    font-weight: 600;
  }

  mark {
    background: none;
    color: var(--wait, light-dark(#855f00, #cca700));
    font-weight: 700;
    text-decoration: underline wavy 1px;
    text-underline-offset: 3px;
  }

  i {
    color: var(--soft, light-dark(#616161, #a6a6a6));
    font-style: normal;
  }
</style>
