<!-- One line: the version of a program, and that it does not update itself while it is started from here
  (NO_UPDATES_OF_CLAUDE and the settings of Codex in desk-core/src/start.rs). -->
<script lang="ts">
  import { knownVersion, openAddress, type Client, type Look } from "./desk";
  import { TOOLS } from "./firstSteps";
  import { U } from "./updatesWords";

  /** `asks` starts the program to say its version. Without it only a version that is known is shown. */
  let { client, asks }: { client: Client; asks?: () => Promise<Pick<Look, "version" | "tried">> } = $props();
  const tool = $derived(TOOLS.find((one) => one.id === client)!);
  let version = $state.raw<string | null>(null);
  let tried = $state.raw<string | null>(null);
  let asking = $state(false);
  let problem = $state("");

  $effect(() => {
    let last = true;
    const answer = asks ? asks() : knownVersion(client).then((known) => ({ version: known, tried: null }));
    [version, tried, asking] = [null, null, !!asks];
    answer.catch(() => ({ version: null, tried: null })).then((now) => last && ([version, tried, asking] = [now.version, now.tried, false]));
    return () => (last = false);
  });
</script>

<p data-what="updates" data-client={client}>
  <span role="status">{asking ? U.asking(tool.name) : U.line(tool.name, version)}{tried && !asking ? ` ${U.tried(tried)}` : ""}</span>
  <button type="button" data-control="quiet" data-do="how-update" aria-label={U.howOf(tool.name)} onclick={() => openAddress(tool.page).catch((e) => (problem = String(e)))}
    >{U.how} <span aria-hidden="true">↗</span></button>
  {#if problem}<span class="bad" role="alert">{problem}</span>{/if}
</p>

<style>
  p {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px var(--control-space);
    margin: 0;
    font-size: 13px;
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
</style>
