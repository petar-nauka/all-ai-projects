// The forms of the buttons come with the panel: it asks no window for them.
import "../../../theme/controls.css";

export { saved } from "./bridge";
export { default as TasksPanel } from "./TasksPanel.svelte";
export type { HandOver, Host, Where } from "./tasks.svelte";
export { showAnswer, showProposal, showTask } from "./tasks.svelte";
