<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { andWords, helperWords, secretUses } from "../../../panels/secret-use/src";
  import { hideWindow, type Project } from "./desk";
  import type { Doc } from "./files.svelte";
  import { hours } from "./messages/hours.svelte";
  import { M } from "./messages/words";
  import { P } from "./pageWords";
  import { type Leaving, room } from "./room.svelte";
  import { placeOf } from "./terminals";
  import { isBusy, requests, runs, type Talking, waits, withWhom } from "./talks";
  import { seconds } from "./second";
  import { W } from "./words";

  /** The one question before the window, or the tab of a project, goes away. Its buttons stand
   * where they came: what it has to know is asked before it is shown, what is late has its place in
   * the part above them, which keeps its height, and no button comes or goes. */
  let { leaving, stay }: { leaving: Leaving; stay: () => void } = $props();

  let problem = $state("");
  let saving = $state(false);
  let answered = false;

  /** In milliseconds. What the question asks is known in about 20, and a slow disk holds the cross
   * no longer than this. */
  const AT_ONCE = 150;
  /** What the buttons offer: as it was when the question came. Null until then. */
  let first = $state.raw<{ cut: number; works: number; unsaved: number } | null>(null);

  const project = $derived(leaving === "window" ? null : leaving.project);
  const removes = $derived(leaving !== "window" && leaving.how === "remove");
  /** A file comes into the project, and only the texts that are not saved are asked about. */
  const brings = $derived(leaving !== "window" && leaving.how === "bring");
  /** What goes on in one of the conversations. The commands with a key have a list of their own, unless they go on. */
  const does = ({ session, talk }: Pick<Talking, "session" | "talk">) =>
    waits(talk) ? requests(waits(talk)) : talk?.turn ? P.closing.works : goesOn ? room.behind(session).join(", ") : W.behind.something;
  // The programs of a project go on without its tab, and its row in the list says what a removal stops.
  // A conversation has a program also when nothing works in it, or when its account is held.
  const live = $derived(
    project
      ? []
      : [
          ...room.running.map((r) => ({ place: r.place, says: P.closing.in(r.name, r.project.name) })),
          ...room.talking
            .filter((t) => runs(t.talk))
            .map(({ project: of, session, talk }) => ({
              place: placeOf(session.id),
              says: `${P.closing.talk(session.name, of.name, session.program)}${room.cuts(session) ? `: ${does({ session, talk })}` : ""}`,
            })),
        ],
  );
  const parcels = $derived(project ? [] : room.parcels);
  const talks = $derived(brings ? [] : room.busy.filter((t) => t.project.id === project?.id));
  const goesOn = $derived(!!project && !removes);
  /** The commands that work with a key of „Тайни“ now: they stop with their session. */
  const withKey = $derived(
    brings || goesOn
      ? []
      : secretUses.now.running.flatMap(({ number, session, secrets }) =>
          (project ? [project] : room.projects)
            .flatMap((of) => of.sessions.filter((s) => placeOf(s.id) === session).map((s) => ({ of, s })))
            .map(({ of, s }) => ({ number, says: P.closing.uses(s.name, of.name, andWords(secrets.map((one) => one.name))) })),
        ),
  );
  /** The tasks that a session gave to a cheaper model: they too stop with it. */
  const helpers = $derived(
    brings || goesOn
      ? []
      : [...secretUses.now.helpers.running, ...secretUses.now.helpers.waiting].filter(
          ({ session }) => !project || project.sessions.some((s) => placeOf(s.id) === session),
        ),
  );
  const unsaved = $derived(room.unsaved.filter((u) => !project || u.project.id === project.id));

  const verb = $derived(P.closing.does[removes ? "remove" : brings ? "bring" : "close"]);
  /** They stop nothing, but do not go while the program is closed. */
  const timed = $derived(project ? 0 : hours.waits.length);
  /** Of no session, so no conversation says that it works. */
  const his = $derived(helpers.filter((one) => !one.session).length);
  const works = $derived(live.length + (goesOn ? 0 : talks.length) + parcels.length + his);
  const cut = $derived(works + timed);
  const stops = $derived(first?.works ? P.closing.stops(first.unsaved > 0) : "");

  /** The texts that no draft keeps; null until it is known. */
  let lacking = $state.raw<Doc[] | null>(null);
  const drafted = $derived(!!lacking && unsaved.some((u) => !lacking!.includes(u.doc)));
  // Until it is known, those whose last draft was refused: that was known before the question.
  const lostHere = $derived(unsaved.filter((u) => (lacking ? lacking.includes(u.doc) : u.doc.undrafted)));

  /** Where a proposal for tasks waits for a "yes". It is kept, so it alone is no reason to ask.
   * Null until it is known. */
  let proposals = $state.raw<Project[] | null>(null);

  /** By place, the second Claude Code or Codex in a group that ends now. Null: Windows did not say. */
  let second = $state.raw<ReadonlyMap<string, string> | null>(new Map());
  const others = $derived(
    brings || goesOn
      ? []
      : !second
      ? [{ id: 0, says: W.secondNotKnown }]
      : (project ? [project] : room.projects).flatMap((of) =>
          of.sessions
            .filter((s) => second!.has(placeOf(s.id)))
            .map((s) => ({ id: s.id, says: `${P.closing.in(s.name, of.name)}: ${W.secondStops(second!.get(placeOf(s.id))!)}` })),
        ),
  );

  /** In lines: the place of what is not known yet. */
  const late = $derived((proposals ? 0 : 2) + (lacking || !unsaved.length ? 0 : lostHere.length ? 2 : 3.5));

  onMount(() => {
    const comes = () => {
      if (!answered) first ??= { cut, works, unsaved: unsaved.length };
    };
    const limit = setTimeout(comes, AT_ONCE);
    void Promise.all([
      room.proposals(leaving).then((projects) => (proposals = projects)),
      room.keepDrafts(leaving).then((docs) => (lacking = docs)),
      brings || goesOn ? null : seconds().then((all) => (second = all)),
    ]).then(comes);
    return () => clearTimeout(limit);
  });
  onDestroy(() => (answered = true));

  async function attempt(work: () => Promise<unknown>) {
    problem = "";
    try {
      await work();
      return true;
    } catch (e) {
      problem = String(e);
      return false;
    }
  }

  async function hide() {
    if (await attempt(hideWindow)) stay();
  }

  async function leave() {
    if (await attempt(() => room.leave(leaving))) stay();
  }

  async function save(e: MouseEvent & { currentTarget: HTMLElement }) {
    // Its other words are shorter, and the button beside it would move.
    e.currentTarget.style.minWidth = `${e.currentTarget.getBoundingClientRect().width}px`;
    saving = true;
    const saved = await room.saveAll(leaving);
    saving = false;
    // The user may have closed the question meanwhile.
    if (answered) return;
    if (saved) await leave();
    else stay();
  }

  function openDialog(dialog: HTMLDialogElement) {
    dialog.showModal();
    const says = dialog.querySelector<HTMLElement>(".says")!;
    says.style.height = `${Math.ceil(says.getBoundingClientRect().height)}px`;
  }
  const intoSight = (line: HTMLElement) => line.scrollIntoView({ block: "nearest" });
</script>

{#if first}
<dialog {@attach openDialog} onclose={stay} aria-labelledby="closing">
  <h2 id="closing">
    {project ? P.closing.asks[brings ? "bring" : removes ? "remove" : "close"](project.name) : P.closing.asks.window}
  </h2>
  <div class="says">
  {#if unsaved.length}
    <p>{P.closing.unsaved(unsaved.length)}</p>
    <ul data-what="unsaved">
      {#each unsaved as { project: of, doc } (doc)}
        <li>{project ? doc.path : P.closing.in(doc.path, of.name)}{doc.news === "changed" ? P.closing.onDisk : ""}</li>
      {/each}
    </ul>
    {#if !removes && lostHere.length}
      <p class="bad" data-what="no-draft" {@attach intoSight}>
        {P.closing.noDraft(lostHere.map((u) => P.closing.name(u.doc.name)).join(", "))}
      </p>
    {/if}
  {/if}
  {#if timed}<p data-what="hours">{M.hour.closing(timed)}</p>{/if}
  {#each parcels as says (says)}<p data-what="parcels">{says}</p>{/each}
  {#if live.length}
    <p>{P.closing.programs(live.length)}</p>
    <ul data-what="programs">
      {#each live as r (r.place)}<li>{r.says}</li>{/each}
    </ul>
  {/if}
  {#if others.length}
    <ul data-what="seconds">
      {#each others as one (one.id)}<li><b>{one.says}</b></li>{/each}
    </ul>
  {/if}
  {#if withKey.length}
    <p>{P.closing.withSecret(withKey.length)}</p>
    <ul data-what="with-key">
      {#each withKey as one (one.number)}<li>{one.says}</li>{/each}
    </ul>
  {/if}
  {#if helpers.length}
    <p>{helperWords.stopWithIt}</p>
    <ul data-what="helpers">
      {#each helpers as one (one.number)}<li>{one.sessionName ? helperWords.works(one.sessionName, one.model) : helperWords.worksForYou(one.model)}</li>{/each}
    </ul>
  {/if}
  {#if talks.length}
    <p>{P.closing.talks(talks.length, withWhom(talks))}</p>
    <ul data-what="talks">
      {#each talks as t (t.session.id)}
        <li>{P.closing.in(t.session.name, t.project.name)}: {does(t)}</li>
      {/each}
    </ul>
    {#if goesOn}
      <p>{P.closing.goesOn(talks.length)}</p>
    {:else if project}
      <p>{#if talks.some((t) => isBusy(t.talk))}{P.closing.cutShort}{/if}
        {#if talks.some((t) => room.behind(t.session).length)}{W.behind.stops}{/if}
        {P.closing.talksStay(talks.length, withWhom(talks))}</p>
    {/if}
  {/if}
  {#if proposals?.length && !brings}
    <p data-what="proposals">
      {P.closing.proposals(proposals.length)}{project ? "" : P.closing.proposalsIn(proposals.map((p) => P.closing.name(p.name)).join(", "))}.
      {removes ? P.closing.proposalsGo : P.closing.proposalsStay}
    </p>
  {/if}
  {#if !project && cut}
    <p>
      <b>{P.closing.hide}:</b> {P.closing.hideSays(unsaved.length > 0)}
    </p>
    {#if live.length}<p>
      <b>{P.closing.stop(unsaved.length > 0)}:</b> {P.closing.stopSays}
    </p>{/if}
  {/if}
  {#if unsaved.length}
    {#if removes}
      <p><b>{P.closing.without}:</b> {P.closing.lost}</p>
    {:else if drafted}
      <p data-what="drafted">
        <b>{P.closing.without}:</b> {P.closing.drafted}
      </p>
    {/if}
  {:else if !live.length && !talks.length && !parcels.length && !timed && !his}
    <p>{project ? P.closing.allSaved : P.closing.nothing}</p>
  {/if}
  {#if late}<p style:min-height={`${late}lh`} data-what="late">{P.closing.late}</p>{/if}
  {#if problem}<p class="bad" role="alert" {@attach intoSight}>{problem}</p>{/if}
  </div>
  <div class="actions">
    <!-- svelte-ignore a11y_autofocus -->
    <button data-control="main" data-do="stay" autofocus onclick={stay}>{brings ? P.closing.doNotBring : P.closing.stay}</button>
    {#if !project && first.cut}<button data-control="quiet" data-do="hide" onclick={hide}>{P.closing.hide}</button>{/if}
    {#if first.unsaved}
      <button data-control="quiet" data-do="save-all" disabled={saving} onclick={save}>
        {saving ? P.closing.saving : P.closing.saveAnd(first.unsaved > 1, first.works > 0, `${stops}${verb}`)}
      </button>
    {/if}
    <button data-control="quiet" data-tone="danger" data-do="close-all" onclick={leave}>
      {P.closing.leave(`${stops}${verb}`, first.unsaved > 0)}
    </button>
  </div>
</dialog>
{/if}

<style>
  /* Never higher than the window: what it says scrolls, and the buttons stay in sight. */
  dialog {
    width: min(520px, calc(100vw - 40px));
    max-height: calc(100vh - 90px);
    margin: 70px auto auto;
    padding: 18px 20px 20px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-box-corner);
    corner-shape: var(--f-curve);
    background: var(--float);
    color: var(--text);
    box-shadow: var(--f-box-shadow);
  }
  dialog[open] {
    display: flex;
    flex-direction: column;
  }
  .says {
    flex: 0 1 auto;
    min-height: 60px;
    overflow: auto;
  }
  h2,
  .actions {
    flex: none;
  }
  dialog::backdrop {
    background: var(--veil);
  }
  h2 {
    margin: 0 0 10px;
    font-size: 17px;
    font-weight: 600;
  }
  p {
    margin: 0 0 8px;
  }
  ul {
    margin: 0 0 8px;
    padding-inline-start: 22px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
    margin-top: 14px;
  }
  .bad {
    color: var(--bad);
  }
</style>
