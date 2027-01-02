<!-- One thing in the conversation: a line, an answer, or what the program did. The time of a turn is
  not one of them: it is in the line of its work. -->
<script lang="ts">
  import { around } from "desk-words";
  import Answer from "./Answer.svelte";
  import Bubble from "./Bubble.svelte";
  import Changes from "./Changes.svelte";
  import type { Signs } from "./Sign.svelte";
  import type { Entry, Request, Wanted } from "./view";
  import { visible } from "./visible";
  import { askedFor, known, middleOf, stateOf, statusOf, toolSaid, W } from "./words";

  /** `speaks`: the name before an answer, for whoever hears the page. */
  type Given = { entry: Entry; who: string; speaks?: string; over: boolean; link: (address: string) => void; sign?: Signs; wants?: (request: Request) => Wanted | undefined };
  let { entry, who, speaks = who, over, link, sign, wants }: Given = $props();

  /** What the program did, in words, when it has some here. */
  const didOf = (what: string) => (what === "contextCompaction" ? W.entry.shortened(who) : (known(W.entry.did, what) ?? W.entry.didOther(who, what)));
  const file = $derived(around(W.sent.file));
  const middle = $derived(entry.kind === "person" && entry.middle ? middleOf(entry.sent, who) : null);
  const wanted = $derived(entry.kind === "request" ? (wants?.(entry)?.line ?? askedFor(entry, who)) : ["", ""]);
  const endedOf = (how: "interrupted" | "failed" | "lost") => (how === "lost" ? W.entry.lost(who) : W.entry[how]);
</script>

{#if entry.kind === "person"}
  {#if middle?.back}
    <p class="did" data-is="not-added">{middle.words}</p>
  {:else}
  <Bubble sent={entry.sent} {who} data-middle={entry.middle}>
    {#if middle}<p class="with" data-is="middle">{middle.words}</p>{/if}
    {#if entry.text}<p class="text">{entry.text}</p>{/if}
    {#each entry.files as path, n (n)}<p class="with" data-is="file">{file.before}<code>{path}</code>{file.after}</p>{/each}
    {#each entry.pictures as name, n (n)}<p class="with">{W.sent.picture(name)}</p>{/each}
    {#if entry.skills.length}<p class="with">{W.sent.skills(entry.skills.join(", "))}</p>{/if}
  </Bubble>
  {/if}
{:else if entry.kind === "answer"}
  <Answer {entry} {who} {speaks} {over} {link} {sign} />
{:else if entry.kind === "command"}
  <p class="did">
    {W.entry.command(statusOf(entry.status), entry.code)}
    <code>{visible(entry.command)}</code>
  </p>
{:else if entry.kind === "files"}
  <div class="did">
    {W.entry.files(statusOf(entry.status))}
    <Changes changes={entry.changes} />
  </div>
{:else if entry.kind === "did"}
  <p class="did">{didOf(entry.what)}{toolSaid(entry.text, entry.end)}</p>
{:else if entry.kind === "request"}
  <p class="did" data-state={entry.state}>{W.entry.request(stateOf(entry.state), wanted[0]!)}{#if wanted[1]}{": "}<code>{visible(wanted[1])}</code>{/if}</p>
{:else if entry.kind === "question"}
  <div class="did" data-state={entry.state}>
    {W.entry.question(who, stateOf(entry.state))}
    {#each entry.parts as part (part.id)}
      <p>{part.text} <b>{part.answer ?? (entry.state === "answered" ? W.entry.answerNotKept : "")}</b></p>
    {/each}
  </div>
{:else if entry.kind === "cannot"}
  <p class="did" data-state={entry.state}>{W.entry.cannot(stateOf(entry.state))} <code>{entry.method}</code></p>
{:else if entry.kind === "turnEnded"}
  <p class={entry.how === "interrupted" ? "did" : "did bad"}>{endedOf(entry.how)} {entry.why}</p>
{:else if entry.kind === "trouble"}
  <p class="did bad">{entry.why} {entry.goesOn ? W.entry.triesAgain(who) : ""}</p>
{:else if entry.kind === "returned"}
  <p class="did line">{W.entry.returned(who, entry.turns)}</p>
{:else if entry.kind === "brought"}
  <p class="did line" data-is="brought">{entry.given ? W.entry.broughtGiven(who) : entry.whole ? W.entry.broughtWhole(who) : entry.knows ? W.entry.broughtKnows(who) : W.entry.brought(who)}</p>
{/if}

<style>
  .with {
    font-size: 0.87em;
    opacity: 0.85;
  }

  code {
    font: 13px "Cascadia Mono", Consolas, monospace;
    overflow-wrap: anywhere;
  }
</style>
