<!-- The button "Облик" and what hangs from it: the language, the theme, the nine looks, the terminals and the
  buttons. A choice is seen at once behind it, so it covers little and shuts nothing off. -->
<script lang="ts">
  import LookFields from "./LookFields.svelte";
  import { W } from "./words";

  let box: HTMLElement;
  let open = $state(false);
</script>

<button
  data-control="quiet"
  popovertarget="look-choice"
  data-do="look"
  aria-haspopup="dialog"
  aria-expanded={open}
  title={W.look.hint}>{W.look.title}</button
>
<div
  id="look-choice"
  popover="auto"
  role="dialog"
  aria-label={W.look.dialog}
  bind:this={box}
  ontoggle={(e) => {
    open = e.newState === "open";
    if (open) box.querySelector<HTMLElement>("[name=theme]:checked")?.focus();
  }}
>
  <LookFields />
</div>

<style>
  /* Beside its button, where there is more room: over it in the bar at the bottom, under it at the
     top of a page. It is never too high for a side, for it scrolls, so by itself it would not turn. */
  #look-choice {
    inset: auto;
    position-area: block-start span-inline-start;
    position-try: most-height flip-block;
    /* Wider only where the letters of a look need it. */
    width: min-content;
    min-width: 300px;
    max-height: calc(100% - 12px);
    box-sizing: border-box;
    margin: 6px 0;
    padding: 12px 14px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-float-corner);
    corner-shape: var(--f-curve);
    background: var(--float);
    color: var(--text);
    box-shadow: var(--f-float-shadow);
    font-size: 14px;
    white-space: normal;
  }
</style>
