// The commands of the Rust side (bridge/src/lib.rs), with their types.
import { Channel, invoke } from "@tauri-apps/api/core";

export type Standing = {
  state: "alive" | "ended" | "unknown";
  /** The exit code, when it has ended. */
  code: number | null;
  /** How many processes run: the program and what it started. */
  running: number | null;
};

/** Bytes for the screen, or how the program stands after its end. */
type Message = ArrayBuffer | Standing;

const ask = <T = void>(command: string, given: Record<string, unknown>) =>
  invoke<T>(`plugin:desk-terminal|${command}`, given);

export function open(name: string, columns: number, rows: number, take: (message: Message) => void) {
  const output = new Channel<Message>();
  output.onmessage = take;
  return ask<number>("open", { name, columns, rows, output });
}

export const processed = (id: number) => ask("processed", { id });
export const write = (id: number, text: string) => ask("write", { id, text });
export const resize = (id: number, columns: number, rows: number) => ask("resize", { id, columns, rows });
export const interrupt = (id: number) => ask("interrupt", { id });
export const end = (id: number) => ask("end", { id });
export const state = (id: number) => ask<Standing>("state", { id });
export const close = (id: number) => ask("close", { id });

/** The text of a place from before. `at` is when it was kept, in milliseconds since 1970;
 * `cut` says that its oldest lines were left out. */
export type Kept = { at: number; cut: boolean; text: string };

/** Whether it was written: `false` when the window does not keep this place. */
export const keep = (place: string, text: string, cut: boolean) => ask<boolean>("keep", { place, text, cut });
export const kept = (place: string) => ask<Kept | null>("kept", { place });
export const forget = (place: string) => ask("forget", { place });

/** Writes a picture into a new file and gives its whole path. */
export const keepPicture = (place: string, picture: ArrayBuffer) =>
  invoke<string>("plugin:desk-terminal|keep_picture", picture, { headers: { place: encodeURIComponent(place) } });
/** A file in the folder of the terminal. `at` says which of the paths it is; `path` goes from the
 * folder, with `/`; `whole` goes from the root of the disk. */
export type FoundFile = { at: number; path: string; whole: string };
/** The first of these paths that is one. */
export const findInFolder = (id: number, paths: string[]) => ask<FoundFile | null>("find_in_folder", { id, paths });
export const forgetPictures = (place: string) => ask("forget_pictures", { place });
