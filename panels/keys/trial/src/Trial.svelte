<!-- A window with nothing in it but the page of the keys, and what shows which command was heard.
  What was changed is kept in the storage of this trial window alone. -->
<script lang="ts">
  import { formsSwitch } from "../../../files/trial/forms";
  import { lookSwitch } from "../../../terminal/trial/src/look";
  import { type Changes, COMMANDS, KeysPage, keysOf } from "../../src";
  import { NEWER, PANELS } from "./today";

  const KEPT = "desk-trial-keys";
  let kept = $state.raw<unknown>(read());
  let newer = $state(false);
  let terminal = $state(false);
  let panel = $state("");
  let fails = $state(false);
  let broken = $state(false);
  let heard = $state("още нищо");
  let times = $state(0);

  const keys = $derived(keysOf(newer ? NEWER : COMMANDS, broken ? {} : kept));

  function read(): unknown {
    try {
      return JSON.parse(localStorage.getItem(KEPT) ?? "{}");
    } catch {
      return {};
    }
  }
  function keep(changes: Changes) {
    if (fails) throw new Error("дискът не отговаря (нагласено в пробата)");
    localStorage.setItem(KEPT, JSON.stringify(changes));
    kept = changes;
  }

  const back = { words: "← Общ преглед", go: () => (heard = "назад") };
  /** What the window does with a value that it cannot read: it goes to another place, whole. */
  function aside() {
    if (fails) throw new Error("дискът не отговаря (нагласено в пробата)");
    localStorage.removeItem(KEPT);
    kept = {};
    broken = false;
    heard = "повреденото е настрана";
  }

  /** As the window would do it: the one place that asks which command a press means. */
  function press(e: KeyboardEvent) {
    const id = keys.find(e, { terminal, panel });
    if (!id) return;
    e.preventDefault();
    e.stopPropagation();
    times++;
    heard = keys.title(id);
  }

  // For the script that works in this window.
  Object.assign(window, { made: { use: (value: unknown) => (kept = value), read } });
</script>

<svelte:window onkeydowncapture={press} />

<div class="window">
  <div class="switches" {@attach (place) => (lookSwitch(place), formsSwitch(place))}>
    <label><input type="checkbox" id="terminal" bind:checked={terminal} /> Терминалът е отпред</label>
    <label>
      Клавиатурата е
      <select id="panel" bind:value={panel}>
        <option value="">никъде особено</option>
        {#each PANELS as one (one.panel)}<option value={one.panel}>{one.words}</option>{/each}
      </select>
    </label>
    <label>
      Списък:
      <select id="list" onchange={(e) => (newer = e.currentTarget.value === "newer")}>
        <option value="today">днешният</option>
        <option value="newer">на измислена по-нова програма</option>
      </select>
    </label>
    <label><input type="checkbox" id="fails" bind:checked={fails} /> Записът не успява</label>
    <label><input type="checkbox" id="broken" bind:checked={broken} /> Запазеното е повредено</label>
  </div>
  <div class="heard">
    <p>Последно чута команда: <strong id="heard" data-times={times}>{heard}</strong></p>
    <p>Заглавие на бутон: <span id="title">{keys.title("sessions.new")}</span></p>
    <label>Ред за писане: <input type="text" id="line" spellcheck="false" /></label>
    <p>Запомнено: <code id="kept">{JSON.stringify(kept)}</code></p>
  </div>
  <main><KeysPage {keys} {keep} {back} broken={broken ? { why: "Краят му липсва (нагласено в пробата).", aside } : undefined} /></main>
</div>

<style>
  .window {
    display: grid;
    grid-template-rows: auto auto 1fr;
    height: 100%;
  }

  .switches,
  .heard {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 16px;
    padding: 8px 16px;
    border-bottom: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    font-size: 13px;
  }

  .heard {
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  main {
    min-height: 0;
  }
</style>
