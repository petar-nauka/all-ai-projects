// A change of the size of a terminal, in step with the console of Windows.
//
// The console keeps the screen of the program in a buffer of its own. After a change of size it lays
// its lines out again and draws its whole screen from the top. xterm.js 6.0 also lays out what it
// shows, by other rules: when the terminal gets wider, it pulls lines from above down into the
// screen, and the console draws over them. So here:
//
// 1. the console hears of the new size first, and xterm.js changes at the place in the output where
//    the console begins to draw for it: what was written for the old size is read at the old size;
// 2. the border between the screen and what is above it is put where the console has it;
// 3. what the console drew is compared with what was expected there, and the border is corrected:
//    the two break a line at different places when it ends in spaces or has wide signs.
import type { Terminal } from "@xterm/xterm";

/** What is used of the inside of xterm.js 6.0.0: its own surface has no way to move the border. */
type Row = {
  isWrapped: boolean;
  length: number;
  getCodePoint(at: number): number;
  getFg(at: number): number;
  getBg(at: number): number;
  setCellFromCodepoint(at: number, code: number, width: number, look: object): void;
  clone(): Row;
  translateToString(trimmed: boolean): string;
};
type Marker = { line: number; isDisposed: boolean; dispose(): void };
type Rows = {
  /** The first row of the screen, the first row that is shown, the row of the cursor on the screen. */
  ybase: number;
  ydisp: number;
  y: number;
  lines: {
    length: number;
    maxLength: number;
    get(y: number): Row;
    push(row: Row): void;
    pop(): void;
    splice(at: number, away: number, ...rows: Row[]): void;
  };
  addMarker(y: number): Marker;
  getBlankLine(attributes: object): Row;
  getNullCell(): object;
};

type Core = {
  buffers: { normal: Rows };
  /** It keeps the place of the bar beside `ydisp`. Not there before the terminal is on the page. */
  _viewport?: { _latestYDisp?: number; _sync(): void };
};

const coreOf = (term: Terminal) => (term as unknown as { _core: Core })._core;
const rowsOf = (term: Terminal) => coreOf(term).buffers.normal;

/** Remembers the line at which someone reads above the screen. The answer says where it is later. It
 * is the first row of the line: another one can be joined to it. */
function reader(all: Rows) {
  if (all.ydisp >= all.ybase) return () => all.ybase;
  let row = all.ydisp;
  while (row > 0 && all.lines.get(row).isWrapped) row--;
  const marker = all.addMarker(row);
  return () => {
    if (!marker.isDisposed) row = marker.line;
    marker.dispose();
    return row;
  };
}

/** What is shown stays, or follows the program: the bar is put there and the rows are drawn. */
function shows(term: Terminal, row: number) {
  const all = rowsOf(term);
  all.ydisp = Math.min(row, all.ybase);
  const view = coreOf(term)._viewport;
  if (term.buffer.active.type === "normal" && view) {
    view._latestYDisp = undefined;
    view._sync();
  }
  term.refresh(0, term.rows - 1);
}
/** What is written in a row. The console and xterm.js do not agree about spaces. */
const read = (row: Row) => row.translateToString(true).replace(/\s+/g, "");

/** Written spaces at the end of a line become empty cells, as the console sees them: else they take
 * rows of their own when the terminal gets narrower. */
function trimmed(row: Row, nothing: object) {
  for (let x = row.length - 1; x >= 0; x--) {
    const code = row.getCodePoint(x);
    if (code === 32) row.setCellFromCodepoint(x, 0, 1, { ...nothing, fg: row.getFg(x), bg: row.getBg(x) });
    else if (code) return;
  }
}

/** Changes the size as the console does: its first row stays the first one, whatever is above. Only
 * what no longer fits goes up. A wrapped line that crosses the border is broken there. The answer is
 * the row where that was done. */
function resizeAsConsole(term: Terminal, cols: number, rows: number) {
  const all = rowsOf(term);
  const { lines } = all;
  const top = all.ybase;
  const reads = reader(all);
  let last = top + all.y;
  for (let y = lines.length - 1; y > last; y--) if (read(lines.get(y)) || lines.get(y).isWrapped) last = y;
  const crossed = lines.get(top).isWrapped;
  if (cols !== term.cols) {
    lines.get(top).isWrapped = false;
    for (let y = top; y <= last; y++)
      if (y + 1 === lines.length || !lines.get(y + 1).isWrapped) trimmed(lines.get(y), all.getNullCell());
  }
  let first = last;
  while (first > top && lines.get(first).isWrapped) first--;
  const [from, to] = [all.addMarker(top), all.addMarker(first)];
  // xterm.js takes away rows under the cursor, also written ones, and leaves its line as it was.
  all.y = last - top;
  term.options.reflowCursorLine = true;
  term.resize(cols, rows);
  let end = to.line;
  while (end + 1 < lines.length && lines.get(end + 1).isWrapped) end++;
  let base = Math.max(from.line, end - rows + 1, 0);
  while (lines.length > base + rows) lines.pop();
  while (lines.length < base + rows) {
    if (lines.length === lines.maxLength) base--;
    lines.push(all.getBlankLine(all.getNullCell()));
  }
  all.ybase = base;
  all.y = Math.min(Math.max(end - base, 0), rows - 1);
  shows(term, reads());
  const broken = crossed ? from.line : -1;
  for (const marker of [from, to]) marker.dispose();
  return broken;
}

const flat = (text: string) => text.replaceAll("\n", "");

/** Rows as one text, with a new line after each line and not after each row, and where in it each row
 * begins. So it does not matter at which places a line was broken into rows. */
function joined(rows: Row[], broken = -1) {
  let text = "";
  const starts = rows.map((row, y) => {
    if (y && !row.isWrapped && y !== broken) text += "\n";
    const start = text.length;
    text += read(row);
    return start;
  });
  return { text: `${text}\n`, starts };
}

/** How much of two texts is the same from their beginning on, in whole lines. A line can be broken in
 * one of them and whole in the other, from an earlier change of size: that costs a little. */
function alike(one: string, other: string) {
  let [i, j, written, broken, match] = [0, 0, 0, 0, 0];
  while (i < one.length && j < other.length) {
    if (one[i] === other[j]) {
      if (one[i] !== "\n") written++;
      else if (written) match = written - broken / 1000;
      i++;
      j++;
    } else if (one[i] === "\n") [i, broken] = [i + 1, broken + 1];
    else if (other[j] === "\n") [j, broken] = [j + 1, broken + 1];
    else break;
  }
  return match;
}

/** How many rows further down the console has its first row than it was expected; less than nothing
 * when it is further up. `old` are the rows before it drew, the first `above` of them over the screen,
 * with a line broken by us in the row `broken`; `now` is what it drew. */
function ahead(old: Row[], above: number, broken: number, now: Row[]) {
  const expected = joined(old, broken);
  const drawn = joined(now);
  if (!drawn.text.trim()) return 0;
  let [by, most] = [0, 0];
  // The first line that is drawn can be the rest of one, from another place on than expected here:
  // then the next one says where the border is.
  const lineStarts = drawn.starts.filter((at, y) => !y || drawn.text[at - 1] === "\n").slice(0, 3);
  for (const from of lineStarts) {
    const row = drawn.starts.indexOf(from);
    old.forEach((_, y) => {
      const at = y - above - row;
      const match = at < -above ? 0 : alike(drawn.text.slice(from), expected.text.slice(expected.starts[y]));
      // Of two that are as good, the nearer one.
      if (match > most || (match && match === most && Math.abs(at) < Math.abs(by))) [by, most] = [at, match];
    });
    if (most) break;
  }
  // Nothing is as expected: the program wrote a whole screen meanwhile, and the old one went up.
  if (!most) by = Math.max(0, old.findLastIndex((row) => read(row)) + 1 - above);
  // Only what the console has drawn again is taken away: a line twice is better than none.
  const goes = () => flat(expected.text.slice(expected.starts[above + by], expected.starts[above]));
  while (by < 0 && !flat(drawn.text).startsWith(goes())) by++;
  return by;
}

/** Remembers the screen before the console draws over it. The answer is called after that, and puts
 * back above the screen what is missing there, or takes away what is there twice. */
function border(term: Terminal, broken = -1) {
  const all = rowsOf(term);
  const { lines } = all;
  const { rows } = term;
  const above = Math.min(rows, all.ybase);
  const first = all.addMarker(all.ybase);
  const from = all.ybase - above;
  const old = Array.from({ length: above + rows }, (_, i) => lines.get(from + i).clone());
  return () => {
    const top = first.isDisposed ? lines.length - rows : first.line;
    const reads = reader(all);
    // After the other screen the console can draw more empty rows than there is room for: they go,
    // and not the first row of the text.
    while (lines.length > top + rows && !read(lines.get(lines.length - 1))) lines.pop();
    const now = Array.from({ length: lines.length - top }, (_, i) => lines.get(top + i));
    const by = ahead(old, above, broken - from, now);
    if (by > 0) lines.splice(top, 0, ...old.slice(above, above + by));
    if (by < 0) lines.splice(top + by, -by);
    all.ybase = lines.length - rows;
    shows(term, reads());
    first.dispose();
  };
}

/** The console says nothing for this long after a new size: then it is taken without it. */
const LATE = 500;

/** Colours, a place on the screen, the size of the window: what can stand before the first row. */
const BEFORE = String.raw`(?:\x1b\[[\d;]*[mHt]|[\r\n])`;
/** Where the console begins to draw its screen. It hides the cursor first, if there is one. */
const BEGINS = new RegExp(String.raw`\x1b\[\?1049[hl]|(?:\x1b\[\?25l${BEFORE}*?|(?:\x1b\[\d+;1H)?(?:(?<!\r)\n)?(?:\x1b\[[\d;]*[mt])*)\x1b\[H`);
/** The end of a piece that can be the beginning of that. */
const PART = new RegExp(String.raw`(?:\x1b\[\?25l${BEFORE}*)?(?:\x1b(?:\[[?\d;]*)?)?$`);

const UP = /(?:\x1b\[\d+;1H)?\r?\n/g;
const HOME = "\x1b[H";

type Size = { cols: number; rows: number };

/** All output for a terminal goes through here, and every change of its size. */
export class Sizes {
  readonly #term: Terminal;
  /** Tells the console. */
  readonly #tell: (size: Size) => void;
  /** What is done when the console is late. It ends with `now()`, after the output that waits. */
  readonly #late: () => void;
  #wanted: Size | undefined;
  /** The console has been told and has not drawn yet. */
  #asked: Size | undefined;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** What waits for its turn, and whether something has it. */
  #queue: (() => Promise<void>)[] = [];
  #works = false;
  /** The end of the last piece, which can be the beginning of a sign. */
  #held = "";
  /** The program went to the other screen or came back: the console draws for that. */
  #switched = false;
  /** The size changed while the other screen was shown: the usual one is drawn at the return. */
  #owed = false;
  /** The console is drawing: the sign after its last row, and what is done there. */
  #draws: { end: RegExp; done?: () => void } | undefined;

  constructor(term: Terminal, tell: (size: Size) => void, late: () => void) {
    [this.#term, this.#tell, this.#late] = [term, tell, late];
  }

  /** A new size. While the console owes an answer for one, only the last wish is kept. */
  want(size: Size) {
    this.#wanted = size;
    this.#ask();
  }

  /** Tells the console, once all that came before has been read: a drawing in it is no answer. */
  #ask() {
    if (this.#works) this.#queue.push(async () => this.#tells());
    else this.#tells();
  }

  #tells() {
    const size = this.#wanted;
    if (this.#asked || !size) return;
    this.#wanted = undefined;
    if (size.cols === this.#term.cols && size.rows === this.#term.rows) return;
    this.#asked = size;
    this.#timer = setTimeout(this.#late, LATE);
    this.#tell(size);
  }

  /** The size that was asked for is taken without the console. */
  now() {
    this.#turn(async () => {
      await this.#rest();
      this.#take();
    });
  }

  /** The size of a terminal behind which no program runs: xterm.js does it alone. */
  alone(size: Size) {
    void this.forget();
    this.#turn(async () => this.#term.resize(size.cols, size.rows));
  }

  /** Nothing is expected of the console any more. The answer comes when all is written. */
  forget() {
    return new Promise<void>((done) =>
      this.#turn(async () => {
        await this.#rest();
        clearTimeout(this.#timer);
        [this.#wanted, this.#asked, this.#draws] = [undefined, undefined, undefined];
        [this.#switched, this.#owed] = [false, false];
        done();
      }),
    );
  }

  /** What was held back is no sign. */
  async #rest() {
    const held = this.#held;
    this.#held = "";
    await this.#put(held);
  }

  /** `done` when it is on the screen. */
  write(piece: Uint8Array | "", done?: () => void) {
    if (!this.#works && !this.#watches()) return this.#term.write(piece, done);
    this.#turn(async () => {
      if (piece) await this.#look(piece);
      if (done) this.#term.write("", done);
    });
  }

  #watches() {
    return !!(this.#asked || this.#owed || this.#draws || this.#held);
  }

  #turn(work: () => Promise<void>) {
    this.#queue.push(work);
    if (!this.#works) void this.#work();
  }

  async #work() {
    this.#works = true;
    // What was written before must have been read.
    await this.#put("");
    for (let next = this.#queue.shift(); next; next = this.#queue.shift()) await next();
    this.#works = false;
  }

  async #look(piece: Uint8Array) {
    // One character for each byte: the signs that are looked for have no others.
    let text = this.#held;
    for (const byte of piece) text += String.fromCharCode(byte);
    this.#held = "";
    while (this.#watches()) {
      const found = (this.#draws?.end ?? BEGINS).exec(text);
      if (!found) {
        const at = PART.exec(text)!.index;
        this.#give(text.slice(0, at));
        this.#held = text.slice(at);
        return;
      }
      const at = found.index;
      const after = at + found[0].length;
      if (this.#draws) {
        await this.#put(text.slice(0, at));
        this.#draws.done?.();
        this.#draws = undefined;
        text = text.slice(at);
      } else if (found[0].includes("1049")) {
        this.#give(text.slice(0, after));
        this.#switched = true;
        text = text.slice(after);
      } else {
        await this.#put("");
        const back = this.#switched && this.#owed && this.#usual();
        const sized = !this.#switched && !!this.#asked;
        // Rows that went up before the change are told together with the drawing, from the last row
        // of the new size. They are rows of the old one.
        const before = text.slice(at, after - HOME.length);
        await this.#put(text.slice(0, at) + (sized ? before.replace(UP, "\x1b[999;1H\n") : before));
        const broken = sized ? this.#take() : -1;
        this.#draws = {
          end: new RegExp(String.raw`\x1b\[\?25[hl]|\x1b\[${this.#term.cols}C`),
          done: back || (sized && this.#usual()) ? border(this.#term, broken) : undefined,
        };
        this.#switched = false;
        if (back) this.#owed = false;
        text = text.slice(after - HOME.length);
      }
    }
    this.#give(text);
  }

  #usual() {
    return this.#term.buffer.active.type === "normal";
  }

  #take() {
    const size = this.#asked;
    if (!size) return -1;
    clearTimeout(this.#timer);
    const broken = resizeAsConsole(this.#term, size.cols, size.rows);
    if (!this.#usual()) this.#owed = true;
    this.#asked = undefined;
    this.#ask();
    return broken;
  }

  #give(text: string, done?: () => void) {
    this.#term.write(Uint8Array.from(text, (c) => c.charCodeAt(0)), done);
  }

  /** The answer comes when it has been read: before a step that depends on what is shown. */
  #put(text: string) {
    return new Promise<void>((done) => this.#give(text, done));
  }
}
