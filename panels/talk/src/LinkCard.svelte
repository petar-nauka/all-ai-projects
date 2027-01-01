<!-- The question before the address of a link is opened, or why it is not opened. -->
<script lang="ts">
  import { around } from "desk-words";
  import { visible } from "./visible";
  import { W } from "./words";

  let { link, who, open, close }: { link: string; who: string; open: (address: string) => void; close: () => void } = $props();

  /** The address as the browser would read it: what is shown is what is opened. */
  const page = $derived.by(() => {
    if (!/^https?:\/\//i.test(link)) return null;
    try {
      return new URL(link);
    } catch {
      return null;
    }
  });
  const first = (button: HTMLButtonElement) => button.focus();
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div
  class="card"
  role="alertdialog"
  aria-label={W.link.title}
  tabindex="-1"
  data-link-asks={page ? "open" : "refused"}
  onkeydown={(e) => e.key === "Escape" && close()}
  {@attach (card) => card.scrollIntoView({ block: "nearest" })}
>
  {#if page}
    {const said = $derived(around((host) => W.link.ask(who, host)))}
    <p>{said.before}<b data-is="host">{page.host}</b>{said.after}</p>
    <pre>{page.href}</pre>
    <div class="buttons">
      <button data-control="quiet" data-do="link-no" {@attach first} onclick={close}>{W.link.no}</button>
      <button data-control="quiet" data-do="link-yes" onclick={() => open(page.href)}>{W.link.yes}</button>
    </div>
  {:else}
    <p>{W.link.refused}</p>
    <pre>{visible(link) || W.link.empty}</pre>
    <div class="buttons"><button data-control="quiet" data-do="link-no" {@attach first} onclick={close}>{W.link.ok}</button></div>
  {/if}
</div>
