<!-- The page „Помощници“ of one project: which cheaper models its sessions may ask, with which key and
  when he is asked; the most for a day, one for all projects; the line from which a session learns of
  them; and what was asked. Nothing here is chosen for him. -->
<script lang="ts">
  import { untrack } from "svelte";
  import * as bridge from "./bridge";
  import * as helpers from "./helperBridge";
  import type { Choice, HelperPast, Helpers, Into, OfProject } from "./helperBridge";
  import HelperOwn from "./HelperOwn.svelte";
  import { byDay, cost, endWords, H, HELPER_LINE, hour, left, measured, notKept, number, priceWords, readOn, tokenWords, troubleOf, whoWords } from "./helperWords";
  import { told } from "./now.svelte";

  type Props = {
    project: OfProject & { name: string };
    /** Puts a text into the clipboard. The window does it. */
    copy: (text: string) => Promise<unknown>;
    back: { words: string; go: () => void };
    /** Where a key is added. */
    toSecrets: () => void;
    /** The session of the project that is open, when it runs. */
    into?: Into;
  };
  let { project, copy, back, toSecrets, into }: Props = $props();

  const own = $props.id();
  const MANY = 50;
  const BILLION = 1_000_000_000;
  const of = $derived<OfProject>({ number: project.number, folder: project.folder });

  let count = $state(MANY);
  let page = $state.raw<Helpers>();
  let trouble = $state("");
  told.begin();

  /** What he is choosing. Empty until the page is read, and then his own until he saves it. */
  let models = $state<string[]>([]);
  let key = $state<number | null>(null);
  let asks = $state(true);
  let stops = $state(false);
  let least = $state<number | null>(null);
  let day = $state<number | null>(null);
  /** What was said to the last press of each of the two buttons. */
  let said = $state.raw<{ of: "choice" | "day" | "record"; words: string; bad: boolean }>();

  const shown = (choice: Choice) => {
    ({ models, key, asks } = { ...choice, models: [...choice.models] });
    [stops, least] = [choice.leastOfPlan !== null, choice.leastOfPlan];
  };
  let asked = 0;
  /** `anew`: also what he can change is set as it is kept. */
  async function load(anew: "all" | "choice" | "day" | "nothing") {
    const mine = ++asked;
    const [now, why] = await helpers.helpers(of, count).then((now) => [now, ""] as const, (why) => [undefined, String(why)] as const);
    if (mine !== asked) return;
    [page, trouble] = [now ?? page, why];
    if (!now) return;
    if (anew === "all" || anew === "choice") shown(now.choice);
    if (anew === "all" || anew === "day") day = now.day === null ? null : now.day / BILLION;
  }
  // Another project, and the first time.
  $effect(() => {
    void project.number;
    said = undefined;
    untrack(() => void load("all"));
  });
  // Something was asked, sent or ended.
  let first = true;
  $effect(() => {
    void told.now.helpers;
    void count;
    if (!first) untrack(() => void load("nothing"));
    first = false;
  });

  type Ends = { of: "choice" | "day" | "record"; what: Promise<unknown>; good: string };
  async function keep({ of, what, good }: Ends) {
    said = undefined;
    const why = await what.then(() => "", notKept);
    said = { of, words: why || good, bad: !!why };
    if (!why) await load(of === "record" ? "nothing" : of);
  }
  /** The key goes with the last tick: without a model there is nothing to pay. */
  const keepChoice = () =>
    keep({ of: "choice", what: helpers.keepHelpers(of, { models: [...models], key, asks, leastOfPlan: stops ? (least ?? 0) : null }), good: H.kept });
  const keepDay = () => keep({ of: "day", what: helpers.keepDay(day === null ? null : Math.round(day * BILLION)), good: H.kept });
  const goOn = () => keep({ of: "record", what: helpers.goOn().then((done) => (done ? undefined : Promise.reject("disk"))), good: "" });

  let news = $state("");
  const copyLine = () => copy(HELPER_LINE).then(() => (news = H.copied), () => (news = H.notCopied));
  const lineInto = (to: Into) => ((news = ""), void to.put(HELPER_LINE).catch((why) => (news = troubleOf(why))));
  const eachTime = $derived(page?.keys.find((one) => one.number === key && one.eachTime));
  /** One that is not for this project any more is not in the list, and he sees that none is chosen. */
  const known = $derived(page?.keys.some((one) => one.number === key) ? key : null);
  const spent = $derived(page?.spent);
  const upTo = (some: { model: string; most: number }[]) => some.map(({ model, most }) => H.upTo(model, number(most))).join(", ");
  /** The button goes away with the task, so the keyboard goes to what stays. */
  function stop(e: MouseEvent, one: HelperPast) {
    (e.currentTarget as Element).closest("section")?.querySelector<HTMLElement>("[data-do=back]")?.focus();
    void bridge.stop(one.number);
  }
</script>

{#snippet heard(of: "choice" | "day" | "record")}
  <span class={{ bad: said?.bad }} role="status" data-said={of}>{said?.of === of ? said.words : ""}</span>
{/snippet}

<section class="helpers" aria-label={H.page}>
  <header>
    <div class="back"><button type="button" data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button></div>
    <h1>{H.page}</h1>
    <p class="project" data-of-project={project.number}>{H.ofProject(project.name)}</p>
    <p class="soft">{H.what}</p>
    <p data-sends>{H.sends} <span class="soft">{H.looked}</span></p>
  </header>

  <div class="all">
    {#if trouble}
      <div class="sheet" role="alert" data-trouble>
        <p class="bad">{H.notRead(trouble)}</p>
        <button type="button" data-control="quiet" data-do="retry" onclick={() => void load("all")}>{H.retry}</button>
      </div>
    {/if}
    {#if !page}
      {#if !trouble}<p class="soft">{H.loading}</p>{/if}
    {:else}
      {#if page.damaged}<p class="sheet bad" role="alert" data-damaged>{H.damaged}</p>{/if}

      <HelperOwn {project} {page} {copy} {into} />

      <form class="sheet" data-form="choice" onsubmit={(e) => (e.preventDefault(), void keepChoice())}>
        <fieldset>
          <legend>{H.models}</legend>
          <p class="soft">{H.prices(readOn(page.readOn))}</p>
          {#each page.models as one (one.name)}
            <label class="tick" data-model={one.name}>
              <input type="checkbox" name="models" value={one.name} bind:group={models} />
              <span><strong>{one.name}</strong> <span data-price>{priceWords(one)}</span><br /><small>{measured(one.name)}</small></span>
            </label>
          {/each}
        </fieldset>

        <label class="field">
          {H.key}
          <select name="key" value={known ?? ""} onchange={(e) => (key = e.currentTarget.value ? Number(e.currentTarget.value) : null)}>
            <option value="">{H.noKeyChosen}</option>
            {#each page.keys as one (one.number)}<option value={one.number}>{one.name}</option>{/each}
          </select>
        </label>
        {#if !page.keys.length}
          <p data-no-keys>{H.noKeys} <button type="button" data-control="quiet" data-do="to-secrets" onclick={toSecrets}>{H.toSecrets}</button></p>
        {/if}

        <fieldset>
          <legend>{H.asks}</legend>
          <label class="tick"><input type="radio" name="asks" value={true} bind:group={asks} /> {H.first}</label>
          <label class="tick"><input type="radio" name="asks" value={false} bind:group={asks} /> {H.never}</label>
          {#if eachTime}<p class="soft" data-each-time>{H.eachTime(eachTime.name)}</p>{/if}
        </fieldset>

        <div class="line">
          <label class="tick"><input type="checkbox" name="stops" bind:checked={stops} aria-describedby="{own}-plan" /> {H.plan}</label>
          <label class="tick"><input type="number" name="least" min="1" max="99" step="1" disabled={!stops} bind:value={least} /> {H.percent}</label>
        </div>
        <p class="soft" id="{own}-plan">{H.planHint}</p>

        <div class="line">
          <button type="submit" data-control="main" data-do="keep">{H.keep}</button>
          {@render heard("choice")}
        </div>
        {#if !page.choice.models.length}<p class="soft" data-off>{H.off}</p>{/if}
      </form>

      <form class="sheet" data-form="day" novalidate onsubmit={(e) => (e.preventDefault(), void keepDay())}>
        <div class="line">
          <label class="field" for="{own}-day">{H.day}</label>
          <span class="tick"><input id="{own}-day" type="number" name="day" min="0.01" max="1000" step="0.01" bind:value={day} /> {H.dollars}</span>
          <button type="submit" data-control="main" data-do="keep-day">{H.keepDay}</button>
          {@render heard("day")}
        </div>
        {#if page.day === null}<p class="strong" data-no-day>{H.noDay}</p>{/if}
        {#if spent === "notRead"}
          <p class="bad" role="alert" data-spent="not-read">{H.notCounted}</p>
        {:else if spent && "lost" in spent}
          <div role="alert" data-spent="lost">
            <p class="bad">{H.lost(cost(spent.lost.was), cost(spent.lost.shows))}</p>
            <button type="button" data-control="quiet" data-do="go-on" onclick={() => void goOn()}>{H.goOn}</button>
            {@render heard("record")}
          </div>
        {:else if spent && page.day !== null}
          <p data-spent="read">{H.spent(cost(spent.read.sum), left(page.day))}</p>
          {#if spent.read.ahead}<p data-ahead>{H.ahead}</p>{/if}
        {/if}
        <p class="soft">{H.noBill}</p>
      </form>

      {#if page.allowed.length}
        <ul aria-label={H.now}>
          {#each page.allowed as one (one.session)}
            <li class="sheet" data-allowed={one.session}>
              <p>{H.allowed(one.sessionName, upTo(one.models))}</p>
              <button type="button" data-control="quiet" data-do="take-back" onclick={() => void helpers.takeHelperBack(one.session).then(() => load("nothing"))}>{H.takeBack}</button>
            </li>
          {/each}
        </ul>
      {/if}

      <details class="sheet" data-how>
        <summary>{H.lineTitle}</summary>
        <p>{H.lineHow}</p>
        <p>{H.lineWho}</p>
        <pre lang="en" data-line>{HELPER_LINE}</pre>
        {#if into?.helped}<p data-line-now>{H.lineNow}</p>{/if}
        <button type="button" data-control="quiet" data-do="copy" onclick={() => void copyLine()}>{H.copy}</button>
        {#if into?.helped}<button type="button" data-control="quiet" data-do="line-into" onclick={() => lineInto(into)}>{H.lineInto(into.name)}</button>{/if}
        <span class="soft" role="status" data-news>{news}</span>
      </details>

      <h2>{H.list}</h2>
      {#if !page.past.length}
        <p class="soft" data-empty>{H.empty}</p>
      {:else}
        <p class="soft">{H.listWhat}</p>
        {#each byDay(page.past) as { day, past } (day)}
          <h3>{day}</h3>
          <ul data-past={day}>
            {#each past as one (one.number)}
              <li class="sheet" data-task={one.number}>
                <p><time datetime={new Date(one.at).toISOString()}>{hour(one.at)}</time> <strong>{one.model}</strong> <small>{whoWords(one)}</small></p>
                <strong class="cost" data-cost>{cost(one.end?.cost ?? one.worst)}</strong>
                <p class="first" data-first-line>{one.firstLine}</p>
                <p class="soft" data-end>{[endWords(one), tokenWords(one.end)].filter(Boolean).join(" ")}</p>
                {#if one.works}<button type="button" data-control="quiet" data-do="stop" onclick={(e) => stop(e, one)}>{H.stop}</button>{/if}
              </li>
            {/each}
          </ul>
        {/each}
        {#if page.more}<button type="button" data-control="quiet" data-do="older" onclick={() => (count += MANY)}>{H.older}</button>{/if}
      {/if}
    {/if}
  </div>
</section>

<style>
  .helpers {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    font-size: 14px;
  }

  /* As wide as the other pages of the window. */
  header,
  .all {
    width: 100%;
    max-width: 1080px;
    margin: 0 auto;
  }

  header {
    display: grid;
    gap: 6px;
    padding: 24px 24px 12px;
    border-bottom: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  h1 {
    margin: 0;
    font-size: 24px;
    font-weight: 600;
  }

  h2 {
    margin: 6px 0 0;
    font-size: 16px;
    font-weight: 600;
  }

  h3 {
    margin: 4px 0 0;
    font-size: 13px;
    font-weight: 600;
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .project,
  .strong,
  strong {
    font-weight: 600;
  }

  .soft,
  small,
  time {
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }

  small {
    font-size: 0.93em;
  }

  .bad {
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .all {
    display: grid;
    flex: 1;
    align-content: start;
    gap: 12px;
    min-height: 0;
    padding: 14px 24px 24px;
    overflow: auto;
  }

  .all > button {
    justify-self: start;
  }

  .sheet {
    display: grid;
    justify-items: start;
    gap: 10px;
    min-width: 0;
    padding: 10px 12px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-secret-use-note, 6px);
    corner-shape: var(--f-secret-use-curve, round);
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  details.sheet {
    display: block;
  }

  details p {
    margin-top: 6px;
  }

  fieldset {
    display: grid;
    gap: 8px;
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    padding: 0 0 6px;
    font-weight: 600;
  }

  .tick {
    display: flex;
    align-items: baseline;
    gap: 7px;
    min-width: 0;
  }

  .field {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    font-weight: 600;
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
  }

  select,
  input[type="number"] {
    max-width: 100%;
    padding: 5px 8px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-secret-use-word, 4px);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: inherit;
    font-weight: 400;
  }

  input[type="number"] {
    width: 6.5em;
  }

  ul {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li.sheet {
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 3px 12px;
  }

  .first,
  li .soft {
    grid-column: 1 / -1;
  }

  li .soft:has(+ button) {
    grid-column: 1;
  }

  .cost,
  time {
    font-variant-numeric: tabular-nums;
  }

  summary {
    border-radius: 3px;
    cursor: pointer;
  }

  summary:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }

  pre {
    margin: 6px 0;
    padding: 6px 10px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-secret-use-word, 4px);
    corner-shape: var(--f-secret-use-curve, round);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: 12.5px/1.5 Consolas, "Cascadia Mono", monospace;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }
</style>
