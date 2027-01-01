<script lang="ts">
  import { colourOf, projectColour, ProjectNumbers } from "desk-overview-panel";
  import { untrack } from "svelte";
  import type { Project } from "./desk";
  import { helperWords } from "../../../panels/secret-use/src";
  import { count, goes } from "./goes";
  import { P } from "./pageWords";
  import { room } from "./room.svelte";
  import { T as OfWindows } from "./windowsLoginWords";

  let { project }: { project: Project } = $props();

  let doing = $state<"nothing" | "changing" | "removing">("nothing");
  let name = $state("");
  let group = $state("");
  let profile = $state("");
  let allowed = $state<string[]>([]);
  let problem = $state("");

  function change() {
    ({ name, group, profile } = project);
    allowed = [...project.allowed];
    problem = "";
    doing = "changing";
  }

  // Asked for from the page of a session.
  $effect(() => {
    if (room.wantsSettings !== project.id) return;
    room.wantsSettings = null;
    untrack(change);
  });

  async function save(e: SubmitEvent) {
    e.preventDefault();
    problem = await room.change(project.id, name, group, profile, allowed);
    if (!problem) doing = "nothing";
  }

  let counted = $state.raw({ drafts: 0, tasks: 0, proposal: false, table: false } as Awaited<ReturnType<typeof count>>);

  async function ask() {
    counted = { drafts: 0, tasks: 0, proposal: false, table: false };
    doing = "removing";
    counted = await count(project.id);
  }

  /** Put in place of a default that is off the list, as soon as another one is allowed. */
  $effect(() => {
    if (!allowed.includes(profile)) profile = allowed[0] ?? profile;
  });

  const live = $derived(room.liveIn(project.id));
  const focus = (field: HTMLElement) => field.focus();
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && doing === "changing" && (doing = "nothing")} />

<li
  data-project={project.id}
  data-colour={projectColour(project.id)}
  class={{ added: room.added === project.id }}
  style:border-inline-start-color={projectColour(project.id) && colourOf(projectColour(project.id))}
>
  {#if doing === "changing"}
    <form onsubmit={save}>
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
        {#each room.listed as p (p.id)}
          <!-- The default account stays allowed: another one has to become the default first. -->
          <label class="tick">
            <input type="checkbox" name="allowed" value={p.id} disabled={p.id === profile} bind:group={allowed} />
            {p.label}
            {#if p.other}<span class="soft">{P.row.other(p.other.model)}</span>
            {:else if p.fromWindows}<span class="soft">{OfWindows.name}, {OfWindows.pays}</span>{/if}
          </label>
        {/each}
      </fieldset>
      <div class="actions">
        <button type="submit" data-control="main">{P.save}</button>
        <button type="button" data-control="quiet" onclick={() => (doing = "nothing")}>{P.cancel}</button>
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
        <button data-control="main" data-tone="danger" data-do="remove" onclick={() => room.remove(project.id)}>{P.remove}</button>
        <button data-control="quiet" onclick={() => (doing = "nothing")} {@attach focus}>{P.cancel}</button>
      </div>
    {:else}
      <ProjectNumbers project={project.id} />
      {#if live}<span class="live">{P.row.running(live)}</span>{/if}
      {#if project.allowed.length}<span class="profile">{room.profileLabel(project.profile)}</span>
      {:else}<span class="bad" data-what="no-account">{P.row.noAccount}</span>{/if}
      <div class="actions">
        <button data-control="quiet" data-do="change" aria-label={P.row.settingsOf(project.name)} onclick={change}>{P.settings}</button>
        {#if !room.shut}<button data-control="quiet" data-do="helpers" aria-label={`${helperWords.page}. ${helperWords.ofProject(project.name)}`} onclick={() => room.toHelpers(project.id)}>{helperWords.page}</button>{/if}
        <button data-control="quiet" data-do="save" aria-label={P.row.saveOf(project.name)} onclick={() => room.save(project.id).catch((e) => (room.problem = String(e)))}>{P.row.saveProject}</button>
        <button data-control="quiet" data-do="ask" aria-label={P.row.removeOf(project.name)} onclick={ask}>{P.remove}</button>
      </div>
    {/if}
  {/if}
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
