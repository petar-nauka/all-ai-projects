<script lang="ts">
  import Panel from "../../src/Panel.svelte";
  import { Talk } from "../../src/talk.svelte";
  import Said from "../../src/Said.svelte";
  import type { SignName } from "../../src/Sign.svelte";
  import type { Parts } from "../../src/Write.svelte";
  import Sign from "../../../../theme/signs/Sign.svelte";
  import { finder, more, OTHER, parrot, place, room, said, signed, SONGS } from "./parrot";

  const talk = new Talk(room, place);
  // Open, and not on the page.
  new Talk(room, OTHER);

  let typed = $state("");
  let shown = $state(true);
  let reading = $state(false);
  let search = $state<{ back: () => boolean; first: () => void }>();
  parrot.hide = () => (shown = false);
  let tells = $state(true);
  parrot.silent = () => (tells = false);

  const slash: Parts["slash"] = {
    label: "Команди на папагала",
    // At „!“ it has no list.
    rows: (letters) => (letters === "!" ? null : SONGS.filter((one) => one.name.includes(letters))),
    none: "Папагалът не знае такава команда.",
    chosen: ({ name }) => `/${name} `,
  };
  const gets = $derived(tells ? (files: number) => `Папагалът изяжда ${files === 1 ? "този файл" : "тези файлове"}.` : undefined);
</script>

{#snippet own(song: { notes: string })}<p data-is="song">♪ {song.notes}</p>{/snippet}
{#snippet sign(name: SignName, size?: number)}<Sign {name} {size} />{/snippet}
{#if said}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="search" onkeydown={(e) => e.key === "Escape" && search?.back()}>
    <input onkeydown={(e) => e.key === "Enter" && search?.first()} aria-label="Думи" bind:value={typed} data-reading={reading} />
    {#if shown}
      <Said {finder} {place} {typed} who="Папагалът" here="р-2" nameOf={(id) => (id === "р-1" ? "Песента" : undefined)} {own} openLink={() => {}} bind:reading bind:this={search}>
        {#snippet actions(one)}<button data-control="quiet" data-do="other">Друго за {one.id}</button>{/snippet}
      </Said>
    {/if}
  </div>
{:else}<Panel {talk} who="Папагалът" program="parrot" waits {...more ? { folds: () => undefined, quotes: true, speaks: "Жако", slash, gets } : {}} sign={signed ? sign : undefined}>
  {#snippet own(song)}<p data-is="song">♪ {song.notes}</p>{/snippet}
</Panel>{/if}

<style>
  .search {
    display: flex;
    flex-direction: column;
    height: 500px;
  }
</style>
