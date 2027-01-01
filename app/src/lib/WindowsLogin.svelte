<!-- For one account of Claude Code: whether it works with the login that is set in Windows. Of what is set
  only the names come here. -->
<script lang="ts">
  import { T } from "./windowsLoginWords";

  let { on, names, isLogin, busy, change }: { on: boolean; names: string[]; isLogin: boolean; busy: boolean; change: (yes: boolean) => Promise<void> } = $props();

  async function turn(e: Event & { currentTarget: HTMLInputElement }) {
    const box = e.currentTarget;
    await change(box.checked);
    // The box shows what is kept, also when the change was not.
    box.checked = on;
  }
</script>

<!-- Somebody who has set nothing does not need it, unless it is on. -->
{#if on || isLogin}
  <div data-what="windows-login">
    <label><input type="checkbox" data-do="windows-login" checked={on} disabled={busy} onchange={turn} /> {T.tick}</label>
    {#if names.length}<p data-what="windows-login-names">{T.set(names.join(", "))}</p>{/if}
    {#if !isLogin}<p data-what="windows-login-none">{T.nothing}</p>{/if}
    <p class="soft">{T.about}</p>
    {#if on}<p class="soft">{T.runs}</p>{/if}
  </div>
{/if}

<style>
  div {
    display: grid;
    gap: 4px;
    max-width: 75ch;
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
</style>
