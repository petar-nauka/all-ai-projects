<!-- The question before the first start in a folder. In the mode without a screen Claude Code does
  not ask it itself, and what the project has set for it runs. So what stands there is shown, as text,
  and nothing is started before the "yes". -->
<script lang="ts">
  import { visible } from "desk-talk/visible";

  import type { Inside, Who } from "./bridge";
  import { W } from "./words";

  const T = W.trust;

  let { folder, has, who, answer }: { folder: string; has: Inside | null; who: Who; answer: (yes: boolean) => void } = $props();

  const KINDS = ["commands", "servers", "allowed", "variables", "plugins"] as const;
  const found = $derived(has ? KINDS.filter((kind) => has[kind].all) : []);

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
  <h3 id="{id}-title">{T.title} <span class="waits">{W.waitsForYou}</span></h3>
  <pre id="{id}-folder" data-is="folder">{visible(folder)}</pre>
  <div id="{id}-what">
    <p>{T.what}</p>
    <p><b>{T.settings}</b> {T.only}</p>
    {#if has}
      <div data-is="folder-has">
        {#if found.length}
          <p>{T.has}</p>
          <dl>
            {#each found as kind (kind)}
              <dt>{T[kind]}: {has[kind].all}</dt>
              {#each has[kind].first as one}<dd><code>{visible(one)}</code></dd>{/each}
              {#if has[kind].all > has[kind].first.length}<dd class="soft">{T.more(has[kind].all - has[kind].first.length)}</dd>{/if}
            {/each}
          </dl>
        {:else if !has.unread.length}
          <p>{T.nothing}</p>
        {/if}
        {#each has.unread as file}<p class="bad" data-is="folder-unread">{T.unread(file)}</p>{/each}
        <p class="soft">{T.notAll}</p>
      </div>
    {/if}
    <p data-is="who">{who === "claude" ? T.claude : T.person} {T.remembered}</p>
  </div>
  <div class="buttons">
    <button data-control="main" data-do="trust-yes" disabled={!armed} onclick={() => answer(true)}>{T.yes}</button>
    <button data-control="quiet" data-do="trust-no" disabled={!armed} onclick={() => answer(false)}>{T.no}</button>
    <span class="soft">{T.until}</span>
  </div>
</div>

<style>
  dl {
    max-height: 14em;
    margin: 4px 0;
    overflow-y: auto;
  }

  dt {
    margin-top: 6px;
  }

  dd {
    margin: 0 0 0 1.2em;
    overflow-wrap: anywhere;
  }
</style>
