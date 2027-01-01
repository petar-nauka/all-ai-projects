<!-- The trial window: the panel over the whole page, and above it which folder it looks at. The
  panel comes by the name of the package. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { ChangesPanel } from "desk-changes-panel";
  import { formsSwitch } from "../../../files/trial/forms";
  import { lookSwitch } from "../../../terminal/trial/src/look";

  type Opened = { project: number; folder: string };
  const OTHERS = {
    clean: "Нищо не е променено",
    noRepository: "Папка без Git",
    noGit: "Компютър без Git",
    noCommit: "Още няма commit",
    many: "Две хиляди нови файла",
    broken: "Счупени настройки",
    filter: "Програма в настройките",
  };

  let opened = $state.raw<Opened | null>(null);
  let making = $state(false);
  let trouble = $state("");
  let other = $state("");
  let told = $state("");
  let shown = $state(true);
  let panel = $state<ReturnType<typeof ChangesPanel>>();

  async function use(name: string, what: Record<string, string> = {}) {
    if (making) return;
    making = true;
    trouble = told = "";
    try {
      opened = (await invoke<Opened | null>(name, what)) ?? opened;
    } catch (e) {
      trouble = String(e);
    }
    making = false;
  }
  // For the script: what the program would do with the panel.
  Object.assign(window, { trial: { again: () => panel?.again(), show: (yes: boolean) => (shown = yes) } });
</script>

<nav>
  <button data-control="main" data-do="sample" disabled={making} onclick={() => ((other = ""), use("made_up", { case: "every" }))}>Пробна папка</button>
  <button data-control="quiet" data-do="folder" disabled={making} onclick={() => use("choose_folder")}>Избери папка</button>
  <label>Друг случай: <select data-do="other" disabled={making} bind:value={other} onchange={() => other && use("made_up", { case: other })}>
    <option value="">няма</option>
    {#each Object.entries(OTHERS) as [name, title] (name)}<option value={name}>{title}</option>{/each}
  </select></label>
  <span class="looks" {@attach (place) => (lookSwitch(place), formsSwitch(place))}></span>
</nav>
<p class="told" role="status">
  {#if making}Прави се…{:else if trouble}{trouble}{:else if told}<span data-is="told">{told}</span>
  {:else if opened}<span data-is="folder">{opened.folder}</span>{:else}Прозорецът само чете. Натисни „Пробна папка“: проектът в нея е измислен.{/if}
</p>
<main>
  {#if opened && shown}
    <ChangesPanel bind:this={panel} project={opened.project} open={(path) => (told = `Програмата щеше да отвори: ${path}`)} />
  {/if}
</main>

<style>
  :global(#app) {
    display: flex;
    flex-direction: column;
  }
  nav {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px var(--control-space);
    padding: 6px 10px;
    font-size: 13px;
  }
  .looks {
    display: contents;
  }
  nav label,
  .looks :global(label) {
    display: flex;
    align-items: center;
    gap: 5px;
    margin-left: 8px;
  }
  nav :global(select) {
    padding: 1px 5px;
    border: 1px solid var(--line);
    border-radius: 5px;
    background: var(--card);
    color: inherit;
  }
  .told {
    margin: 0;
    padding: 2px 14px 6px;
    font-size: 12px;
    color: var(--soft);
    border-bottom: 1px solid var(--line);
    overflow-wrap: anywhere;
  }
  main {
    flex: 1;
    min-height: 0;
  }
</style>
