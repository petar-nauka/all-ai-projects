// The day in the window: what src-tauri/src/day.rs answers, and how the projects and the sessions are
// called now. The page is in project-desk/panels/day.
import { invoke } from "@tauri-apps/api/core";
import { type Bridge, DayDesk, type Names } from "../../../panels/day/src";
import { programAndAccount } from "./desk";
import { room } from "./room.svelte";

const bridge: Bridge = {
  day: (date) => invoke("day_of", { date }),
  git: (project, date) => invoke("git_of_day", { project, date }),
  leave: () => invoke("leave_day"),
  record: (on) => invoke("record_days", { on }),
  erase: () => invoke("erase_days"),
};

export const day = new DayDesk(bridge);

export const names: Names = {
  project: (id) => room.projects.find((p) => p.id === id)?.name ?? null,
  session(id) {
    for (const { sessions } of room.projects) {
      const s = sessions.find((one) => one.id === id);
      if (s) return { name: s.name, about: programAndAccount(s, room.profileLabel(s.profile)), closed: s.closed };
    }
    return null;
  },
};

/** The sessions that run now, with their projects. */
export const dayTakers = () =>
  room.projects.flatMap((p) => p.sessions.filter(room.takesText).map((s) => ({ id: `${s.id}`, project: p.id, name: s.name, about: p.name })));
