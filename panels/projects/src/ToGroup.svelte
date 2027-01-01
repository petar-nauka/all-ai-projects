<!-- Into which group a project goes: one that is there, a new one, or none. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { type Project, sameGroup } from "./list";
  import Question from "./Question.svelte";
  import { W } from "./words";

  type Props = { project: Pick<Project, "name" | "group">; groups: string[]; act: (group: string | null) => void | Promise<void>; close: () => void };
  let { project, groups, act, close }: Props = $props();

  /** The place in the list of groups; -1 is none and -2 is the new one. */
  let chosen = $state(untrack(() => (project.group === null ? (groups.length ? -1 : -2) : groups.indexOf(project.group))));
  let name = $state("");
  // The list can change while the question stands: what was chosen is kept by its name.
  const all = untrack(() => groups);
  const group = $derived(chosen === -1 ? null : chosen === -2 ? (sameGroup(groups, name) ?? name.trim()) : all[chosen]!);
</script>

<Question title={W.whichGroup} action={W.move} ready={group !== "" && group !== project.group} act={() => act(group)} {close}>
  <p class="name">{project.name}</p>
  <div class="all" role="radiogroup" aria-label={W.whichGroup}>
    {#each all as one, n (one)}<label><input type="radio" name="group" value={n} bind:group={chosen} /> <span>{one}</span></label>{/each}
    {#if all.length}<label><input type="radio" name="group" value={-1} bind:group={chosen} /> <span>{W.noGroup}</span></label>{/if}
    <label><input type="radio" name="group" value={-2} bind:group={chosen} /> <span>{W.newGroup}</span></label>
  </div>
  <input class="new" data-field="group" aria-label={W.nameOfGroup} placeholder={W.nameOfGroup} maxlength="60" spellcheck="false" bind:value={name} onfocus={() => (chosen = -2)} />
</Question>

<style>
  .name {
    margin: 0 0 8px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .all {
    max-height: 40vh;
    padding: 2px;
    overflow-y: auto;
  }

  label {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 26px;
  }

  label span {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .new {
    width: 100%;
    min-height: 28px;
    margin-top: 6px;
    padding: 3px 8px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: 6px;
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: inherit;
  }

  input:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }

  input {
    accent-color: var(--accent, light-dark(#005fb8, #4daafc));
  }

  .new::placeholder {
    color: var(--field-hint, light-dark(#767676, #989898));
    opacity: 1;
  }
</style>
