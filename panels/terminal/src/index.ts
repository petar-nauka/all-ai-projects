export { default as TerminalPanel } from "./TerminalPanel.svelte";
export { closeTerminal, forget, forgetPictures, keepTerminals, lastLines, pasteInto, pressEnter, terminalAt, touchedAt } from "./places";
export { terminalLetters } from "./letters";
export { terminalLook } from "./screen.svelte";
/** What the window draws on a button that is a sign alone. */
export type { SignName, Signs } from "./Sign.svelte";
export type { Earlier, Keeping, Look, Pasted } from "./screen.svelte";
export type { Touched } from "./touch";
export type { OpenFile } from "./under";
