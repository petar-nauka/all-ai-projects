<!-- The page „Тайни“: the names of the keys and passwords, for which projects they are, and what can
  be done with one. A value comes here only while a button is held; „Копирай“ does not bring it. -->
<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import * as bridge from "./bridge";
  import type { Copied, Page, Secret, Trouble } from "./bridge";
  import Dialog from "./Dialog.svelte";
  import Hold from "./Hold.svelte";
  import Form from "./Form.svelte";
  import LockBox from "./LockBox.svelte";
  import LockLine from "./LockLine.svelte";
  import { L } from "./lockWords";
  import Unlock from "./Unlock.svelte";
  import { asideWords, asTrouble, canBePutAside, changedWords, copiedWords, forWords, leftWords, paysWords, removeTitle, troubleWords, W } from "./words";

  /** The way to where he came from, when the page is one of a window, and to the page of what the
   * sessions used; `line`: to the text there that a session gets at its start. `servers`: to the
   * MCP servers, which get keys from here. */
  let { back, uses, servers }: { back?: { words: string; go: () => void }; uses?: (line: boolean) => void; servers?: () => void } = $props();

  let page = $state.raw<Page>();
  /** Why there is no list. */
  let trouble = $state.raw<Trouble>();
  let form = $state.raw<{ secret?: Secret }>();
  let leaving = $state.raw<Secret>();
  let aside = $state(false);
  let copied = $state.raw<Copied | null>(null);
  let news = $state("");
  /** What was refused for one secret, beside its buttons. */
  let refused = $state.raw<{ number: number; words: string }>();
  let shown = $state.raw<{ number: number; value: string }>();

  let asked = 0;
  async function load() {
    const mine = ++asked;
    const [now, why] = await bridge.list().then((page) => [page] as const, (why) => [undefined, asTrouble(why)] as const);
    // An answer that a later one has passed is an old one.
    if (mine === asked) [page, trouble] = [now, why];
  }

  let gone = false;
  let timer: ReturnType<typeof setTimeout>;
  /** Asks how long the copy stays, until it is there no more. */
  async function follow() {
    clearTimeout(timer);
    const now = await bridge.copied().catch(() => null);
    if (gone) return;
    if (copied && !now) news = W.cleared;
    copied = now;
    clearTimeout(timer);
    if (now) timer = setTimeout(follow, 300);
  }
  onMount(() => {
    void load();
    // A copy goes on while the page is not in front.
    void follow();
  });
  onDestroy(() => {
    gone = true;
    clearTimeout(timer);
    hide();
  });

  function quiet() {
    news = "";
    refused = undefined;
  }
  const refuse = (secret: Secret) => (why: unknown) => {
    refused = { number: secret.number, words: troubleWords(why, () => secret.name) };
    if (asTrouble(why).kind !== "clipboardBusy") void load();
  };

  const locked = $derived(page?.lock.state === "locked");
  /** Who waits for the password. */
  let unlocking = $state.raw<(open: boolean) => void>();
  const ask = () => new Promise<boolean>((open) => (unlocking = open));
  function tell(open: boolean) {
    const waits = unlocking;
    unlocking = undefined;
    waits?.(open);
  }
  /** Before anything that needs a value or changes something. */
  const unlocked = async () => !locked || (await ask());
  let box = $state<"on" | "change" | "off" | "hello">();
  async function helloOff() {
    quiet();
    news = await bridge.setHello(null).then(() => L.helloIsOff, (why) => troubleWords(why, nameOf));
    await load();
  }
  let forgotten = $state(false);

  async function add() {
    quiet();
    if (await unlocked()) form = {};
  }
  async function change(secret: Secret) {
    quiet();
    if (await unlocked()) form = { secret };
  }
  async function askRemove(secret: Secret) {
    quiet();
    if (await unlocked()) leaving = secret;
  }

  async function copy(secret: Secret) {
    quiet();
    if (!(await unlocked())) return;
    await bridge.copy(secret.number).then(follow, refuse(secret));
  }
  async function clear() {
    // What cannot be cleared now is said by `late` when its time comes.
    await bridge.clear().catch((why) => (news = troubleWords(why)));
    await follow();
  }

  /** Counts the holds, so that a value that comes after the button was let go is not shown. */
  let holds = 0;
  async function show(secret: Secret) {
    quiet();
    const mine = ++holds;
    const value = await bridge.show(secret.number).catch(refuse(secret));
    if (mine === holds && typeof value === "string") shown = { number: secret.number, value };
  }
  function hide() {
    holds++;
    shown = undefined;
  }

  const nameOf = (number: number) => page?.secrets.find((s) => s.number === number)?.name;
</script>

<!-- Not under an open form: a list that cannot be read then would take the form away, with what is typed. -->
<svelte:window onfocus={() => form || void load()} />

<section class="secrets" aria-label={W.page}>
  <header>
    {#if back}<div class="back"><button type="button" data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button></div>{/if}
    <h1>{W.page}</h1>
    <button type="button" data-control="main" data-do="add" disabled={!page} onclick={() => void add()}>{W.add}</button>
    {#if uses}<button type="button" data-control="quiet" data-do="uses" onclick={() => uses(false)}>{W.uses}</button>{/if}
    {#if servers}<button type="button" data-control="quiet" data-do="servers" onclick={servers}>{W.servers}</button>{/if}
    {#if page}
      <LockLine
        lock={page.lock}
        hello={page.hello}
        helloOff={() => void helloOff()}
        unlock={() => (quiet(), void ask())}
        lockNow={() => (quiet(), hide(), void bridge.lockNow().finally(() => (void load(), void follow())))}
        box={(what) => (quiet(), (box = what))}
      />
    {/if}
    <p class="guards" data-guards>{page && page.lock.state !== "off" ? L.guards : W.guards}</p>
    {#if page && page.lock.state !== "off" && !page.withWindows}<p class="guards" data-not-heard><b>{L.notHeard}</b></p>{/if}
    {#if copied}
      <div class="copied" data-copied={copied.number}>
        <p role="status">{copied.late ? W.late : copiedWords(nameOf(copied.number))}</p>
        <!-- Not read aloud each second. -->
        {#if !copied.late}<span aria-hidden="true" data-left>{leftWords(copied.left)}</span>{/if}
        <button type="button" data-control="quiet" data-do="clear" onclick={() => void clear()}>{W.clear}</button>
      </div>
    {/if}
    <p class="news" role="status" data-news>{news}</p>
  </header>

  <div class="list">
    {#if trouble}
      <div class="trouble" role="alert" data-trouble={trouble.kind}>
        <p>{troubleWords(trouble)}</p>
        <button type="button" data-control="quiet" data-do="again" onclick={() => void load()}>{W.again}</button>
        {#if canBePutAside(trouble)}<button type="button" data-control="quiet" data-do="aside" onclick={() => (aside = true)}>{W.aside}</button>{/if}
      </div>
    {:else if !page}
      <p class="soft">{W.loading}</p>
    {:else if !page.secrets.length}
      <p class="soft" data-empty>{W.empty}</p>
    {:else}
      <!-- Not in the head: in a small window the question of a session would lie over its button. -->
      {#if uses}
        <p class="guards told" data-told>
          {W.told}
          <button type="button" data-control="quiet" data-do="line" onclick={() => uses(true)}>{W.toTold}</button>
        </p>
      {/if}
      <ul aria-label={W.page}>
        {#each page.secrets as secret (secret.number)}
          <li data-secret={secret.number}>
            <div class="what">
              <strong data-name>{secret.name}</strong>
              {#if secret.ask}<span class="ask" data-ask>{W.asks}</span>{/if}
              {#if secret.address}<span class="said" data-address>{secret.address}</span>{/if}
              {#if secret.note}<span class="said" data-note>{secret.note}</span>{/if}
              <small data-for>{forWords(secret, page.projects)}</small>
              <small data-changed>{changedWords(secret)}</small>
            </div>
            <div class="buttons">
              <button type="button" data-control="quiet" data-do="copy" aria-label={`${W.copy}: ${secret.name}`} onclick={() => void copy(secret)}>{W.copy}</button>
              {#if locked}
                <!-- Not held: under the hand the box for the password comes. -->
                <button type="button" data-control="quiet" data-do="show" aria-label={`${W.show}: ${secret.name}`} onclick={() => (quiet(), void ask())}>{W.show}</button>
              {:else}
                <Hold label={`${W.show}: ${secret.name}`} start={() => void show(secret)} stop={hide} />
              {/if}
              <button type="button" data-control="quiet" data-do="change" aria-label={`${W.change}: ${secret.name}`} onclick={() => void change(secret)}>{W.change}</button>
              <button type="button" data-control="quiet" data-tone="danger" data-do="remove" aria-label={`${W.remove}: ${secret.name}`} onclick={() => void askRemove(secret)}>{W.remove}</button>
            </div>
            {#if shown?.number === secret.number}<pre data-value>{shown.value}</pre>{/if}
            {#if refused?.number === secret.number}<p class="refused" role="alert" data-refused>{refused.words}</p>{/if}
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</section>

{#if form && page}
  <Form {page} secret={form.secret} done={(stays) => (stays && (news = W.stays), void load())} unlock={ask} close={() => (form = undefined)} />
{/if}

{#if leaving}
  {const { number, name } = $derived(leaving)}
  <Dialog name="remove" title={removeTitle(name)} action={W.remove} danger act={() => bridge.remove(number).finally(load)} close={() => (leaving = undefined)}>
    {#if paysWords(leaving, false)}<p class="text" data-what="pays"><b>{paysWords(leaving, false)}</b></p>{/if}
    <p class="text">{W.removeText}</p>
  </Dialog>
{/if}

{#if unlocking}
  <Unlock hello={!!page?.hello} close={(open) => (tell(open), void load())} forgot={() => (tell(false), (forgotten = true))} />
{/if}

{#if box && page}
  <LockBox what={box} withWindows={page.withWindows} hello={page.hello} shortest={page.shortestPassword} {nameOf} done={(words) => ((news = words), void load())} close={() => (box = undefined)} />
{/if}

{#if forgotten}
  <Dialog name="forgotten" title={L.asideTitle} action={W.aside} danger act={() => bridge.putLockedAside().then((file) => (news = asideWords(file))).finally(load)} close={() => (forgotten = false)}>
    {#if page?.hello}<p class="text" data-what="hello-first"><b>{L.helloFirst}</b></p>{/if}
    <p class="text">{L.asideText}</p>
  </Dialog>
{/if}

{#if aside}
  <Dialog name="aside" title={W.asideTitle} action={W.aside} act={() => bridge.putAside().then((file) => (news = asideWords(file))).finally(load)} close={() => (aside = false)}>
    <p class="text">{W.asideText}</p>
  </Dialog>
{/if}

<style>
  .secrets {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    font-size: 14px;
  }

  /* As wide as the other pages of the window. The list goes under the head, which stays: the copy that
     waits for its end is told there. */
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
    padding: 24px 24px 12px;
    border-bottom: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  .back {
    flex-basis: 100%;
  }

  h1 {
    flex: 1;
    margin: 0;
    font-size: 24px;
    font-weight: 600;
  }

  .back + h1 {
    margin-top: 8px;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .guards,
  .news {
    flex-basis: 100%;
    color: var(--soft, light-dark(#616161, #9d9d9d));
  }

  .guards {
    font-size: 0.93em;
  }

  .told {
    margin-bottom: 10px;
  }

  .news:empty {
    display: none;
  }

  .copied {
    display: flex;
    flex: 1 1 100%;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
    padding: 6px 10px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-secrets-note, 6px);
    corner-shape: var(--f-secrets-curve, round);
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  .copied span {
    color: var(--soft, light-dark(#616161, #9d9d9d));
    font-variant-numeric: tabular-nums;
  }

  .list {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 14px 24px 24px;
  }

  ul {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(200px, 1fr) auto;
    align-items: center;
    gap: 4px 12px;
    padding: 10px 12px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-secrets-note, 6px);
    corner-shape: var(--f-secrets-curve, round);
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  .what {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  strong {
    font-weight: 600;
  }

  .said {
    display: block;
    overflow-wrap: anywhere;
  }

  .ask {
    margin-left: 6px;
    padding: 0 6px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: 5px;
    color: var(--soft, light-dark(#616161, #9d9d9d));
    font-size: 0.86em;
    white-space: nowrap;
  }

  small {
    display: block;
    color: var(--soft, light-dark(#616161, #9d9d9d));
    font-size: 0.9em;
  }

  .soft {
    padding: 8px;
    color: var(--soft, light-dark(#616161, #9d9d9d));
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }

  pre,
  .refused {
    grid-column: 1 / -1;
  }

  pre {
    max-height: 240px;
    margin: 0;
    padding: 6px 10px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-secrets-note, 6px);
    corner-shape: var(--f-secrets-curve, round);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: 13px/1.45 Consolas, "Cascadia Mono", monospace;
    overflow: auto;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
    /* It is there to be read: a copy goes only through the button. */
    user-select: none;
  }

  .refused,
  .trouble p {
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .trouble {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
    padding: 8px;
  }

  .trouble p {
    flex-basis: 100%;
  }

  .text {
    margin: 0;
  }

  @media (max-width: 860px) {
    li {
      grid-template-columns: 1fr;
    }
  }
</style>
