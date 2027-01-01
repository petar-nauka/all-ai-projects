<!-- One proposed task, in fields that the user can change, with the session that will do it. -->
<script lang="ts">
  import type { Field } from "./bridge";
  import { type Editable, faultsAt, leadOf, rename, sessionsOf, type Shown } from "./tasks.svelte";
  import { commandsIn, problemWords, sessionWords, W, willRunWords } from "./words";

  type Props = { project: number; shown: Shown; draft: Editable; at: number; remove: () => void; changed: () => void };
  let { project, shown, draft, at, remove, changed }: Props = $props();
  const lead = $derived(leadOf(project));
  let before = "";
  /** The session is asked to run them, so he sees them before he approves. */
  const commands = $derived(draft.accept.split("\n").flatMap(commandsIn));
</script>

{#snippet faults(field: Field)}
  {#each faultsAt(shown, at, field) as one}<span class="bad" data-fault={field}>✕ {problemWords(one)}</span>{/each}
{/snippet}

<fieldset data-draft={at}>
  <div class="top">
    <label>{W.name}
      <input data-field="name" bind:value={draft.name} oninput={changed} onfocus={() => (before = draft.name.trim())}
        onchange={() => { rename(shown, before, draft.name.trim()); before = draft.name.trim(); changed(); }} />
      {@render faults("name")}
    </label>
    <label>{W.worker}
      <select data-field="session" bind:value={() => (sessionsOf(project).some((one) => one.number === draft.session) ? draft.session : null), (one) => (draft.session = one)}>
        <option value={null}>{W.chooseWorker}</option>
        {#each sessionsOf(project) as one (one.number)}
          <option value={one.number}>{sessionWords(one)}{one.number === lead ? ` (${W.lead})` : ""}</option>
        {/each}
      </select>
    </label>
    <button data-control="quiet" data-do="remove" onclick={remove}>{W.remove}</button>
  </div>
  <label>{W.goal}<textarea data-field="goal" rows="3" bind:value={draft.goal} oninput={changed}></textarea>{@render faults("goal")}</label>
  <label>{W.expected}<textarea data-field="expected" rows="2" bind:value={draft.expected} oninput={changed}></textarea>{@render faults("expected")}</label>
  <label>{W.accept}<textarea data-field="accept" rows="2" bind:value={draft.accept} oninput={changed}></textarea>{@render faults("accept")}</label>
  {#if commands.length}<p class="soft" data-is="will-run">{willRunWords(commands)}</p>{/if}
  <div class="two">
    <label>{W.files}<textarea data-field="files" rows="2" bind:value={draft.files} oninput={changed}></textarea>{@render faults("files")}</label>
    <label>{W.depends}<textarea data-field="depends" rows="2" bind:value={draft.depends} oninput={changed}></textarea>{@render faults("depends")}</label>
  </div>
  {#if draft.files.trim()}
    <label class="check"><input type="checkbox" data-field="own-copy" bind:checked={draft.ownCopy} /> {W.ownCopy}</label>
  {/if}
</fieldset>

<style>
  fieldset {
    margin: 8px 0;
    padding: 8px 10px;
    border: 1px solid var(--l);
    border-radius: 8px;
  }

  .top,
  .two {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 0 10px;
  }

  .top label,
  .two label {
    flex: 1 1 220px;
    min-width: 0;
  }

  /* In the middle of the field beside it: 30 high, with 6 under it. */
  .top > button {
    margin-bottom: 9px;
  }

  .check {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  .bad {
    display: block;
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
