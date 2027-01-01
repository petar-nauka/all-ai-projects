<!-- The shared tables of a project, in the place of the editor: the panel, and round it what only
  the window knows: how each session stands, and the way to its line. The text of a turn goes into
  that line and nothing is sent from here. -->
<script lang="ts">
  import { SessionMark } from "desk-overview-panel";
  import { untrack } from "svelte";
  import type { Project } from "./desk";
  import { lastAnswer } from "./marked";
  import { messages } from "./messages/messages.svelte";
  import { M } from "./messages/words";
  import { opinions as here } from "./opinions/opinions.svelte";
  import { room } from "./room.svelte";
  import { type Host, type OpinionsHost, keepTablePage, standOf, TablePanel, tablePage, tablesReady } from "./tables";
  import { placeOf } from "./terminals";
  import { W } from "./words";

  /** `keyboard` gives it to the session on the page. */
  let { project, keyboard }: { project: Project; keyboard: () => void } = $props();

  // A turn is asked for here and can be answered when another project is on the page: `project` is
  // that one by then.
  const id = untrack(() => project.id);
  /** Why there are no tables; nothing until it is known, and an empty text when there are. */
  let why = $state<string>();
  $effect(() => {
    // Asked again when its folder has gone or has come back.
    void room.missing.has(id);
    void tablesReady(id).then(() => (why = ""), (e) => (why = String(e)));
  });

  const mine = () => room.projects.find((p) => p.id === id);
  const session = (number: number) => mine()?.sessions.find((s) => s.id === number && !s.closed);

  const handOver: Host["handOver"] = async ({ session: number, text, waits }) => {
    const [of, to] = [mine(), session(number)];
    if (!of || !to) throw new Error(W.table.closed);
    if (await room.hand(of, to, text, waits)) keyboard();
  };

  /** How long a conversation may take to come on the page. */
  const PATIENCE = 3000;
  /** The last answer is read where it stands, so its conversation comes to the front first. */
  const answerOf: Host["answerOf"] = async (number) => {
    const from = session(number);
    if (from?.way !== "conversation") return null;
    room.go({ project: id, session: number, task: null });
    for (const end = Date.now() + PATIENCE; Date.now() < end; ) {
      await new Promise((r) => setTimeout(r, 50));
      const area = document.querySelector<HTMLElement>(`[data-shows="${placeOf(number)}"]`);
      if (area?.querySelector(".panel[data-ready=true]")) return lastAnswer(area) || null;
    }
    return null;
  };

  /** Only where it is taken without him, or where he sees it stand in the field of a terminal. */
  const way: OpinionsHost["way"] = (number) => {
    const one = session(number);
    if (!one) return { no: W.table.closed, himself: false, pays: false };
    const now = messages.way(one, "…", true);
    const asks = now.how === "put" && now.why === "asks";
    return { no: asks ? M.why.asks : now.how === "no" ? M.why[now.why] : null, himself: one.way !== "conversation", pays: room.pays(one) };
  };
  const opinions: OpinionsHost = {
    view: (one) => here.views.get(one),
    now: (view) => here.now(view),
    why: here.why,
    begin: (project, question, whom) => here.begin(project, question, whom),
    look: (one) => here.asking.look(one),
    compare: (one, by) => here.compare(one, by),
    stop: here.stop,
    models: here.models,
    price: here.price,
    way,
  };

  const go: Host["go"] = (number) => room.go({ project: id, session: number, task: null });
  const talks: Host["talks"] = (number) => session(number)?.way === "conversation";
  const stands: Host["stands"] = (number) => {
    const one = session(number);
    return one ? standOf(one) : null;
  };
</script>

{#snippet mark(number: number)}<SessionMark session={number} />{/snippet}

<div class="table-place" tabindex="-1">
  {#if why}
    <p class="note" data-what="no-tables" role="alert">{why}</p>
  {:else if why === ""}
    <TablePanel project={id} {handOver} {answerOf} {go} {talks} {stands} {mark} {opinions} kept={tablePage} keep={keepTablePage} />
  {/if}
</div>

<style>
  .table-place {
    flex: 1;
    min-height: 0;
    /* It is only where the keyboard arrives from „Бърз избор“. */
    outline: none;
  }
  .note {
    margin: 10px 12px;
    padding: 9px 12px;
    border-radius: var(--f-note-corner);
    background: var(--page);
    font-size: 14px;
    color: var(--bad);
  }
</style>
