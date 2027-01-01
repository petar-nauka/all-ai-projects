<!-- In place of everything, when a newer program has changed the data. Nothing here can work, so
  nothing is offered but what the user needs to go on. -->
<script lang="ts">
  import { fullTime } from "./accounts";
  import type { Older } from "./desk";
  import { W } from "./words";

  let { older }: { older: Older } = $props();
</script>

<section data-what="older" aria-labelledby="older">
  <h1 id="older">{W.older.title}</h1>
  <p>{W.older.what}</p>
  <p><b>{W.older.todo}</b> {W.older.there}</p>
  <dl>
    {#if older.made !== null}
      <dt>{W.older.made}</dt>
      <dd data-what="made">{fullTime(older.made)}</dd>
    {/if}
    <dt>{W.older.program}</dt>
    <dd data-what="program">{older.program}</dd>
    <dt>{W.older.copy}</dt>
    <dd data-what="copy">{older.copy ?? W.older.noCopy}</dd>
  </dl>
  {#if older.copy}<p class="soft">{W.older.copyNote}</p>{/if}
</section>

<style>
  section {
    max-width: 820px;
    margin: 0 auto;
    padding: 48px 24px;
  }
  h1 {
    margin: 0 0 14px;
    font-size: 22px;
    font-weight: 600;
  }
  p {
    margin: 0 0 14px;
    max-width: 70ch;
  }
  dl {
    margin: 22px 0 14px;
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  dt,
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  dd {
    margin: 0 0 10px;
    overflow-wrap: anywhere;
  }
  dd:last-child {
    margin: 0;
  }
</style>
