<!-- Two made-up computers and a disk that is carried between them. Above: which computer is in
  front, and what is played. Below: a list of projects as a window would have it, with the pages. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { formsSwitch } from "../../../files/trial/forms";
  import { lookSwitch } from "../../../terminal/trial/src/look";
  import { BringPage, ResumedPage, SavePage } from "../../src";

  type Project = { number: number; name: string; folder: string; sessions: [string, string][] };
  type Seen = { computer: number; root: string; projects: Project[]; disk: string; held: boolean; running: boolean; keeps: boolean; copied: string | null; asked: string[] };
  const DISKS = { usual: "истински", slow: "бавен", full: "пълен", small: "не приема голям файл", pulled: "изваден по средата", ends: "внезапен край на програмата" };

  let now = $state.raw<Seen>();
  let ready = $state(false);
  let saves = $state.raw<Project>();
  let brings = $state<"bring" | "check">();
  let opened = $state<number>();
  let problem = $state("");
  /** Begins the question at the start anew, for the other computer. */
  let starts = $state(0);

  const look = async () => (now = await invoke<Seen>("seen"));
  const play = (what: string, how: Record<string, unknown> = {}) => {
    problem = "";
    return invoke(what, how).then(look, (why) => (problem = String(why)));
  };
  const turn = async (which: number) => {
    ready = false;
    opened = undefined;
    await play("computer", { which });
    starts++;
  };
  onMount(() => {
    void look();
    const timer = setInterval(look, 300);
    return () => clearInterval(timer);
  });
</script>

<div class="window">
  <div class="switches" {@attach (at) => (lookSwitch(at), formsSwitch(at))}></div>
  {#if now}
    <div class="switches" id="place" data-computer={now.computer}>
      <label>
        Компютър
        <select id="computer" value={String(now.computer)} disabled={!!saves || !!brings} onchange={(e) => turn(Number(e.currentTarget.value))}>
          <option value="0">ПЪРВИ</option>
          <option value="1">ВТОРИ</option>
        </select>
      </label>
      <label>
        Диск
        <select id="disk" value={now.disk} onchange={(e) => play("disk", { kind: e.currentTarget.value })}>
          {#each Object.entries(DISKS) as [kind, words] (kind)}<option value={kind}>{words}</option>{/each}
        </select>
      </label>
      <label><input type="checkbox" id="held" checked={now.held} onchange={(e) => play("hold", { on: e.currentTarget.checked })} /> Друга програма държи план.md</label>
      <label><input type="checkbox" id="running" checked={now.running} onchange={(e) => play("run", { on: e.currentTarget.checked })} /> Сесия работи</label>
      <label><input type="checkbox" id="keeps" checked={now.keeps} onchange={(e) => play("keep_texts", { on: e.currentTarget.checked })} /> Пазят се текстове</label>
      <button type="button" data-control="quiet" id="work" onclick={() => play("work")}>Промени нещо тук</button>
      {#if problem}<p id="problem">{problem}</p>{/if}
    </div>
  {/if}
  <!-- Folded, it stands in a row of its own here, over nothing. -->
  <div id="saves">{#if saves}<SavePage project={saves.number} name={saves.name} close={() => (saves = undefined)} />{/if}</div>
  <main>
    {#key starts}<ResumedPage ready={() => (ready = true)} />{/key}
    {#if ready && now}
      <div class="top">
        <h1>Проекти</h1>
        <button type="button" data-control="quiet" data-open="bring" onclick={() => (brings = "bring")}>Вземи проект…</button>
        <button type="button" data-control="quiet" data-open="check" onclick={() => (brings = "check")}>Провери копието…</button>
      </div>
      {#each now.projects as project (project.number)}
        <section data-project={project.number} class={{ opened: opened === project.number }}>
          <div>
            <strong>{project.name}</strong>
            <button type="button" data-control="quiet" data-open="save" disabled={!!saves} onclick={() => (saves = project)}>Запази проекта…</button>
          </div>
          <p>{project.folder}</p>
          <ul>{#each project.sessions as [name, account] (name)}<li><span data-session>{name}</span> · {account}</li>{/each}</ul>
        </section>
      {:else}
        <p id="none">На този компютър още няма проекти.</p>
      {/each}
      <label class="other">Друга работа в програмата <input type="text" id="other" autocomplete="off" /></label>
    {/if}
    {#if brings}
      <BringPage only={brings === "check"} came={look} open={(number) => (opened = number)} close={() => (brings = undefined)} />
    {/if}
  </main>
</div>

<style>
  .window {
    display: grid;
    grid-template-rows: auto auto auto 1fr;
    height: 100%;
  }

  .switches {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 16px;
    padding: 8px 16px;
    border-bottom: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    font-size: 13px;
  }

  #place {
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  #saves {
    display: flex;
    justify-content: flex-end;
    padding: 0 16px;
  }

  #saves:has(:global([data-folded])) {
    padding-block: 6px;
  }

  main {
    grid-row: -2;
    min-height: 0;
    padding: 12px 16px;
    overflow: auto;
  }

  h1 {
    flex: 1;
    margin: 0;
    font-size: 1.2em;
  }

  .top,
  section div {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  section {
    margin: 10px 0;
    padding: 10px 14px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: 6px;
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  .opened {
    border-color: var(--accent, light-dark(#005fb8, #4daafc));
  }

  p,
  ul {
    margin: 4px 0;
    color: var(--soft, light-dark(#616161, #9d9d9d));
    font-size: 13px;
    overflow-wrap: anywhere;
  }
</style>
