<!-- Who compares the answers. Those that gave none stand first. -->
<script lang="ts">
  import type { Project } from "./bridge";
  import Dialog from "./Dialog.svelte";
  import { O } from "./opinionWords";
  import { hasUnseen, modelOf, type Opinions, of, type Price, type Who } from "./opinions";
  import type { OpinionsHost } from "./tables.svelte";
  import { seatWords, sessionName, troubleWords } from "./words";

  type Props = { view: Opinions; about: Project; opinions: OpinionsHost; makers: (by: Who) => void; close: () => void };
  let { view, about, opinions, makers, close }: Props = $props();
  const answered = (session: number) => view.asked.some((one) => one.session === session && one.state === "answered");
  const rows = $derived(
    about.sessions
      .map((one) => ({ one, own: answered(one.number), way: opinions.way(one.number) }))
      .toSorted((a, b) => Number(!!a.way.no) - Number(!!b.way.no) || Number(a.own) - Number(b.own)),
  );
  let models = $state.raw<string[]>([]);
  $effect(() => {
    let here = true;
    void opinions.models(view.project).then((all) => here && (models = all), () => {});
    return () => (here = false);
  });
  const ownModel = (name: string) => view.asked.some((one) => one.session === null && one.name === name && one.state === "answered");
  const modelRows = $derived(models.map((name) => ({ name, own: ownModel(name) })).toSorted((a, b) => Number(a.own) - Number(b.own)));
  /** Of the one that is picked, for the text that would go to it. */
  let price = $state.raw<Price | null>(null);
  let by = $state<number | string | null>(null);
  const who = (one: number | string): Who => (typeof one === "number" ? { session: one } : { model: modelOf(one) });
  let text = $state<string | null>(null);
  let problem = $state("");

  async function pick(one: number | string) {
    [by, text, problem, price] = [one, null, "", null];
    try {
      const it = await of(view.id).comparisonText(who(one));
      const costs = typeof one === "string" ? await opinions.price(view.project, one, it) : null;
      if (by === one) [text, price] = [it, costs];
    } catch (why) {
      if (by !== one) return;
      // The one question about two makers is asked where it is always asked.
      if ((why as { kind?: string })?.kind === "makers") makers(who(one));
      else problem = troubleWords(why);
    }
  }
  const ready = $derived(text !== null && (typeof by === "string" ? !!price && "most" in price : rows.some(({ one, way }) => one.number === by && !way.no)));

  async function send() {
    // How it goes on stands on the page.
    void opinions.compare(view.id, who(by!));
  }
</script>

<Dialog name="compare" title={O.compareTitle} action={O.compareNow} {ready} act={send} {close}>
  <p class="soft">{O.compareHint}</p>
  {#each rows as { one, own, way } (one.number)}
    <label class="seat">
      <input type="radio" name="by" data-by={one.number} disabled={!!way.no} checked={by === one.number} onchange={() => void pick(one.number)} />
      <span><b>{sessionName(one)}</b> <span class="soft">{seatWords(one)}</span></span>
      <span class={{ soft: !way.pays }}>{way.no ?? [own && O.ownToo, way.pays ? O.pays : O.message, way.himself && O.himself].filter(Boolean).join(" · ")}</span>
    </label>
  {/each}
  {#each modelRows as { name, own } (name)}
    <label class="seat">
      <input type="radio" name="by" data-by={name} checked={by === name} onchange={() => void pick(name)} />
      <span><b>{name}</b> <span class="soft">{seatWords(modelOf(name))}</span></span>
      <span>{[own && O.ownToo, O.pays, by === name && price && ("no" in price ? price.no : O.most(price.most))].filter(Boolean).join(" · ")}</span>
    </label>
  {/each}
  {#if typeof by === "string" && text !== null}<p data-is="to-ollama">{O.toOllama}</p>{/if}
  {#if text !== null && hasUnseen(text)}<p data-is="unseen">{O.unseenSent}</p>{/if}
  {#if problem}<p role="alert">{problem}</p>{/if}
  {#if text !== null}<details data-is="exact"><summary>{O.exact}</summary><pre>{text}</pre></details>{/if}
</Dialog>

<style>
  .seat {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 8px;
    cursor: pointer;
  }

  .seat > :nth-child(2) {
    flex: 1;
    min-width: min(100%, 200px);
    overflow-wrap: anywhere;
  }

  .seat > :last-child {
    font-size: 0.93em;
  }

  pre {
    margin: 4px 0;
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
