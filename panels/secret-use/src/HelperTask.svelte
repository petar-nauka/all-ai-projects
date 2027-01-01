<!-- What a question for a helper shows: which model, the most that it costs, the beginning of the task
  and on a press all of it. How long it is and what it costs stand above, and the point that opens „Да“
  is the last thing: it is seen after them. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HelperQuestion } from "./helperBridge";
  import { beginning, cost, H, left, number } from "./helperWords";

  let { question, end }: { question: HelperQuestion; end: Snippet } = $props();
  const first = $derived(beginning(question.task));
</script>

<p data-place>{H.of(question.projectName, question.model)}</p>
<p data-worst>{H.worst(cost(question.worst), left(question.left))}</p>
<p class="soft">{H.sends}</p>
<p data-signs>{H.task(number(question.signs))}</p>
{#if question.marked}<p data-marked>{H.marked}</p>{/if}
<pre data-text data-beginning>{first.text}</pre>
{#if first.more}
  <details data-task><summary>{H.allOfIt}</summary><pre data-text>{question.task}</pre></details>
{/if}
{@render end()}

<style>
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .soft,
  summary {
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }

  pre {
    margin: 0;
    padding: 5px 8px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-secret-use-word, 4px);
    corner-shape: var(--f-secret-use-curve, round);
    background: var(--card, light-dark(#ffffff, #1f1f1f));
    font: 12.5px/1.45 Consolas, "Cascadia Mono", monospace;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
    user-select: text;
  }

  summary {
    width: fit-content;
    border-radius: 3px;
    cursor: pointer;
  }

  details[open] pre {
    margin-top: 5px;
  }

  summary:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }
</style>
