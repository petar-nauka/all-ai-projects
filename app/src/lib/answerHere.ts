// A permission answered from „Общ преглед“: the form of src-tauri/src/answer.rs.
import { invoke } from "@tauri-apps/api/core";

/** `Glance` of panels/talk/core/src/glance.rs, whole as it was read. It goes back with the press. */
export type Seen = {
  talk: number;
  number: number;
  kind: "command" | "files";
  command: string | null;
  files: string[];
  others: number;
  folder: string | null;
  reason: string | null;
  helper: boolean;
  behind: number;
  ends: boolean;
  why: "long" | "warns" | "more" | null;
};
export type OnRow = { who: string; may: boolean; seen: Seen };

export const answerHere = (session: number, seen: Seen, allows: boolean) => invoke<void>("answer_here", { session, seen, allows });
