<!-- A field for a password. It is seen only while the button beside it is held. -->
<script lang="ts">
  import Hold from "./Hold.svelte";

  type Props = { label: string; field: string; value: string; hint?: string; first?: boolean };
  let { label, field, value = $bindable(), hint, first = false }: Props = $props();
  const own = $props.id();
  let clear = $state(false);
  const begin = (input: HTMLInputElement) => {
    if (first) input.focus();
  };
</script>

<div class="line">
  <label for={own}>{label}</label>
  <div class="field">
    <!-- „off“: the browser under the page is not to keep it. -->
    <input id={own} data-field={field} type={clear ? "text" : "password"} spellcheck="false" autocomplete="off" autocapitalize="off" aria-describedby={hint ? `${own}-hint` : undefined} bind:value {@attach begin} />
    <Hold start={() => (clear = true)} stop={() => (clear = false)} />
  </div>
  {#if hint}<p id="{own}-hint">{hint}</p>{/if}
</div>

<style>
  .line {
    display: grid;
    gap: 3px;
    margin-bottom: 10px;
  }

  .field {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }

  input {
    flex: 1 1 200px;
    min-width: 0;
    padding: 4px 8px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-secrets-field, 6px);
    corner-shape: var(--f-secrets-curve, round);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: inherit;
  }

  /* The eye of the browser would leave the password in sight; the button beside the field does not. */
  input::-ms-reveal {
    display: none;
  }

  p {
    margin: 0;
    color: var(--soft, light-dark(#616161, #9d9d9d));
    font-size: 0.93em;
  }
</style>
