<!-- What each project costs: hours, sessions, tokens and money, of 7 or 30 days. It only tells what was counted
  while the sessions worked; opening it asks no program and no service anything. -->
<script lang="ts">
  import { onMount } from "svelte";
  import AccountParts from "../AccountParts.svelte";
  import { accountName, clients } from "../desk";
  import { titleOf } from "../modelPlaces";
  import { N } from "../menuWords";
  import { room } from "../room.svelte";
  import { bridge, type Costs, type Known, type Line, type OfModel, type Part, PERIODS } from "./costs";
  import { costsDesk } from "./desk.svelte";
  import { type Names, tableOf } from "./table";
  import { C, dateWords, longWords, moneyWords, tokenWords } from "./words";

  let { back, copy }: { back: { words: string; go: () => void }; copy: (text: string) => Promise<void> } = $props();

  const desk = costsDesk;
  const costs = $derived(desk.costs);
  const seen = $derived(desk.seen);
  let sure = $state(false);

  const names: Names = {
    project: (id) => room.projects.find((p) => p.id === id)?.name ?? C.noProject,
    account: (id, program) => (program === "helper" ? C.helpers : id === null ? C.noAccount : accountName(room.profileLabel(id))),
    program: (id) => ({ claude: clients["claude-code"], codex: clients.codex, opencode: clients.opencode, helper: C.helpers })[id ?? ""] ?? id ?? "",
    platform(id) {
      const place = room.places.find((one) => one.id === id);
      return place ? titleOf(place) : ({ claude: "Anthropic", codex: "OpenAI", windows: C.byWindows }[id ?? ""] ?? id ?? "");
    },
  };

  onMount(() => ((desk.said = ""), void desk.read()));

  const copied = () =>
    copy(tableOf(seen!, costs!.today, names)).then(
      () => (desk.said = C.copied),
      () => (desk.said = C.notCopied),
    );
  function change(how: () => Promise<Costs>, done: string) {
    sure = false;
    void desk.change(how, done);
  }

  const known = (what: Known, words: (n: number) => string) => (what.n === null ? C.notKnown : what.least ? C.atLeast(words(what.n)) : words(what.n));
  const sessions = (of: Line) => [C.sessionsOf(of.sessions), C.together(known(of.together, longWords)), of.turns && C.turns(of.turns)].filter(Boolean).join(" · ");
  function money(of: Line): string {
    if (!of.money) return of.tokens ? C.subscriptions : C.none;
    return of.money.free ? C.free : known(of.money, moneyWords);
  }
  /** One model, with its kinds of tokens apart. */
  function kinds({ sum, on, own, least }: OfModel): string {
    const words = (of: (tokens: string) => string, n: number | undefined) => n !== undefined && of(tokenWords(n));
    const paid = own ? "" : on === "ollama-here" ? C.free : sum.cost === undefined ? `${C.money}: ${C.notKnown}` : moneyWords(sum.cost);
    const all = [words(C.sent, sum.sent), words(C.whole, sum.whole), words(C.answered, sum.answered), words(C.cached, sum.cached), paid, sum.unknown && C.unknown(sum.unknown), sum.most && C.most(moneyWords(sum.most))];
    const line = all.filter(Boolean).join(", ");
    return least ? C.atLeast(line) : line;
  }
  const who = (part: Part) => [part.program && part.program !== "helper" && names.program(part.program), names.account(part.account, part.program)].filter(Boolean).join(" · ");
</script>

{#snippet cells(of: Line)}
  <td data-column="time"><span class="named">{C.time}:</span> <b>{known(of.time, longWords)}</b></td>
  <td data-column="sessions"><p><span class="named">{C.sessions}:</span> {sessions(of)}</p></td>
  <td data-column="tokens">
    <p><span class="named">{C.tokens}:</span> <b>{of.tokens ? known(of.tokens, tokenWords) : of.others ? "" : C.none}</b></p>
    {#if of.others}<p class={{ soft: of.tokens }}>{C.others(known(of.others, tokenWords))}</p>{/if}
  </td>
  <td data-column="money">
    <p><span class="named">{C.money}:</span> <b>{money(of)}</b></p>
    {#if of.money?.most}<p class="soft">{C.most(moneyWords(of.money.most))}</p>{/if}
  </td>
{/snippet}

{#snippet models(all: OfModel[])}
  {#if all.length}
    <ul>
      {#each all as one (`${one.on} ${one.model} ${one.sum.cost !== undefined}`)}
        <li data-model={one.model}><span>{one.model || C.notKnown}</span>{#if !one.own}{" "}<span class="soft">{names.platform(one.on)}</span>{/if}: {kinds(one)}</li>
      {/each}
    </ul>
  {/if}
{/snippet}

<div class="page costs" data-what="costs">
  <header>
    <button data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{N.accounts}</h1>
    <AccountParts />
    <p class="soft">{C.about}</p>
  </header>
  {#if desk.failed}<p class="bad" role="alert" data-what="not-read">{desk.failed}</p>{/if}
  {#if costs && seen}
    <div class="row">
      <div class="row" role="group" aria-label={C.period}>
        {#each PERIODS as days (days)}
          <button data-control="quiet" data-days={days} aria-pressed={desk.period === days} onclick={() => ((desk.period = days), (desk.said = ""))}>{C.days(days)}</button>
        {/each}
      </div>
      <button data-control="quiet" data-do="copy" disabled={!seen.projects.length} onclick={copied}>{C.copy}</button>
      <p role="status" data-said>{desk.said}</p>
    </div>
    <div class="soft" data-what="since">
      {#if costs.trouble}
        {const trouble = $derived(costs.trouble)}
        <p class="bad" role="alert" data-what="trouble">{"why" in trouble ? C.trouble[trouble.what](trouble.why) : C.trouble[trouble.what]}</p>
      {/if}
      <p>{costs.since.hours ? C.since(dateWords(costs.since.hours), dateWords(costs.since.tokens)) : `${C.noHours} ${C.sinceTokens(dateWords(costs.since.tokens))}`}</p>
      {#if !costs.records}<p data-what="no-days">{C.recordOff}</p>{/if}
      {#if !costs.counts}<p data-what="not-counted">{C.countsOff}</p>{/if}
    </div>

    {#if seen.projects.length}
      <section>
        <table>
          <thead>
            <tr>
              <th scope="col">{C.project}</th>
              <th scope="col">{C.time}</th>
              <th scope="col">{C.sessions}</th>
              <th scope="col">{C.tokens}</th>
              <th scope="col">{C.money}</th>
            </tr>
          </thead>
          <tbody>
            <tr data-project="all">
              <th scope="row">{C.all}</th>
              {@render cells(seen.all)}
            </tr>
            {#each seen.projects as one (one.project)}
              {const isOpen = $derived(desk.open.has(one.project))}
              <tr data-project={one.project}>
                <th scope="row"><button type="button" data-row class="project" aria-expanded={isOpen} onclick={() => desk.press(one.project)}>{names.project(one.project)}</button></th>
                {@render cells(one)}
              </tr>
              {#if isOpen}
                <tr class="inside" data-parts-of={one.project}>
                  <td colspan="5">
                    {#each one.parts as part (`${part.account} ${part.program}`)}
                      <div data-account={part.account ?? part.program}>
                        <p>
                          <strong>{who(part)}</strong>{#if part.program !== "helper"}: {known(part.time, longWords)} · {sessions(part)}{/if}
                        </p>
                        {#if part.tokens?.n === null}<p class="soft">{C.tokens}: {C.notKnown}</p>{/if}
                        {@render models(part.models)}
                      </div>
                    {/each}
                    {#if one.before.length}
                      <div data-what="before">
                        <p><strong>{C.before}</strong></p>
                        <p class="soft">{C.beforeAbout}</p>
                        {@render models(one.before)}
                      </div>
                    {/if}
                  </td>
                </tr>
              {/if}
            {/each}
          </tbody>
        </table>
      </section>
    {:else}
      <p data-what="empty">{C.empty}</p>
    {/if}

    <footer class="soft">
      <p>{C.whose}</p>
      <p>{C.said} {C.repeated} {C.helpersOut}</p>
      <p data-what="no-bill">{C.noBill}</p>
      <p>{C.kept}</p>
      <div class="row">
        {#if sure}
          <p class="sure">{C.eraseSure}</p>
          <button data-control="main" data-do="erase-yes" onclick={() => change(bridge.erase, C.erased)}>{C.eraseYes}</button>
          <button data-control="quiet" data-do="erase-no" onclick={() => (sure = false)}>{C.cancel}</button>
        {:else}
          <button data-control="quiet" data-do="count" onclick={() => change(() => bridge.count(!costs!.counts), "")}>{costs.counts ? C.switchOff : C.switchOn}</button>
          <button data-control="quiet" data-do="erase" onclick={() => ((sure = true), (desk.said = ""))}>{C.erase}</button>
        {/if}
      </div>
    </footer>
  {/if}
</div>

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
    overflow-wrap: anywhere;
    font-variant-numeric: tabular-nums;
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
  }
  .inside {
    border-top: 0;
  }
  .inside td {
    padding: 0 0 12px 22px;
  }
  .inside td > div + div {
    margin-block-start: 10px;
  }
  .project {
    display: flex;
    gap: 6px;
    width: 100%;
    padding: 0;
    border: 0;
    border-radius: var(--f-small-corner);
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }
  .project::before {
    content: "▸";
    flex: none;
    width: 16px;
    color: var(--soft);
  }
  .project[aria-expanded="true"]::before {
    content: "▾";
  }
  .project:hover {
    text-decoration: underline;
  }
  ul {
    margin: 4px 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    padding-block: 2px;
    overflow-wrap: anywhere;
  }
  footer {
    display: grid;
    gap: 6px;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
  .named {
    display: none;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
  }
  .sure {
    flex: 1 1 260px;
  }
  /* Each project is a block of its own, and each number says what it is. */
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
    .named {
      display: inline;
    }
  }
</style>
