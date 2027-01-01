<!-- One question that several were asked at once: who is awaited, then the answers beside each other. -->
<script lang="ts">
  // The Markdown of the files panel: no address and no picture in it leads anywhere by itself.
  import { render } from "../../files/src/markdown";
  import type { Project } from "./bridge";
  import CompareDialog from "./CompareDialog.svelte";
  import Dialog from "./Dialog.svelte";
  import Makers from "./Makers.svelte";
  import { isHis, nameOf, O, PARTS, stateWords, whyWords } from "./opinionWords";
  import { type Asked, hasUnseen, type Line, type Model, type Opinion, type Opinions, of, type Who } from "./opinions";
  import type { Host, OpinionsHost } from "./tables.svelte";
  import { makersOf, seatWords, troubleWords, W } from "./words";

  type Props = { view: Opinions; about: Project; host: Host; opinions: OpinionsHost; gone: () => void };
  let { view, about, host, opinions, gone }: Props = $props();
  const here = $derived(of(view.id));
  const over = (one: Asked) => one.state === "answered" || one.state === "ended";
  const by = $derived(view.comparison?.by);

  let open = $state.raw<{ is: "compare" | "remove" } | { is: "answer"; seat: number | null } | { is: "makers"; by: Who } | null>(null);
  let answer = $state("");
  let problem = $state("");
  let busy = $state(false);

  /** What a press has changed. It stands also when the disk did not take it, and then it is said. */
  async function act(what: Promise<Opinions>) {
    busy = true;
    problem = "";
    await what.then(opinions.now, (why) => {
      problem = troubleWords(why);
      return opinions.look(view.id).catch(() => {});
    });
    busy = false;
  }
  async function leave(seat: number | null) {
    const of = seat ?? { mark: view.comparison!.mark };
    const { session } = seat === null ? by! : view.asked[seat]!;
    await act(typeof of === "number" ? here.ended(of, "left") : here.comparisonEnded(of.mark, "left"));
    if (session === null) opinions.stop(view.id, of);
  }
  /** What a model still does for a question that is gone would only cost. */
  async function remove() {
    const all = [...view.asked.entries(), ...(by ? [[{ mark: view.comparison!.mark }, by] as const] : [])];
    const awaited = all.filter(([, one]) => one.session === null && !over(one));
    await here.forget();
    for (const [which] of awaited) opinions.stop(view.id, which);
    gone();
  }
  /** Whoever compares has given one of the answers too. */
  const isOneOfThem = (by: Asked) => view.asked.some((one) => one.state === "answered" && one.session === by.session && (by.session !== null || one.name === by.name));
  const put = (seat: number | null) => (seat === null ? here.compared(view.comparison!.mark, answer, false) : here.answered(seat, answer, false)).then(opinions.now);
  const nameAt = (seat: number | null) => nameOf(seat === null ? by! : view.asked[seat]!);
  const letterOf = (n: number) => view.opinions?.[n]?.letter ?? "?";
  const letters = (line: Line) => line.about.map(letterOf).join(", ");
  /** A service is another place than the program of the same maker. */
  const atService = ({ maker, program }: Pick<Model, "maker" | "program">) => ({ maker: `${maker ?? W.makerUnknown} (${program})` });
  /** The makers whose words would be read: of all that answered, and of the one that compares. */
  const read = (by: Who) =>
    makersOf([...view.asked.filter((one) => one.state === "answered").map((one) => (one.session === null ? atService(one) : one)), ...("model" in by ? [atService(by.model)] : about.sessions.filter((one) => one.number === by.session))]);
  /** It begins under all the answers, where he does not see that his press did something. */
  const inSight = (node: HTMLElement) => node.scrollIntoView({ block: "nearest" });
</script>

{#snippet awaited(one: Asked, seat: number | null)}
  {const stand = $derived(one.session === null ? null : host.stands?.(one.session))}
  {const why = $derived(opinions.why(view.id, seat ?? "c"))}
  <li data-asked={seat ?? "c"} data-state={one.state}>
    <span class="who"><b>{nameOf(one)}</b> <span class="soft">{seatWords(one)}</span></span>
    <span class="ways">
      <span class={{ soft: over(one) }} role="status">{!over(one) && stand === "waits" ? O.asksYou : stateWords(one)}</span>
      {#if !over(one)}
        {#if one.session !== null && host.go}<button data-control="quiet" data-do="go" onclick={() => host.go!(one.session!)}>{O.session}</button>{/if}
        {#if isHis(one)}<button data-control="quiet" data-do="answer" onclick={() => ((answer = ""), (open = { is: "answer", seat }))}>{O.putAnswer}</button>{/if}
        <button data-control="quiet" data-do="without" disabled={busy} onclick={() => void leave(seat)}>{O.without}</button>
      {/if}
    </span>
    {#if why}<p role="alert">{why}</p>{/if}
  </li>
{/snippet}

{#snippet card(one: Opinion, n: number)}
  <article data-opinion={one.letter} class={{ chosen: view.decided && view.chosen === n }}>
    <h3>{O.opinion(one.letter)}{#if one.who !== null && view.asked[one.who]}<span class="soft" data-is="who">{nameOf(view.asked[one.who]!)} · {seatWords(view.asked[one.who]!)}</span>{/if}</h3>
    {#if one.recommends || one.risk}
      <p>{#if one.recommends}<b>{O.recommends}</b> {one.recommends}{:else}<span class="soft">{O.noAdvice}</span>{/if}</p>
      <p>{#if one.risk}<b>{O.risk}</b> {one.risk}{:else}<span class="soft">{O.noRisk}</span>{/if}</p>
    {:else}
      <p class="soft" data-is="no-two">{O.noTwo}</p>
    {/if}
    {#if one.cut}<p class="bad">{O.cut}</p>{/if}
    {#if hasUnseen(one.text)}<p data-is="unseen">{O.unseen}</p>{/if}
    <details open={!one.recommends && !one.risk}>
      <summary>{O.whole}{#if one.covered}<span class="soft" data-is="covered">{" · "}{O.covered(one.covered)}</span>{/if}</summary>
      <!-- `render` lets no tag of the text through. -->
      <div class="text">{@html render(one.text)}</div>
    </details>
    {#if !view.decided}<button data-control="quiet" data-choose={n} disabled={busy} onclick={() => act(here.choose(n))}>{O.choose(one.letter)}</button>{/if}
  </article>
{/snippet}

<div class="opinions" data-opinions={view.id}>
  <h2>{view.question}</h2>
  {#if problem}<p role="alert">{problem}</p>{/if}

  {#if !view.opinions}
    <h3>{O.waitsTitle}</h3>
    <ul class="asked">{#each view.asked as one, n (n)}{@render awaited(one, n)}{/each}</ul>
    <p class="soft">{O.nothingYet}{#if view.asked.some((one) => one.session !== null && !over(one))}{" "}{O.goesOn}{/if}</p>
  {:else}
    {#each view.asked as one, seat (seat)}
      {#if one.state === "ended"}<p data-is="silent">{O.noAnswer(nameOf(one), whyWords(one.why))} <span class="soft">{opinions.why(view.id, seat)}</span></p>{/if}
    {/each}
    {#if view.opinions.length}
      {#if !view.named}<p class="soft" data-is="hidden">{O.hidden}</p>{#if view.uncovered.length}<p class="soft" data-is="names">{O.inQuestion(view.uncovered.join(", "))}</p>{/if}{/if}
      {#if view.decided}<p data-is="chose"><b>{view.chosen === null ? O.choseNeither : O.chose(letterOf(view.chosen))}</b></p>{/if}
      <div class="cards">{#each view.opinions as one, n (n)}{@render card(one, n)}{/each}</div>
    {:else}
      <p data-is="none">{O.none}</p>
    {/if}

    {#if by && view.comparison}
      <section data-is="comparison" aria-label={O.compared(nameOf(by))}>
        {#if !over(by)}
          <h3>{O.compares(nameOf(by))}</h3>
          <ul class="asked" {@attach inSight}>{@render awaited(by, null)}</ul>
          {#if by.session !== null}<p class="soft">{O.goesOn}</p>{/if}
        {:else if view.comparison.text === null}
          <p role="alert">{O.noComparison(nameOf(by), opinions.why(view.id, "c") ?? whyWords(by.why))}</p>
        {:else}
          <h3>{O.compared(nameOf(by))}</h3>
          <p class="soft">{O.mayBeWrong}{#if isOneOfThem(by)}{" "}{O.alsoAnswered}{/if}</p>
          {#if view.comparison.cut}<p class="bad">{O.cut}</p>{/if}
          {#if hasUnseen(view.comparison.text)}<p data-is="unseen">{O.unseen}</p>{/if}
          {#if view.comparison.parts}
            <div class="cards">
              {#each view.comparison.parts as lines, n (n)}
                <div data-part={n}>
                  <h4>{O.parts[PARTS[n]!]}</h4>
                  {#each lines as line, n (n)}
                    <p>{#if line.about.length}<b>{letters(line)}:</b>{" "}{/if}{line.text}
                      {#each line.quotes as quote, n (n)}{" · "}<q class="soft">{O.quoted(quote.words)}</q>{#if !quote.found}{" "}<span class="wait" data-is="not-found">{quote.of === null ? O.noLetter : O.notFound}</span>{/if}{/each}
                    </p>
                  {:else}<p class="soft">{O.nothingIn}</p>{/each}
                </div>
              {/each}
            </div>
          {:else}
            <p class="soft">{O.noForm}</p>
            <div class="text">{@html render(view.comparison.text)}</div>
          {/if}
        {/if}
      </section>
    {/if}

    <!-- One that could not begin, or was not kept: beside the one from before, or where there is none. -->
    {#if opinions.why(view.id, "c") && (!by || (over(by) && view.comparison?.text !== null))}<p role="alert" data-is="no-comparison">{opinions.why(view.id, "c")}</p>{/if}

    {#if view.opinions.length}
      <div class="actions">
        {#if view.opinions.length > 1 && (!by || over(by))}<button data-control="quiet" data-do="compare" onclick={() => (open = { is: "compare" })}>{by ? O.compareAgain : O.compare}</button>{/if}
        {#if !view.decided}<button data-control="quiet" data-do="neither" disabled={busy} onclick={() => act(here.choose(null))}>{O.neither}</button>{/if}
        {#if !view.named}<button data-control="quiet" data-do="names" disabled={busy} onclick={() => act(here.showNames())}>{O.names}</button>{/if}
        <button data-control="quiet" data-do="write" disabled={busy} onclick={() => act(here.write())}>{view.file ? O.writeAgain : O.write}</button>
      </div>
      <p class="soft" data-is="file">{view.file ? O.written(view.file) : O.writeHint}</p>
    {/if}
  {/if}
  <div class="actions"><button data-control="quiet" data-do="remove" onclick={() => (open = { is: "remove" })}>{O.remove}</button></div>
</div>

{#if open?.is === "compare"}
  <CompareDialog {view} {about} {opinions} makers={(by) => (open = { is: "makers", by })} close={() => (open = null)} />
{:else if open?.is === "makers"}
  <Makers project={view.project} makers={read(open.by)} compares close={() => (open = { is: "compare" })} />
{:else if open?.is === "answer"}
  {const seat = $derived(open.is === "answer" ? open.seat : null)}
  <Dialog name="opinion" title={O.putTitle(nameAt(seat))} action={O.putNow} ready={!!answer.trim()} act={() => put(seat)} close={() => (open = null)}>
    <p class="soft">{O.putHint}</p>
    <textarea rows="10" data-field="opinion" aria-label={O.putTitle(nameAt(seat))} bind:value={answer}></textarea>
  </Dialog>
{:else if open?.is === "remove"}
  <Dialog name="remove" title={O.removeTitle} action={O.removeNow} act={remove} close={() => (open = null)}>
    <p>{O.removeHint}</p>
  </Dialog>
{/if}

<style>
  .opinions {
    padding: 12px 16px;
    overflow-y: auto;
    overflow-wrap: anywhere;
    scrollbar-color: var(--f-table-scroll, auto);
  }

  h2 {
    margin: 0 0 8px;
    font-family: var(--f-table-title-family, inherit);
    font-size: 1.2em;
    font-weight: var(--f-table-title-weight, bold);
    white-space: pre-wrap;
  }

  h3,
  h4 {
    margin: 10px 0 4px;
    font-size: 1em;
  }

  h3 > .soft {
    display: block;
    font-weight: normal;
  }

  .asked {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li,
  .ways {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
  }

  /* What he can do about one of them stays together, under the name when there is no room beside it. */
  .ways {
    margin-left: auto;
  }

  li {
    padding: 7px 0;
    border-bottom: 1px solid var(--l);
  }

  .who {
    flex: 1;
    min-width: min(100%, 200px);
  }

  li > p {
    flex-basis: 100%;
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 260px), 1fr));
    gap: 10px;
    margin: 8px 0;
  }

  article {
    min-width: 0;
    padding: 4px 12px 10px;
    border: 1px solid var(--l);
    border-radius: var(--f-table-note, 8px);
    corner-shape: var(--f-table-curve, round);
  }

  .chosen {
    border-color: var(--a);
  }

  summary {
    cursor: pointer;
  }

  .text {
    overflow-x: auto;
  }

  q {
    quotes: none;
  }

  .wait {
    color: var(--wait, light-dark(#855f00, #cca700));
  }

  .bad {
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
