// The shared tables, from the panel in project-desk/panels/table, and what the window keeps for
// it: src-tauri/src/tables.rs. By its files, as the tasks and the changes.
import { invoke } from "@tauri-apps/api/core";
import { keepTables, type Kept, type Stand } from "../../../panels/table/src";
import { room } from "./room.svelte";
import type { Session } from "./desk";
import { doesNow } from "./marks";

export { newOpinions, TablePanel } from "../../../panels/table/src";
export { keepTables };
export type { Host, Kept, OpinionsHost } from "../../../panels/table/src";

/** Refuses with why the project can have no tables. */
export const tablesReady = (project: number) => invoke<void>("tables_ready", { project });
/** Where he was and what he had typed. The panel asks once for each project. */
export const tablePage = (project: number) => invoke<Kept | null>("table_page", { project });
/** Where texts are not kept, the Rust side writes only which table is open. */
export const keepTablePage = (project: number, page: Kept) => invoke<void>("keep_table_page", { project, page });

/** Whether something stands in the fields of the page that is on no table. Refuses when that is not
 * known. */
export async function typedAtTables(project: number): Promise<boolean> {
  // What he typed a moment ago is written a moment later.
  if ((await keepTables()).includes(project)) throw new Error("not written");
  const page = await tablePage(project);
  return !!(page?.question.trim() || page?.line.trim());
}

/** What the session does now, for whether it can get a turn. One of which it is not known, as of
 * Codex in a terminal, can: he sees its terminal when the text comes there. */
export function standOf(session: Session): Stand {
  const does = doesNow(session.id);
  // A conversation asks about its folder before its program is there.
  if (does === "waits") return "waits";
  if (!room.takesText(session)) return "off";
  return does === "works" ? "works" : "free";
}
