// The copy of OpenCode that the program keeps for itself (src-tauri/src/own_opencode.rs).
import { invoke } from "@tauri-apps/api/core";
import { number } from "desk-words";

/** Sizes in bytes. `got` is there while it comes. */
export interface OwnOpenCode {
  version: string;
  here: boolean;
  place: string;
  packed: number;
  unpacked: number;
  got: number | null;
  failed: "notReached" | "anotherFile" | "inUse" | "disk" | null;
}

/** Asks nobody outside the computer. */
export const ownOpenCode = () => invoke<OwnOpenCode>("own_opencode");
/** Only at a press of „Изтегли“. */
export const fetchOwnOpenCode = () => invoke<OwnOpenCode>("fetch_own_opencode");
export const stopOwnOpenCode = () => invoke<OwnOpenCode>("stop_own_opencode");
export const removeOwnOpenCode = () => invoke<OwnOpenCode>("remove_own_opencode");

/** In whole megabytes, of a million bytes each, as npm counts them. */
export const megabytes = (bytes: number) => number(Math.floor(bytes / 1e6));
