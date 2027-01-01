<!-- The message that waits for the end of the turn, above the line for writing: what it says, why it
  was not sent, and what can be done with it. -->
<script lang="ts" generics="T extends Top, Own extends Kind">
  import type { Talk } from "./talk.svelte";
  import type { Held, Kind, Top } from "./view";
  import { W } from "./words";

  let { talk, who, then }: { talk: Talk<T, Own>; who: string; then: () => void } = $props();
  const one = $derived(talk.top?.queued ?? null);

  function why(held: Held) {
    if (held.is === "refused") return W.queue.refused(held.why);
    return held.is === "lost" ? W.queue.lost(who) : W.queue[held.is];
  }
  const stands = $derived(!one ? "" : one.goes ? W.queue.goes : one.held ? why(one.held) : W.queue.waits);
  const pictures = $derived(one?.pictures.length ? W.queue.pictures(one.pictures.join(", ")) : "");
  const whole = $derived(one ? [one.text, ...one.files.map((f) => W.sent.file(f.whole)), pictures].filter(Boolean).join("\n") : "");
</script>

<!-- The words are there also while nothing waits: only what changes in them is read aloud. -->
<div class={["queue", { none: !one }]} data-is="queue">
  <p class={one?.held ? "warn" : "soft"} role="status">{one ? W.queue.one(stands) : ""}{one?.lost ? ` ${W.queue.picturesLost}` : ""}</p>
  {#if one}
    <ul aria-label={W.queue.list}>
      <li>
        <span class="words" title={whole}>{one.text || pictures}</span>
        {#if one.text && pictures}<span class="soft" title={pictures}>{W.queue.withPictures(one.pictures.length)}</span>{/if}
        <span class="does">
          <button data-control="quiet" data-do="queue-now" disabled={!talk.canSendQueued} title={talk.top?.turn ? W.queue.nowAdds(who) : W.queue.nowBegins} onclick={() => { talk.sendQueued(); then(); }}>{W.queue.now}</button>
          <button data-control="quiet" data-do="queue-change" disabled={one.goes} title={W.queue.changeHint} onclick={async () => { await talk.changeQueued(); then(); }}>{W.queue.change}</button>
          <button data-control="quiet" data-do="queue-off" disabled={one.goes} title={W.queue.dropHint} onclick={() => { talk.dropQueued(); then(); }}>{W.queue.drop}</button>
        </span>
      </li>
    </ul>
  {/if}
</div>

<style>
  .queue {
    min-width: 0;
    font-size: 0.93em;
  }

  .none {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  p {
    margin: 0;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0 8px;
    padding: 2px 4px 2px 10px;
    border: 1px solid var(--l);
    border-radius: var(--f-talk-small-corner, 6px);
  }

  .words {
    flex: 1 1 200px;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .does {
    display: flex;
    flex-wrap: wrap;
    margin-left: auto;
  }
</style>
