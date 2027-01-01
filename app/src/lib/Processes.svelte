<!-- What each session takes of the computer. Nothing is asked while the list is closed. -->
<script lang="ts">
  import { type Load, loadNow, mayStop, programAndAccount, type Project, type Session } from "./desk";
  import { loginOf } from "./accounts";
  import { computer, lines, type Named } from "./load";
  import { markWords, ownWord } from "./marks";
  import { hours } from "./messages/hours.svelte";
  import { messages } from "./messages/messages.svelte";
  import { room } from "./room.svelte";
  import { plainStanding } from "./terminals";
  import { panelOf, talkStanding } from "./talks";
  import { whyNot } from "./stops";
  import { taskOf } from "./tasks";
  import { W } from "./words";

  const OFTEN = 2000;
  const READS = 8000;

  let open = $state(false);
  let load = $state.raw<Load | null>(null);
  let asked = $state(false);
  /** The session whose stop was refused by Rust. It is said for as long as it takes to read it. */
  let changed = $state<number | null>(null);
  $effect(() => {
    if (changed === null) return;
    const timer = setTimeout(() => (changed = null), READS);
    return () => clearTimeout(timer);
  });
  /** Being stopped: a second press on it is the same press. */
  const stopping = new Set<string>();

  $effect(() => {
    if (!open) return;
    let gone = false;
    let timer: ReturnType<typeof setTimeout>;
    async function ask(anew: boolean) {
      // Nobody sees it in the corner or behind the lock of Windows.
      if (!document.hidden || anew) {
        const now = await loadNow(anew).catch(() => null);
        if (gone) return;
        [load, asked] = [now, true];
      }
      timer = setTimeout(ask, OFTEN, false);
    }
    void ask(true);
    return () => {
      gone = true;
      clearTimeout(timer);
      [load, asked] = [null, false];
    };
  });

  const placeOf = (s: Session) => `session-${s.id}`;

  const staysOf = (s: Session): NonNullable<Named["stays"]> => (row, second) =>
    whyNot({
      rests: runs(s) && ownWord(s.id).rests,
      behind: room.behind(s),
      task: taskOf(s.id)?.number ?? null,
      message: messages.held.has(s.id) || room.waiting.has(s.id) || hours.waits.some((one) => one.session === s.id),
      typed: s.way === "terminal" && !messages.isUntouched(s.id),
      goesOn: s.conversation === "known",
      second,
      left: row.left,
    });
  const runs = (s: Session) => (s.way === "terminal" ? room.terminals.get(s.id)?.stage : room.talks.get(s.id)?.server.stage) === "alive";

  /** Nothing is asked of him: nothing is lost. Rust looks once more, and what only the page knows is looked at
   * after its answer. */
  async function stop(key: string) {
    const find = () => room.projects.flatMap((p) => p.sessions).find((s) => placeOf(s) === key);
    const session = find();
    if (!session || stopping.has(key)) return;
    stopping.add(key);
    try {
      await end(key, session, find);
    } finally {
      stopping.delete(key);
    }
  }
  async function end(key: string, session: Session, find: () => Session | undefined) {
    changed = null;
    const why = await mayStop(session.id).catch(() => "not-known");
    const now = find();
    if (why || !now || rows.find((row) => row.key === key)?.stays !== "") return void (changed = session.id);
    if (now.way === "terminal") await room.terminals.get(now.id)?.end();
    else await panelOf(now).end(key);
  }
  /** As the user sees them: the projects, in each its sessions, then its plain terminals. */
  const known = $derived.by(() => {
    const all = new Map<string, Named>();
    const put = (place: string, project: Project, name: string, of: string, now: string, stays?: Named["stays"]) =>
      all.set(place, { name: `${project.name} · ${name}`, of, now, stays });
    for (const project of open ? room.projects : []) {
      for (const s of project.sessions) {
        const of = programAndAccount(s, room.profileLabel(s.profile));
        put(placeOf(s), project, s.name, of, markWords(s.id) || (room.talks.has(s.id) ? talkStanding(room.talks.get(s.id)) : ""), staysOf(s));
        put(loginOf(s.id), project, W.processes.login(s.name), of, "");
      }
      for (const t of room.plain) if (t.project === project.id) put(t.place, project, t.name, W.processes.plain, plainStanding(t));
    }
    return all;
  });
  const pays = (key: string) => room.projects.some((p) => p.sessions.some((s) => placeOf(s) === key && room.pays(s)));
  const rows = $derived(load ? lines(load, [...known.keys()], (place) => known.get(place)) : []);
</script>

<details bind:open>
  <summary>{W.processes.title}</summary>
  <div class="float" data-what="processes">
    {#if load}
      <p data-what="computer"><b>{W.processes.computerIs}</b> {computer(load.computer)} <span class="soft">{W.processes.withAll}</span></p>
      <table>
        <thead>
          <tr>
            <th scope="col">{W.processes.session}</th>
            <th scope="col" class="number">{W.processes.memory}</th>
            <th scope="col" class="number">{W.processes.processor}</th>
            <th scope="col" colspan="2">{W.processes.now}</th>
          </tr>
        </thead>
        <tbody>
          {#each rows as row (row.key)}
            <tr data-load={row.key} data-kind={row.kind}>
              <th scope="row">{row.name}{#if row.of}<span class="soft">{row.of}</span>{/if}</th>
              <td class="number" data-what="memory" title={row.asked}>{row.memory}</td>
              <td class="number" data-what="part">{row.part}</td>
              <td>
                {row.now}
                {#if row.stays === ""}
                  <span class="can" data-what="can-stop">{pays(row.key) ? W.processes.canStopPaid : W.processes.canStop}</span>
                {:else if row.stays}
                  <span class="soft" data-what="stays">{row.stays}</span>
                {:else if row.started}
                  <span class="soft" data-what="started">{row.started}</span>
                {/if}
                {#if changed !== null && row.key === `session-${changed}`}<span class="soft" role="alert">{W.processes.notStopped}</span>{/if}
              </td>
              <td class="act">
                {#if row.stays === ""}<button data-control="quiet" data-do="stop-session" title={W.processes.stopHint} onclick={() => stop(row.key)}>{W.processes.stop}</button>{/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      <p class="soft">{W.processes.how}</p>
      <p class="soft">{W.processes.notSeen}</p>
    {:else}
      <p role={asked ? "alert" : undefined}>{asked ? W.processes.notKnown : W.processes.measuring}</p>
    {/if}
  </div>
</details>

<style>
  summary {
    cursor: pointer;
  }
  /* Over the bar at the bottom, which is its box: beside „Процеси“ there is not enough room. */
  .float {
    position: absolute;
    right: 8px;
    bottom: calc(100% + 8px);
    z-index: 30;
    box-sizing: border-box;
    width: max-content;
    max-width: calc(100% - 16px);
    max-height: 70vh;
    overflow: auto;
    padding: 12px 16px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-float-corner);
    background: var(--float);
    color: var(--text);
    box-shadow: 0 4px 16px var(--shadow);
    white-space: normal;
  }
  p {
    margin: 0 0 8px;
    max-width: 46rem;
  }
  p:last-child {
    margin: 0;
  }
  table {
    width: 100%;
    margin: 0 0 10px;
    border-collapse: collapse;
  }
  th,
  td {
    padding: 6px 16px 6px 0;
    border-bottom: 1px solid var(--line);
    text-align: start;
    vertical-align: top;
    font-weight: inherit;
    overflow-wrap: anywhere;
  }
  thead th {
    color: var(--soft);
  }
  th:last-child,
  td:last-child {
    padding-inline-end: 0;
  }
  .number {
    text-align: end;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .soft {
    color: var(--soft);
  }
  .can {
    color: var(--good);
  }
  th .soft,
  td .soft,
  .can {
    display: block;
  }
  .act {
    text-align: end;
  }
  [data-kind="sum"] > * {
    border-top: 2px solid var(--line);
    border-bottom: 0;
    font-weight: 600;
  }
</style>
