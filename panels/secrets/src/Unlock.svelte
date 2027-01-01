<!-- The password, before what he pressed is done. -->
<script lang="ts">
  import { unlock, unlockByHello } from "./bridge";
  import Dialog from "./Dialog.svelte";
  import { L } from "./lockWords";
  import Password from "./Password.svelte";

  /** `close` hears whether it is open now. */
  type Props = { hello: boolean; close: (open: boolean) => void; forgot: () => void };
  let { hello, close, forgot }: Props = $props();
  let password = $state("");
  let open = false;

  async function act() {
    const given = password;
    // Also when it was wrong: he types it anew.
    password = "";
    await opens(unlock(given));
  }
  async function opens(asked: Promise<void>) {
    // It is open already when it was opened elsewhere without a lock left on it.
    await asked.catch((why) => {
      if (why?.kind !== "noLock") throw why;
    });
    open = true;
  }
</script>

<Dialog name="unlock" title={L.unlock} action={L.unlock} ready={!!password} {act} other={hello ? { name: "hello", words: L.hello, act: () => opens(unlockByHello()) } : undefined} close={() => close(open)}>
  <Password label={L.password} field="password" first bind:value={password} />
  <button type="button" data-control="quiet" data-do="forgot" onclick={forgot}>{L.forgot}</button>
</Dialog>
