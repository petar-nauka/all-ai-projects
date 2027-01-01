<!-- The question before Codex uses what a project has set for it. In a conversation Codex does not ask it
  itself, and the programs that are named there start. What stands there is shown as text, and nothing is
  started before the answer. -->
<script lang="ts">
  import { visible } from "desk-talk/visible";
  import { W as common } from "desk-talk/words";
  import type { AsksTrust } from "./bridge";
  import { W } from "./words";

  const T = W.trust;

  let { folder, inside, again, answer }: AsksTrust & { answer: (yes: boolean) => void } = $props();

  const KINDS = ["unread", "servers", "commands", "allowed", "variables", "settings", "files"] as const;
  const found = $derived(KINDS.filter((kind) => inside[kind].all));
  const unread = $derived(inside.unread.all > 0);
  /** Said only when it is not simply the one in this folder. */
  const elsewhere = $derived(inside.folders.length !== 1 || inside.folders[0] !== `${folder}\\.codex`);

  /** A click that was meant for what stood here a moment ago decides nothing. */
  const ARMED = 600;
  let armed = $state(false);
  $effect(() => {
    const timer = setTimeout(() => (armed = true), ARMED);
    return () => clearTimeout(timer);
  });
  const id = $props.id();
</script>

<div class="card" data-is="trust" role="alertdialog" aria-labelledby="{id}-title" aria-describedby="{id}-folder {id}-what">
  <h3 id="{id}-title">{T.title} <span class="waits">{common.waitsForYou}</span></h3>
  <pre id="{id}-folder" data-is="folder">{visible(folder)}</pre>
  <div id="{id}-what">
    {#if again}<p data-is="trust-changed"><b>{T.again}</b></p>{/if}
    <p>{unread ? T.what : `${T.what} ${T.only}`}</p>
    {#if unread}
      <p class="bad" data-is="folder-unread">{T.cannot}</p>
    {:else}
      <p>{T.withYes}</p>
    {/if}
    <p data-is="trust-without">{T.without}</p>
    <div data-is="folder-has">
      {#if elsewhere}
        <p>{T.folders}</p>
        {#each inside.folders as one}<p><code>{visible(one)}</code></p>{/each}
      {/if}
      <dl>
        {#each found as kind (kind)}
          <dt class={{ bad: kind === "unread" }}>{T[kind]}: {inside[kind].all}</dt>
          {#each inside[kind].first as one}<dd><code>{visible(one)}</code></dd>{/each}
          {#if inside[kind].all > inside[kind].first.length}<dd class="soft">{T.more(inside[kind].all - inside[kind].first.length)}</dd>{/if}
        {/each}
      </dl>
    </div>
    <p class="soft">{T.remembered} {T.elsewhere}</p>
  </div>
  <div class="buttons">
    {#if !unread}<button data-control="main" data-do="trust-yes" disabled={!armed} onclick={() => answer(true)}>{T.yes}</button>{/if}
    <button data-control="quiet" data-do="trust-no" disabled={!armed} onclick={() => answer(false)}>{T.no}</button>
    <span class="soft">{T.until}</span>
  </div>
</div>

<style>
  dl {
    margin: 4px 0;
  }

  dt {
    margin-top: 6px;
  }

  dd {
    margin: 0 0 0 1.2em;
    overflow-wrap: anywhere;
  }

  p {
    overflow-wrap: anywhere;
  }
</style>
