<!-- Whether the texts of the sessions are kept after the program is closed, on the page „Настройки“. -->
<script lang="ts">
  import { room } from "./room.svelte";
  import { withWhom } from "./talks";
  import { W } from "./words";

  /** The texts would be removed: first a "yes". */
  let asking = $state(false);
  let working = $state(false);
  let textsProblem = $state("");

  async function texts(keep: boolean) {
    [asking, working] = [false, true];
    textsProblem = await room.chooseTexts(keep);
    working = false;
  }

  /** Off is not off before the question is answered. */
  function press(e: Event & { currentTarget: HTMLInputElement }) {
    if (e.currentTarget.checked) return void texts(true);
    e.currentTarget.checked = true;
    asking = true;
  }

  const first = (button: HTMLElement) => button.focus();
</script>

<label>
  <input type="checkbox" name="keep-texts" checked={room.keepTexts} disabled={working || room.shut} onchange={press} />
  {W.look.keep}
</label>
{#if asking}
  <div class="ask" role="alertdialog" aria-label={W.look.asks}>
    <p>
      {W.look.deletes}
      {#if room.toEnd.length}
        <b data-what="ends">{W.look.ends(withWhom(room.toEnd), room.toEnd.length)}</b>
      {/if}
    </p>
    <button data-control="main" data-tone="danger" data-do="texts-off" onclick={() => texts(false)}>{W.look.delete}</button>
    <button data-control="quiet" data-do="texts-stay" onclick={() => (asking = false)} {@attach first}>{W.look.cancel}</button>
  </div>
{:else}
  <p class="soft">{room.keepTexts ? W.look.kept : W.look.notKept}</p>
{/if}
{#if textsProblem}<p class="bad" role="alert">{textsProblem}</p>{/if}

<style>
  label {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 3px 4px;
    border-radius: var(--f-small-corner);
    cursor: pointer;
  }
  label:hover {
    background: var(--hover);
  }
  input {
    margin: 0;
  }
  p {
    margin: 4px 0 0;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .ask {
    display: flex;
    flex-wrap: wrap;
    gap: 6px var(--control-space);
    margin-top: 4px;
    padding-top: 6px;
    border-top: 1px solid var(--line);
  }
  .bad {
    margin-top: 10px;
    color: var(--bad);
  }
</style>
