// A second Claude Code, or a second Codex, in the group of a session. When it is the one that runs the background
// sessions of an account, they end with this session: so it is said before each stop, and nothing is kept from him.
import { secondPrograms } from "./desk";
import { NAMES } from "./stops";
import { W } from "./words";

/** A stop is not held for longer than this by the question. In milliseconds. */
const LONGEST = 1000;

/** By place, the name of the program. Null when Windows did not say in time. */
export async function seconds(): Promise<Map<string, string> | null> {
  const late = new Promise<null>((r) => setTimeout(r, LONGEST, null));
  const all = await Promise.race([secondPrograms(), late]).catch(() => null);
  return all && new Map(all.map((one) => [one.place, one.client ? NAMES[one.client] : W.processes.stays.program]));
}

/** What is said of one place before it is stopped; empty when there is nothing to say. That it is not known is
 * said too. */
export async function warningOf(place: string): Promise<string> {
  const all = await seconds();
  if (!all) return W.secondNotKnown;
  const name = all.get(place);
  return name ? W.secondStops(name) : "";
}
