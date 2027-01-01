<!-- The message that waits for an hour, or why it did not go: over its session, and in the list of „Съобщения“. -->
<script lang="ts">
  import type { Project, Session } from "../desk";
  import { hours } from "./hours.svelte";
  import { room } from "../room.svelte";
  import { messages } from "./messages.svelte";
  import { clock } from "./when";
  import { M, willWords } from "./words";

  /** `named`: it says to whom. */
  let { project, session, named = false }: { project: Project; session: Session; named?: boolean } = $props();
  const H = M.hour;
  const one = $derived(hours.all.get(session.id));
  /** In the list of the page the keyboard has no session to go back to. */
  const pressed = (does: Promise<void>) => (named ? does : messages.pressed(does));
  const change = () => (hours.box = { project, session, text: one?.text ?? "" });
</script>

{#if one}
  <div data-what="message-hour" data-why={one.why} data-turn={one.turn && !one.why}>
    <p role="status">
      {#if named}<b>{session.name} · {project.name}</b>{/if}
      {#if room.pays(session)}<strong>{M.several.pays}</strong>{/if}
      {one.why ? (one.why === "limit" ? M.limit.reached : H.not[one.why])(clock(one.at)) : one.turn ? H.turn(clock(one.at)) : willWords(new Date(one.at), clock(one.at), new Date())}
      <span title={one.text}>{one.text}</span>
      {#if !one.why && session.way === "terminal"}<small>{H.terminalShort}</small>{/if}
    </p>
    {#if one.why}<button data-control="quiet" data-do="hour-now" disabled={one.goes} onclick={() => pressed(hours.now(session))}>{M.now}</button>{/if}
    <button data-control="quiet" data-do="hour-change" disabled={one.goes} onclick={change}>{one.why ? H.another : M.change}</button>
    <button data-control="quiet" data-do="hour-drop" disabled={one.goes} onclick={() => pressed(hours.drop(session.id))}>{M.drop}</button>
  </div>
{/if}

<style>
  div {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--control-space);
    padding: 4px 14px;
    border-bottom: 1px solid var(--line);
    font-size: 13px;
  }
  p {
    flex: 1;
    min-width: 0;
    margin: 0;
    overflow: hidden;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  span,
  small {
    color: var(--soft);
  }
</style>
