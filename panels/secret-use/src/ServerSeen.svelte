<!-- What a server would run or where it would connect, whole, before his „Да“. -->
<script lang="ts">
  import type { ServerDraft, ServerLook, Servers } from "./serverBridge";
  import { clientWords, isDocker, isImage, projectWords, S } from "./serverWords";

  /** `sure`: his second „да“, to a key for something in a project. */
  let { draft, look, page, sure = $bindable(false) }: { draft: ServerDraft; look: ServerLook; page: Servers; sure?: boolean } = $props();
  const key = $derived(draft.key && page.keys.find((one) => one.number === draft.key?.secret));
  const program = $derived(look.line[0]?.map((piece) => piece.text).join("") ?? "");
  const mixed = $derived(look.line.some((word) => word.some((piece) => piece.mixed)));
</script>

<p>{draft.address ? S.connects : S.starts}</p>
<!-- Each argument in a frame of its own: a space inside one is not its end. -->
<p class="line" data-line>{#each look.line as word, n (n)}<span class="word">{#each word as piece, n (n)}{#if piece.mixed}<mark>{piece.text}</mark>{:else}{piece.text}{/if}{/each}</span>{" "}{/each}</p>
{#if mixed}<p class="bad" data-mixed>{S.mixed}</p>{/if}
{#if look.code}<p class="bad" data-code>{S.code}</p>{/if}
{#if look.fetches}<p class="strong" data-fetches>{S.fetches(look.fetches)}{#if isImage(look.fetches)}{" "}{S.image}{/if}</p><p class="soft" data-from>{S.from}</p>{/if}
{#if look.installs}<p class="strong" data-installs>{S.installs}</p>{/if}
{#if !draft.address && isDocker(program, look.fetches)}<p class="soft" data-docker>{S.docker}</p>{/if}
<p data-for>{S.forWhom(clientWords(draft), projectWords(draft, page.projects))}</p>
{#if draft.address}
  <p>{S.theirs}</p>
  {#if look.listens}<p class="strong" data-listens>{S.listens(look.listens)}</p><p class="soft" data-here>{S.here}</p>{/if}
  {#if look.service}<p class="strong" data-listens>{S.listensAsService(look.service)}</p><p class="soft" data-here>{S.hereAsService}</p>{/if}
  {#if look.inAProject}<p class="bad" data-in-a-project>{S.listensInAProject}</p>{/if}
{:else}
  <p>{S.rights} {S.each}</p>
  <p class={{ bad: draft.inProject }} data-folder={draft.inProject ? "project" : "empty"}>{draft.inProject ? S.inFolder : S.inEmpty}</p>
  {#if look.inAProject && !draft.inProject}<p class="bad" data-in-a-project>{S.inAProject}</p>{/if}
  <p class="soft" data-port>{S.port}</p>
{/if}
{#if draft.key && key}
  <p data-key>{S.goesAs(key.name, draft.key.into, draft.address && draft.key.bearer)}{#if key.eachTime}{" "}{S.eachTime(key.name)}{/if}</p>
  {#if draft.address}<p class="soft" data-asked>{S.asked} {S.notItself}</p>{:else}<p class="soft" data-readable>{S.readable}</p>{/if}
  {#if draft.inProject || look.inAProject}
    <label class="sure"><input type="checkbox" name="sure" bind:checked={sure} /> {draft.inProject ? S.sure : S.sureOfFiles}</label>
  {/if}
{/if}
{#if look.watched.length}<p class="soft" data-watched>{S.watched(look.watched.join(", "))}</p>{/if}
{#if look.notWatched.length}<p class="soft" data-not-watched>{S.notWatched(look.notWatched.join(", "))}</p>{/if}

<style>
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .line {
    padding: 6px 10px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-secret-use-word, 4px);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: 12.5px/1.9 Consolas, "Cascadia Mono", monospace;
    white-space: pre-wrap;
  }

  .word {
    padding: 1px 4px;
    /* The frame says where an argument ends, so it is seen in every theme. */
    border: 1px solid color-mix(in srgb, currentColor 40%, transparent);
    border-radius: var(--f-secret-use-word, 4px);
    box-decoration-break: clone;
  }

  mark {
    background: var(--bad, light-dark(#b01011, #f88070));
    color: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  .sure {
    display: flex;
    align-items: baseline;
    gap: 7px;
    font-weight: 600;
  }

  .strong {
    font-weight: 600;
  }

  .soft {
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }

  .bad {
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
