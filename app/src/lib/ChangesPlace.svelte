<!-- What is changed in a project since its last commit, in the place of the editor. The panel asks
  Git when it comes on the page. Only the window knows when to ask again: a session of the project
  has ended its turn, or a file was saved. The place is on the page only while it is seen. -->
<script lang="ts">
  import { ChangesPanel } from "../../../panels/changes/src";
  import type { Recipient, Session as Taker } from "../../../panels/files/src";
  import { whenChanged } from "./changed.svelte";
  import { changeNotes, putNotesAside } from "./changeNotes";
  import type { Project } from "./desk";
  import { room } from "./room.svelte";
  import { W } from "./words";

  interface Given {
    project: Project;
    /** The sessions that run now, the one in front first. */
    recipients: Taker[];
    send: (to: Recipient, text: string, from: unknown, waits: () => boolean) => Promise<void>;
  }
  let { project, recipients, send }: Given = $props();

  /** Before the others the one that leads, if it runs. Which of them changed a file is not known here. */
  const leads = (id: string) => project.sessions.some((s) => s.lead && `${s.id}` === id);
  const takers = $derived([...recipients].sort((a, b) => Number(leads(b.id)) - Number(leads(a.id))));

  /** The panel begins anew at each word about which project it is. The project is told again at
   * every new session and every start, its number only when it is another. */
  const id = $derived(project.id);

  let panel = $state<ReturnType<typeof ChangesPanel>>();
  whenChanged(() => project, () => panel?.again());

  function open(path: string) {
    // The files of this project: a path alone does not say whose it is.
    if (room.files.has(project.id)) room.openFile(project.id, { path, line: null, column: null });
    else room.problem = room.filesProblem.get(project.id) ?? W.changes.notRead;
  }

  /** Whoever came to the panel while Git was answering goes on to its list. */
  function toList(place: HTMLElement) {
    const eyes = new MutationObserver(() => {
      if (document.activeElement?.matches(".changes[data-changes=still]")) place.querySelector<HTMLElement>("[role=listbox]")?.focus();
    });
    eyes.observe(place, { subtree: true, childList: true, attributeFilter: ["data-changes"] });
    return () => eyes.disconnect();
  }
</script>

<div {@attach toList}><ChangesPanel bind:this={panel} project={id} {open} notes={changeNotes} recipients={takers} send={(to, text, waits) => send(to, text, null, waits)} {putNotesAside} versions={() => room.toVersions(project.id)} /></div>

<style>
  div {
    flex: 1;
    min-height: 0;
  }
</style>
