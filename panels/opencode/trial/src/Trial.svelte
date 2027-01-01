<!-- The trial window: one conversation at a time, and what the made-up OpenCode does at a word. -->
<script lang="ts">
  // By the name of the package, as the real window does it.
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { closeConversation, conversationAt, conversations, forgetConversation, keepConversations, OpenCodePanel, type SignName, type Standing, watchConversations } from "desk-opencode-panel";
  import Sign from "../../../../theme/signs/Sign.svelte";
  import { formsSwitch } from "../../../files/trial/forms";
  import { lookSwitch } from "../../../terminal/trial/src/look";

  const WORDS = ["команда", "промяна", "навън", "търси", "скрипт", "помощник", "остава", "дълго", "твърде", "падни", "връзка", "отказ 401", "отказ 402", "без брой"];
  const NAMES = { play: "Обикновен", version: "Друга версия", nokey: "Без ключ", missing: "Без OpenCode" };
  let name = $state<keyof typeof NAMES>("play");
  let on = $state(true);
  let all = $state.raw<Standing[]>([]);
  $effect(() => watchConversations((now) => (all = now)));
  const place = $derived(`trial-${name}`);

  async function clear() {
    on = false;
    await closeConversation(place);
    await forgetConversation(place);
    on = true;
  }

  // The window waits for what is typed, and closes also when the disk does not answer.
  void getCurrentWindow().onCloseRequested(async () => {
    await Promise.race([keepConversations().catch(() => []), new Promise((r) => setTimeout(r, 5000))]);
  });

  // For the script.
  Object.assign(window, { desk: { conversationAt, conversations, standing: () => all } });
</script>

{#snippet sign(name: SignName, size?: number)}<Sign {name} {size} />{/snippet}
{#snippet first()}<p>Това е проба. Нищо не се плаща.</p>{/snippet}

<header>
  <label>Разговор: <select id="name" bind:value={name}>
    {#each Object.entries(NAMES) as [one, title] (one)}<option value={one}>{title}</option>{/each}
  </select></label>
  <button id="clear" data-control="quiet" onclick={clear}>Изтрий го и започни отначало</button>
  <span>{#each all as one (one.place)}<b data-stands={one.place}>{one.waiting ? "● чака теб" : one.afterTurn ? "… работи след отговора" : ""}</b>{/each}</span>
  <span class="look" {@attach (place) => (lookSwitch(place), formsSwitch(place))}></span>
</header>
<p data-is="played">Тук не говори истинският OpenCode, а програма, която го играе, и модел, който го няма. Думата избира какво става: {WORDS.join(", ")}.</p>
<main>
  {#if on}{#key place}<OpenCodePanel program={name} {place} {sign} {first} />{/key}{/if}
</main>

<style>
  :global(#app) {
    display: flex;
    flex-direction: column;
  }

  header {
    --control-ink: var(--on-bar);
    --control-edge: var(--on-bar-soft);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    padding: 8px 12px;
    background: var(--bar);
    color: var(--on-bar);
  }

  p[data-is="played"] {
    margin: 0;
    padding: 4px 12px;
    color: var(--soft);
  }

  .look {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 12px;
    margin-left: auto;
  }

  main {
    flex: 1;
    min-height: 0;
  }

  @media (max-height: 560px) {
    p[data-is="played"] {
      display: none;
    }
  }
</style>
