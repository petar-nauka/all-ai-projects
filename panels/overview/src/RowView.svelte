<!-- One line of the overview: project, session and account, what is with it, and the question. -->
<script lang="ts">
  import type { Row } from "./bridge";
  import { colourOf, signOf, sinceWhen } from "./picture.svelte";
  import { W } from "./words";

  /** `whole`: what it asks stands whole below the row. */
  let { row, reached, whole = false }: { row: Row; reached: boolean; whole?: boolean } = $props();
  const colour = $derived(row.kept ? undefined : colourOf(row.group === "review" ? "over" : row.group));
</script>

{#snippet name(given: string | null, missing: string)}
  {#if given}<span title={given}>{given}</span>{:else}<em>{missing}</em>{/if}
{/snippet}

<button data-row={row.key} tabindex={reached ? 0 : -1}>
  <i class="sign" style:color={colour}>{signOf(row.group)}</i>
  <span class="names">
    <b>{@render name(row.projectName, W.noProject)}</b>
    <span class="session">{@render name(row.sessionName, W.noSession)}</span>
    {#if row.taskName}<span class="task" title={row.taskName}>{row.taskName}</span>{/if}
  </span>
  <span class="account soft">{@render name(row.accountName, W.noAccount)}</span>
  <span class="state" style:color={colour}>{row.words}</span>
  <time class="soft" datetime={row.since === null ? undefined : new Date(row.since).toISOString()}>{sinceWhen(row.since)}</time>
  {#if row.question && !whole}<span class="question" title={row.question}>{row.question}</span>{/if}
</button>

<style>
  button {
    display: grid;
    grid-template-columns: 1.2em minmax(0, 1fr) auto;
    gap: 0 8px;
    width: 100%;
    padding: 5px 12px;
    border: 0;
    border-bottom: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  button:hover {
    background: var(--hover, light-dark(#f2f2f2, #2a2d2e));
  }

  button:focus {
    background: var(--chosen, light-dark(#e4e6f1, #37373d));
    color: var(--on-chosen, light-dark(#3b3b3b, #cccccc));
    outline: 1px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: -1px;
  }

  .sign {
    text-align: center;
    font-style: normal;
    font-weight: 600;
  }

  .names {
    display: flex;
    min-width: 0;
    white-space: nowrap;
  }

  .names > * {
    flex: 0 1 auto;
    min-width: 3em;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* A long name of a project leaves room for the session and the task. */
  .names > b {
    max-width: 45%;
  }

  .names > * + *::before {
    content: "· ";
    margin-left: 0.4em;
  }

  .account {
    max-width: 14em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .state {
    grid-column: 2;
  }

  time {
    text-align: right;
  }

  .question {
    display: -webkit-box;
    grid-column: 2 / -1;
    overflow: hidden;
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .soft {
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }
</style>
