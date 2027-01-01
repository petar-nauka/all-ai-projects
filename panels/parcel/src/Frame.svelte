<!-- The window of one work, over the program. Esc is the same as the button that leaves. -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";

  type Props = {
    name: string;
    title: string;
    /** Which of its steps is shown: with each new one the keyboard goes to what comes next. */
    step: string;
    wide?: boolean;
    problem?: string;
    /** Nothing while it cannot be left. */
    leave?: () => void;
    /** Enter in a field, and the main button when it is of the kind `submit`. */
    act?: () => void;
    children: Snippet;
    ways: Snippet;
  };
  let { name, title, step, wide = false, problem = "", leave, act, children, ways }: Props = $props();
  let dialog = $state<HTMLDialogElement>();

  $effect(() => {
    void step;
    void tick().then(() => {
      const at = document.activeElement;
      if (!dialog || (at !== dialog && dialog.contains(at))) return;
      // One by one: of a list of selectors the first in the document would answer.
      const first = ["[data-first]", "[data-control=main]:not(:disabled)", "[data-control]:not(:disabled)"];
      first.map((what) => dialog!.querySelector<HTMLElement>(what)).find((one) => one)?.focus();
    });
  });
</script>

<dialog bind:this={dialog} {@attach (d) => d.showModal()} class={{ wide }} data-dialog={name} data-step={step} aria-label={title} oncancel={(e) => (e.preventDefault(), leave?.())}>
  <form onsubmit={(e) => (e.preventDefault(), act?.())} autocomplete="off">
    <h2>{title}</h2>
    {@render children()}
    <!-- They stay in sight however long the text above is. -->
    <div class="ways">
      {#if problem}<p role="alert" data-problem>{problem}</p>{/if}
      {@render ways()}
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(600px, calc(100vw - 32px));
    max-height: 90vh;
    /* What is brought into sight stops above the buttons, which stay at the bottom. */
    scroll-padding-bottom: 80px;
    padding: 0;
    border: 1px solid var(--float-line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: var(--f-parcel-corner, 10px);
    corner-shape: var(--f-parcel-curve, round);
    background: var(--float, light-dark(#ffffff, #1f1f1f));
    box-shadow: var(--f-parcel-shadow, 0 8px 28px var(--shadow, rgb(0 0 0 / 30%)));
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    font-size: var(--f-parcel-letters, 14px);
    line-height: 1.45;
  }

  dialog.wide {
    width: min(820px, calc(100vw - 32px));
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 25%);
  }

  form {
    padding: var(--f-parcel-top, 16px) var(--f-parcel-side, 20px) 0;
    background: inherit;
  }

  h2 {
    margin: 0 0 8px;
    font-family: var(--f-parcel-title-family, inherit);
    font-size: 1.15em;
    font-weight: var(--f-parcel-title-weight, 700);
    overflow-wrap: anywhere;
  }

  .ways {
    position: sticky;
    bottom: 0;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
    margin: 14px calc(-1 * var(--f-parcel-side, 20px)) 0;
    padding: 8px var(--f-parcel-side, 20px) 16px;
    background: inherit;
  }

  .ways p {
    flex-basis: 100%;
    margin: 0;
    color: var(--bad, light-dark(#b01011, #f88070));
    overflow-wrap: anywhere;
  }
</style>
