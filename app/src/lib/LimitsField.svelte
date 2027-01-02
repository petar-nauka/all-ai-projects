<!-- The account of the session in front, and how much is left of its limits. Nothing is asked by a
  clock: the window hears each number when a program says it. When Claude Code is asked for them is in
  src-tauri/src/limits.rs, and every word in limits-words.ts. -->
<script lang="ts">
  import { innerHeight } from "svelte/reactivity/window";
  import { A } from "./all-limits-words";
  import { openAddress, type Session } from "./desk";
  import { askLimits, letLimitsLine, type Limits, limitsOf, nothingYet, rowsOf, shortOf, stepOf } from "./limits";
  import { W } from "./limits-words";
  import { paidAndLeft } from "./paidWords";
  import { room } from "./room.svelte";
  import { T as OfWindows } from "./windowsLoginWords";

  let { session }: { session: Session } = $props();

  /** Kept by WebView2 in the data folder. */
  const FOLDED = "limits-folded";
  let folded = $state(localStorage.getItem(FOLDED));
  /** Until the user says how it should be, it is open where there is room for it. */
  const LOW = 600;
  const open = $derived(folded === null ? (innerHeight.current ?? LOW) >= LOW : folded !== "yes");

  /** With whose they are: after another session comes in front nothing of the first stays. */
  let got = $state.raw<{ id: number; limits: Limits } | null>(null);
  /** The last question about them failed. What was told before it stays, with its hour. */
  let failed = $state(false);
  let problem = $state("");
  let asks = $state(false);
  /** The person asked Claude Code for the numbers, since this session came in front. */
  let pressed = $state(false);
  let now = $state(Date.now());

  const limits = $derived(got?.id === session.id ? got.limits : null);
  const rows = $derived(limits ? rowsOf(limits, session, now) : []);
  /** Once for all, when it is the same. */
  const ages = $derived(new Set(rows.map((row) => row.age).filter(Boolean)));
  const age = $derived(ages.size === 1 ? [...ages][0]! : "");
  const step = $derived(limits ? stepOf(limits, session, now, pressed) : "");
  const codex = $derived(session.program === "Codex");
  const terminal = $derived(!codex && session.way === "terminal");
  const talk = $derived(!codex && !terminal);
  const label = $derived(room.profileLabel(session.profile));
  /** Another model, by use or free: there is no limit for the hours and the week. */
  const service = $derived(room.serviceOf(session.profile));
  /** Nor with a login that is set in Windows: what stands here would be of the login in its folder. */
  const fromWindows = $derived(room.paidTo(session) === "windows");
  const byUse = $derived(!!service || fromWindows);
  const reads = $derived(talk ? limits?.talk === "asks" : room.checking.has(session.id));

  $effect(() => {
    const id = session.id;
    let gone = false;
    let turn = 0;
    [problem, asks, failed, pressed] = ["", false, false, false];
    async function ask() {
      const mine = ++turn;
      const answer = await limitsOf(id);
      if (gone || mine !== turn) return;
      now = Date.now();
      failed = !answer;
      if (answer) got = { id, limits: answer };
    }
    void ask();
    // Sent by src-tauri/src/limits.rs.
    window.addEventListener("desk-limits", ask);
    // Only the words of how old a number is.
    const timer = setInterval(() => (now = Date.now()), 30_000);
    return () => {
      gone = true;
      clearInterval(timer);
      window.removeEventListener("desk-limits", ask);
    };
  });

  function fold() {
    folded = open ? "yes" : "no";
    localStorage.setItem(FOLDED, folded);
  }

  async function line(on: boolean) {
    const id = session.id;
    asks = false;
    problem = "";
    try {
      const limits = await letLimitsLine(id, on);
      if (id === session.id) [got, failed] = [{ id, limits }, false];
    } catch (e) {
      if (id === session.id) problem = String(e);
    }
  }

  async function read() {
    const id = session.id;
    problem = "";
    const said = await (talk ? askClaude(id) : room.check(id, "look"));
    if (id === session.id) problem = said;
  }

  /** The answer comes by itself, as every number. Gives what is wrong with the asking. */
  async function askClaude(id: number): Promise<string> {
    pressed = true;
    const said = await askLimits(id).catch(String);
    return said === "asked" ? "" : said === "works" ? W.works : said === "off" ? W.notStarted : said;
  }
</script>

<section class={{ limits: true, open }} aria-label={W.field} data-what="limits" data-of={session.profile}>
  <button class="head" data-control="quiet" data-do="limits-fold" aria-expanded={open} title={open ? W.fold : W.unfold} onclick={fold}>
    <b>{label}</b>
    {#if !open && limits && !byUse}<span class="short" data-mark={rows.find((row) => row.mark)?.mark ?? null}>{shortOf(limits.all, now)}</span>{/if}
    {#if !open && failed && !byUse}<span class="short soft">{W.failedShort}</span>{/if}
  </button>
  {#if open && failed && !byUse}<p class="failed" role="status" data-what="limits-failed">{W.failed}</p>{/if}
  {#if open && service}
    <div class="body">
      <p data-what="credit">{paidAndLeft(service, room.places)}</p>
      {#if service.moneyPage}{const page = $derived(service.moneyPage)}<button data-control="quiet" data-do="money" title={page} onclick={() => openAddress(page)}>{W.spending}</button>{/if}
      {@render everyone()}
    </div>
  {:else if open && fromWindows}
    <div class="body"><p data-what="limits-by-use">{OfWindows.noLimits}</p></div>
  {:else if open && limits}
    <div class="body">
      {#each rows as row, at (at)}
        <p data-limit={row.name} data-mark={row.mark || null}>
          {row.before}{#if row.thick}<b>{row.thick}</b>{/if}{row.after}{#if !age && row.told}<span class="soft">{row.told}</span>{/if}
        </p>
      {:else}
        <p data-what="limits-none">{nothingYet(limits, session)}</p>
      {/each}
      {#if age}<p class="soft" data-what="limits-age">{W.told(age)}</p>{/if}
      {#if rows.length && limits.why}<p class="soft" data-what="limits-why">{limits.why}</p>{/if}
      {#if step}<p data-what="limits-step">{step}</p>{/if}
      {#if codex || (talk && limits.talk !== "off")}
        <button data-control="quiet" data-do="limits-read" disabled={reads} onclick={read}>{reads ? W.reads : W.read}</button>
      {:else if terminal && limits.line.can}
        {#if asks}
          <p data-what="limits-price">{W.price(label)}</p>
          <span class="row">
            <button data-control="main" data-do="limits-yes" onclick={() => line(true)}>{W.turnOn}</button>
            <button data-control="quiet" data-do="limits-no" onclick={() => (asks = false)}>{W.no}</button>
          </span>
        {:else if limits.line.on}
          <button data-control="quiet" data-do="limits-off" title={W.turnOffWhen} onclick={() => line(false)}>{W.turnOff}</button>
        {:else}
          {#if rows.length}<p class="soft">{W.notInTerminal}</p>{/if}
          <button data-control="quiet" data-do="limits-on" onclick={() => (asks = true)}>{W.turnOn}</button>
        {/if}
      {/if}
      {@render everyone()}
      {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
    </div>
  {/if}
</section>

{#snippet everyone()}
  <button data-control="quiet" data-do="all-limits" onclick={() => room.toLimits()}>{A.all}</button>
{/snippet}

<style>
  .limits {
    display: flex;
    flex: 0 1 auto;
    flex-direction: column;
    /* The first row always, and the rest as far as the files leave room. */
    min-height: 32px;
    max-height: 45%;
    padding-block: 3px;
    border-top: 1px solid var(--line);
    font-size: 13px;
  }
  .head {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 8px;
    /* Room for the ring of the keyboard. */
    width: calc(100% - 6px);
    margin-inline: 3px;
    text-align: start;
  }
  .head b::before {
    content: "";
    display: inline-block;
    margin-inline-end: 6px;
    border: 4px solid transparent;
    border-inline-start-color: currentColor;
    border-inline-end-width: 0;
  }
  .open .head b::before {
    margin-block-end: -1px;
    border: 4px solid transparent;
    border-block-start-color: currentColor;
    border-block-end-width: 0;
  }
  .short {
    font-variant-numeric: tabular-nums;
  }
  .body {
    min-height: 0;
    overflow-y: auto;
    /* The words stand under those of the button above. */
    padding: 3px 14px 5px;
  }
  p {
    margin: 0 0 4px;
    overflow-wrap: anywhere;
    font-variant-numeric: tabular-nums;
  }
  .failed {
    padding: 3px 14px 0;
  }
  p[data-mark] b,
  .short[data-mark],
  .bad {
    color: var(--bad);
  }
  .soft {
    color: var(--soft);
  }
  .body button {
    margin-inline-start: -11px;
  }
  .row {
    display: flex;
    gap: 14px;
    margin-inline-start: 11px;
  }
</style>
