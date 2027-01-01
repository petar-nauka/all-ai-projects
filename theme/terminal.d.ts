/** The fields of the theme of xterm.js that the names --term-… fill. All are fields of its ITheme. */
export interface TerminalTheme {
  background?: string;
  foreground?: string;
  cursor?: string;
  cursorAccent?: string;
  selectionBackground?: string;
  selectionInactiveBackground?: string;
  black?: string;
  red?: string;
  green?: string;
  yellow?: string;
  blue?: string;
  magenta?: string;
  cyan?: string;
  white?: string;
  brightBlack?: string;
  brightRed?: string;
  brightGreen?: string;
  brightYellow?: string;
  brightBlue?: string;
  brightMagenta?: string;
  brightCyan?: string;
  brightWhite?: string;
}

/**
 * The theme for xterm.js as the colours are at an element. An element that is not in the page
 * yet has no colours: the <html> element is asked then. Empty if the CSS file is not loaded.
 */
export function terminalTheme(element?: Element): TerminalTheme;

/** The least contrast that xterm.js should hold, as the terminal of VS Code does. */
export const TERMINAL_CONTRAST: 4.5;
