// Whether there is a newer version, as src-tauri/src/newer.rs says it. The page asks nobody but Rust.
import { invoke } from "@tauri-apps/api/core";
import { language } from "../../../words/both.ts";
import { N } from "./newerWords";

export interface Stands {
  /** Null until the user has answered. */
  lets: boolean | null;
  /** Whether npm may be asked for the newest OpenCode. Null with a „Да“ from before the question named npm. */
  npm: boolean | null;
  /** A version of OpenCode that is newer than the one that was tried here. */
  opencode: string | null;
  own: string;
  newer: { version: string; news: { bg: string | null; en: string | null }; hidden: boolean } | null;
  /** How the last request ended, and when there was an answer last, in milliseconds since 1970. */
  end: "told" | "noNetwork" | "tooOften" | "strange" | null;
  told: number | null;
}
const FAULTS = ["notKept", "notOpened"] as const;
type Fault = (typeof FAULTS)[number] | "failed";

export class Newer {
  /** Null while it is not known, and when this program has nobody to ask: then nothing is shown. */
  stands = $state.raw<Stands | null>(null);
  checking = $state(false);
  /** What the last press could not do. */
  fault = $state<Fault | null>(null);
  /** The last press was „Провери сега“: only then a failure is told. */
  pressed = $state(false);

  begin = () => {
    const read = () => invoke<Stands | null>("newer_stands").then((now) => (this.stands = now), () => {});
    window.addEventListener("desk-newer", read);
    void read();
    return () => window.removeEventListener("desk-newer", read);
  };

  choose = (lets: boolean) => {
    this.pressed = false;
    return this.#ask("newer_choose", { lets });
  };
  chooseNpm = (lets: boolean) => this.#ask("newer_choose_npm", { lets });
  hide = () => this.#ask("newer_hide");
  check = async () => {
    if (this.checking) return;
    this.checking = true;
    await this.#ask("newer_check");
    this.checking = false;
    this.pressed = true;
  };
  open = async () => {
    this.fault = null;
    await invoke("newer_open").catch(this.#failed);
  };

  async #ask(what: string, more: Record<string, unknown> = {}) {
    this.fault = null;
    await invoke<Stands>(what, more).then((now) => (this.stands = now), this.#failed);
  }
  #failed = (why: unknown) => void (this.fault = FAULTS.find((one) => one === why) ?? "failed");
}

/** One for the window. */
export const newer = new Newer();

/** What is new, in the language of now; nothing when whoever made the version wrote nothing in it. */
export const newsOf = (stands: Stands) => stands.newer?.news[language()] ?? null;

/** What „Диагностика“ says of the last check. A failure is said only to who has pressed. */
export function lastCheck(stands: Stands, pressed: boolean, time: (at: number) => string): string {
  if (pressed && stands.end === "noNetwork") return N.noNetwork;
  if (pressed && (stands.end === "strange" || stands.end === "tooOften")) return N.strange;
  if (stands.told === null) return N.never;
  return stands.newer ? N.checked(time(stands.told)) : N.last(time(stands.told));
}
