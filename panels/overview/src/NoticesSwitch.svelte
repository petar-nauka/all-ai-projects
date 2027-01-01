<!-- The one switch for the notices of Windows. -->
<script lang="ts">
  import { setNotices } from "./bridge";
  import { begin, picture } from "./picture.svelte";
  import { W } from "./words";

  begin();
  let problem = $state("");

  function change(e: Event & { currentTarget: HTMLInputElement }) {
    problem = "";
    const box = e.currentTarget;
    // The box shows what the bridge says, also when it was not asked with success.
    setNotices(box.checked).catch((e) => {
      problem = String(e);
      box.checked = picture.notices.on;
    });
  }
</script>

<label>
  <input type="checkbox" data-do="notices" checked={picture.notices.on} onchange={change} />
  {W.notices}
</label>
{#if problem || picture.notices.trouble}<span role="alert">{problem || picture.notices.trouble}</span>{/if}

<style>
  label {
    white-space: nowrap;
  }

  span {
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
