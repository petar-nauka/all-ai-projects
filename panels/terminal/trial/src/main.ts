import { mount } from "svelte";
import { terminalLook } from "desk-terminal-panel";
import { TERMINAL_CONTRAST, terminalTheme } from "../../../../theme/terminal.js";
// The forms of the buttons: the panel leaves them to its window.
import "../../../../theme/controls.css";
import { onLook } from "./look";
import "./trial.css";
import Trial from "./Trial.svelte";

/** A place that is dark in every theme: a terminal that stays dark takes its colours from there. */
const dark = document.createElement("div");
dark.style.cssText = "display: none; color-scheme: dark";
document.body.append(dark);

onLook(({ look, darkTerminal }) => {
  // Without a colours file the panel is not told of any look, as a window that does not know of it.
  if (look === "today") return;
  terminalLook({ theme: (place) => terminalTheme(darkTerminal ? dark : place), contrast: TERMINAL_CONTRAST });
});

mount(Trial, { target: document.getElementById("app")! });
