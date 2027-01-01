<!-- Why a session with a model of another maker does not start, or what has changed under one that
  works. The button that starts it stands elsewhere: in the line above, in the conversation or under it. -->
<script lang="ts">
  import { goesOn, reason, type Held, W } from "./otherModels";
  import { room } from "./room.svelte";

  interface Props {
    held: Held;
    service: string;
    account: string;
    project: number;
    profile: string;
    /** Its program goes on, whatever was heard; or its terminal has ended and still stands here. */
    runs?: "terminal" | "conversation" | "ended" | null;
  }
  let { held, service, account, project, profile, runs = null }: Props = $props();

  const said = $derived(reason(held, service, account));
  const todo = $derived.by(() => {
    if (runs && held.why === "not-allowed-here") return goesOn[runs];
    if (!runs || runs === "ended") return said.todo;
    return W.held.stillRuns;
  });
</script>

<div class="held" data-what="other-model-held" data-why={held.why} role={held.why === "not-pressed" ? "note" : "alert"}>
  <p><b>{said.what}</b></p>
  <p>{todo}</p>
  <div class="buttons">
    {#if said.to === "settings"}
      <button type="button" data-control="quiet" data-do="to-settings" onclick={() => room.toSettings(project)}>{W.held.toSettings}</button>
    {:else if said.to === "secrets"}
      <button type="button" data-control="quiet" data-do="to-secrets" onclick={() => room.toSecrets()}>{W.held.toSecrets}</button>
      <button type="button" data-control="quiet" data-do="to-accounts" onclick={() => room.toAccounts(profile)}>{W.held.toAccounts}</button>
    {:else if said.to === "accounts"}
      <button type="button" data-control="quiet" data-do="to-accounts" onclick={() => room.toAccounts(profile)}>{W.held.toAccounts}</button>
    {/if}
  </div>
</div>

<style>
  .held {
    display: grid;
    gap: 6px;
    padding: 10px 14px;
    border-left: 5px solid var(--wait);
    background: color-mix(in srgb, var(--wait) 14%, var(--card));
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
</style>
