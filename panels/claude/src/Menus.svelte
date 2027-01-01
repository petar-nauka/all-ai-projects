<!-- The menus over the line for writing: the model, the effort and who approves. The names are those of the official
  page (`words.ts`), or the list that Claude Code itself gave when it started. -->
<script lang="ts">
  import { effortOf } from "desk-talk/words";
  import type { Menu } from "desk-talk/Write.svelte";
  import type { ClaudeTalk } from "./talk.svelte";
  import type { Who } from "./bridge";
  import { costOf, EFFORTS, modelsNow, W } from "./words";

  let { menu, talk }: { menu: Menu; talk: ClaudeTalk } = $props();
  let other = $state("");

  const top = $derived(talk.top);
  const chosen = $derived(talk.alive ? talk.model : (top?.choice.model ?? null));
  const models = $derived(
    top?.models.length
      ? top.models.map(({ value, name }) => ({ value, about: name === value ? "" : name }))
      : modelsNow(),
  );
  /** Those of the model that is chosen, when Claude Code has said them. */
  const efforts = $derived.by(() => {
    const said = top?.models.find((one) => one.value === chosen)?.efforts ?? [];
    return said.length ? said : EFFORTS;
  });
  const effort = $derived(top?.choice.effort ?? null);

  function model(value: string | null) {
    talk.choose({ model: value });
    menu.close();
  }
  function level(value: string | null) {
    talk.choose({ effort: value });
    menu.close();
  }
  const may = $derived<Who[]>(top?.service ? ["person"] : ["person", "claude"]);
  function who(value: Who) {
    if (value !== chosenWho) talk.approves(value);
    menu.close();
  }
  /** „ти“ that waits for the end of the turn is chosen already, and the other one takes it back. */
  const chosenWho = $derived<Who | undefined>(top?.afterTurn ? "person" : top?.who);
  const inTurn = $derived(!!top?.turn || !!top?.waiting);
  /** Whether that hears of the change nobody says, so it does not go on. */
  const behind = $derived(!!top?.background && top.who === "claude" && talk.alive);
  const written = $derived(other.trim());
</script>

{#snippet how(command: string)}
  {#if talk.alive}
    <p class="soft">{W.menu.sends(command)}</p>
  {:else}
    <p class="soft">{W.menu.fromNextHere}</p>
  {/if}
{/snippet}

{#if menu.is === "model"}
  <h3>{W.menu.model}</h3>
  {@render how("/model")}
  <div role="radiogroup" aria-label={W.menu.model}>
    {#if !talk.alive}
      <button class="one" data-row role="radio" data-model="" aria-checked={chosen === null} onclick={() => model(null)}>
        <b>{W.menu.noChoice}</b>
        <small>{W.menu.itDecidesModel}</small>
      </button>
    {/if}
    {#each models as one (one.value)}
      {const cost = $derived(costOf(one.value))}
      <button class="one" data-row role="radio" data-model={one.value} aria-checked={one.value === chosen} onclick={() => model(one.value)}>
        <b>{one.value}</b>
        <small>{one.about}</small>
        {#if cost}<small class="warn">{cost}</small>{/if}
      </button>
    {/each}
  </div>
  <label class="other">
    {W.menu.otherName}
    <input type="text" data-do="other-model" bind:value={other} autocomplete="off" spellcheck="false" placeholder={W.menu.otherHint} onkeydown={(e) => {
      if (e.key !== "Enter" || e.isComposing) return;
      e.preventDefault();
      if (written) model(written);
    }} />
  </label>
  <div class="buttons"><button data-control="quiet" data-do="other-model-yes" disabled={!written} onclick={() => model(written)}>{W.menu.otherYes}</button></div>
{:else if menu.is === "effort"}
  <h3>{W.menu.effort}</h3>
  <p class="soft">{W.menu.effortWhat}</p>
  {@render how("/effort")}
  <div role="radiogroup" aria-label={W.menu.effort}>
    {#if !talk.alive}
      <button class="one" data-row role="radio" data-effort="" aria-checked={effort === null} onclick={() => level(null)}><b>{W.menu.noChoice}</b> <small>{W.menu.itDecides}</small></button>
    {/if}
    {#each efforts as name (name)}
      <button class="one" data-row role="radio" data-effort={name} aria-checked={name === effort} onclick={() => level(name)}><b>{effortOf(name)}</b> <span class="soft">{name}</span></button>
    {/each}
  </div>
{:else if menu.is === "who"}
  <h3>{W.who.title}</h3>
  <div role="radiogroup" aria-label={W.who.title}>
    {#each may as one (one)}
      <button class="one" data-row role="radio" data-who={one} aria-checked={one === chosenWho} onclick={() => who(one)}>
        <b class={{ warn: one === "claude" }}>{W.approves[one].name}</b>
        <small>{W.approves[one].about} {W.approves[one].more}</small>
        {#if top?.afterTurn}
          <small data-is={one === "person" ? "waits" : "back"}>{one === "person" ? W.who.waits : W.who.back}</small>
        {/if}
        {#if one === "person" && behind}
          <small class="warn" data-is="behind">{inTurn ? W.who.behindAfter : W.who.behind}</small>
        {/if}
      </button>
    {/each}
  </div>
  {#if top?.service}<p class="soft" data-is="only-person">{W.who.onlyPerson(top.service)}</p>{/if}
  <p class="soft">{!talk.alive ? W.menu.fromNextHere : inTurn ? W.who.inTurn : W.who.atOnce} {W.who.kept}</p>
{/if}

<style>
  .other {
    display: block;
    padding: 6px 6px 0;
  }
</style>
