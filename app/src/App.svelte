<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { whenNoticePressed } from "desk-overview-panel";
  import { inForce } from "../../panels/keys/src/force.svelte";
  import { IdeaKept, NewIdea } from "../../panels/ideas/src";
  import { BringPage, ResumedPage, SavePage } from "../../panels/parcel/src";
  import { SecretQuestions, secretUses } from "../../panels/secret-use/src";
  import Closing from "./lib/Closing.svelte";
  import HourBox from "./lib/messages/HourBox.svelte";
  import { hours } from "./lib/messages/hours.svelte";
  import MessageMenu from "./lib/messages/MessageMenu.svelte";
  import { beginChangeNotes } from "./lib/changeNotes";
  import { messages } from "./lib/messages/messages.svelte";
  import SeveralBox from "./lib/messages/SeveralBox.svelte";
  import { several } from "./lib/messages/several.svelte";
  import { boards } from "./lib/board/boards.svelte";
  import { ending } from "./lib/ending/ending.svelte";
  import { opinions } from "./lib/opinions/opinions.svelte";
  import { closingHeard, sayFront, sayLive, sessionEnded } from "./lib/desk";
  import { harness } from "./lib/harness.svelte";
  import { ideas } from "./lib/ideas.svelte";
  import { changeLetters, frontColour } from "./lib/look.svelte";
  import LeftEdge from "./lib/LeftEdge.svelte";
  import Overview from "./lib/Overview.svelte";
  import ProjectView from "./lib/ProjectView.svelte";
  import StartPlace from "./lib/start-day/StartPlace.svelte";
  import { startDay } from "./lib/start-day/startDay.svelte";
  import QuickChoice from "./lib/QuickChoice.svelte";
  import Tabs from "./lib/Tabs.svelte";
  import { room } from "./lib/room.svelte";

  let choosing = $state(false);
  /** The field for a new idea is open. */
  let writing = $state(false);
  let secrets = $state<ReturnType<typeof SecretQuestions>>();

  /** What he asked a helper himself: of no session, and it stops with the window. */
  const asked = $derived([...secretUses.now.helpers.running, ...secretUses.now.helpers.waiting].filter((one) => !one.session).length);
  $effect(() => void sayLive(room.programs, room.running.length + room.busy.length + room.unsaved.length + room.parcels.length + hours.waits.length + asked));

  // Two of the looks take the colour of the project in front.
  $effect.pre(() => frontColour(room.current?.id));

  // What the user has before the eyes gets no notice, and what is finished there is seen.
  $effect(() => void sayFront(room.ready ? room.inSight : null));

  // Claude Code cannot say that its process is gone; its terminal can.
  const gone = new Set<number>();
  $effect(() => {
    for (const [id, { stage, code }] of room.terminals) {
      if (stage !== "ended" && stage !== "failed") gone.delete(id);
      else if (!gone.has(id)) {
        gone.add(id);
        void sessionEnded(id, code);
      }
    }
  });

  // The client that was open for a login has ended: who is logged in now?
  $effect(() => {
    for (const [id, { terminal }] of room.visits)
      if (terminal.stage === "ended" || terminal.stage === "failed") untrack(() => void room.endVisit(id));
  });

  // Also after a project is taken off the list: its ideas are then for none.
  $effect(() => {
    if (room.ready) void (room.projects.length, untrack(ideas.load));
  });

  function newIdea(project: number | null) {
    if (!room.ready || room.shut || room.leaving) return;
    ideas.begin(project);
    writing = true;
  }
  /** What is typed waits for the next time. */
  function putIdeaAway() {
    if (writing) ideas.keepDraft(true);
    writing = false;
  }

  function askToClose() {
    void closingHeard();
    choosing = false;
    putIdeaAway();
    messages.menu = null;
    several.open = false;
    hours.box = null;
    room.stay();
    room.leaving = "window";
  }

  messages.begin();
  beginChangeNotes();
  void harness.ask();
  several.follow();
  ending.follow();
  startDay.follow();
  boards.follow();
  opinions.follow();

  onMount(() => {
    // Sent by src-tauri/src/closing.rs when something is not finished or not saved.
    window.addEventListener("desk-closing", askToClose);
    // And this by the same file when nothing is: only what the sessions showed is still to be kept.
    const leaving = () => void room.closeQuietly();
    window.addEventListener("desk-leaving", leaving);
    // And this by src-tauri/src/accounts.rs, after it has decided about an account.
    const hear = () => void room.hearAccounts();
    window.addEventListener("desk-account", hear);
    // And this by src-tauri/src/picture.rs: Claude Code says which conversation is open now.
    const renew = (e: Event) => void room.refresh((e as CustomEvent<number>).detail);
    window.addEventListener("desk-sessions", renew);
    // And this by src-tauri/src/records.rs, for „Край на деня“.
    window.addEventListener("desk-records", ending.load);
    window.addEventListener("desk-records", boards.hear);
    const deaf = whenNoticePressed(room.go);
    return () => {
      deaf();
      window.removeEventListener("desk-sessions", renew);
      window.removeEventListener("desk-records", ending.load);
      window.removeEventListener("desk-records", boards.hear);
      window.removeEventListener("desk-closing", askToClose);
      window.removeEventListener("desk-leaving", leaving);
      window.removeEventListener("desk-account", hear);
    };
  });

  /** After what a sudden end had cut is finished or given back: until then the projects are not as
   * they will be. */
  async function begin() {
    await room.load();
    await tick();
    // The first frame with the projects in it. The trial reads this mark; nothing is sent.
    requestAnimationFrame(() => setTimeout(() => performance.mark("usable")));
    room.lookForFolders();
    void room.lookAtTasks();
  }

  const boxed = () => document.querySelector("dialog[open]") !== null;

  function toOverview() {
    room.toOverview();
    // Where it was may be gone from the page.
    void tick().then(() => document.querySelector<HTMLElement>("#tab-overview")?.focus());
  }

  /** By the key the list comes with the keyboard in its field: there he types or goes down. */
  function turnEdge() {
    if (room.shut) return;
    room.turnEdge();
    if (room.edgeSeen) void tick().then(() => document.querySelector<HTMLElement>("#edge [data-field=search]")?.focus());
  }

  // A window that became wide or narrow again begins with nothing over it.
  $effect(() => {
    void room.narrow;
    untrack(room.closeEdge);
  });

  /** The commands of the window. Those of a project are heard in its own parts. */
  const DOES: Record<string, () => void> = {
    "window.overview": toOverview,
    "window.waiting": () => room.toWaiting(),
    "window.quick": () => (choosing = room.ready && !room.shut && !choosing),
    "window.edge": turnEdge,
    "messages.menu": () => messages.toggle(),
    "window.secrets": () => room.toSecrets(),
    "window.idea": () => (writing ? putIdeaAway() : newIdea(room.current?.id ?? null)),
    "window.question": () => void secrets?.reach(),
    "tabs.next": () => room.step(1),
    "tabs.previous": () => room.step(-1),
  };

  /** Whose letters a key changes: the terminal or the file in which the keyboard is. */
  function lettersAt(at: EventTarget | null) {
    if (!(at instanceof Element)) return null;
    if (at.closest(".terminal")) return "lettersInTerminal";
    return at.closest("[data-letters=files]") ? "lettersInFiles" : null;
  }

  /** Before a terminal, an editor or a panel sees the key: these are also the ways out of a
   * program that has the keyboard. */
  function keys(e: KeyboardEvent) {
    const id = inForce.find(e);
    if (!id) return;
    // While a box of the window is open, the editor behind it gets no keys.
    if ((choosing || writing || messages.menu || several.open || hours.box || room.leaving) && id.startsWith("files.")) return e.preventDefault();
    if (id === "letters.larger" || id === "letters.smaller" || id === "letters.first") {
      e.preventDefault();
      e.stopPropagation();
      const where = lettersAt(e.target);
      if (where && !boxed()) changeLetters(where, id === "letters.first" ? 0 : id === "letters.larger" ? 1 : -1);
      return;
    }
    const project = room.current;
    const does = id === "window.changes" ? project && (() => room.changesByKey(project)) : DOES[id];
    // The same key puts the quick choice away, and the list of the messages. An idea is written over any other box too.
    const again = (id === "window.quick" && choosing) || (id === "messages.menu" && messages.menu) || id === "window.idea";
    if (!does || (boxed() && !again)) return;
    e.preventDefault();
    e.stopPropagation();
    // The tabs go on while the key is held.
    if (!e.repeat || id === "tabs.next" || id === "tabs.previous") does();
  }
</script>

<!-- A folder that is not there is put back in another window. -->
<svelte:window onkeydowncapture={keys} onfocus={() => void (room.missing.size && room.lookForFolders())} bind:innerWidth={room.width} />

<div class={["window", { beside: room.edgeSeen && !room.narrow }]}>
  <div class="bar">
    <Tabs />
    <!-- Folded, it goes on while he works in a project. At the end of this row it lies over no button. -->
    {#if room.saves}
      <div class="saves"><SavePage {...room.saves} writes={(on) => (room.saveRuns = on)} close={() => (room.saves = null)} /></div>
    {/if}
  </div>
  {#if room.edgeSeen}<LeftEdge />{/if}
  {#if room.ready}
    <!-- Only what is in front exists on the page, and the session that is being started. -->
    <StartPlace />
    <div class="front" role="tabpanel" id="front" aria-labelledby={`tab-${room.current?.id ?? "overview"}`}>
      {#if room.current}
        {#key room.current.id}
          <ProjectView project={room.current} {newIdea} />
        {/key}
      {:else}
        <Overview {newIdea} />
      {/if}
    </div>
  {:else}
    <div class="front"><ResumedPage ready={begin} /></div>
  {/if}
  <!-- Over what is in front, whatever it is, and not in it: that one scrolls. A question is seen over
    everything. A command can work for hours, so its line is only where it lies over no button: under
    the head of a session. The page of the uses has them all. -->
  <div class={["asks", { page: !room.sessionPlaces }]}><SecretQuestions bind:this={secrets} only={room.sessionPlaces ? undefined : "questions"} /></div>
</div>

{#if choosing}
  <QuickChoice close={() => (choosing = false)} />
{/if}

{#if messages.menu}
  <MessageMenu {...messages.menu} close={() => (messages.menu = null)} />
{/if}

{#if several.open}<SeveralBox />{/if}
{#if hours.box}<HourBox {...hours.box} />{/if}

<IdeaKept {ideas} projects={room.projects} see={(project) => room.toIdeas(project)} />
{#if writing}<NewIdea {ideas} projects={room.projects} close={() => (writing = false)} />{/if}

{#if room.brings}
  <BringPage
    before={room.makeWay}
    changes={(name) => (room.changes = name)}
    came={(id) => room.came(id)}
    open={(id) => room.showCame(id)}
    close={() => (room.brings = false)}
  />
{/if}

<!-- The cross over the question of a tab is another question. -->
{#key room.leaving}
  {#if room.leaving}<Closing leaving={room.leaving} stay={room.stay} />{/if}
{/key}

<style>
  .window {
    position: relative;
    height: 100%;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
  }
  .beside {
    grid-template-columns: auto minmax(0, 1fr);
  }
  .bar {
    grid-column: 1 / -1;
    display: flex;
    min-width: 0;
  }
  .bar > :global(nav) {
    flex: 1 1 0;
  }
  /* Only while it is folded: open, it is a box over the window, with the colours of the page. */
  .saves:has(:global([data-folded])) {
    flex: none;
    max-width: 45%;
    display: flex;
    align-items: center;
    padding-right: 8px;
    background: var(--f-bar-ground);
    color: var(--on-bar);
    border-bottom: var(--f-bar-line);
    --control-ink: var(--on-bar-soft);
    --control-ink-over: var(--on-bar);
  }
  .window > :global(.edge),
  .front,
  .asks {
    grid-row: 2;
  }
  /* In a narrow window both are in the only column. */
  .window > :global(.edge) {
    grid-column: 1;
  }
  .front {
    grid-column: -2;
    /* What lies over it in a narrow window is above everything in it. */
    isolation: isolate;
    min-width: 0;
    padding: var(--f-front-space);
    overflow: auto;
  }
  /* Under the head of the session, or the lower of two, and to the right end of the last; with none on
   * the page, under the head of the page. But always so wide and so high that all of it can be read. */
  .asks {
    --needs: 130px;
    --head: max(anchor(--session-head bottom, 0px), anchor(--second-head bottom, 0px));
    grid-column: -2;
    position: absolute;
    inset: 0;
    top: min(var(--head), max(0px, 100% - var(--needs)));
    right: min(anchor(--second-head right, anchor(--session-head right, 0px)), max(0px, 100% - 490px));
    pointer-events: none;
  }
  .asks.page {
    --head: anchor(--page-head bottom, 0px);
  }
  .asks:has(:global([data-question])) {
    --needs: 350px;
  }
  /* „Общ преглед“ and the pages of the window; the places of a project whose sessions are folded. */
  .front > :global(:is(*, * > *, * > * > *) > header) {
    anchor-name: --page-head;
  }
</style>
