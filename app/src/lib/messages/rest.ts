// A pause that lasts as long when nobody sees the window: there the browser slows its own clock down.
import { invoke } from "@tauri-apps/api/core";

/** At most five seconds. */
export const rest = (ms: number): Promise<void> => invoke<void>("message_beat", { ms: Math.ceil(ms) }).catch(() => new Promise((done) => setTimeout(done, ms)));
