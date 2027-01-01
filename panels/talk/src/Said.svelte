<!-- What was found in the kept conversations by the words that are typed, and one of them to be read
  at the passage. The one who draws it has the field, and gives what is typed in it. Nothing here
  starts a program or sends a message: `open` is what a further press does, and is of the panel. -->
<script lang="ts" generics="Own extends Kind = never">
  import { tick, untrack, type Snippet } from "svelte";
  import { Said, SHORTEST } from "./finding.svelte";
  import type { Finder, SaidPlace } from "./said";
  import SaidReading from "./SaidReading.svelte";
  import type { Kind } from "./view";
  import { visible } from "./visible";
  import { W, whenOf } from "./words";

  type Given = {
    finder: Finder<Own>;
    /** Whose folder, account and project are looked in. */
    place: string;
    typed: string;
    who: string;
    /** The conversation that stands in the panel now, by its number. */
    here?: string | null;
    /** What the person knows a conversation by, when there is something better than its first words. */
    nameOf?: (id: string) => string | undefined;
    when?: (at: number) => string;
    /** An entry of a kind that only this program has. */
    own?: Snippet<[entry: Own, link: (address: string) => void]>;
    openLink: (address: string) => void;
    /** Buttons for the conversation that is read. */
    actions?: Snippet<[place: SaidPlace, name: string]>;
    /** One is read now, and the list is not on the page. */
    reading?: boolean;
  };
  let { finder, place, typed, who, here, nameOf, when = whenOf, own, openLink, actions: buttons, reading = $bindable(false) }: Given = $props();

  /** Milliseconds after the last letter. */
  const PAUSE = 250;
  const said = $derived(new Said<Own>(finder, place));
  $effect(() => {
    const now = said;
    const words = typed;
    const soon = setTimeout(() => void untrack(() => now.look(words)), PAUSE);
    return () => clearTimeout(soon);
  });
  $effect(() => {
    const now = said;
    return () => void now.stop();
  });
  $effect.pre(() => void (reading = !!said.reads));

  let list = $state<HTMLElement>();
  const keyOf = (one: SaidPlace) => `${one.place} ${one.entry}`;
  const nameIt = (one: SaidPlace) => visible(nameOf?.(one.id) || one.words) || W.said.noWords;
  const talks = $derived(new Set(said.places.map((one) => one.place)).size);

  /** The words for whose first row the keyboard waits, and what had it then. */
  let goes = $state.raw<{ words: string; from: Element | null } | null>(null);
  /** The keyboard goes to the first row, as soon as there is one for what is typed now. */
  export function first() {
    const words = typed.trim();
    if (words.length < SHORTEST) return;
    goes = { words, from: document.activeElement };
    // Enter waits for no pause.
    if (said.words !== words && !(said.busy && said.asks === words)) void said.look(words);
  }
  $effect(() => {
    if (!goes) return;
    if (goes.words !== typed.trim() || goes.from !== document.activeElement) goes = null;
    else if (said.words === goes.words && said.places.length) {
      goes = null;
      list?.querySelector<HTMLElement>("[data-said]")?.focus();
    }
  });

  /** One step back: from what is read to the list, or the search is called off. `false`: there is
   * none, and the one who draws this closes it. */
  export function back(): boolean {
    const was = said.reads;
    if (!was) return said.stop();
    said.reads = null;
    void tick().then(() => [...(list?.querySelectorAll<HTMLElement>("[data-said]") ?? [])].find((one) => one.dataset.said === keyOf(was.place))?.focus());
    return true;
  }
</script>

{#if said.reads}
  {const { place: found, words, copy } = $derived(said.reads)}
  {#key said.reads}
    <SaidReading {found} {words} {copy} name={nameIt(found)} when={when(copy.at)} {who} {own} {openLink} back={() => void back()}>
      {#snippet actions()}{@render buttons?.(found, nameIt(found))}{/snippet}
    </SaidReading>
  {/key}
{:else}
  <div class="rows" data-is="said-rows" data-words={said.words} aria-busy={said.busy} bind:this={list}>
    <div class="says">
      <p role="status" data-is="said-says" class="soft">
        {#if said.busy}{W.said.busy}
        {:else if said.end === "off"}{W.said.off(said.places.length)}
        {:else if said.end === "full"}{W.said.full(said.places.length)}
        {:else if said.end && said.places.length}{W.said.found(said.places.length, talks, said.searched)}
        {:else if said.end && said.searched}{W.said.nowhere(said.searched)}
        {:else if said.end}{W.said.nothingKept}
        {:else if !said.why && typed.trim().length < SHORTEST}{W.said.type(SHORTEST)}{/if}
      </p>
      {#if said.busy}<button data-control="quiet" data-do="said-stop" title={W.said.stopHint} onclick={() => said.stop()}>{W.said.stop}</button>
      {:else if said.end === "off" || said.why}<button data-control="quiet" data-do="said-again" onclick={() => said.look(typed)}>{W.said.again}</button>{/if}
    </div>
    {#if said.why}<p class="warn" role="alert" data-is="said-why">{said.why}</p>{/if}
    {#if said.refused}<p class="warn" role="alert" data-is="said-refused">{said.refused}</p>{/if}
    {#if said.unread.length}
      <p class="soft" data-is="said-unread">
        {#if said.unread.length === 1}{W.said.unreadOne(visible(said.unread[0]!))}
        {:else}{W.said.unread(said.unread.length, said.unread.map(visible).join(", "))}{/if}
      </p>
    {/if}
    {#if said.places.length}
      <ul aria-label={W.said.list}>
        {#each said.places as one (keyOf(one))}
          <li>
            <button data-row data-said={keyOf(one)} disabled={!!said.opens && said.opens !== one} aria-busy={said.opens === one} onclick={() => said.read(one)}>
              <span class="passage">{one.before ? "… " : ""}{#each one.parts as [text, marked], n (n)}{#if marked}<mark>{visible(text)}</mark>{:else}{visible(text)}{/if}{/each}{one.after ? " …" : ""}</span>
              <small>{#if one.id === here}<b class="here">{W.said.here}</b>{" · "}{/if}{one.person ? W.said.byYou : W.said.byIt(who)} · {W.quotes(nameIt(one))} · {when(one.at)}</small>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

<style>
  .rows {
    flex: 1;
    min-height: 60px;
    /* Room for the ring of the keyboard. */
    margin: -4px -4px 0;
    padding: 4px;
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  .says {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0 var(--control-space, 4px);
    min-height: 26px;
  }

  p {
    margin: 0 0 4px;
  }

  .says p {
    margin: 0;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* A row of a list, and no control of the forms of the theme. */
  [data-row] {
    display: block;
    width: 100%;
    padding: 5px 8px;
    border: 1px solid transparent;
    border-radius: var(--f-talk-small-corner, 6px);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  [data-row]:disabled {
    opacity: 0.5;
    cursor: default;
  }

  [data-row]:focus-visible,
  [data-row]:hover:not(:disabled) {
    background: var(--hover, var(--page, light-dark(#f4f5f7, #17191d)));
  }

  .passage {
    display: block;
    overflow-wrap: anywhere;
  }

  /* The grounds of what is found are see-through in some looks: the letters keep to black or white. */
  mark {
    border-radius: 2px;
    background: var(--editor-found, light-dark(#f7d774, #6b5310));
    color: light-dark(#000000, #ffffff);
  }

  [data-row] small {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    color: var(--s, var(--soft, light-dark(#59626e, #a3acb8)));
    overflow-wrap: anywhere;
  }

  .here {
    color: var(--text, inherit);
  }
</style>
