<!-- The page „Клавиши“: every command with its key, by group. It keeps nothing: each change goes to
  the window as a value, and what is shown changes when the window gives new `keys`. -->
<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import Sign from "../../../theme/signs/Sign.svelte";
  import { type Changes, heldWords, hush, isHeld, type Keys, keyOf, keysOf, listen, words, writesSign } from "./keys";
  import { allWords, brokenWords, countWords, missingWords, newsWords, noneOnKey, notAside, notKept, takenWords, W, whereWords } from "./words";

  type Props = {
    keys: Keys;
    /** Keeps this value, and gives the page the keys made from it. What it throws is said here. */
    keep: (changes: Changes) => void | Promise<void>;
    /** The way to where he came from, when the page is one of a window. */
    back?: { words: string; go: () => void };
    /** What was kept cannot be read, and why, a sentence. The window gives the first keys then. Nothing
     * is written over it: a key can be changed only after `aside` has put it in another place. */
    broken?: { why: string; aside: () => void | Promise<void> };
  };
  let { keys, keep, back, broken }: Props = $props();

  /** The search, when the page waits for the key to look for; no name of a command. */
  const SEARCH = "";
  let page: HTMLElement;
  let text = $state("");
  let byKey = $state<string>();
  /** For whom the page waits for a key. */
  let waits = $state<string>();
  let held = $state("");
  let refused = $state("");
  let question = $state<{ id: string; key: string; taken: string[] }>();
  let askAll = $state(false);
  let news = $state("");
  let problem = $state("");
  /** The command changed last stays in sight when the search no longer finds it by its old key. */
  let last = $state<string>();
  /** The key that ended the waiting, while it is still down. */
  let down = "";

  const found = $derived(new Set(keys.search(text, byKey).map((c) => c.id)));
  const shown = $derived(keys.commands.filter((c) => found.has(c.id) || c.id === last));
  const groups = $derived([...new Set(shown.map((c) => c.group))]);
  const looks = $derived(!!text.trim() || byKey !== undefined);

  const inRow = (id: string, what: string) => page.querySelector<HTMLElement>(`[data-command="${CSS.escape(id)}"] ${what}`);
  const focusOn = async (id: string, what: string) => {
    await tick();
    (id === SEARCH ? page.querySelector<HTMLElement>("[data-do=by-key]") : inRow(id, what))?.focus();
  };

  function wait(id: string) {
    listen(true);
    [waits, held, refused, question, problem, news] = [id, "", "", undefined, "", ""];
  }
  function stop() {
    listen(false);
    [waits, held, refused] = [undefined, "", ""];
  }
  onDestroy(() => listen(false));

  /** Before anything else on the page sees it, a terminal and the window among them. */
  function pressed(e: KeyboardEvent) {
    const mine = waits !== undefined || (e.repeat && e.code === down);
    if (!e.repeat) down = "";
    if (!mine) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    if (waits === undefined || e.repeat) return;
    held = isHeld(e.code) ? heldWords(e) : "";
    if (isHeld(e.code)) return;
    const id = waits;
    const key = keyOf(e);
    if (!key) {
      refused = writesSign(e) ? W.sign : W.unknown;
      return;
    }
    const { refused: why, taken } = key === "Escape" || id === SEARCH ? {} : keys.try(id, key);
    if (why) {
      refused = why;
      return;
    }
    hush((down = e.code));
    stop();
    if (key === "Escape") void focusOn(id, "[data-do=change]");
    else if (id === SEARCH) {
      [byKey, last] = [key, undefined];
      void focusOn(id, "");
    } else if (taken) ask(id, key, taken);
    else void give(id, key);
  }
  function released(e: KeyboardEvent) {
    if (waits === undefined) return;
    // Alt alone would open the menu of the window.
    e.preventDefault();
    e.stopImmediatePropagation();
    held = heldWords(e);
  }
  /** A press of the mouse elsewhere gives up. */
  function away(e: PointerEvent) {
    if (waits !== undefined && !(e.target as Element).closest?.("[data-asks]")) stop();
  }

  function ask(id: string, key: string, taken: string[]) {
    question = { id, key, taken };
    void focusOn(id, "[data-do=take]");
  }
  function giveUp(id: string) {
    stop();
    question = undefined;
    void focusOn(id, "[data-do=change]");
  }
  function first(id: string) {
    const key = keys.command(id).first;
    [question, problem, news] = [undefined, "", ""];
    const { taken } = key ? keys.try(id, key) : {};
    if (key && taken) ask(id, key, taken);
    else void give(id, key);
  }

  async function give(id: string, key: string | null) {
    const before = keys;
    const value = keys.give(id, key);
    question = undefined;
    problem = news = "";
    try {
      await keep(value);
      last = id;
      news = newsWords(before, keysOf(before.commands, value), id);
    } catch (why) {
      problem = notKept(why);
    }
    void focusOn(id, "[data-do=change]");
  }
  async function giveAll() {
    askAll = false;
    problem = news = "";
    try {
      await keep({});
      last = undefined;
      news = W.allBack;
    } catch (why) {
      problem = notKept(why);
    }
  }
  async function putAside() {
    problem = news = "";
    try {
      await broken?.aside();
    } catch (why) {
      problem = notAside(why);
    }
  }
  function clear() {
    [text, byKey, last] = ["", undefined, undefined];
    page.querySelector<HTMLElement>("input")?.focus();
  }
</script>

<svelte:window onkeydowncapture={pressed} onkeyupcapture={released} onpointerdowncapture={away} onblur={() => (held = "")} />

{#snippet waiting(id: string, say: string)}
  <div class="asks" data-asks="key" role="group" aria-label={say} tabindex="-1" {@attach (box) => box.focus()}>
    <kbd class="now" data-held>{held || "…"}</kbd>
    <p>{#if refused}<strong role="alert" data-refused>{refused}</strong> {W.still}{:else}{say}{/if}</p>
    <button type="button" data-control="quiet" data-do="cancel" onclick={() => giveUp(id)}>{W.cancel}</button>
  </div>
{/snippet}

<section class="keys" aria-label={W.page} bind:this={page}>
  <header>
    {#if back}<div class="back"><button type="button" data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button></div>{/if}
    <h1>{W.page}</h1>
    <div class="find">
      <input type="text" data-field="search" placeholder={W.search} aria-label={W.search} spellcheck="false" bind:value={text} oninput={() => ([last, news] = [undefined, ""])} />
      {#if byKey}<kbd data-by>{words(byKey)}</kbd>{/if}
      {#if looks}<button type="button" data-control="sign" data-do="clear" aria-label={W.clear} title={W.clear} onclick={clear}><Sign name="close" /></button>{/if}
    </div>
    <button type="button" data-control="quiet" data-do="by-key" aria-pressed={waits === SEARCH} onclick={() => wait(SEARCH)}>{W.byKey}</button>
    <button type="button" data-control="quiet" data-do="all" disabled={!keys.differs || !!broken} onclick={() => (stop(), (question = undefined), (askAll = true))}>{W.all}</button>
    {#if waits === SEARCH}{@render waiting(SEARCH, W.pressAny)}{/if}
    <p class="news" role="status" data-news>{news || (looks ? (byKey && !found.size ? noneOnKey(words(byKey)) : found.size ? countWords(found.size, keys.commands.length) : W.notFound) : "")}</p>
    {#if problem}<p class="problem" role="alert" data-problem>{problem}</p>{/if}
    {#if broken}
      <div class="broken" role="alert" data-broken>
        <p>{brokenWords(broken.why)}</p>
        <button type="button" data-control="main" data-do="aside" onclick={() => void putAside()}>{W.aside}</button>
      </div>
    {/if}
  </header>

  <div class="list">
    {#each groups as group (group)}
      <h3>{group}</h3>
      <ul aria-label={group}>
        {#each shown.filter((c) => c.group === group) as c (c.id)}
          {const key = $derived(keys.shown(c.id))}
          {const missing = $derived(missingWords(keys, c.id, words))}
          <li data-command={c.id}>
            <span class="name">{c.words} <small>{whereWords(c)}</small></span>
            {#if key}<kbd data-key>{key}</kbd>{:else}<span class="none" data-key>{W.none}</span>{/if}
            <span class="buttons">
              <button type="button" data-control="quiet" data-do="change" disabled={!!broken} aria-label={`${W.change}: ${c.words}`} onclick={() => wait(c.id)}>{W.change}</button>
              {#if key}<button type="button" data-control="quiet" data-do="remove" disabled={!!broken} aria-label={`${W.remove}: ${c.words}`} onclick={() => void give(c.id, null)}>{W.remove}</button>{/if}
              {#if keys.changed(c.id)}<button type="button" data-control="quiet" data-do="first" disabled={!!broken} aria-label={`${W.first}: ${c.words}`} title={c.first ? words(c.first) : W.none} onclick={() => first(c.id)}>{W.first}</button>{/if}
            </span>
            {#if missing}<p class="missing" data-missing>{missing}</p>{/if}
            {#if waits === c.id}
              {@render waiting(c.id, W.press)}
            {:else if question?.id === c.id}
              {const { key: asked, taken } = $derived(question)}
              <div class="asks" data-asks="taken" role="alertdialog" aria-label={W.take} tabindex="-1" onkeydown={(e) => e.key === "Escape" && giveUp(c.id)}>
                <kbd class="now">{words(asked)}</kbd>
                <p>{takenWords(keys, words(asked), taken, c.id)}</p>
                <button type="button" data-control="main" data-do="take" onclick={() => void give(c.id, asked)}>{W.take}</button>
                <button type="button" data-control="quiet" data-do="cancel" onclick={() => giveUp(c.id)}>{W.cancel}</button>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {/each}
  </div>
</section>

{#if askAll}
  <dialog {@attach (dialog) => dialog.showModal()} aria-label={W.allTitle} onclose={() => (askAll = false)}>
    <h2>{W.allTitle}</h2>
    <p>{allWords(keys.differs)}</p>
    <div class="answers">
      <button type="button" data-control="main" data-tone="danger" data-do="all-now" onclick={() => void giveAll()}>{W.allNow}</button>
      <!-- svelte-ignore a11y_autofocus -->
      <button type="button" data-control="quiet" data-do="cancel-all" autofocus onclick={() => (askAll = false)}>{W.cancel}</button>
    </div>
  </dialog>
{/if}

<style>
  .keys {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    font-size: 14px;
  }

  /* As wide as the other pages of the window. The list goes under the head, which stays: what a change
     did is told there. */
  header,
  .list {
    width: 100%;
    max-width: 1080px;
    margin: 0 auto;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
    padding: 24px 24px 8px;
    border-bottom: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  .back,
  h1 {
    flex-basis: 100%;
  }

  h1 {
    margin: 0 0 4px;
    font-size: 24px;
    font-weight: 600;
  }

  .back + h1 {
    margin-top: 8px;
  }

  h3 {
    margin: 0 0 6px;
    font-size: 1.05em;
    font-weight: 600;
  }

  ul + h3 {
    margin-top: 20px;
  }

  .find {
    display: flex;
    flex: 1 1 220px;
    align-items: center;
    gap: 6px;
    max-width: 420px;
  }

  input {
    flex: 1;
    min-width: 0;
    min-height: 28px;
    padding: 3px 8px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-keys-field, 6px);
    corner-shape: var(--f-keys-curve, round);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: inherit;
  }

  input::placeholder {
    color: var(--soft, light-dark(#616161, #9d9d9d));
  }

  input:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .news {
    flex-basis: 100%;
    min-height: 1.45em;
    color: var(--soft, light-dark(#616161, #9d9d9d));
  }

  .problem {
    flex-basis: 100%;
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .broken {
    display: flex;
    flex: 1 1 100%;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-keys-note, 6px);
    corner-shape: var(--f-keys-curve, round);
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  .broken p {
    flex-basis: 100%;
  }

  .list {
    flex: 1;
    min-height: 0;
    overflow: auto;
    /* A button that is brought into sight comes with the whole of its row. */
    scroll-padding: 28px 0;
    padding: 16px 24px 24px;
  }

  /* One sheet for a group. */
  ul {
    margin: 0;
    padding: 0;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-keys-note, 6px);
    corner-shape: var(--f-keys-curve, round);
    background: var(--card, light-dark(#ffffff, #1f1f1f));
    list-style: none;
  }

  /* The name, the key, the buttons, each where it is in the other rows, however many the buttons are.
     What is asked takes the whole line under them. */
  li {
    display: grid;
    grid-template-columns: minmax(180px, 1fr) minmax(130px, max-content) minmax(330px, 380px);
    align-items: center;
    gap: 2px 12px;
    padding: 4px 12px;
  }

  li + li {
    border-top: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  small,
  .none,
  .missing {
    color: var(--soft, light-dark(#616161, #9d9d9d));
  }

  small {
    margin-left: 6px;
    font-size: 0.9em;
  }

  .missing,
  .asks {
    grid-column: 1 / -1;
  }

  kbd {
    justify-self: start;
    padding: 1px 7px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-keys-key, 5px);
    corner-shape: var(--f-keys-curve, round);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: inherit;
    font-size: 0.93em;
    white-space: nowrap;
  }

  .buttons,
  .answers {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }

  .asks {
    display: flex;
    flex: 1 1 100%;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 6px 4px;
    outline: none;
  }

  .asks p {
    flex: 1 1 240px;
  }

  .now {
    min-width: 64px;
    border-color: var(--focus, light-dark(#005fb8, #0078d4));
    text-align: center;
  }

  strong {
    color: var(--bad, light-dark(#b01011, #f88070));
    font-weight: 600;
  }

  @media (max-width: 760px) {
    li {
      grid-template-columns: 1fr auto;
    }

    .buttons {
      grid-column: 1 / -1;
    }
  }

  dialog {
    width: min(420px, calc(100vw - 32px));
    padding: 16px 20px;
    border: 1px solid var(--float-line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: var(--f-keys-box, 10px);
    corner-shape: var(--f-keys-curve, round);
    background: var(--float, light-dark(#ffffff, #1f1f1f));
    box-shadow: var(--f-keys-shadow, 0 8px 28px var(--shadow, rgb(0 0 0 / 30%)));
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    font-size: 14px;
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 25%);
  }

  dialog h2 {
    margin: 0 0 8px;
    font-size: 1.15em;
  }

  .answers {
    margin-top: 14px;
  }
</style>
