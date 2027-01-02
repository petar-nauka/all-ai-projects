<!-- „Настройки“: what is chosen once for the whole window. What belongs to a project is in the settings of the project. -->
<script lang="ts">
  import { NoticesSwitch } from "desk-overview-panel";
  import { inForce } from "../../../panels/keys/src/force.svelte";
  import { fullTime } from "./accounts";
  import KeepTexts from "./KeepTexts.svelte";
  import LookFields from "./LookFields.svelte";
  import { lastCheck, newer } from "./newer.svelte";
  import { N } from "./newerWords";
  import { P } from "./pageWords";
  import { room } from "./room.svelte";
  import { G } from "./settingsWords";

  let { back }: { back: { words: string; go: () => void } } = $props();

  const quick = $derived(inForce.keys.shown("window.quick"));
  const overview = $derived(inForce.keys.shown("window.overview"));
</script>

<div class="settings" data-what="settings">
  <header>
    <button data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{P.settings}</h1>
  </header>
  <section aria-labelledby="set-look">
    <h2 id="set-look">{G.look}</h2>
    <div class="look"><LookFields /></div>
  </section>
  <section aria-labelledby="set-keys">
    <h2 id="set-keys">{G.keys}</h2>
    {#if quick && overview}<p>{G.keysNow(quick, overview)}</p>{/if}
    <div><button data-control="quiet" id="keys" onclick={room.toKeys}>{G.allKeys}</button></div>
  </section>
  <section aria-labelledby="set-notices">
    <h2 id="set-notices">{G.notices}</h2>
    <div><NoticesSwitch /></div>
    <p class="soft">{G.noticesSay}</p>
  </section>
  <section aria-labelledby="set-texts">
    <h2 id="set-texts">{G.texts}</h2>
    <div><KeepTexts /></div>
  </section>
  <section aria-labelledby="set-program">
    <h2 id="set-program">{G.program}</h2>
    {#if room.version}<p>{P.version(room.version)}</p>{/if}
    <div class="presses">
      {#if newer.stands}<button data-control="quiet" data-do="newer-check" disabled={newer.checking} onclick={newer.check}>{N.check}</button>{/if}
      <button data-control="quiet" id="diagnostics" onclick={room.toDiagnostics}>{P.diagnostics}</button>
    </div>
    {#if newer.stands}<p class="soft" role="status">{newer.checking ? N.checking : lastCheck(newer.stands, newer.pressed, fullTime)}</p>{/if}
    {#if newer.fault}<p class="bad" role="alert">{N[newer.fault]}</p>{/if}
  </section>
</div>

<style>
  .settings {
    height: 100%;
    overflow: auto;
    display: grid;
    align-content: start;
    gap: 16px;
    max-width: 1080px;
    margin: 0 auto;
    padding: 24px;
    font-size: 14px;
  }
  header {
    display: grid;
    justify-items: start;
    gap: 8px;
  }
  section {
    display: grid;
    gap: 6px;
    padding-top: 12px;
    border-top: 1px solid var(--line);
  }
  h1,
  h2,
  p {
    margin: 0;
  }
  h1 {
    font-size: 24px;
    font-weight: 600;
  }
  h2 {
    font-size: 16px;
    font-weight: 600;
  }
  /* The groups of choices stand beside each other while there is room. */
  .look {
    display: flex;
    flex-wrap: wrap;
    align-items: start;
    gap: 14px 40px;
  }
  .look > :global(fieldset + fieldset) {
    margin-top: 0;
  }
  .presses {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
  .soft {
    color: var(--soft);
    font-size: 13px;
  }
  .bad {
    color: var(--bad);
  }
</style>
