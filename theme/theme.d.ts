/** The three ways to choose the look. */
export type ThemeChoice = "system" | "light" | "dark";

/** Sets the choice. "system" follows Windows. */
export function chooseTheme(choice: ThemeChoice, root?: HTMLElement): void;

/** The choice as it is set now. */
export function chosenTheme(root?: HTMLElement): ThemeChoice;

/** Whether the place of an element is light or dark right now. The element must be in the page. */
export function shownTheme(element?: Element): "light" | "dark";

/** Calls back when the look may have changed. Returns a function that stops the watching. */
export function onThemeChange(callback: () => void, root?: HTMLElement): () => void;
