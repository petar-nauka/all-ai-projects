<!-- What only a conversation with Claude Code has in it: the words of a helper, what the person
  said with a refusal, a model or a mode that was not taken, what Claude Code stopped by itself, what was not read before a stop, what ended in the background, a mode that was never named, the way to a
  terminal and back, what Claude knows and is not here, and lines that are not understood. -->
<script lang="ts">
  import Formatted from "desk-talk/Formatted.svelte";
  import { visible } from "desk-talk/visible";
  import { around, pieces } from "desk-words";
  import type { Own } from "./bridge";
  import { strangeOf, W } from "./words";

  let { entry, link }: { entry: Own; link: (address: string) => void } = $props();
</script>

{#snippet saying(say: (words: string) => string, words: string)}
  {const said = $derived(around(say))}
  {said.before}<span class="said">{words}</span>{said.after}
{/snippet}

{#if entry.kind === "helper"}
  <div class="did" data-is="helper">
    <p>{W.own.helper}</p>
    <Formatted text={entry.text} {link} />
  </div>
{:else if entry.kind === "words"}
  <p class="did" data-is="words">{@render saying(W.own.words, entry.words)}</p>
{:else if entry.kind === "refused"}
  <p class="did bad" data-is="refused-model">{#each pieces(2, W.own.refused) as one}{#if one === 0}<code>{visible(entry.name)}</code>{:else if one === 1}<span class="said">{visible(entry.words)}</span>{:else}{one}{/if}{/each}</p>
{:else if entry.kind === "stillAsks"}
  <p class="did bad" data-is="still-asks">{@render saying(W.own.stillAsks, visible(entry.words))}</p>
{:else if entry.kind === "blocked"}
  {const stopped = $derived(around(entry.check ? W.own.blockedByCheck : W.own.blockedByRule))}
  <p class="did" data-is="blocked">{stopped.before}<code>{visible(entry.tool)}</code>{stopped.after}{#if entry.why.trim()}{" "}{@render saying(W.own.itsWords, visible(entry.why))}{/if}</p>
{:else if entry.kind === "notRead"}
  <p class="did" data-is="not-read">{@render saying(W.own.notRead, entry.text)}</p>
{:else if entry.kind === "handed"}
  <p class="did" data-is="handed">{entry.back ? W.own.handedBack : W.own.handed}</p>
{:else if entry.kind === "cut"}
  <p class="did" data-is="cut">{W.own.cut}</p>
{:else if entry.kind === "unnamed"}
  <p class="did" data-is="unnamed">{W.own.unnamed(W.approves[entry.who].name)}</p>
{:else if entry.kind === "unseen"}
  <p class="did" data-is="unseen">{entry.other ? W.own.unseenOther : W.own.unseen}</p>
{:else}
  {const names = $derived(around(W.own.names))}
  <p class="did bad" data-is="strange">
    {W.own.strange(strangeOf(entry))}
    {#if Object.keys(entry.names).length}{names.before}<code>{Object.entries(entry.names).map(([name, n]) => (n > 1 ? `${name} × ${n}` : name)).join(", ")}</code>{names.after}{/if}
  </p>
{/if}

<style>
  .said {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
