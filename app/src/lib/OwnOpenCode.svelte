<!-- The OpenCode that the program fetches for itself: what it is, how much and into which folder stand here before
  „Изтегли“. Nothing is asked of the registry before that press. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { O } from "./modelPlacesWords";
  import { newer } from "./newer.svelte";
  import { N } from "./newerWords";
  import { fetchOwnOpenCode, megabytes, ownOpenCode, type OwnOpenCode, removeOwnOpenCode, stopOwnOpenCode } from "./ownOpenCode";

  /** `given` is for the drawn page of the tests. */
  let { given = null }: { given?: OwnOpenCode | null } = $props();
  // svelte-ignore state_referenced_locally
  let now = $state.raw<OwnOpenCode | null>(given);
  let removes = $state(false);
  let busy = $state(false);
  let problem = $state("");
  let asksAgain: ReturnType<typeof setTimeout> | undefined;
  let gone = false;

  async function take(answer: Promise<OwnOpenCode>) {
    clearTimeout(asksAgain);
    busy = true;
    try {
      now = await answer;
      problem = "";
    } catch (e) {
      problem = String(e);
    }
    busy = false;
    if (now && now.got !== null && !gone) asksAgain = setTimeout(() => void take(ownOpenCode()), 500);
  }
  function remove() {
    removes = false;
    void take(removeOwnOpenCode());
  }
  onMount(() => {
    void take(ownOpenCode());
    return () => {
      gone = true;
      clearTimeout(asksAgain);
    };
  });
</script>

{#if now}
  {const comes = $derived(now.got !== null)}
  <section data-what="own-opencode" data-state={comes ? "comes" : now.here ? "here" : "none"} aria-label="OpenCode">
    <div class="head">
      <h2>OpenCode</h2>
      <span class={now.here ? "good" : "soft"} role="status">{comes ? O.opencode.comes : now.here ? `✓ ${O.opencode.here(now.version)}` : ""}</span>
    </div>
    {#if comes}
      <progress max={now.packed} value={now.got} aria-label={O.opencode.comes}></progress>
      <p class="soft" data-what="got">{O.opencode.got(megabytes(now.got ?? 0), megabytes(now.packed))}</p>
      <div class="actions"><button data-control="quiet" data-do="own-stop" onclick={() => take(stopOwnOpenCode())}>{O.opencode.stop}</button></div>
    {:else}
      <p>{now.here ? O.opencode.uses : O.opencode.about(now.version)}</p>
      {#if !now.here}<p data-what="from">{O.opencode.from(megabytes(now.packed), megabytes(now.unpacked))}</p>{/if}
      <p class="soft place" data-what="place">{O.opencode.place(now.place)}</p>
      {#if newer.stands?.opencode}<p class="soft" data-what="newer-opencode">{N.opencode(newer.stands.opencode)}</p>{/if}
      {#if now.failed}<p class="bad" role="alert" data-why={now.failed}>{O.opencode.why[now.failed]}</p>{/if}
      {#if removes}
        <p>{O.opencode.removes}</p>
        <div class="actions">
          <button data-control="main" data-do="own-remove-yes" disabled={busy} onclick={remove}>{O.remove}</button>
          <button data-control="quiet" data-do="own-remove-no" onclick={() => (removes = false)}>{O.cancel}</button>
        </div>
      {:else if now.here}
        <div class="actions"><button data-control="quiet" data-do="own-remove" disabled={busy} onclick={() => (removes = true)}>{O.remove}</button></div>
      {:else}
        <div class="actions"><button data-control="main" data-do="own-fetch" disabled={busy} onclick={() => take(fetchOwnOpenCode())}>{O.opencode.fetch}</button></div>
      {/if}
    {/if}
    {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
  </section>
{/if}

<style>
  section {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  h2,
  p {
    margin: 0;
  }
  h2 {
    font-size: 16px;
    font-weight: 600;
  }
  progress {
    width: 100%;
    accent-color: var(--accent);
  }
  .place {
    overflow-wrap: anywhere;
  }
  .soft,
  .good {
    font-size: 13px;
    color: var(--soft);
  }
  .good {
    color: var(--good);
  }
  .bad {
    color: var(--bad);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 4px var(--control-space);
  }
  .actions [data-control="quiet"]:first-child {
    margin-inline-start: -11px;
  }
</style>
