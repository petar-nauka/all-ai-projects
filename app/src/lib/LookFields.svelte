<!-- The language, the theme, the nine looks, the terminals and the buttons: in the place for the choices of a project
  and on the page „Настройки“. A choice is seen at once. -->
<script lang="ts">
  import { type Appearance, chooseLook, look } from "./look.svelte";
  import { W } from "./words";

  let problem = $state("");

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

  const choose = async (what: keyof Appearance, value: string) => (problem = await chooseLook({ [what]: value }));
</script>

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
{#if problem}<p class="bad" role="alert">{W.look.notSaved(problem)}</p>{/if}

<style>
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
  .bad {
    margin-top: 10px;
    color: var(--bad);
  }
</style>
