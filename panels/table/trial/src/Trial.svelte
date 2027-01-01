<!-- The trial window: the panel, and the made-up sessions with the text that each holds and has
  not sent. The panel comes by the name of the package, as in the real window. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { type Kept, keepTables, type Stand as Stands, TablePanel } from "desk-table-panel";
  import { formsSwitch } from "../../../files/trial/forms";
  import { lookSwitch } from "../../../terminal/trial/src/look";

  type Stand = { number: number; project: number; name: string; words: string; does: string; here: boolean; talks: boolean };
  let stands = $state<Stand[]>([]);
  const load = async () => (stands = await invoke<Stand[]>("stands"));
  void load();

  let project = $state(1);
  let said = $state("Всичко тук е измислено. Започни с бутона „Маса“.");
  /** The line of each session that is not sent. */
  let lines = $state<Record<number, string>>({});
  let refuses = $state(false);
  let looked = $state<number | null>(null);

  // How each session stands: here it is chosen by hand, in the real window the program knows it.
  const WORDS: Record<Stands, string> = { free: "свободна", works: "работи", waits: "чака отговор", off: "не е пусната" };
  let how = $state<Record<number, Stands>>({});
  const standOf = (session: number) => how[session] ?? "free";
  const talks = (session: number) => !!stands.find((s) => s.number === session)?.talks;

  const kept = async (of: number) => JSON.parse((await invoke<string | null>("kept", { project: of })) ?? "null") as Kept | null;
  const keep = (of: number, what: Kept) => invoke<void>("keep", { project: of, what: JSON.stringify(what) });

  // What the real window does with its terminals and its Codex panel.
  async function handOver({ session, text }: { session: number; text: string }) {
    if (refuses) throw new Error("програмата в сесията още не е готова за текст.");
    // Beside what is there already, as a paste would.
    lines[session] = (lines[session] ?? "") + text;
    looked = session;
    said = "Текстът е в сесията и не е изпратен. Натисни Enter при нея долу.";
  }
  const answerOf = (session: number) => invoke<string | null>("answer_of", { session });
  function go(session: number) {
    looked = session;
    said = `Тук би се отворила сесията „${stands.find((s) => s.number === session)?.name}“.`;
  }

  async function enter(session: number) {
    const text = lines[session] ?? "";
    lines[session] = "";
    looked = session;
    how[session] = "works";
    said = await invoke<string>("enter", { session, text }).catch(String);
    how[session] = "free";
  }
  async function turnOff(one: Stand) {
    await invoke("turn", { session: one.number, on: !one.here });
    await load();
  }
</script>

{#snippet mark(session: number)}<span class={["mark", standOf(session)]} data-mark={session}>{WORDS[standOf(session)]}</span>{/snippet}

<nav>
  <button data-control="quiet" data-tab="1" aria-pressed={project === 1} onclick={() => (project = 1)}>Пробен магазин</button>
  <button data-control="quiet" data-tab="2" aria-pressed={project === 2} onclick={() => (project = 2)}>Втори проект</button>
  <span class="gap"></span>
  <label><input type="checkbox" data-do="refuses" bind:checked={refuses} /> Сесиите отказват текста</label>
  <span class="look" {@attach (place) => (lookSwitch(place), formsSwitch(place))}></span>
  <button data-control="quiet" data-event="restart" onclick={() => keepTables().then(() => invoke("restart"))}>Затвори и отвори отначало</button>
</nav>
<main><TablePanel {project} {handOver} {answerOf} {talks} stands={standOf} {mark} {kept} {keep} {go} /></main>
<footer>
  <p role="status" data-is="said">{said}</p>
  <div class="sessions">
    {#each stands.filter((s) => s.project === project) as one (one.number)}
      <section data-session={one.number} class={{ looked: looked === one.number }}>
        <b>{one.name}</b> <small>{one.words}</small>
        <select aria-label="Как стои {one.name}" data-stands={one.number} value={standOf(one.number)} onchange={(e) => (how[one.number] = e.currentTarget.value as Stands)}>
          {#each Object.entries(WORDS) as [stand, words] (stand)}<option value={stand}>{words}</option>{/each}
        </select>
        <pre data-line={one.number} title={one.does}>{lines[one.number] || one.does}</pre>
        <button data-control="quiet" data-enter={one.number} disabled={!lines[one.number] || !one.here} onclick={() => enter(one.number)}>Enter</button>
        <button data-control="quiet" data-turn={one.number} onclick={() => turnOff(one)}>{one.here ? "Затвори сесията" : "Пусни сесията"}</button>
      </section>
    {/each}
  </div>
</footer>

<style>
  :global(#app) {
    display: flex;
    flex-direction: column;
  }

  nav {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    padding: 4px 8px;
  }

  .look {
    display: flex;
    gap: 8px;
  }

  .gap {
    flex: 1;
  }

  main {
    flex: 1;
    min-height: 0;
    border-block: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  footer {
    padding-bottom: 6px;
    font-size: 0.87em;
  }

  footer p {
    margin: 4px 8px;
  }

  .sessions {
    display: flex;
    gap: 6px;
    padding: 0 8px;
    overflow-x: auto;
  }

  section {
    flex: 1 0 170px;
    padding: 4px 6px;
    border: 1px solid var(--line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 6px;
  }

  .mark::before {
    content: "● ";
  }

  .works {
    color: var(--good, light-dark(#007100, #73c991));
  }

  .waits {
    color: var(--wait, light-dark(#855f00, #cca700));
  }

  .looked {
    border-color: var(--accent, light-dark(#005fb8, #4daafc));
  }

  pre {
    height: 4.2em;
    margin: 2px 0 4px;
    overflow: auto;
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  nav :global(select) {
    padding: 1px 7px;
    border: 1px solid var(--line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 5px;
    background: var(--card, light-dark(#ffffff, #1f1f1f));
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
</style>
