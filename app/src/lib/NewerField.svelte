<!-- In „Диагностика“, by the number of the program: the one place where the choice is changed later. -->
<script lang="ts">
  import { fullTime } from "./accounts";
  import { lastCheck, newsOf, type Newer } from "./newer.svelte";
  import { N } from "./newerWords";

  let { newer }: { newer: Omit<Newer, "begin"> } = $props();
  const news = $derived(newer.stands && newsOf(newer.stands));

  async function change(e: Event & { currentTarget: HTMLInputElement }) {
    const box = e.currentTarget;
    await newer.choose(box.checked);
    // The box shows what is kept, also when the change was not.
    box.checked = newer.stands?.lets === true;
  }
  async function changeNpm(e: Event & { currentTarget: HTMLInputElement }) {
    const box = e.currentTarget;
    await newer.chooseNpm(box.checked);
    box.checked = newer.stands?.npm === true;
  }
</script>

{#if newer.stands}
  <div data-what="newer-field">
    <dt>{N.name}</dt>
    {#if newer.stands.newer}
      <dd data-what="newer-number">{N.newer(newer.stands.newer.version, newer.stands.own)}</dd>
      {#if news}
        <dd class="soft">{N.news}</dd>
        <dd class="news">{news}</dd>
      {/if}
    {/if}
    <dd class="soft" role="status" data-what="newer-last">
      {newer.checking ? N.checking : lastCheck(newer.stands, newer.pressed, fullTime)}
    </dd>
    <dd>
      <label>
        <input type="checkbox" data-do="newer-lets" checked={newer.stands.lets === true} onchange={change} />
        {N.lets}
      </label>
    </dd>
    {#if newer.stands.lets}
      <dd>
        <label>
          <input type="checkbox" data-do="newer-npm" checked={newer.stands.npm === true} onchange={changeNpm} />
          {N.letsNpm}
        </label>
      </dd>
    {/if}
    {#if newer.stands.opencode}<dd data-what="newer-opencode">{N.opencode(newer.stands.opencode)}</dd>{/if}
    <dd class="soft">{N.about}</dd>
    <dd class="presses">
      <button data-control="quiet" data-do="newer-check" disabled={newer.checking} onclick={newer.check}>{N.check}</button>
      <button data-control="quiet" data-do="newer-page" title={N.outside} onclick={newer.open}>{N.open}</button>
    </dd>
    {#if newer.fault}<dd class="bad" role="alert">{N[newer.fault]}</dd>{/if}
  </div>
{/if}

<style>
  div {
    grid-column: 1 / -1;
    max-width: 75ch;
  }
  dt,
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  dd {
    margin: 0 0 6px;
  }
  .news {
    white-space: pre-line;
    overflow-wrap: anywhere;
    overflow: hidden;
  }
  .bad {
    color: var(--bad);
  }
  .presses {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
</style>
