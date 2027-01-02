<script lang="ts">
  import { OverviewPanel, type Row, waitingInAll } from "desk-overview-panel";
  import { KeysPage } from "../../../panels/keys/src";
  import { inForce } from "../../../panels/keys/src/force.svelte";
  import { DayPage } from "../../../panels/day/src";
  import { IdeasPage } from "../../../panels/ideas/src";
  import { HelperPage, SecretUsesPage, ServersPage } from "../../../panels/secret-use/src";
  import { SecretsPage } from "../../../panels/secrets/src";
  import Accounts from "./Accounts.svelte";
  import AllAllowed from "./AllAllowed.svelte";
  import type { OnRow } from "./answerHere";
  import AskedHere from "./AskedHere.svelte";
  import AllLimits from "./AllLimits.svelte";
  import CostsPage from "./costs/CostsPage.svelte";
  import DayParts from "./DayParts.svelte";
  import { openAddress, toldAtStart } from "./desk";
  import Diagnostics from "./Diagnostics.svelte";
  import EndingLine from "./ending/EndingLine.svelte";
  import EndingPage from "./ending/EndingPage.svelte";
  import { programsHere } from "./firstSteps";
  import FirstSteps from "./FirstSteps.svelte";
  import HelpPage from "./HelpPage.svelte";
  import { keptKeys } from "./keys.svelte";
  import KeysLine from "./KeysLine.svelte";
  import { newer } from "./newer.svelte";
  import ModelPlaces from "./ModelPlaces.svelte";
  import NewerVersion from "./NewerVersion.svelte";
  import MessagesPage from "./messages/MessagesPage.svelte";
  import SeveralLine from "./messages/SeveralLine.svelte";
  import OlderProgram from "./OlderProgram.svelte";
  import ProjectRow from "./ProjectRow.svelte";
  import { day, dayTakers, names } from "./day.svelte";
  import { ideas, openIdeasFile, takers, toTask } from "./ideas.svelte";
  import { P } from "./pageWords";
  import { room } from "./room.svelte";
  import StartLine from "./start-day/StartLine.svelte";
  import StartPage from "./start-day/StartPage.svelte";
  import SettingsPage from "./SettingsPage.svelte";
  import CopiesPage from "./copies/CopiesPage.svelte";
  import VersionsPage from "./versions/VersionsPage.svelte";
  import WindowMenu from "./WindowMenu.svelte";

  let { newIdea }: { newIdea: (project: number | null) => void } = $props();

  const helpersOf = $derived(room.projects.find((p) => p.id === room.helpersOf));
  const copiesOf = $derived(room.projects.find((p) => p.id === room.copiesOf));
  const versionsOf = $derived(room.projects.find((p) => p.id === room.versionsOf));
  /** The session of that project that is open there and runs: a text can go into its field. */
  const helpersInto = $derived.by(() => {
    const open = helpersOf?.sessions.find((s) => s.id === helpersOf.chosen && !s.closed);
    if (!open || !room.takesText(open)) return undefined;
    // One that is answered by a model paid for with a key gets no helper (src-tauri/src/secret_use.rs).
    return { name: open.name, helped: !room.serviceOf(open.profile), put: (text: string) => room.giveIdea(`${open.id}`, text) };
  });
  /** Whose start can be looked at: the sessions of the project that he came from first. */
  const starts = $derived(
    [...room.projects]
      .sort((a, b) => Number(b.id === room.cameFrom) - Number(a.id === room.cameFrom))
      .flatMap((p) => p.sessions.filter((s) => !s.closed).map((s) => ({ id: s.id, name: `${p.name} · ${s.name}` }))),
  );
</script>

{#if room.older}
  <OlderProgram older={room.older} />
{:else if room.page === "diagnostics"}
  <Diagnostics back={room.back} />
{:else if room.page === "settings"}
  <SettingsPage back={room.back} />
{:else if room.page === "help"}
  <HelpPage back={room.back} bind:open={room.helpOn} go={(page) => room.toPage(page)} />
{:else if room.page === "accounts"}
  <Accounts back={room.back} />
{:else if room.page === "limits"}
  <AllLimits back={room.back} />
{:else if room.page === "costs"}
  <CostsPage back={room.back} copy={(text) => navigator.clipboard.writeText(text)} />
{:else if room.page === "models"}
  <ModelPlaces back={room.back} secrets={() => room.toSecrets()} changed={() => void room.readProfiles().catch((e) => (room.problem = String(e)))} />
{:else if room.page === "secrets"}
  <SecretsPage back={room.back} uses={room.toSecretUses} servers={room.toServers} />
{:else if room.page === "ideas"}
  <IdeasPage
    {ideas}
    projects={room.projects}
    bind:only={room.ideasOf}
    back={room.back}
    key={inForce.keys.shown("window.idea")}
    add={newIdea}
    sessions={takers}
    give={room.giveIdea}
    task={toTask}
    openFile={(project, file) => void openIdeasFile(project, file)}
  />
{:else if room.page === "day"}
  <DayPage
    {day}
    {names}
    back={room.back}
    waiting={waitingInAll()}
    see={() => room.toWaiting()}
    openSession={(project, session) => room.go({ project, session, task: null })}
    openTask={(project, session, task) => room.go({ project, session, task })}
    openChanges={(project) => {
      room.show(project);
      room.toChanges(project);
    }}
    takers={dayTakers}
    give={room.giveIdea}
    copy={(text) => navigator.clipboard.writeText(text)}
  >
    {#snippet parts()}<DayParts />{/snippet}
  </DayPage>
{:else if room.page === "start-day"}
  <StartPage back={room.back} />
{:else if room.page === "ending"}
  <EndingPage back={room.back} />
{:else if room.page === "secret-uses"}
  <SecretUsesPage line={room.toLine} back={room.back} sessions={starts} tells={toldAtStart} />
{:else if room.page === "servers"}
  <ServersPage back={room.back} />
{:else if room.page === "helpers" && helpersOf}
  <HelperPage
    project={{ number: helpersOf.id, folder: helpersOf.folder, name: helpersOf.name }}
    copy={(text) => navigator.clipboard.writeText(text)}
    back={room.back}
    toSecrets={() => room.toSecrets()}
    into={helpersInto}
  />
{:else if room.page === "versions" && versionsOf}
  {#key versionsOf.id}
    <VersionsPage project={{ number: versionsOf.id, name: versionsOf.name }} back={room.back} sessions={takers(versionsOf.id)} give={room.giveIdea} />
  {/key}
{:else if room.page === "copies" && copiesOf}
  {#key copiesOf.id}
    <CopiesPage
      project={{ number: copiesOf.id, name: copiesOf.name }}
      back={room.back}
      sessions={takers(copiesOf.id).filter((one) => !copiesOf.sessions.some((s) => `${s.id}` === one.id && s.copy))}
      give={room.giveIdea}
      toVersions={() => room.toVersions(copiesOf.id)}
    />
  {/key}
{:else if room.page === "keys"}
  <KeysPage
    keys={inForce.keys}
    keep={keptKeys.keep}
    back={room.back}
    broken={keptKeys.broken ? { why: keptKeys.broken, aside: keptKeys.putAside } : undefined}
  />
{:else if !room.shut && (room.page === "first-steps" || !room.projects.length)}
  <FirstSteps
    project={room.firstProject}
    look={programsHere}
    page={openAddress}
    add={() => void room.add()}
    bring={() => (room.brings = true)}
    begin={room.beginFirst}
    problem={room.problem}
    back={room.projects.length ? room.back : undefined}
    others={ofFirst}
  />
{:else if room.page === "messages"}
  <MessagesPage back={room.back} />
{:else if room.projects.length}
  <OverviewPanel go={room.go} {projects} {actions} {top} {answer} />
{:else}
  <div class="empty">
    <header>
      <h1>{P.projects}</h1>
      {@render actions()}
    </header>
    {@render others()}
    {@render lostKeys()}
    {#if room.problem}<p class="problem" role="alert">{room.problem}</p>{/if}
    <KeysLine />
  </div>
{/if}

{#snippet top()}
  {#if !room.edgeSeen}<div class="menu">{@render others()}</div>{/if}
  <AllAllowed />
{/snippet}

{#snippet answer(row: Row)}
  <AskedHere answer={row.answer as OnRow} question={row.question} session={row.where.session} open={() => room.go(row.where)} />
{/snippet}

{#snippet actions()}
  {#if !room.shut}
    <button data-control="main" id="add" onclick={() => room.add()}>{P.addProject}</button>
    <button data-control="quiet" id="bring" onclick={() => (room.brings = true)}>{P.bringProject}</button>
  {/if}
{/snippet}

{#snippet ofFirst()}
  <NewerVersion {newer} />
  {@render others()}
{/snippet}

<!-- Where the left column is not seen, its menu stands here. -->
{#snippet others()}
  {#if !room.edgeSeen}<WindowMenu row />{/if}
{/snippet}

<!-- Below what waits, in the same list and with the same scroll. -->
{#snippet projects()}
  <div class="projects">
    <NewerVersion {newer} />
    <StartLine />
    <SeveralLine />
    <EndingLine />
    <h3>{P.projects}</h3>
    {@render lostKeys()}
    {#if room.problem}<p class="problem" role="alert">{room.problem}</p>{/if}
    <datalist id="groups">
      {#each room.groups.filter(Boolean) as group (group)}<option value={group}></option>{/each}
    </datalist>
    {#each room.groups as group (group)}
      <section>
        <h4>{group || P.noGroup}</h4>
        <ul>
          {#each room.inGroup(group) as project (project.id)}
            <ProjectRow {project} />
          {/each}
        </ul>
      </section>
    {/each}
    <KeysLine first={room.toFirstSteps} />
  </div>
{/snippet}

{#snippet lostKeys()}
  {#if keptKeys.broken}
    <p class="problem" role="alert" data-what="lost-keys">
      {P.keysLost.say}
      <button data-control="quiet" onclick={room.toKeys}>{P.keysLost.see}</button>
    </p>
  {/if}
{/snippet}

<style>
  .menu {
    padding: 4px 2px;
    border-bottom: 1px solid var(--line);
  }
  .empty,
  .projects {
    max-width: 1080px;
    display: grid;
    gap: 14px;
  }
  .projects {
    padding: 10px 12px 16px;
  }
  .empty {
    height: 100%;
    overflow: auto;
    align-content: start;
    margin: 0 auto;
    padding: 16px 24px;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--control-space);
  }
  h1 {
    margin: 0 auto 0 0;
    font-size: 18px;
    font-weight: 600;
  }
  h3 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }
  h4 {
    margin: 0 0 6px;
    font-size: 13px;
    font-weight: 600;
    color: var(--soft);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  .problem {
    margin: 0;
    padding: 10px 14px;
    border: 1px solid var(--bad);
    border-radius: var(--f-note-corner);
    color: var(--bad);
  }
</style>
