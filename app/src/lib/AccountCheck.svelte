<!-- Why a session does not start, or what has changed under one that works, and what the user can do. -->
<script lang="ts">
  import { canVisit, isFirstLogin, parts, words, type Seen } from "./accounts";
  import { L } from "./accountWords";
  import { clients, type Client } from "./desk";
  import { P } from "./pageWords";

  interface Props {
    seen: Seen;
    client: Client;
    label: string;
    /** The client is asked again now. */
    busy: boolean;
    /** Nothing can be pressed for a moment, though nothing is being checked. */
    waits: boolean;
    /** Its program goes on, whatever was heard. */
    runs?: boolean;
    /** The client is open for a login already. */
    visiting?: boolean;
    /** It was heard right after a login that the user has made from here. */
    own?: boolean;
    answer: (yes: boolean) => void;
    again: () => void;
    visit: () => void;
    /** To the page with who is confirmed for each account. */
    page: () => void;
  }
  let { seen, client, label, busy, waits, runs = false, visiting = false, own = false, answer, again, visit, page }: Props = $props();

  const said = $derived(words(seen, client, label, own));
  /** Nothing was stopped when its program goes on. */
  const what = $derived(runs ? said.alone : said.what);

  // A click meant for what stood here a moment ago decides nothing.
  let early = $state(true);
  $effect(() => {
    void seen.at;
    early = true;
    const timer = setTimeout(() => (early = false), 600);
    return () => clearTimeout(timer);
  });
</script>

<div class={["check", { begins: isFirstLogin(seen) }]} data-account={seen.code} data-say={seen.say} role="alert">
  <p><b>{what}</b></p>
  {#if said.faces.length}
    <div class="faces">
      {#each said.faces as [heading, face] (heading)}
        <dl data-face={heading}>
          <dt class="head">{heading}</dt>
          {#each parts(face) as [name, value] (name)}
            <dt>{name}</dt>
            <dd>{value}</dd>
          {/each}
        </dl>
      {/each}
    </div>
  {/if}
  {#if seen.also && seen.say === "ask"}
    <p data-what="also">
      <b>{L.check.also(seen.also)}</b> {L.check.alsoTodo(label)}
    </p>
  {/if}
  <p>{said.todo}</p>
  {#if runs}
    <p class="soft">
      {L.check.goesOn}
    </p>
  {/if}
  <div class="buttons">
    {#if seen.say === "ask"}
      <button data-control="main" data-do="account-yes" disabled={busy || early || waits} onclick={() => answer(true)}>{L.check.yes}</button>
      <button data-control="quiet" data-do="account-no" disabled={busy || early || waits} onclick={() => answer(false)}>{L.check.no}</button>
    {/if}
    {#if canVisit(seen) && !visiting}
      <button data-control={isFirstLogin(seen) ? "main" : "quiet"} data-do="account-visit" disabled={busy || early || waits} onclick={visit}>
        {L.check.open(clients[client], seen.say === "ask")}
      </button>
    {/if}
    {#if !visiting}
      <button data-control="quiet" data-do="account-again" disabled={busy || early || waits} onclick={again}>{L.check.again}</button>
    {/if}
    <button data-control="quiet" data-do="to-accounts" title={L.check.accountsHint} onclick={page}>{P.accounts}</button>
    {#if busy}<span class="soft">{L.check.checking}</span>{/if}
  </div>
</div>

<style>
  .check {
    display: grid;
    gap: 10px;
    padding: 10px 14px;
    border: 1px solid var(--bad);
    border-radius: var(--f-note-corner);
  }
  .check[data-say="ask"],
  .check.begins {
    border-color: var(--accent);
  }
  p {
    margin: 0;
  }
  .faces {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 28px;
  }
  dl {
    margin: 0;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-content: start;
    gap: 2px 12px;
  }
  .head {
    grid-column: 1 / -1;
    color: var(--text);
    font-weight: 600;
  }
  dt,
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--control-space);
  }
</style>
