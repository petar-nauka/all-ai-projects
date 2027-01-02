// The window reaches this panel through a link, from where no path leads to `project-desk/theme`.
// So the window itself loads `theme/controls.css`, and the trial window in its `main.ts`.
export { default as Diagnostic } from "./Diagnostic.svelte";
export { default as NoticesSwitch } from "./NoticesSwitch.svelte";
export { default as OverviewPanel } from "./OverviewPanel.svelte";
export { default as ProjectNumbers } from "./ProjectNumbers.svelte";
export { default as SessionMark } from "./SessionMark.svelte";
export { default as WaitingSessions } from "./WaitingSessions.svelte";
export type { Colour, Mark, Row, Where } from "./bridge";
export { showWaiting } from "./place.svelte";
export { colourOf, numbersOf, projectColour, waitingInAll, whenNoticePressed } from "./picture.svelte";
