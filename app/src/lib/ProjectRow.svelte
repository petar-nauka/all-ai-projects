<script lang="ts">
  import { colourOf, projectColour, ProjectNumbers } from "desk-overview-panel";
  import { untrack } from "svelte";
  import { W } from "../../../panels/projects/src/words";
  import Sign from "../../../theme/signs/Sign.svelte";
  import type { Project } from "./desk";
  import { boards } from "./board/boards.svelte";
  import { count, goes } from "./goes";
  import { type Place, titleOf } from "./modelPlaces";
  import { O } from "./modelPlacesWords";
  import { P } from "./pageWords";
  import ProjectMenu from "./ProjectMenu.svelte";
  import { room } from "./room.svelte";
  import { T as OfWindows } from "./windowsLoginWords";

  let { project }: { project: Project } = $props();

  let doing = $state<"nothing" | "changing" | "removing">("nothing");
  let name = $state("");
  let group = $state("");
  let profile = $state("");
  let allowed = $state<string[]>([]);
  let problem = $state("");
  let menu = $state.raw<{ x: number; y: number } | null>(null);

  function change() {
    ({ name, group, profile } = project);
    allowed = [...project.allowed];
    problem = "";
    leadsBack = false;
    doing = "changing";
  }

  /** Asked for from another place, to which they then lead back. */
  let leadsBack = $state(false);
  $effect(() => {
    const wanted = room.wantsSettings;
    if (wanted?.project !== project.id) return;
    room.wantsSettings = null;
    untrack(change);
    leadsBack = wanted.leadsBack;
  });

  function putAway() {
    doing = "nothing";
    if (leadsBack) room.back.go();
  }

  async function save(e: SubmitEvent) {
    e.preventDefault();
    problem = await room.change(project.id, name, group, profile, allowed);
    if (!problem) putAway();
  }

  let counted = $state.raw({ drafts: 0, tasks: 0, proposal: false, table: false, versions: { count: 0, bytes: 0 }, copies: [] } as Awaited<ReturnType<typeof count>>);

  async function ask() {
    counted = { drafts: 0, tasks: 0, proposal: false, table: false, versions: { count: 0, bytes: 0 }, copies: [] };
    doing = "removing";
    counted = await count(project.id);
  }

  /** Put in place of a default that is off the list, as soon as another one is allowed. */
  $effect(() => {
    if (!allowed.includes(profile)) profile = allowed[0] ?? profile;
  });

  /** A place of „Други модели“ is one tick, whichever programs it works through. */
  const places = $derived(room.places.filter((one) => one.connected && one.accounts.length));
  const inPlace = $derived(new Set(places.flatMap((one) => one.accounts)));
  function tickPlace({ accounts }: Place, yes: boolean) {
    const others = allowed.filter((one) => !accounts.includes(one));
    allowed = yes ? [...others, ...accounts] : others;
  }

  /** The press began while the menu was open: that has closed it, and the click is not to open it again. */
  let wasOpen = false;
  function openMenu(e: MouseEvent & { currentTarget: HTMLElement }) {
    if (wasOpen && e.type === "click" && e.detail) return;
    // While he changes it or is asked about it, a right press is for the field under it. What the menu opens lies in this row too.
    if (doing !== "nothing" || (e.target as Element).closest("[popover], dialog")) return;
    e.preventDefault();
    const { left, bottom } = e.currentTarget.getBoundingClientRect();
    menu = e.button === 2 ? { x: e.clientX, y: e.clientY } : { x: left, y: bottom + 2 };
  }

  const live = $derived(room.liveIn(project.id));
  const focus = (field: HTMLElement) => field.focus();
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && doing === "changing" && putAway()} />

<li
  data-project={project.id}
  data-colour={projectColour(project.id)}
  class={{ added: room.added === project.id }}
  style:border-inline-start-color={projectColour(project.id) && colourOf(projectColour(project.id))}
  oncontextmenu={openMenu}
>
  {#if doing === "changing"}
    <form onsubmit={save}>
      {#if leadsBack}<div class="back"><button type="button" data-control="quiet" data-do="back" onclick={putAway}>{room.back.words}</button></div>{/if}
      <label>{P.row.name} <input name="name" maxlength="80" required bind:value={name} {@attach focus} /></label>
      <label>{P.row.group} <input name="group" maxlength="80" list="groups" placeholder={P.row.noGroup} bind:value={group} /></label>
      <label>
        {P.row.byDefault}
        <select name="profile" bind:value={profile}>
          {#each room.listed.filter((p) => allowed.includes(p.id) && (!p.other || p.id === profile)) as p (p.id)}<option value={p.id}>{p.label}</option>
          {:else}<option value={profile}>{P.row.offList(room.profileLabel(profile))}</option>{/each}
        </select>
      </label>
      <fieldset>
        <legend>{P.row.allowed}</legend>
        {#each room.listed.filter((p) => !inPlace.has(p.id)) as p (p.id)}
          <!-- The default account stays allowed: another one has to become the default first. -->
          <label class="tick">
            <input type="checkbox" name="allowed" value={p.id} disabled={p.id === profile} bind:group={allowed} />
            {p.label}
            {#if p.other}<span class="soft">{P.row.other(p.other.model)}</span>
            {:else if p.fromWindows}<span class="soft">{OfWindows.name}, {OfWindows.pays}</span>{/if}
          </label>
        {/each}
      </fieldset>
      {#if places.length}
        <fieldset data-what="places">
          <legend>{O.inProject}</legend>
          <p class="soft">{O.inProjectSays}</p>
          {#each places as one (one.id)}
            <label class="tick">
              <input type="checkbox" name="place" value={one.id} disabled={one.accounts.includes(profile)} checked={one.accounts.some((id) => allowed.includes(id))} onchange={(e) => tickPlace(one, e.currentTarget.checked)} />
              {titleOf(one)}
            </label>
          {/each}
        </fieldset>
      {/if}
      <div class="actions">
        <button type="submit" data-control="main">{P.save}</button>
        <button type="button" data-control="quiet" onclick={putAway}>{P.cancel}</button>
      </div>
      {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
    </form>
  {:else}
    <div class="about">
      <button class="open" data-link onclick={() => room.show(project.id)}>{project.name}</button>
      <span class="folder" title={project.folder}>{project.folder}</span>
      {#if room.missing.has(project.id)}<span class="bad">{P.row.noFolder}</span>{/if}
    </div>
    {#if doing === "removing"}
      <span>
        {#each goes(project, counted) as { what, text, lost } (what)}<span class={{ lost }} data-what={what}>{text}</span>{" "}{/each}
        {P.row.asks}
      </span>
      <div class="actions">
        <button data-control="main" data-tone="danger" data-do="remove" onclick={() => room.remove(project.id)}>{W.removeNow}</button>
        <button data-control="quiet" onclick={() => (doing = "nothing")} {@attach focus}>{P.cancel}</button>
      </div>
    {:else}
      <ProjectNumbers project={project.id} />
      {#if boards.waits(project.id)}<button data-control="quiet" data-do="board" title={P.row.boardHint} onclick={() => room.toBoard(project.id)}>{P.row.forYou(boards.waits(project.id))}</button>{/if}
      {#if live}<span class="live">{P.row.running(live)}</span>{/if}
      {#if project.allowed.length}<span class="profile">{room.profileLabel(project.profile)}</span>
      {:else}<span class="bad" data-what="no-account">{P.row.noAccount}</span>{/if}
      <div class="actions">
        <button data-control="quiet" data-do="change" aria-label={P.row.settingsOf(project.name)} onclick={change}>{P.settings}</button>
        <button data-control="sign" data-do="more" aria-label={W.menuOf(project.name)} title={W.more} aria-haspopup="menu" aria-expanded={!!menu} onpointerdown={() => (wasOpen = !!menu)} onclick={openMenu}><Sign name="menu" /></button>
      </div>
    {/if}
  {/if}
  {#if menu}<ProjectMenu {project} at={menu} label={W.menuOf(project.name)} done={() => (menu = null)} remove={ask} />{/if}
</li>

<style>
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    padding: 10px 14px 10px 10px;
    border-inline-start: 4px solid transparent;
  }
  li + :global(li) {
    border-top: 1px solid var(--line);
  }
  .added {
    background: var(--chosen);
  }
  .about {
    flex: 1 1 320px;
    min-width: 0;
    display: grid;
    justify-items: start;
  }
  .folder {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 13px;
    color: var(--soft);
  }
  .lost {
    font-weight: 600;
  }
  .live {
    color: var(--good);
  }
  .profile {
    color: var(--soft);
  }
  .actions {
    display: flex;
    gap: var(--control-space);
  }
  form {
    flex: 1;
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 10px 14px;
  }
  .back,
  form p {
    flex-basis: 100%;
    margin: 0;
  }
  label {
    flex: 1 1 180px;
    display: grid;
    gap: 4px;
    font-size: 13px;
    color: var(--soft);
  }
  fieldset {
    flex-basis: 100%;
    margin: 0;
    padding: 0;
    border: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 4px 18px;
  }
  legend {
    padding: 0 0 4px;
    font-size: 13px;
    color: var(--soft);
  }
  .tick {
    flex: none;
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 15px;
    color: var(--text);
  }
  input,
  select {
    padding: 6px 12px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
    background: var(--field);
    color: var(--on-field);
    font-size: 15px;
  }
  .open {
    max-width: 100%;
    padding: 0;
    border: 0;
    border-radius: 2px;
    background: none;
    color: var(--text);
    font-weight: 600;
    text-align: left;
    cursor: pointer;
    overflow-wrap: anywhere;
  }
  .open:hover {
    color: var(--accent);
    text-decoration: underline;
  }
  .bad {
    color: var(--bad);
  }
</style>
