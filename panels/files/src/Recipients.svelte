<!-- To which session: the one part for „Изпрати откъса“ and „Дай на сесия…“. -->
<script lang="ts">
  import type { Recipient } from "./recipient";
  import { W } from "./words";

  interface Given {
    recipients: Recipient[];
    /** Its `id`. */
    chosen: string | undefined;
    /** What is said when there is no session. */
    nobody: string;
    /** Set while the chosen one is being given something: the choice stands still. */
    off?: boolean;
  }
  let { recipients, chosen = $bindable(), nobody, off = false }: Given = $props();
</script>

{#if recipients.length}
  <fieldset disabled={off}>
    <legend>{W.give.toWhom}</legend>
    {#each recipients as r (r.id)}
      <label data-recipient={r.id}>
        <input type="radio" name="recipient" value={r.id} bind:group={chosen} />
        <span><b>{r.name}</b> <span class="soft">{[r.program, r.account].filter(Boolean).join(" · ")}</span></span>
      </label>
    {/each}
  </fieldset>
  {#if !recipients.some((r) => r.id === chosen)}<p class="note" role="alert">{W.give.choose}</p>{/if}
{:else}
  <p class="note" data-note="nobody">{nobody}</p>
{/if}

<style>
  fieldset {
    max-height: 170px;
    margin: 0 0 10px;
    padding: 4px 12px 8px;
    overflow: auto;
    border: 1px solid var(--float-line, var(--line));
    border-radius: 8px;
  }
  legend {
    font-size: 13px;
    color: var(--soft);
  }
  label {
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 3px 0;
    cursor: pointer;
  }
  .soft {
    color: var(--soft);
  }
  input {
    accent-color: var(--accent);
  }
  .note {
    margin: 0 0 10px;
    padding: 6px 12px;
    border-radius: 6px;
    background: var(--chosen);
    color: var(--on-chosen, inherit);
  }
</style>
