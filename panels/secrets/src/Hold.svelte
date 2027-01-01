<!-- A button that does something only while it is held, with the mouse or with the keyboard. Whatever
  takes the hand off it also ends it: another window in front, the page that goes away. -->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { W } from "./words";

  type Props = { label?: string; start: () => void; stop: () => void };
  let { label, start, stop }: Props = $props();
  let held = $state(false);

  function begin() {
    if (held) return;
    held = true;
    start();
  }
  function end() {
    if (!held) return;
    held = false;
    stop();
  }
  onDestroy(end);

  function press(e: PointerEvent & { currentTarget: HTMLElement }) {
    if (e.button) return;
    // From here on the button hears of the release also when it is somewhere else.
    e.currentTarget.setPointerCapture(e.pointerId);
    begin();
  }
  function down(e: KeyboardEvent) {
    if (e.key !== " " && e.key !== "Enter") return end();
    e.preventDefault();
    begin();
  }
</script>

<svelte:window onblur={end} />
<svelte:document onvisibilitychange={end} />
<button
  type="button"
  data-control="quiet"
  data-do="show"
  aria-label={label}
  aria-pressed={held}
  onpointerdown={press}
  onlostpointercapture={end}
  onkeydown={down}
  onkeyup={end}
  onblur={end}>{W.show}</button
>
