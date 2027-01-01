<script lang="ts">
  import { NoticesSwitch, OverviewPanel, waitingInAll } from "desk-overview-panel";
  import { KeysPage } from "../../../panels/keys/src";
  import { inForce } from "../../../panels/keys/src/force.svelte";
  import { DayPage, W as D } from "../../../panels/day/src";
  import { IdeasPage, W as I } from "../../../panels/ideas/src";
  import { HelperPage, SecretUsesPage, ServersPage } from "../../../panels/secret-use/src";
  import { SecretsPage } from "../../../panels/secrets/src";
  import Accounts from "./Accounts.svelte";
  import { A } from "./all-limits-words";
  import AllAllowed from "./AllAllowed.svelte";
  import AllLimits from "./AllLimits.svelte";
  import { openAddress } from "./desk";
  import Diagnostics from "./Diagnostics.svelte";
  import EndingLine from "./ending/EndingLine.svelte";
  import EndingPage from "./ending/EndingPage.svelte";
  import { E } from "./ending/words";
  import { C } from "../../../panels/keys/src/words";
  import { programsHere } from "./firstSteps";
  import FirstSteps from "./FirstSteps.svelte";
  import { keptKeys } from "./keys.svelte";
  import KeysLine from "./KeysLine.svelte";
  import LookChoice from "./LookChoice.svelte";
  import { newer } from "./newer.svelte";
  import NewerVersion from "./NewerVersion.svelte";
  import MessagesPage from "./messages/MessagesPage.svelte";
  import SeveralLine from "./messages/SeveralLine.svelte";
  import { M } from "./messages/words";
  import OlderProgram from "./OlderProgram.svelte";
  import ProjectRow from "./ProjectRow.svelte";
  import { day, dayTakers, names } from "./day.svelte";
  import { ideas, openIdeasFile, takers, toTask } from "./ideas.svelte";
  import { P } from "./pageWords";
  import { room } from "./room.svelte";

  let { newIdea }: { newIdea: (project: number | null) => void } = $props();

  const helpersOf = $derived(room.projects.find((p) => p.id === room.helpersOf?.project));
  /** The session of that project that is open there and runs: a text can go into its field. */
  const helpersInto = $derived.by(() => {
    const open = helpersOf?.sessions.find((s) => s.id === helpersOf.chosen && !s.closed);
    if (!open || !room.takesText(open)) return undefined;
    // One that is answered by a model paid for with a key gets no helper (src-tauri/src/secret_use.rs).
    return { name: open.name, helped: !room.serviceOf(open.profile), put: (text: string) => room.giveIdea(`${open.id}`, text) };
  });
  const from = $derived(room.projects.find((p) => p.id === room.cameFrom && room.tabs.includes(p.id)));
</script>

{#if room.older}
  <OlderProgram older={room.older} />
{:else if room.page === "diagnostics"}
  <Diagnostics back={() => (room.page = "projects")} />
{:else if room.page === "accounts"}
  <Accounts back={() => (room.page = "projects")} />
{:else if room.page === "limits"}
  <AllLimits back={{ words: `← ${from?.name ?? P.overview}`, go: () => room.fromSecrets() }} />
{:else if room.page === "secrets"}
  <SecretsPage back={{ words: `← ${from?.name ?? P.overview}`, go: () => room.fromSecrets() }} uses={room.toSecretUses} servers={room.toServers} />
{:else if room.page === "ideas"}
  <IdeasPage
    {ideas}
    projects={room.projects}
    bind:only={room.ideasOf}
    back={{ words: `← ${from?.name ?? C.names["window.overview"]}`, go: () => room.fromSecrets() }}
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
    back={{ words: `← ${from?.name ?? C.names["window.overview"]}`, go: () => room.fromSecrets() }}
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
    ending={() => room.toEnding()}
  />
{:else if room.page === "ending"}
  <EndingPage back={{ words: `← ${from?.name ?? C.names["window.overview"]}`, go: () => room.fromSecrets() }} />
{:else if room.page === "secret-uses"}
  <SecretUsesPage line={room.toLine} back={{ words: P.toSecrets, go: room.fromSecretUses }} copy={(text) => navigator.clipboard.writeText(text)} />
{:else if room.page === "servers"}
  <ServersPage back={{ words: P.toSecrets, go: room.fromServers }} />
{:else if room.page === "helpers" && helpersOf}
  <HelperPage
    project={{ number: helpersOf.id, folder: helpersOf.folder, name: helpersOf.name }}
    copy={(text) => navigator.clipboard.writeText(text)}
    back={{ words: `← ${room.helpersOf?.fromTab ? helpersOf.name : P.overview}`, go: room.fromHelpers }}
    toSecrets={() => room.toSecrets()}
    into={helpersInto}
  />
{:else if room.page === "keys"}
  <KeysPage
    keys={inForce.keys}
    keep={keptKeys.keep}
    back={{ words: P.toOverview, go: () => (room.page = "projects") }}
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
    back={room.projects.length ? () => (room.page = "projects") : undefined}
    others={ofFirst}
  />
{:else if room.page === "messages"}
  <MessagesPage back={{ words: `← ${from?.name ?? C.names["window.overview"]}`, go: () => room.fromSecrets() }} />
{:else if room.projects.length}
  <OverviewPanel go={room.go} {projects} {actions} {top} />
{:else}
  <div class="empty">
    <header>
      <h1>{P.projects}</h1>
      {@render actions()}
    </header>
    {@render lostKeys()}
    {#if room.problem}<p class="problem" role="alert">{room.problem}</p>{/if}
    <KeysLine />
  </div>
{/if}

{#snippet top()}<AllAllowed />{/snippet}

{#snippet actions()}
  <NoticesSwitch />
  {#if !room.shut}
    <button data-control="main" id="add" onclick={() => room.add()}>{P.addProject}</button>
    <button data-control="quiet" id="bring" onclick={() => (room.brings = true)}>{P.bringProject}</button>
  {/if}
  {@render others()}
{/snippet}

{#snippet ofFirst()}
  <NewerVersion {newer} />
  <NoticesSwitch />
  {@render others()}
{/snippet}

{#snippet others()}
  {#if !room.shut}
    <button data-control="quiet" id="accounts" onclick={() => room.toAccounts(null)}>{P.accounts}</button>
    <button data-control="quiet" id="all-limits" onclick={() => room.toLimits()}>{A.title}</button>
    <button data-control="quiet" id="secrets" onclick={() => room.toSecrets()}>{P.secrets}</button>
    <button data-control="quiet" id="ideas" onclick={() => room.toIdeas()}>{I.page}</button>
    <button data-control="quiet" id="day" onclick={() => room.toDay()}>{D.page}</button>
  {/if}
  <LookChoice />
  <button data-control="quiet" id="keys" onclick={() => (room.page = "keys")}>{P.keys}</button>
  <button data-control="quiet" id="messages" onclick={() => room.toMessages()}>{M.page}</button>
  {#if room.projects.length}
    <button data-control="quiet" id="ending" onclick={() => room.toEnding()}>{E.page}</button>
  {/if}
  <button data-control="quiet" id="diagnostics" onclick={() => (room.page = "diagnostics")}>{P.diagnostics}</button>
{/snippet}

<!-- Below what waits, in the same list and with the same scroll. -->
{#snippet projects()}
  <div class="projects">
    <NewerVersion {newer} />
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
    <KeysLine first={() => (room.page = "first-steps")} />
  </div>
{/snippet}

{#snippet lostKeys()}
  {#if keptKeys.broken}
    <p class="problem" role="alert" data-what="lost-keys">
      {P.keysLost.say}
      <button data-control="quiet" onclick={() => (room.page = "keys")}>{P.keysLost.see}</button>
    </p>
  {/if}
{/snippet}

<style>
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
