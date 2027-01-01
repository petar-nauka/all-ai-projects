// What is under the mouse in a terminal while Ctrl is held: an address of the web, or a file of the
// folder of the terminal. Without Ctrl nothing is searched: only where the mouse is, is remembered.
//
// xterm.js 6.0.0 has a way of its own to find links. It searches at every move of the mouse, Ctrl or
// not, and under a link that a program marks it draws the line and the pointer at once; without a
// `linkHandler` a press there asks with `confirm()` in English and opens a window. So that way is
// taken out here, and what a program marked is only read.
import type { Terminal } from "@xterm/xterm";
import type { FoundFile } from "./bridge";
import { addresses, LONGEST, type MaybePath, type Page, pageOf, pathsAt } from "./links";

/** An address to ask about. `marked`: the program has put it behind words of its own. */
export type Link = { page: Page; marked: boolean };
/** A file of the folder of the terminal. `line` and `column` count from 1. */
export type OpenFile = { path: string; whole: string; line: number | null; column: number | null };
export type Target = { link: Link } | { file: OpenFile };

/** A piece of one row, in the pixels of the terminal. */
export type Piece = { left: number; top: number; width: number };
export type Mark = { target: Target; pieces: Piece[]; high: number };

/** What the terminal is told and asked. */
type Around = {
  /** What can be opened now. Nothing is searched for what cannot. */
  wants: () => { address: boolean; file: boolean };
  find: (paths: string[]) => Promise<FoundFile | null>;
  /** What is marked now. */
  marks: (mark: Mark | null) => void;
  pressed: (target: Target) => void;
};

/** What is used of the inside of xterm.js 6.0.0. */
type Core = {
  _linkProviderService: { linkProviders: unknown[] };
  _oscLinkService: { getLinkData(id: number): { uri: string } | undefined };
};
type Asked = { key: string; answer?: FoundFile | null };
type MarkedCell = { hasExtendedAttrs(): number; extended: { urlId: number } };

/** One line of a program with the rows over which it goes: for each sign its cell. */
type Line = { text: string; cells: { x: number; y: number; wide: number; link: number }[]; above: boolean; below: boolean };

export class Under {
  readonly #term: Terminal;
  readonly #core: Core;
  readonly #around: Around;
  readonly #forget = new AbortController();
  /** Heard only while the mouse is over the terminal. */
  #over: AbortController | undefined;
  #mouse: { x: number; y: number } | undefined;
  #held = false;
  #mark: Mark | null = null;
  #down: Mark | null = null;
  /** The last question to the disk, and its answer once it is here. */
  #asked: Asked | undefined;

  constructor(term: Terminal, holder: HTMLElement, around: Around) {
    this.#term = term;
    this.#around = around;
    this.#core = (term as unknown as { _core: Core })._core;
    this.#core._linkProviderService.linkProviders.length = 0;
    const heard = { capture: true, signal: this.#forget.signal };
    holder.addEventListener("mousemove", (e) => this.#move(e), heard);
    holder.addEventListener("mouseleave", () => this.leave(), { signal: this.#forget.signal });
    holder.addEventListener("mousedown", (e) => this.#press(e), heard);
    term.onRender(() => this.#held && this.#look());
  }

  /** The mouse is not here, or nothing is to be marked now. */
  leave() {
    this.#over?.abort();
    [this.#over, this.#mouse] = [undefined, undefined];
    this.#holds(false);
  }

  dispose() {
    this.leave();
    this.#forget.abort();
  }

  #move(e: MouseEvent) {
    this.#mouse = { x: e.clientX, y: e.clientY };
    if (!this.#over) {
      this.#over = new AbortController();
      const heard = { capture: true, signal: this.#over.signal };
      const key = (e: KeyboardEvent) => e.repeat || this.#holds(alone(e));
      window.addEventListener("keydown", key, heard);
      window.addEventListener("keyup", key, heard);
      // Of the window itself: a field on the page that loses the keys to the terminal says it too.
      window.addEventListener("blur", (e) => e.target === window && this.#holds(false), heard);
      window.addEventListener("mouseup", (e) => this.#release(e), heard);
    }
    // With a button down a text is being marked, or a program is told of it.
    this.#holds(alone(e) && (!e.buttons || !!this.#down));
  }

  #holds(held: boolean) {
    this.#held = held;
    if (held) this.#look();
    else {
      this.#asked = undefined;
      this.#shows(null);
    }
  }

  #shows(mark: Mark | null) {
    if (JSON.stringify(mark) === JSON.stringify(this.#mark)) return;
    this.#mark = mark;
    this.#around.marks(mark);
  }

  #press(e: MouseEvent) {
    this.#down = null;
    if (e.button || !alone(e) || !this.#mark) return;
    // It is for the link alone: nothing is marked as a text, and a program that has asked for the
    // mouse is not told.
    e.preventDefault();
    e.stopPropagation();
    this.#term.focus();
    this.#down = this.#mark;
  }

  #release(e: MouseEvent) {
    const down = this.#down;
    if (!down || e.button) return;
    e.preventDefault();
    e.stopPropagation();
    this.#down = null;
    // Taken away from it, or with Ctrl let go, a press does nothing.
    if (!this.#mark || JSON.stringify(this.#mark.target) !== JSON.stringify(down.target)) return;
    this.leave();
    this.#around.pressed(down.target);
  }

  /** Searches what is at the mouse. */
  #look() {
    const [wants, screen] = [this.#around.wants(), this.#term.element?.querySelector(".xterm-screen")];
    if (!this.#mouse || !screen || (!wants.address && !wants.file)) return this.#shows(null);
    const box = screen.getBoundingClientRect();
    const [wide, high] = [box.width / this.#term.cols, box.height / this.#term.rows];
    const [x, row] = [Math.floor((this.#mouse.x - box.x) / wide), Math.floor((this.#mouse.y - box.y) / high)];
    if (x < 0 || row < 0 || x >= this.#term.cols || row >= this.#term.rows) return this.#shows(null);

    const first = this.#term.buffer.active.viewportY;
    const line = this.#line(first + row);
    const at = line.cells.findIndex((c) => c.y === first + row && x >= c.x && x < c.x + c.wide);
    if (at < 0) return this.#shows(null);
    const shows = (target: Target, from: number, to: number) => {
      const pieces: Piece[] = [];
      let y = -1;
      for (const cell of line.cells.slice(from, to)) {
        const top = cell.y - first;
        if (top < 0 || top >= this.#term.rows) continue;
        if (top !== y) pieces.push({ left: cell.x * wide, top: top * high, width: 0 });
        y = top;
        const piece = pieces.at(-1)!;
        piece.width = (cell.x + cell.wide) * wide - piece.left;
      }
      this.#shows({ target, pieces, high });
    };

    // Of what a program marked only its address counts, and never the words: an address of another
    // kind is not opened, and words that look like one are not taken for it.
    const { link } = line.cells[at]!;
    const uri = link ? this.#core._oscLinkService.getLinkData(link)?.uri : undefined;
    const page = uri === undefined ? null : pageOf(uri);
    if (page) {
      if (!wants.address) return this.#shows(null);
      let [from, to] = [at, at + 1];
      while (line.cells[from - 1]?.link === link) from--;
      while (line.cells[to]?.link === link) to++;
      return shows({ link: { page, marked: true } }, from, to);
    }
    if (uri === undefined && wants.address) {
      const found = addresses(line.text).find((a) => at >= a.from && at < a.to);
      // What goes out of the part that was read is not whole.
      if (found && !(line.above && !found.from) && !(line.below && found.to === line.text.length))
        return shows({ link: { page: found.page, marked: false } }, found.from, found.to);
    }
    if (!wants.file) return this.#shows(null);
    this.#file(pathsAt(line.text, at), shows);
  }

  /** Asks the disk, once for the same place. */
  #file(paths: MaybePath[], shows: (target: Target, from: number, to: number) => void) {
    if (!paths.length) return this.#shows(null);
    const key = JSON.stringify(paths);
    if (this.#asked?.key !== key) {
      const asked: Asked = { key };
      this.#asked = asked;
      const heard = (answer: FoundFile | null) => {
        asked.answer = answer;
        if (this.#asked === asked && this.#held) this.#look();
      };
      this.#around.find(paths.map((p) => p.path)).then(heard, () => heard(null));
    }
    const answer = this.#asked!.answer;
    if (!answer) return this.#shows(null);
    const { from, to, line, column } = paths[answer.at]!;
    shows({ file: { path: answer.path, whole: answer.whole, line, column } }, from, to);
  }

  /** The line of the program that goes through this row, as far as an address can be long. */
  #line(row: number): Line {
    const buffer = this.#term.buffer.active;
    const most = Math.ceil(LONGEST / this.#term.cols) + 1;
    let [from, to] = [row, row];
    while (from > 0 && row - from < most && buffer.getLine(from)?.isWrapped) from--;
    while (to - row < most && buffer.getLine(to + 1)?.isWrapped) to++;
    const line: Line = { text: "", cells: [], above: !!buffer.getLine(from)?.isWrapped, below: !!buffer.getLine(to + 1)?.isWrapped };
    for (let y = from; y <= to; y++) {
      const cells = buffer.getLine(y);
      for (let x = 0; cells && x < this.#term.cols; x++) {
        const cell = cells.getCell(x);
        const wide = cell?.getWidth();
        // The second half of a wide sign; and the room at the end of a row in which one had no place.
        if (!cell || !wide || (y < to && x === this.#term.cols - 1 && !cell.getChars())) continue;
        const signs = cell.getChars() || " ";
        const marked = cell as unknown as MarkedCell;
        const link = marked.hasExtendedAttrs() ? marked.extended.urlId : 0;
        // As many times as the sign has places in the text.
        for (let i = 0; i < signs.length; i++) line.cells.push({ x, y, wide, link });
        line.text += signs;
      }
    }
    const end = line.below ? line.text.length : line.text.trimEnd().length;
    [line.text, line.cells.length] = [line.text.slice(0, end), end];
    return line;
  }
}

/** Ctrl and no other key: Alt with it is the right Alt of a layout, Shift marks a text. */
const alone = (e: MouseEvent | KeyboardEvent) => e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey;
