import { untrack } from "svelte";
import type { Project } from "./desk";
import type { Doc } from "./files.svelte";
import { endOf } from "./marks";
import { room } from "./room.svelte";

/** For a place that shows how the files of a project are, while it is on the page: calls `ask` when
 * they may have changed, because a session of the project has ended its turn or a file was saved.
 * In a hidden window it waits until the window is seen. */
export function whenChanged(project: () => Project, ask: () => void) {
  /** Something was changed while the window was hidden. */
  let owed = false;
  function changed() {
    owed = document.hidden;
    if (!owed) ask();
  }

  let ends = new Map<number, string>();
  $effect(() => {
    const now = new Map(project().sessions.map((s) => [s.id, endOf(s.id)]));
    // Of a session that was not here before nobody knows whether it did something.
    if ([...now].some(([id, end]) => end && end !== (ends.get(id) ?? end))) untrack(changed);
    ends = now;
  });

  let saving = new Set<Doc>();
  $effect(() => {
    const now = new Set(room.files.get(project().id)?.files.docs.all.filter((d) => d.saving));
    if ([...saving].some((doc) => !now.has(doc))) untrack(changed);
    saving = now;
  });

  $effect(() => {
    const seen = () => owed && changed();
    document.addEventListener("visibilitychange", seen);
    return () => document.removeEventListener("visibilitychange", seen);
  });
}
