// What the line for writing says of a file that is named with „@“ in a conversation with a model of another
// company, before the message goes. Nothing is refused. The list is that of crates/desk-keys-in-files.
import { holdsKeys, inEnv } from "../../../panels/files/src/holdsKeys";
import { HERE } from "./modelPlaces";
import { type Service, W } from "./otherModels";

/** MEASURED with Claude Code 2.1.358: with the rules that such a session gets, `@.env` brings nothing of the
 * file. OpenCode is told not to read it. Of the others it is not known whether they are asked about first. */
export function saidOfNamed(path: string, service: Pick<Service, "name" | "place">): string | null {
  if (inEnv(path)) return W.named.env(path, service.name);
  // A model on his own computer sends nothing away.
  return holdsKeys(path) && service.place !== HERE ? W.named.keys(path, service.name) : null;
}
