<!-- The menus of a conversation with Codex, over the line for writing: the model, how long it
  thinks, who approves, a skill, a review of the changes, a shorter conversation. -->
<script lang="ts">
  import { around } from "desk-words";
  import type { Person } from "desk-talk/view";
  import { effortOf, fillOf } from "desk-talk/words";
  import type { Menu } from "desk-talk/Write.svelte";
  import type { Approves, Offer } from "./bridge";
  import AllCard from "./AllCard.svelte";
  import ReviewMenu from "./ReviewMenu.svelte";
  import type { CodexTalk } from "./talk.svelte";
  import { aboutWho, W } from "./words";

  const WHO: Approves[] = ["person", "codex", "all"];

  type Given = {
    menu: Menu;
    talk: CodexTalk;
    /** The account that a turn counts for, in words. */
    account: string;
  };
  let { menu, talk, account }: Given = $props();
  let find = $state("");

  const top = $derived(talk.top);
  const next = $derived(talk.next);
  const written = $derived(talk.entries.some((e): e is Person => e.kind === "person" && e.sent.how !== "refused"));

  const found = $derived.by(() => {
    const { skills } = talk;
    if (!skills || skills === "asked" || "why" in skills) return [];
    const words = find.trim().toLowerCase();
    return skills.all.filter((one) => `${one.name} ${one.description}`.toLowerCase().includes(words));
  });

  /** „ти“ that waits for the end of the turn is chosen already, and the other one takes it back. */
  const chosen = $derived<Approves>(top?.askedApproves ?? (top?.afterTurn ? "person" : talk.who));
  function who(value: Approves) {
    if (value === "all" && talk.who !== "all") return menu.open("all");
    if (value !== chosen) talk.approves(value);
    menu.close();
  }
  /** What a press does to the turn that goes on, and which is not possible in one. */
  const away = $derived((value: Approves) => !!top?.turn && value !== "person" && value !== talk.who);

  function open(what: "skills" | "compact" | "review") {
    find = "";
    talk.askFor(what);
    menu.open(what);
  }

  function choose(offer: Offer) {
    // The step that was chosen stays, if the new model has it.
    const kept = offer.efforts.some(([name]) => name === next?.effort) ? next?.effort : offer.defaultEffort;
    talk.choose({ model: offer.model, effort: offer.efforts.length ? (kept ?? null) : null });
    menu.close();
  }
</script>

{#snippet wait(what: string)}<p class="soft" role="status">{what}</p>{/snippet}
{#snippet none(why: string, again: () => void)}
  <p class="warn" data-is="no-list">{W.noList(why)}</p>
  {const said = $derived(around(W.goesOnWith))}
  <p>{said.before}<b>{next?.model}</b>{said.after}</p>
  <button data-control="quiet" data-do="ask-again" onclick={again}>{W.tryAgain}</button>
{/snippet}

{#if menu.is === "model"}
  <h3>{W.modelTitle}</h3>
  {#if !talk.models || talk.models === "asked"}
    {@render wait(W.askingModels)}
  {:else if "why" in talk.models}
    {@render none(talk.models.why, talk.askModels)}
  {:else}
    <div role="radiogroup" aria-label={W.model}>
      {#each talk.models.all as one (one.model)}
        <button class="one" data-row role="radio" data-model={one.model} aria-checked={one.model === next?.model} onclick={() => choose(one)}>
          <b>{one.name}</b>
          <span class="soft">{one.isDefault ? W.isDefault : ""}{one.isDefault && !one.pictures ? ", " : ""}{one.pictures ? "" : W.withoutPictures}</span>
          <small>{one.description}</small>
        </button>
      {:else}
        <p>{W.noModels}</p>
      {/each}
    </div>
  {/if}
{:else if menu.is === "effort"}
  <h3>{W.thinksFor}</h3>
  {#if !talk.models || talk.models === "asked"}
    {@render wait(W.askingEfforts)}
  {:else if "why" in talk.models}
    {@render none(talk.models.why, talk.askModels)}
  {:else if !talk.offer}
    {const said = $derived(around(W.noEfforts))}
    <p>{said.before}<b>{next?.model}</b>{said.after}</p>
  {:else}
    <div role="radiogroup" aria-label={W.thinks}>
      {#each talk.offer.efforts as [name, about] (name)}
        <button class="one" data-row role="radio" data-effort={name} aria-checked={name === next?.effort} onclick={() => { talk.choose({ model: talk.offer!.model, effort: name }); menu.close(); }}>
          <b>{effortOf(name)}</b> <span class="soft">{name}{name === talk.offer.defaultEffort ? `, ${W.isDefault}` : ""}</span>
          <small>{about}</small>
        </button>
      {/each}
    </div>
  {/if}
{:else if menu.is === "who"}
  <h3>{W.who.title}</h3>
  <div role="radiogroup" aria-label={W.who.title}>
    {#each WHO as one (one)}
      <button class="one" data-row role="radio" data-who={one} aria-checked={one === chosen} disabled={away(one)} onclick={() => who(one)}>
        <b class={{ warn: one !== "person" }}>{W.who.names[one]}</b>
        <small data-is="about">{aboutWho(one, top)}</small>
        {#if one === "person" && top?.turn && talk.who === "all"}
          <small class="warn" data-is="stops">{W.who.stops}</small>
        {:else if one === "person" && top?.turn && talk.who === "codex"}
          <small data-is="waits">{top.afterTurn ? W.who.waits : W.who.after}</small>
        {:else if one === talk.who && top?.afterTurn}
          <small data-is="back">{W.who.back}</small>
        {:else if away(one)}
          <small>{W.who.notInTurn}</small>
        {/if}
      </button>
    {/each}
  </div>
  <p class="soft">{W.who.how}</p>
{:else if menu.is === "all"}
  <AllCard off={!talk.ready} yes={() => { talk.approves("all", true); menu.close(); }} no={() => menu.close()} />
{:else if menu.is === "more"}
  <button class="one" data-row data-do="picture" onclick={() => { menu.pick(); menu.close(); }}>
    <b>{W.picture}</b>
    <small>{W.pictureHow}</small>
  </button>
  <button class="one" data-row data-do="skills" onclick={() => open("skills")}>
    <b>{W.skill}</b>
    <small>{W.skillWhat}</small>
  </button>
  <button class="one" data-row data-do="review" disabled={!talk.ready || !talk.byPerson} onclick={() => open("review")}>
    <b>{W.review}</b>
    <small>{!talk.byPerson ? W.who.only : top?.turn ? W.reviewLater : W.reviewWhat}</small>
  </button>
  <button class="one" data-row data-do="compact" disabled={!talk.ready || !written || !talk.byPerson} onclick={() => open("compact")}>
    <b>{W.compact}</b>
    <small>{!talk.byPerson ? W.who.only : top?.fill ? W.fillWhole(fillOf(top.fill)) : W.fillUnknown}</small>
  </button>
{:else if menu.is === "skills"}
  <h3>{W.skillTitle}</h3>
  {#if !talk.skills || talk.skills === "asked"}
    {@render wait(W.askingSkills)}
  {:else if "why" in talk.skills}
    <p class="warn" data-is="no-list">{W.noList(talk.skills.why)}</p>
    <button data-control="quiet" data-do="ask-again" onclick={talk.askSkills}>{W.tryAgain}</button>
  {:else if !talk.skills.all.length}
    <p>{W.noSkills}</p>
  {:else}
    <input data-first type="text" bind:value={find} aria-label={W.findSkill} placeholder={W.find} autocomplete="off" spellcheck="false" />
    {#each found as one (`${one.scope} ${one.name}`)}
      <button class="one" data-row data-skill={one.name} onclick={() => { talk.useSkill(one.name); menu.close(); }}>
        <b>{one.name}</b> <span class="soft">{one.scope === "repo" ? W.fromProject : ""}</span>
        <small>{one.description}</small>
      </button>
    {:else}
      <p>{W.noSuchSkill}</p>
    {/each}
  {/if}
{:else if menu.is === "review"}
  <ReviewMenu {talk} {account} low={menu.most * 1.5 < 380} close={() => menu.close()} />
{:else}
  <h3>{W.compactTitle}</h3>
  <p>{W.compactWhat}</p>
  {#if top?.fill}<p class="soft">{W.fillWhole(fillOf(top.fill))}</p>{/if}
  <div class="buttons">
    <button data-control="main" data-do="compact-yes" disabled={!talk.ready} onclick={() => { talk.compact(); menu.close(); }}>{W.compactNow}</button>
    <button data-control="quiet" data-do="compact-no" data-first onclick={() => menu.close()}>{W.notNow}</button>
  </div>
{/if}
