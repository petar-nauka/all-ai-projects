<script lang="ts">
  import { piecesOf, search, type Question } from "../../../portable/help.ts";
  import { questions } from "./help";
  import { G } from "./helpWords";
  import { nameOfPage, type FoundPage } from "./pageNames";

  interface Props {
    back: { words: string; go: () => void };
    /** The name of the question whose answer is open. */
    open: string | null;
    go: (page: FoundPage) => void;
  }
  let { back, open = $bindable(), go }: Props = $props();

  let typed = $state("");
  let field = $state<HTMLInputElement>();
  const found = $derived(search(questions(), typed));
  /** In groups while nothing is looked for; what is found stands by how well it fits. */
  const groups = $derived.by((): { name: string; all: Question[] }[] => {
    if (typed.trim()) return [{ name: "", all: found }];
    const names = [...new Set(found.map(({ group }) => group))];
    return names.map((name) => ({ name, all: found.filter(({ group }) => group === name) }));
  });
  const isOpen = ({ id }: Question) => open === id || (!!typed.trim() && found.length === 1);

  function clear() {
    typed = "";
    field?.focus();
  }
  function keys(e: KeyboardEvent) {
    if (e.key !== "Escape" || !typed) return;
    e.preventDefault();
    e.stopPropagation();
    clear();
  }
  /** One that was asked for from elsewhere is in sight. */
  const inSight = (id: string) => (place: HTMLElement) => {
    if (open === id) place.scrollIntoView?.({ block: "nearest" });
  };
</script>

{#snippet line(text: string)}{#each piecesOf(text) as piece, n (n)}{#if piece.name}<b>{piece.text}</b>{:else}{piece.text}{/if}{/each}{/snippet}
{#snippet toPage(page: FoundPage)}<button data-control="quiet" data-do="to-page" onclick={() => go(page)}>{G.open(nameOfPage(page))}</button>{/snippet}

<div class="page help" data-what="help">
  <header>
    <button data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{G.title}</h1>
    <div class="find">
      <input type="text" data-field="search" placeholder={G.search} aria-label={G.search} spellcheck="false" bind:this={field} bind:value={typed} onkeydown={keys} />
      {#if typed}<button type="button" data-control="quiet" data-do="clear" onclick={clear}>{G.clear}</button>{/if}
    </div>
    <p class="soft" role="status">{typed.trim() ? (found.length ? G.found(found.length) : G.nothing) : ""}</p>
  </header>
  {#each groups as { name, all } (name)}
    <section aria-label={name || G.questions}>
      {#if name}<h2>{name}</h2>{/if}
      <ul>
        {#each all as one (one.id)}
          <li data-question={one.id} {@attach inSight(one.id)}>
            <h3><button type="button" data-row class="question" aria-expanded={isOpen(one)} onclick={() => (open = open === one.id ? null : one.id)}>{one.title}</button></h3>
            {#if isOpen(one)}
              <div class="answer">
                <p>{@render line(one.about)}</p>
                <ol>{#each one.steps as step (step)}<li>{@render line(step)}</li>{/each}</ol>
                {#each one.told as told (told)}<p class="told">{@render line(told)}</p>{/each}
                {#if one.rare}<p>{@render line(one.rare)}</p>{/if}
                {#if one.part}<p class="soft">{G.whole(one.part)}</p>{/if}
                {#if one.page}{@render toPage(one.page as FoundPage)}{/if}
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    </section>
  {/each}
</div>

<style>
  .page {
    max-width: 820px;
    margin: 0 auto;
    padding: 24px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 18px;
  }
  h1 {
    margin: 14px 0 8px;
    font-size: 24px;
    font-weight: 600;
  }
  h2 {
    margin: 0 0 4px;
    font-size: 16px;
    font-weight: 600;
  }
  h3 {
    margin: 0;
    font-size: inherit;
    font-weight: inherit;
  }
  /* The question is a whole line: easy to press, and two lines where it is long. */
  .question {
    width: 100%;
    min-height: 32px;
    padding: 5px 8px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }
  .question:hover {
    background: color-mix(in srgb, currentColor 7%, transparent);
  }
  .question:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }
  .question[aria-expanded="true"] {
    font-weight: 600;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .answer {
    display: grid;
    justify-items: start;
    gap: 8px;
    margin: 4px 0 12px;
    padding: 12px 16px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
    line-height: 1.5;
  }
  ol {
    display: grid;
    gap: 4px;
    margin: 0;
    padding-inline-start: 22px;
    overflow-wrap: anywhere;
  }
  b {
    font-weight: 600;
  }
  .told {
    padding-inline-start: 10px;
    border-inline-start: 3px solid var(--accent);
  }
  .soft {
    color: var(--soft);
  }
  .find {
    display: flex;
    align-items: center;
    gap: 6px;
    max-width: 420px;
  }
  input {
    flex: 1;
    min-width: 0;
    min-height: 30px;
    padding: 3px 8px;
    border: 1px solid var(--field-line);
    border-radius: 6px;
    background: var(--field);
    color: var(--on-field, inherit);
    font: inherit;
  }
  input::placeholder {
    color: var(--soft);
  }
  input:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }
</style>
