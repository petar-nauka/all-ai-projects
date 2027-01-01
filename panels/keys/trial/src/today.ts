// What the trial window shows beside the list of the program itself.
import { COMMANDS } from "../../src/commands";
import type { Command } from "../../src/keys";

/** The panels that the trial window can stand the keyboard in, for its choice. */
export const PANELS = [...new Map(COMMANDS.flatMap(({ where }) => (typeof where === "string" ? [] : [[where.panel, where] as const]))).values()];

/** As a newer program might have it: one command is gone, and a new one begins with a key that
 * the user may have given to „Нова сесия“ meanwhile. Made up. */
export const NEWER: Command[] = [
  { id: "window.table", words: "Обща маса (измислена нова команда)", group: "Прозорец", first: "Ctrl+Shift+KeyG", where: "everywhere" },
  ...COMMANDS.filter((c) => c.id !== "sessions.menu"),
];
