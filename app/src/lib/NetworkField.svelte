<!-- In „Диагностика“: which settings of the network are set in Windows, and whether they go along to what
  is started from here. Of a value nothing comes to the page. -->
<script lang="ts">
  import { networkChoose, type Network } from "./desk";
  import { T } from "./networkWords";

  let { stands }: { stands: Network } = $props();
  let chosen = $state.raw<Network | null>(null);
  let problem = $state("");
  const now = $derived(chosen ?? stands);

  async function change(e: Event & { currentTarget: HTMLInputElement }) {
    const box = e.currentTarget;
    problem = "";
    await networkChoose(box.checked).then((next) => (chosen = next), (why) => (problem = T.notKept(String(why))));
    // The box shows what is kept, also when the change was not.
    box.checked = now.goes;
  }
</script>

<div data-what="network">
  <dt>{T.name}</dt>
  <dd data-what="network-names">{now.names.length ? T.set(now.names.join(", ")) : T.none}</dd>
  <dd>
    <label><input type="checkbox" data-do="network-goes" checked={now.goes} onchange={change} /> {T.lets}</label>
  </dd>
  <dd class="soft">{T.about} {T.later}</dd>
  {#if problem}<dd class="bad" role="alert">{problem}</dd>{/if}
</div>

<style>
  div {
    grid-column: 1 / -1;
    max-width: 75ch;
  }
  dt {
    font-size: 13px;
    color: var(--soft);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
</style>
