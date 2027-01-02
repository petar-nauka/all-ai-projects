// A press on what a board names: an address of the web, a file of the project or one from elsewhere.
import { invoke } from "@tauri-apps/api/core";
import { openAddress } from "../desk";
import { openIdeasFile } from "../ideas.svelte";
import { isOther, isWeb, type NoCopy } from "./board";
import { T } from "./words";

/** Why a file is not shown, in words. `path` as the board names it. */
export const whyNot = (fault: NoCopy, path: string): string => T.no[fault.kind](fault.kind === "keys" ? path.split(/[\\/]/).pop()! : path);

/** What the press does, for the hint over it. Null for what this program does not open. */
export const opens = (to: string): string | null => (isOther(to) ? null : isWeb(to) ? T.opens(to.trim()) : T.opensFile(to));

/** Answers with why it did not, or with nothing. Nothing that is named here is started. */
export async function openFrom(project: number, to: string): Promise<string> {
  try {
    if (isWeb(to)) await openAddress(to.trim());
    else {
      // One of the project opens in the editor; any other is only shown in Explorer.
      const inside = await invoke<string | null>("open_from_board", { project, path: to });
      if (inside) await openIdeasFile(project, inside);
    }
    return "";
  } catch (e) {
    const fault = e as NoCopy | null;
    return fault && typeof fault === "object" && "kind" in fault && fault.kind in T.no ? whyNot(fault, to) : String(e);
  }
}
