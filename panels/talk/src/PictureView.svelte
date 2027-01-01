<!-- A picture that waits to be sent, as large as the window lets it. The keyboard stays inside
  until it is closed, and then goes back to the small one. -->
<script lang="ts">
  import { sizeOf } from "./pictures";
  import type { Attached } from "./talk.svelte";
  import { W } from "./words";

  let { picture, close, remove }: { picture: Attached; close: () => void; remove: () => void } = $props();
  const id = $props.id();

  const open = (dialog: HTMLDialogElement) => dialog.showModal();
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
<dialog
  data-is="picture"
  aria-labelledby={id}
  {@attach open}
  onclose={close}
  onkeydown={(e) => e.stopPropagation()}
  onclick={(e) => e.target === e.currentTarget && e.currentTarget.close()}
>
  <div class="inside">
    <p {id}><b>{picture.name}</b> <span data-is="picture-size">{picture.width} × {picture.height}, {sizeOf(picture.bytes)}</span></p>
    <img src={picture.shown} alt={W.picture.alt} />
    <div class="buttons">
      <button data-control="quiet" data-do="picture-close" onclick={(e) => e.currentTarget.closest("dialog")?.close()}>{W.picture.close}</button>
      <button data-control="quiet" data-do="picture-remove" onclick={remove}>{W.picture.remove}</button>
    </div>
  </div>
</dialog>

<style>
  dialog {
    max-width: calc(100vw - 24px);
    max-height: calc(100vh - 24px);
    padding: 0;
    overflow: hidden;
    border: 1px solid var(--l);
    border-radius: var(--f-talk-menu-corner, 8px);
    corner-shape: var(--f-talk-curve, round);
    background: var(--card, light-dark(#ffffff, #20242a));
    color: inherit;
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 55%);
  }

  .inside {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  span {
    color: var(--s);
    white-space: nowrap;
  }

  /* The rest of the box has its place first. */
  img {
    display: block;
    max-width: 100%;
    max-height: calc(100vh - 150px);
    margin: 0 auto;
    object-fit: contain;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space, 4px);
  }
</style>
