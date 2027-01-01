// A made-up program, and the maker of its conversation: what a second panel gives this part. It
// has no process and no bridge. `tell` is what its bridge would say, and `asked` is all that the
// page has asked of it, in order.
import { Room } from "../../src/talk.svelte";
import type { Finder, SaidCopy, SaidPart } from "../../src/said";
import type { Maker, Top, Update } from "../../src/view";
import type { Row } from "../../src/Write.svelte";

/** Only this program sings. */
export type Song = { kind: "song"; notes: string };
type Told = Update<Top, Song>;

const asked: [string, ...unknown[]][] = [];
let take: ((update: Told) => void) | undefined;
let refusal = "";
/** What the page gave of its line, for the disk, and whether it said that the message is there. */
const lines: [string, boolean][] = [];
/** What is asked under these names is not answered yet. */
const slow = new Map<string, { until: Promise<void>; go: () => void }>();
const note =
  (what: string) =>
  async (...given: unknown[]): Promise<void> => {
    asked.push([what, ...given]);
    await slow.get(what)?.until;
    if (refusal) throw refusal;
  };
const no = async () => {
  throw "Папагалът няма файлове.";
};

/** Of the conversation on the page, and of one that is not on it. */
export const place = "клетка";
export const OTHER = "друга клетка";
const DOT = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

const maker: Maker<Top, Song> = {
  async open(place, name, on, how) {
    asked.push(["open", place, name, how]);
    take = on;
    return 1;
  },
  leave: note("leave"),
  start: note("start"),
  say: note("say"),
  add: note("add"),
  decide: note("decide"),
  reply: note("reply"),
  stop: note("stop"),
  end: note("end"),
  close: note("close"),
  openLink: note("openLink"),
  // What is typed is for the disk only.
  async typed(_, { text }, moved = false) {
    lines.push([text, moved]);
    await slow.get("typed")?.until;
  },
  keep: async () => [],
  forget: note("forget"),
  standing: async () => [place, OTHER].map((place) => ({ place, server: { stage: "alive" } })),
  findFiles: no,
  nameFile: no,
  // The first of several takes the longest, as a large one does.
  async projectPicture(_, path) {
    await new Promise((r) => setTimeout(r, path.startsWith("бавна") ? 400 : 0));
    return Uint8Array.from(atob(DOT), (one) => one.charCodeAt(0)).buffer;
  },
  watchDrops: () => () => {},
  takeDropped: no,
};

/** With `?looks`: as with `?more`, and the window draws the signs, as the program does. */
export const signed = location.search === "?looks";
/** With `?more` in the address: the same program with a queue and two files, and a panel that folds and
 * quotes, has a list at `/`, says what becomes of a file, and has a name of its own for who speaks. */
export const more = signed || location.search === "?more";
let queued: Awaited<ReturnType<NonNullable<typeof maker.unqueue>>> | null = null;
if (more)
  Object.assign(maker, {
    queue: async (place, line, pictures) => {
      await note("queue")(place, line, pictures);
      queued = { line, pictures };
    },
    unqueue: async (place) => {
      await note("unqueue")(place);
      if (!queued) throw "Съобщението вече тръгна.";
      const one = queued;
      queued = null;
      return one;
    },
    findFiles: async (_, letters) => ({ files: ["ноти.md", "нрави.md"].filter((name) => name.includes(letters)).map((name) => ({ name, path: name, whole: `C:\\клетка\\${name}` })), more: false }),
  } satisfies Partial<typeof maker>);

export const SONGS: Row[] = [
  { name: "песен", about: "Изпява я докрай" },
  { name: "пауза", about: "Мълчи толкова", hint: "[секунди]" },
  { name: "вик", about: "Вика", mark: "силно" },
];

/** With `?said`: only the search in what was said. The test gives each part, and the conversations. */
export const said = location.search === "?said";
let searches = 0;
let part: { give: (part: SaidPart | null) => void; refuse: (why: string) => void } | undefined;
const copies: Record<string, SaidCopy<Song>> = {};
export const finder: Finder<Song> = {
  async findSaid(place, words) {
    await note("findSaid")(place, words);
    return ++searches;
  },
  moreSaid(place, number) {
    asked.push(["moreSaid", place, number]);
    return new Promise((give, refuse) => (part = { give, refuse }));
  },
  async saidOver(place) {
    asked.push(["saidOver", place]);
    part?.give(null);
  },
  async readSaid(place, of) {
    await note("readSaid")(place, of);
    return copies[of]!;
  },
};

export const room = new Room<Top, Song>(maker);

const NOTHING: Told = { whole: false, top: null, entries: [], added: [], typed: null };
export const parrot = {
  asked,
  tell: (update: Partial<Told>) => take?.({ ...NOTHING, ...update }),
  refuse: (why: string) => (refusal = why),
  lines,
  /** From now on what is asked under this name waits for `answer`. */
  slow(what: string) {
    let go = () => {};
    const until = new Promise<void>((done) => (go = done));
    slow.set(what, { until, go });
  },
  answer(what: string) {
    slow.get(what)?.go();
    slow.delete(what);
  },
  /** As the window does it, all at once; gives what it was told for each. */
  give: (place: string, names: string[]) => Promise.all(names.map((name) => room.addPicture(place, name).catch((e: Error) => e.message))),
  /** The next part of the search that goes on. */
  part: (given: SaidPart | null) => part!.give(given),
  noPart: (why: string) => part!.refuse(why),
  /** The question that waits is answered only by what this gives, also when the search is over. */
  late: () => {
    const { give } = part!;
    part = undefined;
    return give;
  },
  copies,
  /** Takes the search off the page. */
  hide: () => {},
  /** The panel says no more what becomes of a file. */
  silent: () => {},
  waits: (place: string) => room.field(place).draft.pictures.map((one) => one.name),
};
