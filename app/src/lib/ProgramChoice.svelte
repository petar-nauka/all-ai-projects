<!-- What a session in which nothing was started yet is begun with. A plain terminal is no session: it has a
  sign of its own in the row. -->
<script lang="ts">
  import Sign from "../../../theme/signs/Sign.svelte";
  import type { Client } from "./desk";
  import { notYet, PROGRAMS } from "./programs";
  import { W } from "./words";

  let { now, disabled, change }: { now: Client; disabled: boolean; change: (client: Client) => void } = $props();
</script>

<fieldset {disabled}>
  <legend>{W.program.title}</legend>
  {#each PROGRAMS as { id, sign, name } (id)}
    {#if id !== "terminal"}
      <label class={{ chosen: id === now }}>
        <input
          type="radio"
          name="program"
          value={id}
          checked={id === now}
          onchange={(e) => {
            notYet(e, now);
            change(id);
          }}
        />
        <Sign name={sign} size={16} />
        <span>{name} {#if id === "opencode"}<span class="soft">{W.program.other}</span>{/if}</span>
      </label>
    {/if}
  {/each}
</fieldset>
