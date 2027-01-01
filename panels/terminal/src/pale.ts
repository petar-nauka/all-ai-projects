// The pale text of a terminal ("dim"). xterm.js gives it half the colour of the letters, and the
// least contrast that it is asked for counts only by half for it. On a light ground that is hard
// to read. Here is the colour that is still paler than the usual one, and is read.
import type { ITheme } from "@xterm/xterm";

type Colour = [number, number, number];
const COLOURS = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"] as const;
const BRIGHT = ["brightBlack", "brightRed", "brightGreen", "brightYellow", "brightBlue", "brightMagenta", "brightCyan", "brightWhite"] as const;

const read = (hex: string | undefined): Colour | null => {
  const found = /^#([\da-f]{2})([\da-f]{2})([\da-f]{2})/i.exec(hex ?? "");
  return found && [parseInt(found[1]!, 16), parseInt(found[2]!, 16), parseInt(found[3]!, 16)];
};
const mix = (a: Colour, b: Colour, part: number) => a.map((n, i) => Math.round(n * part + b[i]! * (1 - part))) as Colour;
const light = (colour: Colour) => {
  const [r, g, b] = colour.map((n) => n / 255).map((n) => (n <= 0.04045 ? n / 12.92 : ((n + 0.055) / 1.055) ** 2.4)) as Colour;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const contrast = (a: Colour, b: Colour) => {
  const [x, y] = [light(a), light(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
};

/** Whether this ground is dark. */
export const isDark = (ground: string) => light(read(ground) ?? [0, 0, 0]) < 0.18;

/** Half of the colour, as xterm.js has it, and more of it until it is read on this ground. A
 * colour that is itself not read goes on towards black or white. */
export function pale(colour: string, ground: string, least: number): string | null {
  const [from, on] = [read(colour), read(ground)];
  if (!from || !on) return null;
  const end: Colour = isDark(ground) ? [255, 255, 255] : [0, 0, 0];
  let now = from;
  for (let step = 0; step <= 40; step++) {
    now = step <= 20 ? mix(from, on, 0.5 + step / 40) : mix(end, from, (step - 20) / 20);
    if (contrast(now, on) >= least) break;
  }
  return `rgb(${now.join(" ")})`;
}

/** The rules for one terminal: for the letters and for the 16 colours. A letter on a ground of
 * its own is left to xterm.js. Where a program gave the colour itself, or xterm.js corrected one,
 * the colour is on the letter: it keeps its hue and is made as strong as it must be. */
export function paleRules(at: string, theme: ITheme, least: number): string {
  const { background, foreground } = theme;
  if (!background) return "";
  const one = (of: string, colour: string | undefined) => {
    const now = colour && pale(colour, background, least);
    return now ? `${at} .xterm-dim${of}:not([class*="xterm-bg-"],[style*="background"]){color:${now}!important}` : "";
  };
  const strength = isDark(background) ? "max(l, 0.68)" : "min(l, 0.5)";
  return [
    `${at} .xterm-dim[style*="color"]:not([class*="xterm-bg-"],[style*="background"]){-webkit-text-fill-color:oklch(from currentColor ${strength} c h)}`,
    one(':not([class*="xterm-fg-"],[style*="color"])', foreground),
    ...[...COLOURS, ...BRIGHT].map((name, n) => one(`.xterm-fg-${n}`, theme[name])),
  ].join("\n");
}
