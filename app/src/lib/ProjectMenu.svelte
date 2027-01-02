<!-- The menu of a project and the questions that come out of it, for its tab and for its row in „Общ преглед“. The
  list at the left has the same one in its own panel. It is there from the press until all is answered. -->
<script lang="ts">
  import Menu from "../../../panels/projects/src/Menu.svelte";
  import { type Act, menuOf } from "../../../panels/projects/src/ofProject";
  import Remove from "../../../panels/projects/src/Remove.svelte";
  import ToGroup from "../../../panels/projects/src/ToGroup.svelte";
  import type { Project } from "./desk";
  import { goesWith } from "./goes";
  import { harness } from "./harness.svelte";
  import { room } from "./room.svelte";

  interface Props {
    project: Project;
    at: { x: number; y: number };
    label: string;
    /** Nothing of it is on the page any more. */
    done: () => void;
    /** What the place does by itself: a tab keeps its place in the row. */
    out?: () => unknown;
    /** The row asks in itself. */
    remove?: () => void;
  }
  let { project, at, label, done, out, remove }: Props = $props();

  let asking = $state<"group" | "remove" | null>(null);

  /** The place among the favourites is changed in the list at the left, where it is seen. While the secrets and the
   * ideas are shut, nothing that leads to them is offered. */
  const can = (act: Act) => act !== "up" && act !== "down" && !(room.shut && ["helpers", "versions", "copies", "ideas", "favourite", "group", "out", "harness", "open", "close"].includes(act));
  const items = $derived(
    menuOf(
      { favourite: project.favourite !== null, inGroup: !!project.group, open: room.tabs.includes(project.id), front: room.front === project.id },
      can,
    ),
  );

  const does: Record<Exclude<Act, "up" | "down">, () => unknown> = {
    settings: () => room.toSettings(project.id),
    helpers: () => room.toHelpers(project.id),
    versions: () => room.toVersions(project.id),
    copies: () => room.toCopies(project.id),
    ideas: () => room.toIdeas(project.id),
    harness: () => (harness.show(project.id), room.show(project.id)),
    favourite: () => room.setFavourite(project.id, project.favourite === null),
    group: () => (asking = "group"),
    out: () => (out ?? (() => room.setGroup(project.id, "")))(),
    save: () => room.save(project.id),
    open: () => room.show(project.id),
    close: () => room.close(project.id),
    remove: () => (remove ? remove() : (asking = "remove")),
  };
  function choose(id: string) {
    // What could not be done is said where the other troubles of the window are.
    void (async () => does[id as keyof typeof does]())().catch((why) => (room.problem = String(why)));
    if (!asking) done();
  }
</script>

{#if asking === "group"}
  <ToGroup project={{ name: project.name, group: project.group || null }} groups={room.groups.filter(Boolean)} act={(group) => room.setGroup(project.id, group ?? "")} close={done} />
{:else if asking === "remove"}
  <Remove {project} goesWith={() => goesWith(project)} act={() => room.takeOut(project.id)} close={done} />
{:else}
  <Menu {at} {label} {items} {choose} close={() => !asking && done()} />
{/if}
