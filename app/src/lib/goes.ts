// What goes with a project that is removed from the program: for the question in the list of
// „Общ преглед“ and for the one in the panel at the left edge.
import { countDrafts, countTasks, type Project } from "./desk";
import { typedAtTables } from "./tables";
import { room } from "./room.svelte";
import { unapproved } from "./tasks";
import { type Goes as OfCopies, goesWith as withCopies, saidOfGoes } from "./copies/copies";
import { K } from "./copies/words";
import { countVersions, sizeOf } from "./versions/versions";
import { W } from "./words";

/** `null` when it could not be counted. */
export interface Counted {
  drafts: number | null;
  tasks: number | null;
  /** Whether a proposal for tasks waits for a "yes". It is typed work, and no task yet. */
  proposal: boolean | null;
  /** Whether something is typed for a table and is on none. */
  table: boolean | null;
  /** How many versions of its files are kept, and how large. */
  versions: { count: number; bytes: number } | null;
  /** Separate copies for its sessions, those included of which only a rest is left. */
  copies: OfCopies | null;
}

export interface Goes {
  what: "programs" | "sessions" | "drafts" | "tasks" | "proposal" | "table" | "versions" | "copies" | "texts" | "unsent";
  text: string;
  /** It cannot be had back. */
  lost?: true;
}

export async function count(project: number): Promise<Counted> {
  const [drafts, tasks, proposal, table, versions, copies] = await Promise.all([
    countDrafts(project).catch(() => null),
    countTasks(project).catch(() => null),
    unapproved(project).then((kept) => !!kept, () => null),
    typedAtTables(project).catch(() => null),
    countVersions(project).catch(() => null),
    withCopies(project).catch(() => null),
  ]);
  return { drafts, tasks, proposal, table, versions, copies };
}

export function goes(project: Project, { drafts, tasks, proposal, table, versions, copies }: Counted): Goes[] {
  const live = room.liveIn(project.id);
  const sessions = project.sessions.length;
  const all: (Goes | false)[] = [
    live > 0 && { what: "programs", text: W.goes.programs(live) },
    sessions > 0 && { what: "sessions", text: W.goes.sessions(sessions) },
    drafts !== 0 && { what: "drafts", lost: true, text: drafts === null ? W.goes.draftsNotKnown : W.goes.drafts(drafts) },
    tasks !== 0 && { what: "tasks", lost: true, text: tasks === null ? W.goes.tasksNotKnown : W.goes.tasks(tasks) },
    proposal !== false && { what: "proposal", lost: true, text: proposal === null ? W.goes.proposalNotKnown : W.goes.proposal },
    table !== false && { what: "table", lost: true, text: table === null ? W.goes.tableNotKnown : W.goes.table },
    versions?.count !== 0 && { what: "versions", lost: true, text: versions ? W.goes.versions(versions.count, sizeOf(versions.bytes)) : W.goes.versionsNotKnown },
    copies?.length !== 0 && { what: "copies", lost: true, text: copies === null ? K.goesNotKnown : saidOfGoes(copies) },
    (sessions > 0 || room.plain.some((t) => t.project === project.id)) && { what: "texts", text: W.goes.texts },
    project.sessions.some((s) => s.way === "conversation") && { what: "unsent", text: W.goes.unsent },
  ];
  return all.filter((one) => one !== false);
}

/** The same for the panel, which asks with one text. */
export async function goesWith(project: Project): Promise<string> {
  const all = goes(project, await count(project.id)).map((one) => one.text);
  return [...all, W.goes.folderStays].join("\n");
}
