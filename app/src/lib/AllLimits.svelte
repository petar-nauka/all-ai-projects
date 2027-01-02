<!-- The limits of all accounts: what the programs said last, and when. It only tells: nothing is sorted
  by what is left, and no account is proposed in place of another. Opening it asks no program anything. -->
<script lang="ts">
  import Sign from "../../../theme/signs/Sign.svelte";
  import { type Cell, letLimitsLineOf, lineOf, type OfAccount, readLimitsOf } from "./all-limits";
  import { A } from "./all-limits-words";
  import AccountParts from "./AccountParts.svelte";
  import { allLimits } from "./everyLimit.svelte";
  import { accountName, clients, openAddress, type Profile } from "./desk";
  import { nameOf } from "./limits";
  import { W } from "./limits-words";
  import { T as OfWindows } from "./windowsLoginWords";
  import { paidAndLeft } from "./paidWords";
  import { room } from "./room.svelte";
  import { N } from "./menuWords";

  let { back }: { back: { words: string; go: () => void } } = $props();

  /** The accounts that are asked now, and what came of the last press beside each. */
  let reading = $state.raw<ReadonlySet<string>>(new Set());
  let said = $state.raw<ReadonlyMap<string, string>>(new Map());
  /** The accounts that were asked at least once, for the words when no number came. */
  let pressed = $state.raw<ReadonlySet<string>>(new Set());
  /** The one account whose „Включи“ was pressed and waits for a yes. */
  let price = $state<string | null>(null);

  const FIVE = nameOf({ minutes: 300, model: null });
  const WEEK = nameOf({ minutes: 10_080, model: null });

  const groups = $derived(
    (
      [
        [clients["claude-code"], (p) => !p.other && p.client === "claude-code"],
        [clients.codex, (p) => !p.other && p.client === "codex"],
        [A.otherModel, (p) => !!p.other],
      ] as [string, (p: Profile) => boolean][]
    )
      .map(([name, own]) => ({ name, own: room.listed.filter(own) }))
      .filter(({ own }) => own.length),
  );

  $effect(() => {
    // An account that is new, or that went off the list.
    void room.listed;
    return allLimits.watch();
  });

  const say = (account: string, words: string) => (said = new Map([...said, [account, words]]));

  async function read(account: string) {
    reading = new Set([...reading, account]);
    pressed = new Set([...pressed, account]);
    say(account, "");
    const came = await readLimitsOf(account).catch(String);
    reading = new Set([...reading].filter((one) => one !== account));
    const words: Record<string, string> = { asked: "", works: W.works, off: W.notStarted, another: A.another, "no-answer": A.noAnswer };
    say(account, words[came] ?? came);
  }

  async function line(account: string, on: boolean) {
    price = null;
    say(account, await letLimitsLineOf(account, on).then(() => "", String));
  }

  /** Why there is no number, for an account that has told nothing. */
  function nothing(p: Profile, of: OfAccount): string {
    if (p.client === "codex") return of.none ? W.codexHasNone : W.notReadYet;
    return of.none ? W.claudeHasNone : A.fromTalk;
  }
</script>

{#snippet cell(one: Cell | null, head: string, column: string, own: boolean)}
  <td data-column={column} data-mark={one?.mark || null}>
    {#if one}{@render inCell(one, head, own)}{/if}
  </td>
{/snippet}

{#snippet inCell(one: Cell, head: string, own: boolean)}
  <!-- The head of the column is out of sight in a narrow window. -->
  <p class="cell"><span class="named">{head}:</span> <b>{one.thick}</b></p>
  {#if one.rest}<p class="soft">{one.rest}</p>{/if}
  {#if own}<p class="soft">{W.told(one.age)}</p>{/if}
{/snippet}

<div class="page all-limits" data-what="all-limits">
  <header>
    <button data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{N.accounts}</h1>
    <AccountParts />
    <p class="soft">{A.about}</p>
  </header>
  {#if allLimits.failed}<p class="bad" role="alert" data-what="all-limits-failed">{A.failed}</p>{/if}
  {#if allLimits.all}
    {const all = $derived(allLimits.all)}
    {#each groups as { name, own } (name)}
      <section aria-label={name}>
        <h2>{#if own[0] && !own[0].other}<Sign name={own[0].client} size={16} />{/if} {name}</h2>
        <table>
          <thead>
            <tr>
              <th scope="col">{A.account}</th>
              <th scope="col">{FIVE}</th>
              <th scope="col">{WEEK}</th>
              <th scope="col">{A.byModel}</th>
              <th scope="col">{A.toldHead}</th>
              <td></td>
            </tr>
          </thead>
          <tbody>
            {#each own as p (p.id)}
              {const of = $derived(all.get(p.id))}
              {const service = $derived(room.serviceOf(p.id))}
              {const row = $derived(lineOf(of?.all ?? [], allLimits.now))}
              {const some = $derived(!!of?.all.length)}
              <tr data-limits-of={p.id} class={{ old: row.old }}>
                <th scope="row">{accountName(p.label)}</th>
                {#if service}
                  <td colspan="4" data-what="credit">{paidAndLeft(service, room.places)}</td>
                  <td class="does">{#if service.moneyPage}{const page = $derived(service.moneyPage)}<button data-control="quiet" data-do="money" title={page} onclick={() => openAddress(page)}>{W.spending}</button>{/if}</td>
                {:else if p.fromWindows}
                  <!-- What was told before the tick is of the login in the folder, which is not used now. -->
                  <td colspan="5" data-what="by-windows">{OfWindows.noLimits}</td>
                {:else if of}
                  {#if some}
                    {@render cell(row.five, FIVE, "five", !row.age)}
                    {@render cell(row.week, WEEK, "week", !row.age)}
                    <td data-column="others">
                      {#each row.others as one, at (at)}
                        <div data-mark={one.mark || null}>
                          <p><span>{one.name}:</span> <b>{one.thick}</b></p>
                          {#if one.rest}<p class="soft">{one.rest}</p>{/if}
                          {#if !row.age}<p class="soft">{W.told(one.age)}</p>{/if}
                        </div>
                      {/each}
                    </td>
                    <td data-column="told">
                      {#if row.age}<p class="soft"><span class="named">{A.toldHead}:</span> {row.age}</p>{/if}
                      {#if row.old}<p data-what="old">{A.old}</p>{/if}
                      {#if of.why}<p class="soft" data-what="not-read">{A.notRead}</p>{/if}
                      {@render after(p, of)}
                    </td>
                  {:else}
                    <td colspan="4" data-what="nothing">
                      <p>{nothing(p, of)}</p>
                      {#if of.why}<p class="soft" data-what="not-read">{A.notRead}</p>{/if}
                      {@render after(p, of)}
                      {#if p.client === "claude-code" && !of.none && of.line.can}
                        <p>{of.line.on ? A.fromTerminalOn : A.fromTerminal}</p>
                        {#if price === p.id}
                          <p data-what="limits-price">{W.price(p.label)}</p>
                          <span class="row">
                            <button data-control="main" data-do="limits-yes" onclick={() => line(p.id, true)}>{W.turnOn}</button>
                            <button data-control="quiet" data-do="limits-no" onclick={() => (price = null)}>{W.no}</button>
                          </span>
                        {:else if of.line.on}
                          <button data-control="quiet" data-do="limits-off" title={W.turnOffWhen} onclick={() => line(p.id, false)}>{W.turnOff}</button>
                        {:else}
                          <button data-control="quiet" data-do="limits-on" onclick={() => (price = p.id)}>{W.turnOn}</button>
                        {/if}
                      {/if}
                    </td>
                  {/if}
                  <td class="does">
                    {#if p.client === "codex" || of.talk !== "off"}
                      {const waits = $derived(reading.has(p.id) || of.talk === "asks")}
                      <button data-control="quiet" data-do="limits-read" aria-label={A.readOf(accountName(p.label))} disabled={waits} onclick={() => read(p.id)}>
                        {waits ? W.reads : some ? W.read : A.read}
                      </button>
                    {/if}
                  </td>
                {/if}
              </tr>
            {/each}
          </tbody>
        </table>
      </section>
    {:else}
      <p data-what="no-accounts">{A.none}</p>
    {/each}
  {/if}
</div>

{#snippet after(p: Profile, of: OfAccount)}
  {#if said.get(p.id)}<p class="bad" role="alert" data-what="limits-said">{said.get(p.id)}</p>
  {:else if pressed.has(p.id) && of.talk === "nothing"}<p data-what="limits-said">{W.gaveNone}</p>{/if}
{/snippet}

<style>
  .page {
    max-width: 1080px;
    margin: 0 auto;
    padding: 24px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 18px;
    container-type: inline-size;
  }
  h1 {
    margin: 14px 0 4px;
    font-size: 24px;
    font-weight: 600;
  }
  h2 {
    margin: 0 0 8px;
    font-size: 16px;
    font-weight: 600;
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
    font-variant-numeric: tabular-nums;
  }
  section {
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    table-layout: fixed;
  }
  th,
  td {
    padding: 8px 14px 8px 0;
    text-align: start;
    vertical-align: top;
  }
  thead th {
    padding-block: 0 4px;
    font-size: 13px;
    font-weight: 400;
    color: var(--soft);
  }
  tbody tr {
    border-top: 1px solid var(--line);
  }
  tbody th {
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .does {
    padding-inline-end: 0;
    text-align: end;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  /* What was told long ago is not drawn as what is known now. */
  .old b {
    font-weight: 400;
  }
  [data-mark] b,
  .bad {
    color: var(--bad);
  }
  .named {
    display: none;
  }
  td > div + div {
    margin-block-start: 6px;
  }
  [data-what="nothing"] {
    max-width: 60ch;
  }
  [data-what="nothing"] > * + * {
    margin-block-start: 6px;
  }
  [data-what="nothing"] > button {
    margin-inline-start: -11px;
  }
  .row {
    display: flex;
    gap: 14px;
  }
  /* Each account is a block of its own, and each limit says its name. */
  @container (max-width: 760px) {
    thead {
      display: none;
    }
    table,
    tbody,
    tr,
    th,
    td {
      display: block;
    }
    tbody tr {
      padding-block: 8px;
    }
    tbody th,
    td {
      padding: 3px 0;
    }
    td:empty {
      display: none;
    }
    .named {
      display: inline;
    }
    .does {
      text-align: start;
    }
    .does button {
      margin-inline-start: -11px;
    }
  }
</style>
