<!-- Over the lists of „Общ преглед“: each conversation in which everything is allowed, also one that does nothing
  now and so has no row there. A press opens it. -->
<script lang="ts">
  import { room } from "./room.svelte";
  import { Q } from "./sessionWords";

  const all = $derived(room.projects.flatMap((project) => project.sessions.filter(room.allowsAll).map((session) => ({ project, session }))));
</script>

{#if all.length}
  <div class="all" data-part="all-allowed" role="status">
    <b>{Q.allAllowed}</b>
    {#each all as { project, session } (session.id)}
      <button data-control="quiet" data-session={session.id} onclick={() => room.go({ project: project.id, session: session.id, task: null })}>{project.name} · {session.name}</button>
    {/each}
  </div>
{/if}

<style>
  .all {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
    padding: 6px 12px;
    color: var(--bad);
    border-bottom: 1px solid var(--bad);
  }

  button {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
