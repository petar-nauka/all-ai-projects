// The ideas in the window: what src-tauri/src/ideas.rs answers, and the ways from an idea to a
// session, to a task and to its file. The page and the field are in project-desk/panels/ideas.
import { invoke } from "@tauri-apps/api/core";
import { type Bridge, IdeasDesk } from "../../../panels/ideas/src";
import { programAndAccount } from "./desk";
import { proposalFrom } from "./ideaTask";
import { room } from "./room.svelte";
import { form, placeOf, showProposal, troubleWords } from "./tasks";
import { W } from "./words";

/** Whether the file is open here with a text that is not saved. Rust knows it later, by the draft. */
const unsaved = (project: number, file = ideas.kept.files[project] ?? "") =>
  room.unsaved.some((one) => one.project.id === project && one.doc.path.toLowerCase() === file.toLowerCase());

const bridge: Bridge = {
  kept: () => invoke("kept_ideas"),
  add: (project, at, text, typed) => invoke("add_idea", { project, at, text, typed }),
  toFile: (project, only) => invoke("ideas_to_file", { project, only, unsaved: unsaved(project) }),
  keepDraft: (draft) => invoke("keep_idea_draft", { draft }),
  inFile: (project) => invoke("ideas_in_file", { project }),
  choose: (project, title) => invoke("choose_ideas_file", { project, title }),
  keepIn: (project, file, fresh) => invoke("keep_ideas_in", { project, file, fresh, unsaved: unsaved(project, file) }),
  keepHere: (project) => invoke("keep_ideas_here", { project }),
  rewrite: (number, text) => invoke("rewrite_idea", { number, text }),
  giveTo: (number, project) => invoke("give_idea_to", { number, project }),
  remove: (number) => invoke("remove_idea", { number }),
  removeFromFile: (project, item) => invoke("remove_idea_from_file", { project, item, unsaved: unsaved(project) }),
  putAside: () => invoke("put_ideas_aside"),
};

export const ideas = new IdeasDesk(bridge);

/** The sessions that run now, of a project or of all of them. */
export const takers = (project: number | null) =>
  room.projects
    .filter((p) => project === null || p.id === project)
    .flatMap((p) =>
      p.sessions
        .filter(room.takesText)
        .map((s) => ({ id: `${s.id}`, name: s.name, about: project === null ? p.name : programAndAccount(s, room.profileLabel(s.profile)) })),
    );

/** For which idea he was told that a second press takes away the proposal that is there. */
let sure = "";

/** Answers with why it did not, or with nothing. Only his „Одобри“ makes a task of it. */
export async function toTask(project: number, text: string): Promise<string> {
  const no = room.noTasks(project);
  if (no) return no;
  const { shown } = placeOf(project);
  if (sure !== text && shown?.drafts.length && (shown.changed || shown.drafts.some((d) => d.session !== null))) {
    sure = text;
    return W.take.replaces;
  }
  sure = "";
  room.show(project);
  room.showTasks(project);
  return showProposal(project, proposalFrom(text, form())).then(() => "", troubleWords);
}

export async function openIdeasFile(project: number, file: string) {
  room.show(project);
  await room.openFiles(project);
  const docs = room.files.get(project)?.files.docs;
  if (!docs) return;
  void docs.open(file);
  room.showEditor(project);
}
