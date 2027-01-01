<!-- The client of a session in which nothing was started yet. A plain terminal is no session: it
  has a sign of its own in the row. -->
<script lang="ts">
  import Sign from "../../../theme/signs/Sign.svelte";
  import { type Kind, notYet, paidIn, PROGRAMS } from "./programs";
  import { W } from "./words";

  let { now, disabled, change }: { now: Kind; disabled: boolean; change: (kind: Kind) => void } = $props();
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
        <span>{name} {#if paidIn(id)}<span class="soft">{W.program.paid}</span>{/if}</span>
      </label>
    {/if}
  {/each}
  <label class={{ chosen: now === "other-model" }}>
    <input
      type="radio"
      name="program"
      value="other-model"
      checked={now === "other-model"}
      onchange={(e) => {
        notYet(e, now);
        change("other-model");
      }}
    />
    <span>{W.otherModel} <span class="soft">{W.program.paid}</span></span>
  </label>
</fieldset>
