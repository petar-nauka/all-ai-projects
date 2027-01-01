// The forms of the buttons come with the part: it asks no window for them.
import "../../../theme/controls.css";

export { default as SecretQuestions } from "./Corner.svelte";
export { default as HelperPage } from "./HelperPage.svelte";
export { default as HelpersToday } from "./HelpersToday.svelte";
export { default as SecretUsesPage } from "./UsesPage.svelte";
export { default as ServersPage } from "./ServersPage.svelte";
export { S as serverWords } from "./serverWords";
/** What waits and runs now, for the question at closing. `begin` is called by the two above. */
export { told as secretUses } from "./now.svelte";
/** He has read what was told of a session. */
export { dismiss as readNote } from "./bridge";
/** The task that he writes himself for a helper, by project. */
export { ownOf } from "./own.svelte";
export { H as helperWords } from "./helperWords";
export { andWords } from "./words";
