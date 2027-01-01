// The keys of the window. What the user changed is kept by src-tauri/src/keys.rs, which gives it to the
// page before anything is drawn. Everybody asks `inForce` which command a press means and how a key
// is told; only a conversation, which is reached through a link, is given the same answers here.
import { invoke } from "@tauri-apps/api/core";
import { talkKeys } from "desk-talk/keys";
import { inForce } from "../../../panels/keys/src/force.svelte";
import type { Changes } from "../../../panels/keys/src/keys";

declare global {
  interface Window {
    deskKeys?: { changes: Changes; broken: string | null };
  }
}

class KeptKeys {
  /** Why what was kept does not open. The first keys are in force then, and it is not written over. */
  broken = $state(window.deskKeys?.broken ?? "");

  /** What it throws is said on the page, and the old keys stay. */
  keep = async (changes: Changes) => {
    await invoke("keep_keys", { changes });
    inForce.use(changes);
  };

  putAside = async () => {
    inForce.use(await invoke<Changes>("put_keys_aside"));
    this.broken = "";
  };
}

export const keptKeys = new KeptKeys();

/** Once, before the page is mounted. */
export function beginKeys() {
  inForce.use(window.deskKeys?.changes);
  talkKeys.use({
    find: (e) => inForce.find(e, "talk"),
    shown: (id) => inForce.keys.shown(id),
    aria: (id) => inForce.keys.aria(id),
  });
}
