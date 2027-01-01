// The look and the theme of the three trial windows (this one, files and codex), with the small
// switch for them. The colours are those of `project-desk/theme`. No part of the product.
import looks2026 from "../../../../theme/colours-2026.css?inline";
import looksModern from "../../../../theme/colours-modern.css?inline";
import "../../../../theme/letters.css";
import { chooseTheme, onThemeChange, type ThemeChoice } from "../../../../theme/theme.js";
import today from "./today.css?inline";

/** `today` is for the checks and is not offered: the window without a colours file. */
const LOOKS = { modern: looksModern, "2026": looks2026, today };
export type LookName = keyof typeof LOOKS;
const THEMES: Record<ThemeChoice, string> = { system: "Както е Windows", light: "Светла", dark: "Тъмна" };

export interface Choice {
  look: LookName;
  theme: ThemeChoice;
  /** Only the window with a terminal asks about it. */
  darkTerminal: boolean;
}

/** In the storage of this trial window alone: each has a data folder of its own. */
const KEPT = "desk-trial-look";
const choice: Choice = { look: "modern", theme: "system", darkTerminal: false };
try {
  const kept = JSON.parse(localStorage.getItem(KEPT) ?? "{}");
  if (kept.look in LOOKS) choice.look = kept.look;
  if (kept.theme in THEMES) choice.theme = kept.theme;
  choice.darkTerminal = kept.darkTerminal === true;
} catch {
  // What is kept there cannot be read: the window starts as the first time.
}

const colours = document.createElement("style");
const watchers = new Set<(choice: Readonly<Choice>) => void>();
const tell = () => watchers.forEach((w) => w(choice));

function use() {
  colours.textContent = LOOKS[choice.look];
  chooseTheme(choice.theme);
  tell();
}

document.head.append(colours);
use();
// Before anything is drawn. The page tells when that was, for the check.
performance.mark("look");
onThemeChange(tell);

/** Calls at once, and again when the look, the theme or the mode of Windows has changed. */
export function onLook(watcher: (choice: Readonly<Choice>) => void) {
  watchers.add(watcher);
  watcher(choice);
}

function change(what: Partial<Choice>) {
  Object.assign(choice, what);
  localStorage.setItem(KEPT, JSON.stringify(choice));
  use();
}

function list<T extends string>(id: string, label: string, all: [T, string][], now: T, chosen: (value: T) => void) {
  const holder = document.createElement("label");
  const select = document.createElement("select");
  select.id = id;
  select.append(...all.map(([value, title]) => new Option(title, value, false, value === now)));
  select.onchange = () => chosen(select.value as T);
  holder.append(`${label} `, select);
  return holder;
}

/** Puts the switch into this place of the page. */
export function lookSwitch(place: HTMLElement, withTerminal = false) {
  place.append(
    list("look", "Облик:", [["modern", "Modern"], ["2026", "2026"]], choice.look, (look) => change({ look })),
    list("theme", "Тема:", Object.entries(THEMES) as [ThemeChoice, string][], choice.theme, (theme) => change({ theme })),
  );
  if (!withTerminal) return;
  const holder = document.createElement("label");
  const box = document.createElement("input");
  Object.assign(box, { type: "checkbox", id: "dark-terminal", checked: choice.darkTerminal });
  box.onchange = () => change({ darkTerminal: box.checked });
  holder.append(box, " Терминалът остава тъмен");
  place.append(holder);
}
