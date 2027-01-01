<!-- The tasks of a project, in the place of the editor: the panel, and round it what only the
  window knows: whether there are tasks at all, which session leads, and the text that asks it
  for a proposal. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { fromHere } from "../../../panels/keys/src/late";
  import { whenChanged } from "./changed.svelte";
  import { programAndAccount, type Project } from "./desk";
  import { room } from "./room.svelte";
  import { gapOf, type HandOver, requestNow, requests, TasksPanel, troubleWords, type Where } from "./tasks";
  import { W } from "./words";

  /** `keyboard` gives it to the session on the page. */
  let { project, keyboard }: { project: Project; keyboard: () => void } = $props();

  // The answer to a press can come when another project is on the page: `project` is that one by then.
  const id = untrack(() => project.id);
  const lead = $derived(project.sessions.find((s) => s.lead));
  const why = $derived(room.noTasks(project.id));
  const request = $derived(lead && !lead.closed ? requests.get(project.id) : undefined);
  let problem = $state("");
  let busy = $state(false);

  onMount(() => void room.lookAtTasks());

  let panel = $state<ReturnType<typeof TasksPanel>>();
  whenChanged(() => project, () => panel?.again());

  async function handOver({ session, text, waits }: HandOver) {
    if (await room.give(id, session, text, waits)) keyboard();
  }
  const stopWork = ({ session }: Where) => room.interrupt(session);
  /** Only the session: its task is on the page already. */
  const go = ({ project, session }: Where) => room.go({ project, session, task: null });

  async function ask() {
    if (!lead || !request) return;
    busy = true;
    problem = "";
    const text = request;
    try {
      await handOver({ task: 0, session: lead.id, text, waits: fromHere() });
      // What he has typed since the press is not in the session, and stays.
      if (requests.get(id) === text) requests.delete(id);
    } catch (e) {
      problem = troubleWords(e);
    }
    busy = false;
  }

  /** The keyboard goes where the work has to be described. */
  function begin(area: HTMLTextAreaElement) {
    area.focus();
    if (area.value === requestNow()) area.setSelectionRange(gapOf(area.value), gapOf(area.value));
  }
</script>

{#if why}
  <p class="note bad" data-what="no-tasks" role="alert">{why}</p>
{:else if room.work}
  <!-- Without a lead session the panel says how to get one. -->
  {#if lead?.closed}
    <p class="note" data-what="closed-lead">{W.ask.leadClosed(lead.name)}</p>
  {:else if lead && request === undefined}
    <p class="ask">
      <button data-control="quiet" data-do="request" onclick={() => requests.set(project.id, requestNow())}>{W.ask.begin}</button>
      <span>{W.ask.from(lead.name)}</span>
    </p>
  {/if}
  {#if lead && request !== undefined}
    <section class="request" data-what="request">
      <p><b>{W.ask.to}</b> {lead.name} · {programAndAccount(lead, room.profileLabel(lead.profile))}</p>
      <textarea
        aria-label={W.ask.field}
        data-field="request"
        spellcheck="false"
        value={request}
        oninput={(e) => requests.set(project.id, e.currentTarget.value)}
        {@attach begin}
      ></textarea>
      <p class="soft">{W.ask.hint}</p>
      {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
      <p class="buttons">
        <button data-control="main" data-do="request-now" disabled={busy || !request.trim()} onclick={ask}>{W.ask.put}</button>
        <button data-control="quiet" data-do="request-cancel" onclick={() => (requests.delete(project.id), (problem = ""))}>{W.ask.cancel}</button>
      </p>
    </section>
  {:else}
    <div class="panel"><TasksPanel bind:this={panel} project={project.id} {handOver} {stopWork} {go} changes={() => room.toChanges(project.id)} /></div>
  {/if}
{/if}

<style>
  .panel {
    flex: 1;
    min-height: 0;
  }
  .note {
    margin: 10px 12px;
    padding: 9px 12px;
    border-radius: var(--f-note-corner);
    background: var(--page);
    font-size: 14px;
  }
  .ask {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
    margin: 0;
    padding: 6px 12px;
    border-bottom: 1px solid var(--line);
    font-size: 13px;
    color: var(--soft);
  }
  .request {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
  }
  .request p {
    margin: 0;
  }
  textarea {
    flex: 1;
    min-height: 120px;
    resize: none;
    padding: 6px 9px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
    background: var(--field);
    color: var(--on-field);
    font: inherit;
    font-size: 14px;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
</style>
