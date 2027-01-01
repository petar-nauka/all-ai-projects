<!-- A window with nothing in it but the page of the secrets, and what plays the clipboard. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { formsSwitch } from "../../../files/trial/forms";
  import { lookSwitch } from "../../../terminal/trial/src/look";
  import { SecretsPage } from "../../src";

  type Shown = { real: boolean; text: string | null; busy: boolean };
  let place = $state.raw<Shown>();
  /** Away and back, as in the window, where the page is not always in front. */
  let there = $state(true);

  const look = async () => (place = await invoke<Shown>("stand_in"));
  const set = (what: { text?: string; busy?: boolean }) => invoke("set_stand_in", what).then(look);
  onMount(() => {
    void look();
    const timer = setInterval(look, 200);
    return () => clearInterval(timer);
  });
</script>

<div class="window">
  <div class="switches" {@attach (at) => (lookSwitch(at), formsSwitch(at))}>
    <label><input type="checkbox" id="there" bind:checked={there} /> Страницата е отпред</label>
  </div>
  <div class="switches" id="place" data-real={place?.real}>
    {#if place?.real}
      <p><strong>„Копирай“ слага в истинското копирано на Windows.</strong> Тайните тук са измислени.</p>
    {:else if place}
      <p>Копираното тук е наужким и не пипа твоето. В него сега: <code id="in-place">{place.text ?? "нищо"}</code></p>
      <button type="button" data-control="quiet" id="other" onclick={() => set({ text: "изречение от писмо" })}>Копирай нещо друго</button>
      <label><input type="checkbox" id="busy" checked={place.busy} onchange={(e) => set({ busy: e.currentTarget.checked })} /> Друга програма го държи</label>
    {/if}
  </div>
  <main>{#if there}<SecretsPage />{/if}</main>
</div>

<style>
  .window {
    display: grid;
    grid-template-rows: auto auto 1fr;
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

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  code {
    white-space: pre-wrap;
  }

  main {
    min-height: 0;
  }
</style>
