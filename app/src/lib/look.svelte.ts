// How the window looks: which of the nine looks, light or dark, whether the terminals follow, and
// which of the three forms of the buttons, until the user has named one. The colours and the forms
// are in `project-desk/theme`; the choice is kept by the Rust side, which gives it to the page
// before anything is drawn: see src-tauri/src/look.rs.
import { invoke } from "@tauri-apps/api/core";
import { terminalLetters, terminalLook } from "desk-terminal-panel";
import { filesLetters } from "../../../panels/files/src";
import of2026 from "../../../theme/colours-2026.css?inline";
import modern from "../../../theme/colours-modern.css?inline";
import colourIslandsColours from "../../../theme/looks/colours-colour-islands.css?inline";
import consoleColours from "../../../theme/looks/colours-console.css?inline";
import glassColours from "../../../theme/looks/colours-glass.css?inline";
import islandsColours from "../../../theme/looks/colours-islands.css?inline";
import projectColours from "../../../theme/looks/colours-project.css?inline";
import thinLineColours from "../../../theme/looks/colours-thin-line.css?inline";
import warmPaperColours from "../../../theme/looks/colours-warm-paper.css?inline";
import colourIslandsForms from "../../../theme/looks/forms-colour-islands.css?inline";
import consoleForms from "../../../theme/looks/forms-console.css?inline";
import glassForms from "../../../theme/looks/forms-glass.css?inline";
import islandsForms from "../../../theme/looks/forms-islands.css?inline";
import projectForms from "../../../theme/looks/forms-project.css?inline";
import thinLineForms from "../../../theme/looks/forms-thin-line.css?inline";
import warmPaperForms from "../../../theme/looks/forms-warm-paper.css?inline";
import { TERMINAL_CONTRAST, terminalTheme } from "../../../theme/terminal.js";
import type { Language } from "../../../words/both.ts";
import { speak } from "../../../words/language.svelte.ts";
import { chooseTheme, onThemeChange, type ThemeChoice } from "../../../theme/theme.js";

/** The two that were there have the forms of theme/looks/forms.css, which is always loaded. The
 * other seven change it by a file of their own. */
const LOOKS = {
  modern,
  "2026": of2026,
  islands: islandsColours + islandsForms,
  "thin-line": thinLineColours + thinLineForms,
  "warm-paper": warmPaperColours + warmPaperForms,
  project: projectColours + projectForms,
  glass: glassColours + glassForms,
  console: consoleColours + consoleForms,
  "colour-islands": colourIslandsColours + colourIslandsForms,
};

/** What a look gives the panels: a file for each panel, written by the maker of that panel. They are
 * found by this pattern, so a file that is new is in force with no line here. The two that were
 * there have none, and a panel then draws its own second values. */
const PANELS = import.meta.glob<string>("../../../theme/looks/panels/*/*.css", { query: "?inline", import: "default", eager: true });

/** The whole of a look: its colours, the forms of the window, and after them those of the panels. */
const sheetOf = (colours: keyof typeof LOOKS) =>
  [LOOKS[colours], ...Object.keys(PANELS).filter((path) => path.endsWith(`/${colours}.css`)).map((path) => PANELS[path])].join("\n");

export interface Appearance {
  /** The look: its colours, and its forms where it has its own. */
  colours: keyof typeof LOOKS;
  theme: ThemeChoice;
  /** Of the terminals while the window is light. */
  terminals: "follow" | "dark";
  /** The variants of theme/controls.css. */
  forms: "lined" | "plain" | "compact";
  language: Language;
  /** How much larger the letters are than the look gives, in halves of a point; less than 0: smaller. */
  lettersInTerminal: number;
  lettersInFiles: number;
}

declare global {
  interface Window {
    deskAppearance?: Appearance;
  }
}

export const look: Appearance = $state(window.deskAppearance ?? { colours: "modern", theme: "system", terminals: "follow", forms: "plain", language: "bg", lettersInTerminal: 0, lettersInFiles: 0 });

/** What the window counts with: the room between two places, in points. */
export const sizes = $state({ between: 7 });

/** The colour of a project, from 1 to 10. It comes from the number that the database gave the
 * project when it was added, so it is the same at every start, and no other project gets that
 * number again. Orange, red and ochre are near the colours of the states and come last. */
const ORDER = [1, 2, 3, 4, 6, 8, 9, 10, 5, 7];
export const colourNumber = (project: number): number => ORDER[(project - 1) % ORDER.length]!;

/** What the chip of a project shows. */
export const firstLetter = (name: string): string => [...name.trim()][0]?.toLocaleUpperCase("bg") ?? "";

/** Some looks take the colour of the project in front for the whole window; nothing when there is none. */
export function frontColour(project: number | undefined) {
  const { dataset } = document.documentElement;
  if (project === undefined) delete dataset.projectColour;
  else dataset.projectColour = `${colourNumber(project)}`;
}

const sheet = document.createElement("style");
/** A place that is dark in every theme: terminals that stay dark take their colours from it. */
const dark = document.createElement("div");
dark.style.cssText = "display: none; color-scheme: dark";

const tellTerminals = () =>
  terminalLook({ theme: (place) => terminalTheme(look.terminals === "dark" ? dark : place), contrast: TERMINAL_CONTRAST });

function show() {
  if (sheet.dataset.colours !== look.colours) {
    sheet.dataset.colours = look.colours;
    sheet.textContent = sheetOf(look.colours);
    const between = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--f-between"));
    if (!Number.isNaN(between)) sizes.between = between;
  }
  document.documentElement.dataset.forms = look.forms;
  speak(look.language);
  chooseTheme(look.theme);
}

/** Once, before the page is mounted. */
export function beginLook() {
  document.head.append(sheet);
  document.body.append(dark);
  show();
  terminalLetters(look.lettersInTerminal / 2);
  filesLetters(look.lettersInFiles / 2);
  tellTerminals();
  // Windows changed between light and dark, or the choice did.
  onThemeChange(tellTerminals);
  performance.mark("look");
}

/** In force at once. Answers with why it is not kept for the next start, or with nothing. */
export async function chooseLook(what: Partial<Appearance>): Promise<string> {
  Object.assign(look, what);
  show();
  // It draws by itself and has the colours as values. A change of the theme is heard above.
  if (what.colours || what.terminals) tellTerminals();
  try {
    await invoke("set_appearance", { appearance: $state.snapshot(look) });
    return "";
  } catch (e) {
    return String(e);
  }
}

/** From 10 to 32 points, when the look gives 14. */
const [LEAST, MOST] = [-8, 36];
let keeping = false;
let changed = false;

/** One press of a key: half a point up or down, or with 0 the size of the look. In force at once. */
export function changeLetters(where: "lettersInTerminal" | "lettersInFiles", by: 1 | -1 | 0) {
  const now = by && Math.max(LEAST, Math.min(MOST, look[where] + by));
  if (now === look[where]) return;
  look[where] = now;
  if (where === "lettersInFiles") filesLetters(now / 2);
  else {
    terminalLetters(now / 2);
    tellTerminals();
  }
  changed = true;
  void keepLetters();
}

/** One at a time and the last one last, also while the key is held down. */
async function keepLetters() {
  if (keeping) return;
  keeping = true;
  while (changed) {
    changed = false;
    // What is not kept is in force until the end of the program.
    await invoke("set_appearance", { appearance: $state.snapshot(look) }).catch(() => {});
  }
  keeping = false;
}
