<!-- The button "Облик" and what hangs from it: the language, the theme, the nine looks, the terminals, the buttons, and
  whether the texts of the sessions are kept. A choice is seen at once behind it, so it covers
  little and shuts nothing off. -->
<script lang="ts">
  import { type Appearance, chooseLook, look } from "./look.svelte";
  import { room } from "./room.svelte";
  import { withWhom } from "./talks";
  import { W } from "./words";

  let box: HTMLElement;
  let problem = $state("");
  let open = $state(false);

  type Choice<K extends keyof Appearance> = { what: K; title: string; ways: [Appearance[K], string][] };
  const choices: [Choice<"theme">, Choice<"colours">, Choice<"terminals">, Choice<"forms">] = $derived([
    { what: "theme", title: W.look.theme, ways: [["system", W.look.themes.system], ["light", W.look.themes.light], ["dark", W.look.themes.dark]] },
    {
      what: "colours",
      title: W.look.colours,
      ways: [
        ["modern", "Modern"],
        ["2026", "2026"],
        ["islands", W.look.coloursOf.islands],
        ["thin-line", W.look.coloursOf.thinLine],
        ["warm-paper", W.look.coloursOf.warmPaper],
        ["project", W.look.coloursOf.project],
        ["glass", W.look.coloursOf.glass],
        ["console", W.look.coloursOf.console],
        ["colour-islands", W.look.coloursOf.colourIslands],
      ],
    },
    { what: "terminals", title: W.look.terminals, ways: [["follow", W.look.terminalsOf.follow], ["dark", W.look.terminalsOf.dark]] },
    { what: "forms", title: W.look.forms, ways: [["lined", W.look.formsOf.lined], ["plain", W.look.formsOf.plain], ["compact", W.look.formsOf.compact]] },
  ]);

  /** Each by its own name, in both languages: whoever does not read this one finds theirs. */
  const languages: [Appearance["language"], string][] = [["bg", "Български"], ["en", "English"]];

  /** The texts would be removed: first a "yes". */
  let asking = $state(false);
  let working = $state(false);
  let textsProblem = $state("");

  async function texts(keep: boolean) {
    [asking, working] = [false, true];
    textsProblem = await room.chooseTexts(keep);
    working = false;
  }

  /** Off is not off before the question is answered. */
  function press(e: Event & { currentTarget: HTMLInputElement }) {
    if (e.currentTarget.checked) return void texts(true);
    e.currentTarget.checked = true;
    asking = true;
  }

  const first = (button: HTMLElement) => button.focus();

  const choose = async (what: keyof Appearance, value: string) => (problem = await chooseLook({ [what]: value }));
</script>

<button
  data-control="quiet"
  popovertarget="look-choice"
  data-do="look"
  aria-haspopup="dialog"
  aria-expanded={open}
  title={W.look.hint}>{W.look.title}</button
>
<div
  id="look-choice"
  popover="auto"
  role="dialog"
  aria-label={W.look.dialog}
  bind:this={box}
  ontoggle={(e) => {
    open = e.newState === "open";
    if (!open) asking = false;
    if (open) box.querySelector<HTMLElement>("[name=theme]:checked")?.focus();
  }}
>
  <fieldset>
    <legend>{W.look.language}</legend>
    <div class="languages">
      {#each languages as [value, name] (value)}
        <label lang={value}>
          <input type="radio" name="language" {value} checked={look.language === value} onchange={() => choose("language", value)} />
          {name}
        </label>
      {/each}
    </div>
    <p class="soft">{W.look.languageSays}</p>
  </fieldset>
  {#each choices as { what, title, ways } (what)}
    <fieldset class={{ two: ways.length > 3 || what === "theme" }}>
      <legend>{title}</legend>
      {#each ways as [value, name] (value)}
        <label>
          <input type="radio" name={what} {value} checked={look[what] === value} onchange={() => choose(what, value)} />
          {name}
        </label>
      {/each}
    </fieldset>
  {/each}
  <fieldset>
    <legend>{W.look.sessions}</legend>
    <label>
      <input type="checkbox" name="keep-texts" checked={room.keepTexts} disabled={working || room.shut} onchange={press} />
      {W.look.keep}
    </label>
    {#if asking}
      <div class="ask" role="alertdialog" aria-label={W.look.asks}>
        <p>
          {W.look.deletes}
          {#if room.toEnd.length}
            <b data-what="ends">{W.look.ends(withWhom(room.toEnd), room.toEnd.length)}</b>
          {/if}
        </p>
        <button data-control="main" data-tone="danger" data-do="texts-off" onclick={() => texts(false)}>{W.look.delete}</button>
        <button data-control="quiet" data-do="texts-stay" onclick={() => (asking = false)} {@attach first}>{W.look.cancel}</button>
      </div>
    {:else}
      <p class="soft">{room.keepTexts ? W.look.kept : W.look.notKept}</p>
    {/if}
    {#if textsProblem}<p class="bad" role="alert">{textsProblem}</p>{/if}
  </fieldset>
  {#if problem}<p class="bad" role="alert">{W.look.notSaved(problem)}</p>{/if}
</div>

<style>
  /* Beside its button, where there is more room: over it in the bar at the bottom, under it at the
     top of a page. It is never too high for a side, for it scrolls, so by itself it would not turn. */
  #look-choice {
    inset: auto;
    position-area: block-start span-inline-start;
    position-try: most-height flip-block;
    /* Wider only where the letters of a look need it. */
    width: min-content;
    min-width: 300px;
    max-height: calc(100% - 12px);
    box-sizing: border-box;
    margin: 6px 0;
    padding: 12px 14px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-float-corner);
    corner-shape: var(--f-curve);
    background: var(--float);
    color: var(--text);
    box-shadow: var(--f-float-shadow);
    font-size: 14px;
    white-space: normal;
  }
  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }
  fieldset + fieldset {
    margin-top: 10px;
  }
  .languages {
    display: flex;
    gap: 16px;
  }
  .two {
    display: grid;
    grid-template-columns: repeat(2, minmax(max-content, 1fr));
    white-space: nowrap;
  }
  legend {
    padding: 0 0 2px;
    font-size: 13px;
    color: var(--soft);
  }
  label {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 3px 4px;
    border-radius: var(--f-small-corner);
    cursor: pointer;
  }
  label:hover {
    background: var(--hover);
  }
  input {
    margin: 0;
  }
  p {
    margin: 4px 0 0;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .ask {
    display: flex;
    flex-wrap: wrap;
    gap: 6px var(--control-space);
    margin-top: 4px;
    padding-top: 6px;
    border-top: 1px solid var(--line);
  }
  .bad {
    margin-top: 10px;
    color: var(--bad);
  }
</style>
