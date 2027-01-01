<!-- What differs, in the three groups, with a choice for each. Nothing is replaced here: this only
  says what he chose. -->
<script lang="ts">
  import type { Line, Take } from "./bridge";
  import { forAll, isGone, type All } from "./choices";
  import { goneWords, GROUPS, groupsWords, lineWords, takeWords, W } from "./words";

  type Props = { lines: Line[]; takes: (Take | null)[] };
  let { lines, takes = $bindable() }: Props = $props();
  const STEP = 200;
  let shown = $state<Record<string, number>>({});

  const groups = $derived(
    GROUPS.map((group) => ({ ...group, own: lines.map((line, at) => ({ line, at })).filter(({ line }) => (group.since as readonly string[]).includes(line.since)) })),
  );
  const many = (key: string) => groups.find((group) => group.key === key)?.own.length ?? 0;
  const set = (at: number, take: Take) => (takes = takes.with(at, take));
  const setAll = (own: { at: number }[], all: All) => (takes = forAll(lines, takes, own.map(({ at }) => at), all));
  const gone = (own: { line: Line }[]) => own.filter(({ line }) => isGone(line)).length;
</script>

<p data-counts>{groupsWords(many)}</p>
{#each groups as { key, own } (key)}
  {#if own.length}
    <section data-group={key}>
      <header>
        <h3>{W.groups[key]} ({own.length})</h3>
        {#if own.length > 1}
          <div class="row">
            <span>{W.forAll}</span>
            <button type="button" data-control="quiet" data-all="there" onclick={() => setAll(own, "there")}>{W.takes.there}</button>
            <button type="button" data-control="quiet" data-all="here" onclick={() => setAll(own, "here")}>{W.takes.here}</button>
            {#if gone(own)}
              <button type="button" data-control="quiet" data-all="gone" onclick={() => setAll(own, "gone")}>{goneWords(gone(own))}</button>
            {/if}
          </div>
        {/if}
      </header>
      <ul>
        {#each own.slice(0, shown[key] ?? STEP) as { line, at } (at)}
          <li data-line={line.name} data-take={takes[at] ?? "none"}>
            <div class="what">
              <span class="name">{line.name}</span>
              <span class="soft">{lineWords(line)}</span>
            </div>
            <div class="row" role="group" aria-label={line.name}>
              {#each line.ways as way (way)}
                <button type="button" data-control="quiet" data-way={way} aria-pressed={takes[at] === way} onclick={() => set(at, way)}>{takeWords(line, way)}</button>
              {/each}
            </div>
          </li>
        {/each}
      </ul>
      {#if own.length > (shown[key] ?? STEP)}
        <button type="button" data-control="quiet" data-do="more" onclick={() => (shown[key] = (shown[key] ?? STEP) + STEP)}>{W.more} ({own.length - (shown[key] ?? STEP)})</button>
      {/if}
    </section>
  {/if}
{/each}

<style>
  p {
    margin: 0 0 8px;
  }

  section {
    margin-bottom: 10px;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 2px 12px;
  }

  h3 {
    margin: 0;
    font-size: 1em;
    font-weight: 600;
  }

  ul {
    margin: 4px 0;
    padding: 0;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-parcel-field-corner, 6px);
    corner-shape: var(--f-parcel-curve, round);
    list-style: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 4px 12px;
    padding: 5px 6px 5px 10px;
  }

  li + li {
    border-top: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  /* What still waits for him is seen without reading. */
  li[data-take="none"] {
    box-shadow: inset 3px 0 var(--wait, light-dark(#895503, #cca700));
  }

  .what {
    flex: 1 1 260px;
    min-width: 0;
  }

  .name {
    display: block;
    overflow-wrap: anywhere;
  }

  .soft,
  header span {
    color: var(--soft, light-dark(#616161, #9d9d9d));
    font-size: 0.93em;
  }

  .row {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--control-space);
  }
</style>
