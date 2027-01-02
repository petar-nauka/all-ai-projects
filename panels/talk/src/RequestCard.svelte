<!-- A request for approval that waits, whole, with its three buttons. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Decision, Request, Wanted } from "./view";
  import Changes from "./Changes.svelte";
  import { visible } from "./visible";
  import { rightsOf, W } from "./words";

  let { request, who, wanted, session, decide, more }: { request: Request; who: string; wanted?: Wanted; session?: string; decide: (decision: Decision) => void; more?: Snippet } = $props();

  /** A click that was meant for what stood here a moment ago decides nothing. */
  const ARMED = 600;
  let armed = $state(false);
  $effect(() => {
    const timer = setTimeout(() => (armed = true), ARMED);
    return () => clearTimeout(timer);
  });

  const KINDS = ["command", "input", "files", "permissions", "tool", "serverAsks"] as const;
  const kind = $derived(KINDS.find((one) => one === request.what));
  const title = $derived(kind === "command" && request.network ? W.request.network(who) : kind ? W.request[kind](who) : (wanted?.title ?? W.request.unknown(who, request.what)));
  const rights = $derived(request.permissions && rightsOf(request.permissions));
  /** What cannot be said in words is opened at once. */
  const unclear = $derived((!kind && !wanted) || request.what === "input" || !!rights?.unclear || (!!request.server && !request.server.yes && !request.server.page));
  const of = $derived(request.server);
</script>

<section data-request={request.number} data-unclear={unclear} aria-label={title}>
  <h3>{title} <span class="waits">{W.waitsForYou}</span></h3>
  {#if request.elsewhere}<p class="warn">{W.request.elsewhere(who)}</p>{/if}
  {#if request.reason}<p>{W.request.reason(who, visible(request.reason))}</p>{/if}
  {#if request.network}
    <p>{W.request.host} <code>{visible(`${request.network.protocol ?? "?"}://${request.network.host ?? "?"}`)}</code></p>
  {/if}
  {#if request.command && !wanted?.whole}
    <pre>{visible(request.command)}</pre>
  {:else if request.what === "command" || request.what === "input"}
    <p class="warn">{W.request.noCommand(who)}</p>
  {/if}
  {#if request.folder}<p>{W.request.folder} <code>{visible(request.folder)}</code></p>{/if}
  {#if request.root}<p class="warn">{W.request.root} <code>{visible(request.root)}</code></p>{/if}
  {#if request.what === "files"}
    {#if request.changes.length}
      <Changes changes={request.changes} open />
    {:else}
      <p class="warn">{W.request.noChanges(who)}</p>
    {/if}
  {/if}
  {#if of}
    <p>{W.request.server} <code>{visible(of.name)}</code></p>
    {#if of.foreign}<p>{W.request.foreignServer(who)}</p>{/if}
    {#if of.tool}<p>{W.request.toolName} <code>{visible(of.tool)}</code>{#if of.title && of.title !== of.tool}{` (${visible(of.title)})`}{/if}</p>{/if}
    {#if of.words}<p>{of.tool ? W.request.toolDoes(visible(of.words)) : W.request.serverSays(visible(of.words))}</p>{/if}
    {#if of.question}<p class="warn">{W.request.serverSays(visible(of.question))}</p>{/if}
    {#if of.page}<p>{W.request.page} <code>{visible(of.page)}</code></p>{/if}
    {#if of.tool}
      {#if of.given && Object.keys(of.given).length}
        <p>{W.request.given}</p>
        <pre>{visible(JSON.stringify(of.given, null, 2))}</pre>
      {:else}
        <p>{W.request.givenNothing}</p>
      {/if}
    {:else if !of.yes}
      <p class="warn">{of.page ? W.request.noPage : W.request.noWords}</p>
    {/if}
  {/if}
  {#each rights?.lines as line (line)}<p>{visible(line)}</p>{/each}
  <details class="raw" open={unclear}>
    <summary>{W.request.raw(who)}</summary>
    <pre>{visible(JSON.stringify(request.raw, null, 2))}</pre>
  </details>
  <div class="buttons">
    {#if of?.yes ?? true}<button data-control="main" data-do="accept" disabled={!armed} title={W.request.allowHint} onclick={() => decide("accept")}>{W.request.allow}</button>{/if}
    {#if session}<button data-control="quiet" data-do="accept-session" disabled={!armed} title={session} onclick={() => decide("acceptSession")}>{W.request.untilEnd}</button>{/if}
    <button data-control="quiet" data-do="decline" disabled={!armed} title={W.request.denyHint(who)} onclick={() => decide("decline")}>{W.request.deny}</button>
    <button data-control="quiet" data-do="cancel" disabled={!armed} title={W.request.stopHint} onclick={() => decide("cancel")}>{W.request.stop}</button>
    {@render more?.()}
    <span class="soft">{W.request.afterDeny(who)}</span>
  </div>
</section>
