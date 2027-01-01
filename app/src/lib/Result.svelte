<script lang="ts">
  import { checkName, type Answer } from "./desk";
  import { W } from "./words";

  let { label, answer }: { label: string; answer: Answer } = $props();
  const good = $derived(answer.outcome?.ok ?? false);
</script>

<section data-profile={answer.profileId} data-ok={good}>
  <h2>
    {label}
    <span class={good ? "good" : "bad"}>{good ? `✓ ${W.check.good}` : `✗ ${W.check.bad}`}</span>
  </h2>
  {#if answer.problem}
    <p class="bad">{answer.problem}</p>
  {:else if answer.outcome}
    <table>
      <thead>
        <tr><th scope="col">{W.check.what}</th><th scope="col">{W.check.expected}</th><th scope="col">{W.check.seen}</th></tr>
      </thead>
      <tbody>
        {#each answer.outcome.checks as c (c.what)}
          <tr>
            <th scope="row">{checkName(c.what)}</th>
            <td>{c.expected}</td>
            <td class={c.ok ? "good" : "bad"}>{c.ok ? "✓" : "✗"} {c.seen || W.check.nothing}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>

<style>
  section {
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
    padding: 14px 16px;
  }
  h2 {
    margin: 0 0 8px;
    font-size: 16px;
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 8px;
  }
  h2 span {
    font-size: 14px;
  }
  p {
    margin: 0;
  }
  table {
    width: 100%;
    table-layout: fixed;
    border-collapse: collapse;
    font-size: 13px;
  }
  th,
  td {
    text-align: left;
    vertical-align: top;
    padding: 6px 10px 6px 0;
    border-top: 1px solid var(--line);
    overflow-wrap: anywhere;
  }
  thead th {
    border-top: 0;
    color: var(--soft);
    font-weight: 500;
  }
  tbody th {
    font-weight: 500;
  }
  th:first-child {
    width: 24%;
  }
  .good {
    color: var(--good);
  }
  .bad {
    color: var(--bad);
  }
</style>
