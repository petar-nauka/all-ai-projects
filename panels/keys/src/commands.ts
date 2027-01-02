// The commands of the program, as they are on 2026-12-30 after „Тайни“. The window takes the list
// from here. `npm test` compares it with every key that the window and the other panels tell or read:
// scripts/commands.test.mjs. Their names are in words.ts, by the id.
import type { Command, Where } from "./keys";
import { C } from "./words.ts";

/** Its words are asked anew each time: they follow the language. */
const only = (panel: string, words: () => string): Where => ({ panel, get words() { return words(); } });
const TABS = only("tabs", () => C.places.tabs);
const TREE = only("tree", () => C.places.tree);
const CHANGES = only("changes", () => C.places.changes);
const PROJECTS = only("projects", () => C.places.projects);
/** A conversation is one place, whichever program it is with: its commands do not share a key. */
const TALK = only("talk", () => C.places.talk);
const CODEX = only("talk", () => C.places.codex);
const LINE = only("talk", () => C.places.line);

type Row = { id: string; group: keyof typeof C.groups; first: string | null; where: Where };
const command = ({ id, group, first, where }: Row, words = () => C.names[id as keyof typeof C.names]): Command => ({
  id,
  get words() {
    return words();
  },
  get group() {
    return C.groups[group];
  },
  first,
  where,
});

export const COMMANDS: Command[] = [
  command({ id: "window.overview", group: "window", first: "Ctrl+Shift+KeyO", where: "everywhere" }),
  command({ id: "window.waiting", group: "window", first: "Ctrl+Shift+KeyJ", where: "everywhere" }),
  command({ id: "window.quick", group: "window", first: "Ctrl+KeyK", where: "outside-terminal" }),
  command({ id: "window.edge", group: "window", first: "Ctrl+Shift+KeyB", where: "everywhere" }),
  command({ id: "window.changes", group: "window", first: "Ctrl+Shift+KeyD", where: "everywhere" }),
  command({ id: "window.secrets", group: "window", first: "Ctrl+Shift+KeyT", where: "everywhere" }),
  command({ id: "window.idea", group: "window", first: "Ctrl+Shift+KeyI", where: "everywhere" }),
  command({ id: "window.question", group: "window", first: "Ctrl+Shift+KeyY", where: "everywhere" }),
  command({ id: "letters.larger", group: "window", first: "Ctrl+Equal", where: "everywhere" }),
  command({ id: "letters.smaller", group: "window", first: "Ctrl+Minus", where: "everywhere" }),
  command({ id: "letters.first", group: "window", first: "Ctrl+Digit0", where: "everywhere" }),
  command({ id: "tabs.next", group: "window", first: "Ctrl+Tab", where: "everywhere" }),
  command({ id: "tabs.previous", group: "window", first: "Ctrl+Shift+Tab", where: "everywhere" }),
  command({ id: "tabs.left", group: "window", first: "Ctrl+Shift+ArrowLeft", where: TABS }),
  command({ id: "tabs.right", group: "window", first: "Ctrl+Shift+ArrowRight", where: TABS }),

  command({ id: "sessions.new", group: "sessions", first: "Ctrl+Shift+KeyN", where: "everywhere" }),
  command({ id: "sessions.next", group: "sessions", first: "Ctrl+Shift+PageDown", where: "everywhere" }),
  command({ id: "sessions.previous", group: "sessions", first: "Ctrl+Shift+PageUp", where: "everywhere" }),
  command({ id: "sessions.menu", group: "sessions", first: "Ctrl+Shift+KeyM", where: "everywhere" }),
  command({ id: "messages.menu", group: "sessions", first: "Ctrl+Shift+KeyG", where: "everywhere" }),
  command({ id: "sessions.split", group: "sessions", first: "Ctrl+Shift+Backslash", where: "everywhere" }),
  command({ id: "sessions.left", group: "sessions", first: "Ctrl+Shift+BracketLeft", where: "everywhere" }),
  command({ id: "sessions.right", group: "sessions", first: "Ctrl+Shift+BracketRight", where: "everywhere" }),
  ...Array.from({ length: 9 }, (_, i) => command({ id: `sessions.${i + 1}`, group: "sessions", first: `Ctrl+Shift+Digit${i + 1}`, where: "everywhere" }, () => C.sessionNumber(i + 1))),

  command({ id: "files.open", group: "files", first: "Ctrl+KeyP", where: "outside-terminal" }),
  command({ id: "files.save", group: "files", first: "Ctrl+KeyS", where: "outside-terminal" }),
  command({ id: "files.send", group: "files", first: "Ctrl+Shift+KeyE", where: "outside-terminal" }),
  command({ id: "files.preview", group: "files", first: "Ctrl+Shift+KeyV", where: "outside-terminal" }),
  command({ id: "files.inside", group: "files", first: "Ctrl+Shift+KeyF", where: "outside-terminal" }),
  command({ id: "tree.rename", group: "files", first: "F2", where: TREE }),
  command({ id: "tree.delete", group: "files", first: "Delete", where: TREE }),
  command({ id: "changes.refresh", group: "files", first: "F5", where: CHANGES }),

  command({ id: "projects.rename", group: "projects", first: "F2", where: PROJECTS }),
  command({ id: "projects.up", group: "projects", first: "Ctrl+Shift+ArrowUp", where: PROJECTS }),
  command({ id: "projects.down", group: "projects", first: "Ctrl+Shift+ArrowDown", where: PROJECTS }),

  command({ id: "talk.queue", group: "talks", first: "Ctrl+Enter", where: LINE }),
  command({ id: "talk.quote", group: "talks", first: "Ctrl+Shift+KeyQ", where: TALK }),
  command({ id: "codex.earlier", group: "talks", first: "Ctrl+KeyH", where: CODEX }),
];
