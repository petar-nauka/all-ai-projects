<!-- Whether the keys can be read now, and what can be done about it. -->
<script lang="ts">
  import type { Lock } from "./bridge";
  import { L } from "./lockWords";

  type Props = { lock: Lock; hello: boolean; unlock: () => void; lockNow: () => void; box: (what: "on" | "change" | "off" | "hello") => void; helloOff: () => void };
  let { lock, hello, unlock, lockNow, box, helloOff }: Props = $props();
</script>

<div class="lock" data-lock={lock.state}>
  <p role="status">
    {lock.state === "off" ? L.off : lock.state === "open" ? L.open : L.locked}
    {#if lock.state !== "off" && lock.stays}<span data-stays={lock.stays}>{L.stays(lock.stays)}</span>{/if}
  </p>
  {#if lock.state === "off"}
    <button type="button" data-control="quiet" data-do="lock-on" onclick={() => box("on")}>{L.setUp}</button>
  {:else}
    {#if lock.state === "open"}
      <button type="button" data-control="quiet" data-do="lock-now" onclick={lockNow}>{L.lockNow}</button>
    {:else}
      <button type="button" data-control="main" data-do="unlock" onclick={unlock}>{L.unlock}</button>
    {/if}
    <button type="button" data-control="quiet" data-do="lock-change" onclick={() => box("change")}>{L.change}</button>
    {#if hello}
      <button type="button" data-control="quiet" data-do="hello-off" onclick={helloOff}>{L.helloOff}</button>
    {:else}
      <button type="button" data-control="quiet" data-do="hello-on" onclick={() => box("hello")}>{L.helloOn}</button>
    {/if}
    <button type="button" data-control="quiet" data-do="lock-off" onclick={() => box("off")}>{L.remove}</button>
  {/if}
</div>

<style>
  .lock {
    display: flex;
    flex: 1 1 100%;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px var(--control-space);
  }

  p {
    flex: 1 1 260px;
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>
