<!-- Another name for a group. A name that another group has is not taken: it would join the two. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { sameGroup } from "./list";
  import Question from "./Question.svelte";
  import { W } from "./words";

  type Props = { group: string; groups: string[]; act: (to: string) => void | Promise<void>; close: () => void };
  let { group, groups, act, close }: Props = $props();
  let name = $state(untrack(() => group));
  const taken = $derived(sameGroup(groups.filter((one) => one !== group), name) !== undefined);
</script>

<Question title={W.renameTitle(group)} action={W.renameNow} ready={!!name.trim() && name.trim() !== group && !taken} act={() => act(name.trim())} {close}>
  <input data-field="name" aria-label={W.nameOfGroup} maxlength="60" spellcheck="false" bind:value={name} {@attach (field) => (field.focus(), field.select())} />
  {#if taken}<p role="status">{W.taken}</p>{/if}
</Question>

<style>
  input {
    width: 100%;
    min-height: 28px;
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

  p {
    margin: 6px 0 0;
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
