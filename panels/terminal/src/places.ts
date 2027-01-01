import * as bridge from "./bridge";
import { allTurns, inTurn } from "./kept";
import { hearDrops } from "./pictures";
import { type Pasted, Screen } from "./screen.svelte";
import type { Touched } from "./touch";

const places = new Map<string, Screen>();

/** The terminal of this place; a new one if there is none yet. */
export function terminalAt(place: string, program: string) {
  hearDrops(dropAt);
  let screen = places.get(place);
  if (!screen) places.set(place, (screen = new Screen(program, place)));
  return screen;
}

/** Files from Windows, dropped at this place of the page: for the terminal there, if any. */
function dropAt(paths: string[], x: number, y: number) {
  const under = document.elementFromPoint(x, y);
  [...places.values()].find((screen) => screen.has(under))?.drop(paths);
}

/** Ends the program of this place, with everything it started, and forgets its screen. The text
 * stays on the disk, for the next time, until `forget(place)`. */
export function closeTerminal(place: string) {
  places.get(place)?.close();
  places.delete(place);
}

/** Writes the text of every terminal that has changed, also of those just closed. For a window
 * that is about to close. The answer names the places whose text could not be written. */
export async function keepTerminals(): Promise<string[]> {
  const all = [...places].map(async ([place, screen]) => ((await screen.keep()) ? [] : [place]));
  const lost = await Promise.all(all);
  await allTurns();
  return lost.flat();
}

/** Removes the kept text of this place. A terminal that is still open here is kept again when
 * its program writes more; close it first, or show it with `keep={false}`. */
export const forget = (place: string): Promise<void> => inTurn(place, () => bridge.forget(place));

/** Removes all the pictures that were pasted into the terminal of this place. A program that has
 * only the path of one cannot open it after that. Files that were dropped there stay. */
export const forgetPictures = (place: string): Promise<void> => bridge.forgetPictures(place);

/** The last lines of this place, at most as many as `count`, as text: what marking them would
 * give, with a line that the terminal wrapped joined again and `\r\n` between two lines. Also
 * while its panel is hidden, and after its program has ended. Empty when there is no terminal. */
export async function lastLines(place: string, count: number): Promise<string> {
  return (await places.get(place)?.lines(count)) ?? "";
}

/** Puts a text into the program of this place as a paste, and presses no Enter. When the program
 * has not said that it understands a paste, nothing is done: each line would run by itself. */
export async function pasteInto(place: string, text: string): Promise<Pasted> {
  return (await places.get(place)?.put(text)) ?? "notRunning";
}

/** What was typed or pasted in this place, counted; nothing where there is no terminal. */
export const touchedAt = (place: string): Touched | undefined => places.get(place)?.touched();

/** Presses Enter in this place, and says whether there was a program to get it. Whatever is asked there takes
 * it for an answer: only for a window that knows that nothing is. */
export const pressEnter = (place: string): boolean => places.get(place)?.enter() ?? false;
