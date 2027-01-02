// The notes on lines in „Промени“, kept by src-tauri/src/change_notes.rs. What a note is and how it goes to a
// session is the matter of the panel.
import { invoke } from "@tauri-apps/api/core";
import { type Note, notesFrom } from "../../../panels/changes/src/notes";
import { ChangeNotes } from "../../../panels/changes/src/notes.svelte";

type Kept = { list: unknown; broken: string | null };

export const changeNotes = new ChangeNotes((list: Note[]) => invoke("keep_change_notes", { list }));

const take = ({ list, broken }: Kept) => changeNotes.take(notesFrom(list), broken ?? "");

/** Once, when the window begins. */
export const beginChangeNotes = () => void invoke<Kept>("change_notes").then(take, (e) => changeNotes.take([], String(e)));

/** Gives a file that does not open another name. */
export const putNotesAside = () => invoke<Kept>("put_change_notes_aside").then(take);
