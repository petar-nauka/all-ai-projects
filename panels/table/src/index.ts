// The forms of the buttons come with the panel: it asks no window for them.
import "../../../theme/controls.css";

export { default as TablePanel } from "./TablePanel.svelte";
export * as opinions from "./opinions";
export { keepTables, newOpinions } from "./tables.svelte";
export type { Host, Kept, OpinionsHost } from "./tables.svelte";
export type { Stand } from "./words";
