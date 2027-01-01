// A made-up bridge that keeps what is typed and not sent, as the bridges of the programs do: it reads
// its disk when a place is opened, and gives the line with the first word to a panel. That word comes
// only when the test lets it, so nothing here hangs on who is faster.
import { flushSync } from "svelte";
import { Room } from "../../src/talk.svelte";
import type { Line, Maker, Top, Update } from "../../src/view";

type Told = Update<Top, never>;
export const place = "клетка";

/** What is on the disk, also after a sudden end. */
let disk: Line | null = null;
/** The place while it is open: what is still to be given. */
let open: { gives: Line | null } | null = null;
/** Each panel is given what is on the disk now, and not only the first one what was there. With `late`
 * that is read when the word is given: the bridge was slow to begin with this panel. */
let always = false;
let late = false;
/** The first word to each panel, by its number less one. */
const words: (() => void)[] = [];
/** The disk refuses in these words, or is slow until this is over. */
let refusal = "";
let slow: Promise<void> | null = null;
let fast = () => {};
/** What was asked, in order. */
const asked: string[] = [];
const top = { server: { stage: "alive" }, turn: null, rests: null, earlier: null, unread: null, unkept: null } as unknown as Top;

const no = async () => {
  throw "Папагалът няма такова.";
};
const done = async () => {};
const maker: Maker<Top, never> = {
  async open(_, __, on) {
    asked.push("open");
    open ??= { gives: disk };
    const told: Told = { whole: true, top, entries: [], added: [], typed: always ? disk : open.gives };
    open.gives = null;
    return words.push(() => on(late ? { ...told, typed: disk } : told));
  },
  leave: async () => void asked.push("leave"),
  async close() {
    asked.push("close");
    open = null;
  },
  // As the shared part of the bridges: a line with no text in it has no file.
  async typed(_, line) {
    asked.push(`typed ${line.text}`);
    await slow;
    if (refusal) throw refusal;
    if (!open) throw "Това място не е отворено.";
    disk = line.text ? line : null;
  },
  say: async (_, text) => void asked.push(`say ${text}`),
  standing: async () => (open ? [{ place, server: top.server }] : []),
  nameFile: async (_, path) => ({ name: path, path, whole: `C:\\клетка\\${path}` }),
  start: done,
  add: done,
  decide: done,
  reply: done,
  stop: done,
  end: done,
  openLink: done,
  forget: done,
  keep: async () => [],
  findFiles: no,
  projectPicture: no,
  takeDropped: no,
  watchDrops: () => () => {},
};

const page = $state({ room: new Room<Top>(maker), shown: false });
export { page };

export const kept = {
  /** The program was closed with this line in the field, and is started: nothing is open yet. */
  begin(text: string, each = false, slowly = false) {
    flushSync(() => (page.shown = false));
    // What follows `@` up to a space is the name of a file.
    const files = [...text.matchAll(/@(\S+)/g)].map((one) => ({ at: one.index, name: one[1]!, path: one[1]!, whole: `C:\\клетка\\${one[1]}` }));
    [disk, open, always, late] = [text ? { text, skills: [], files } : null, null, each, slowly];
    words.length = asked.length = 0;
    page.room = new Room(maker);
  },
  /** The panel comes to the page, or leaves it, at once. */
  show: (shown: boolean) => flushSync(() => (page.shown = shown)),
  /** The first word to this panel arrives, the first one being 1. */
  word: (panel: number) => flushSync(words[panel - 1]!),
  /** The page is loaded again and knows nothing; the bridge goes on. */
  again() {
    flushSync(() => (page.shown = false));
    page.room = new Room(maker);
  },
  put: (text: string) => page.room.putInto(place, text),
  name: (path: string) => page.room.nameFile(place, path),
  refuse: (why: string) => void (refusal = why),
  slow: () => void (slow = new Promise((done) => (fast = done))),
  fast: () => fast(),
  close: () => page.room.closeConversation(place),
  /** The window is about to close. */
  keep: () => page.room.keepConversations(),
  disk: () => disk?.text ?? "",
  files: () => disk?.files.map((one) => [one.at, one.name]) ?? [],
  asked: () => [...asked],
};
