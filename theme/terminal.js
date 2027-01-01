// The colours of the terminal, in the form that xterm.js takes as its `theme`.
//
// xterm.js draws by itself and wants values, not names. The values are written once, in the
// CSS file, as the names --term-…; this reads them as they are at one element. So the terminal
// is light where its place is light and dark where it is dark, and a terminal that should
// stay dark needs only "color-scheme: dark" on its element.

/** A field of the theme of xterm.js, and the name that holds its colour. */
const NAMES = {
  background: "term-page",
  foreground: "term-text",
  cursor: "term-cursor",
  cursorAccent: "term-on-cursor",
  selectionBackground: "term-marked",
  selectionInactiveBackground: "term-marked-idle",
  black: "term-black",
  red: "term-red",
  green: "term-green",
  yellow: "term-yellow",
  blue: "term-blue",
  magenta: "term-magenta",
  cyan: "term-cyan",
  white: "term-white",
  brightBlack: "term-bright-black",
  brightRed: "term-bright-red",
  brightGreen: "term-bright-green",
  brightYellow: "term-bright-yellow",
  brightBlue: "term-bright-blue",
  brightMagenta: "term-bright-magenta",
  brightCyan: "term-bright-cyan",
  brightWhite: "term-bright-white",
};

/** "rgb(12, 34, 56)" or "rgba(12, 34, 56, 0.5)", as a browser gives a colour, to "#0c2238" or "#0c223880". */
function hex(colour) {
  const found = /^rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)(?:[\s,/]+([\d.]+))?\s*\)$/.exec(colour);
  if (!found) return colour;
  const two = (n) => Math.round(n).toString(16).padStart(2, "0");
  const alpha = found[4] === undefined ? 1 : Number(found[4]);
  return `#${two(found[1])}${two(found[2])}${two(found[3])}${alpha < 1 ? two(alpha * 255) : ""}`;
}

/**
 * The theme for xterm.js as the colours are at an element: `new Terminal({ theme: terminalTheme(element) })`,
 * and after a change of the look `terminal.options.theme = terminalTheme(element)`.
 *
 * An element that is not in the page yet has no colours: the <html> element is asked then.
 * If the CSS file with the names is not loaded, the answer is empty and xterm.js keeps its own colours.
 *
 * @param {Element} [element] where the terminal is shown
 * @returns {Record<string, string>} the fields of ITheme of xterm.js
 */
export function terminalTheme(element = document.documentElement) {
  const place = element.isConnected ? element : document.documentElement;
  if (!getComputedStyle(place).getPropertyValue(`--${NAMES.background}`).trim()) {
    console.warn("terminalTheme: the names of the colours are not loaded; xterm.js keeps its own.");
    return {};
  }
  const probe = document.createElement("span");
  probe.style.display = "none";
  place.append(probe);
  const seen = getComputedStyle(probe);
  const theme = {};
  for (const [field, name] of Object.entries(NAMES)) {
    probe.style.color = `var(--${name})`;
    theme[field] = hex(seen.color);
  }
  probe.remove();
  return theme;
}

/**
 * The least contrast that xterm.js should hold between a letter and its ground, as the
 * terminal of VS Code does: `new Terminal({ minimumContrastRatio: TERMINAL_CONTRAST })`.
 * Without it some of the 16 colours are faint, most of all in the light look.
 */
export const TERMINAL_CONTRAST = 4.5;
