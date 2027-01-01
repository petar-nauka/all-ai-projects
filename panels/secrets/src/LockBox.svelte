<!-- Switches the lock on or off, puts another password, or lets Windows Hello open it too. Until it says that it is done, the keys are as
  they were. -->
<script lang="ts">
  import { lockAnew, setHello } from "./bridge";
  import Dialog from "./Dialog.svelte";
  import { L } from "./lockWords";
  import Password from "./Password.svelte";
  import { asTrouble, troubleWords } from "./words";

  type Props = {
    what: "on" | "change" | "off" | "hello";
    /** It locks with Windows too. */
    withWindows: boolean;
    /** Windows Hello opens it now. */
    hello: boolean;
    shortest: number;
    nameOf: (number: number) => string | undefined;
    done: (words: string) => void;
    close: () => void;
  };
  let { what, withWindows, hello, shortest, nameOf, done, close }: Props = $props();
  let [old, fresh, again] = $state(["", "", ""]);
  let understood = $state(false);
  /** He has forgotten the old one. */
  let instead = $state(false);
  const anew = $derived(what === "on" || what === "change");

  const TEXTS = $derived(
    { on: [L.onTitle, L.turnOn, L.isOn], change: [L.change, L.change, L.isChanged], off: [L.remove, L.remove, L.isOff], hello: [L.helloOn, L.turnOn, L.helloIsOn] }[what] as [string, string, string],
  );
  const ready = $derived((what === "on" ? understood : instead || !!old) && (!anew || (!!fresh && !!again)));

  async function act() {
    if (what === "hello") await setHello(old);
    else await lockAnew({ old: what === "on" || instead ? null : old, new: anew ? fresh : null, again: anew ? again : null, hello: instead });
    [old, fresh, again] = ["", "", ""];
    done(TEXTS[2]);
  }
  const TYPED = ["wrongPassword", "wait", "shortPassword", "passwordsDiffer", "helloUnfit"];
  /** What is wrong with the typing needs no word that nothing is lost. */
  const say = (why: unknown) => [troubleWords(why, nameOf), !TYPED.includes(asTrouble(why).kind) && L.notChanged].filter(Boolean).join(" ");
</script>

<Dialog name="lock-{what}" title={TEXTS[0]} action={TEXTS[1]} {ready} {say} {act} {close}>
  {#if what === "on"}
    <p data-what="locks">{L.what}</p>
    <p class="soft">{L.notStopped}</p>
    <p class="soft">{withWindows ? L.when : `${L.whenClosed} ${L.notHeard}`}</p>
  {:else if what === "off"}
    <p>{L.removeText}</p>
  {:else if what === "hello"}
    <p data-what="who"><b>{L.helloWho}</b></p>
    <p class="soft">{L.helloAsks}</p>
  {/if}
  {#if what !== "on" && !instead}<Password label={L.old} field="old" first bind:value={old} />{/if}
  {#if what === "change" && hello}
    <label class="tick"><input type="checkbox" data-field="instead" bind:checked={instead} /> {L.helloInstead}</label>
    <p class="soft">{L.helloAgain}</p>
  {/if}
  {#if anew}
    <Password label={L.new} field="new" first={what === "on"} hint={L.hint(shortest)} bind:value={fresh} />
    <Password label={L.again} field="again" bind:value={again} />
    <p data-what="forgotten"><b>{L.forgotten}</b></p>
  {/if}
  {#if what === "on"}
    <label class="tick"><input type="checkbox" data-field="understood" bind:checked={understood} /> {L.understood}</label>
  {/if}
</Dialog>

<style>
  p {
    margin: 0 0 8px;
    overflow-wrap: anywhere;
  }

  .soft {
    color: var(--soft, light-dark(#616161, #9d9d9d));
  }

  .tick {
    display: flex;
    align-items: baseline;
    gap: 6px;
  }
</style>
