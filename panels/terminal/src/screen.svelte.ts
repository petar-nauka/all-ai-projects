// One terminal: the screen of xterm.js and the program behind it. It lives apart from the
// component that shows it, so that a panel can leave the page and come back while the
// program goes on.
import { FitAddon } from "@xterm/addon-fit";
import { type IMarker, type ITheme, Terminal } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { tick } from "svelte";
import { altKey, ESC } from "./alt";
import * as bridge from "./bridge";
import { dayAndHour, inTurn, textOf } from "./kept";
import { FAMILY, heightOf, LETTERS, lettersOf } from "./letters";
import { isDark, paleRules } from "./pale";
import { isPicture, LARGEST, quoted } from "./pictures";
import { Attempt, brought, divided, type Fate, type Held, PROVEN_AFTER } from "./starts";
import { Touch } from "./touch";
import { type Link, type Mark, type OpenFile, type Target, Under } from "./under";
import { Sizes } from "./width";
import { W } from "./words";

/** Dragging has paused when the size has not changed for this long. */
const PAUSE = 100;
/** Output that is kept for a terminal that nobody sees. With more it goes through xterm.js. */
const KEPT = 1024 * 1024;

/** Whether the cursor blinks. A blinking one makes the page draw all the time: about a tenth of
 * one core for a terminal that does nothing. This is the one place of the choice. */
const BLINKS = false;

/** While a program writes, its text is kept at most once in this time: a sudden end loses no more
 * than what came in it. Nothing works while nothing is written. After a start the first time is
 * `PROVEN_AFTER`: until then the file holds the text from before. */
const KEEP_EVERY = 20_000;

/** Of what a program wrote in a start that failed, at most as many lines are said. */
const WORDS = 200;

/** What went well with a picture is said for this long. A refusal stays until it is closed. */
const SAID_FOR = 8000;


export type Stage = "starting" | "alive" | "ended" | "unknown" | "failed";

/** What became of a text for the program: it was given as a paste; the program has not said that
 * it understands a paste, so nothing was done; there is no running program. */
export type Pasted = "pasted" | "notUnderstood" | "notRunning";

/** The text from before, while the terminal shows it. */
export type Earlier = { at: number; cut: boolean; after?: { fate: Fate; code: number | null; words: string } };

/** How the panel deals with the text that this terminal showed before the program was closed.
 * `keep` says whether it is written at all, `earlier` what becomes of it at a start: it stays
 * above what the program draws, or is taken away. */
export type Keeping = { keep: boolean; earlier: "above" | "away" };

/** What the window opens for a terminal. Without the first no address is marked, without the second
 * no path of a file. The panel opens nothing itself. */
export type Openers = {
  /** Called only after the answer "open". */
  openAddress?: (address: string) => unknown;
  openFile?: (file: OpenFile) => unknown;
};

/** ESC, its one-character forms and the rest, without the tab and the new line. */
const COMMANDS = /[\0-\x08\x0b\x0c\x0e-\x1f\x7f-\x9f]/g;

/** What the window gives for its look: the colours at a place of the page, and the least contrast
 * between a letter and its ground. */
export type Look = { theme: (place: Element) => ITheme; contrast: number };
let look: Look | undefined;
const screens = new Set<Screen>();
/** How many there have been: each has a class of its own for its rules. */
let made = 0;

/** Gives every terminal, open or still to come, the look of the window. With nothing given the
 * same look is asked again: its theme has changed. Never called, a terminal has the colours of
 * xterm.js. */
export function terminalLook(value = look) {
  look = value;
  for (const screen of screens) screen.paint();
}

export class Screen {
  stage = $state<Stage>("starting");
  code = $state<number | null>(null);
  /** What the program started and still runs after its end. */
  left = $state(0);
  problem = $state("");
  /** Text of several lines that waits for a "yes" before it is pasted. */
  pasting = $state("");
  /** The number of other programs that would end too, while the panel asks before the end. */
  asked = $state<number | null>(null);
  /** What the window adds to that question. */
  warning = $state("");
  #endsToo?: () => Promise<string>;
  /** The ground of the terminal in the look of the window, for what is around it. */
  ground = $state<string>();
  /** Nothing has been started here since the panel was opened: it shows the text from before, if
   * there is any, and waits for `start()`. `stage` is "ended" then, with no `code`. */
  waiting = $state(false);
  /** What is said over the terminal while it shows the text from before: about that text, or why
   * it is not there. `after` is the start after which it was shown again: its end, its code, or
   * none when the program did not begin, and what the program wrote. */
  earlier = $state.raw<Earlier | { problem: string } | null>(null);
  /** The last start failed: its program ended by itself with a code other than 0, soon and before
   * anything was typed, or did not begin (`stage` is "failed" then). `src/starts.ts` has the rule. */
  startFailed = $state(false);
  /** What became of a picture that was pasted or dropped here, or of an address. The panel says
   * it, with a head or without; `low` when the cursor is in the upper half, so that the line does
   * not hide it. */
  notice = $state<{ text: string; refused: boolean; low: boolean } | null>(null);
  /** What is under the mouse with Ctrl, in the pixels of the place where the terminal is. */
  mark = $state.raw<Mark | null>(null);
  /** An address that waits for an answer before it is opened. */
  link = $state.raw<Link | null>(null);
  /** What stands around the terminal takes the light or the dark colours with it. Without a look
   * the ground is that of xterm.js, which is black. */
  get scheme() {
    return !this.ground || isDark(this.ground) ? "dark" : "light";
  }

  get running() {
    return this.stage === "alive" || this.stage === "unknown";
  }
  /** Whether there is something to end: the program, or what it left. */
  get canEnd() {
    return this.running || this.left > 0;
  }
  get canStart() {
    return !this.running && this.stage !== "starting";
  }

  readonly #place: string;
  readonly #program: string;
  readonly #holder = document.createElement("div");
  readonly #pale = document.createElement("style");
  readonly #name = `desk-terminal-${++made}`;
  readonly #fit = new FitAddon();
  readonly #term = new Terminal({
    fontFamily: FAMILY,
    ...LETTERS,
    scrollback: 5000,
    cursorBlink: BLINKS,
    // The console of Windows keeps its own idea of the screen; xterm.js follows it.
    windowsPty: { backend: "conpty" },
    // Links are found in `Under`, and xterm.js does nothing with one itself. This stands in case
    // it would: without it a press asks in English and opens a window.
    linkHandler: { activate: () => {} },
  });
  /** All output goes through it, and every change of size. When the console is late with its answer,
   * that can wait among what nobody has seen yet. */
  readonly #sizes = new Sizes(
    this.#term,
    ({ cols, rows }) => bridge.resize(this.#id!, cols, rows).catch(() => {}),
    () => this.#draw(() => this.#sizes.now()),
  );
  /** When the program was started, by the clock of the page. */
  #since = 0;
  /** Counts the starts, so that a late word from an earlier program is not heard. */
  #start = 0;
  #id: number | undefined;
  /** The console is being made, with the size that the terminal has now. */
  #opening = false;
  #typed = "";
  #writing = false;
  /** Whether any of it is on the screen. xterm.js 6.0 stops drawing when it is not, except
   * when the output scrolls; so nothing is given to it then. */
  readonly #sight = new IntersectionObserver((list) => this.#see(list.at(-1)!.isIntersecting));
  #seen = false;
  #kept: Uint8Array[] = [];
  #keptBytes = 0;
  #keeping: Keeping = { keep: true, earlier: "away" };
  /** Something was written since the text was last kept. */
  #changed = false;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** The window keeps no text of this place. */
  #unkept = false;
  /** The last writing failed, and `problem` says so. */
  #failed = false;
  /** The text from before is being shown, at first or again. */
  #waited: Promise<void> | undefined;
  /** The text that is in the file, while it is on the screen too and nothing runs. */
  #held: Held | null = null;
  /** The last start, and whether the terminal has the text from before above it. */
  #attempt: Attempt | undefined;
  #above = false;
  #proof: ReturnType<typeof setTimeout> | undefined;
  /** The last row before what the program writes. Without one it began at the first row. */
  #border: IMarker | undefined;
  #left: Promise<void> | undefined;
  #pictures = false;
  #openers: Openers = {};
  readonly #under: Under;
  /** While a picture is on its way: what was typed after it, which goes in after its path. */
  #after: string | undefined;
  #silence: ReturnType<typeof setTimeout> | undefined;
  #touch = new Touch();

  constructor(program: string, place: string) {
    this.#program = program;
    this.#place = place;
    screens.add(this);
    this.#holder.style.height = "100%";
    this.#holder.className = this.#name;
    this.#holder.append(this.#pale);
    this.#term.loadAddon(this.#fit);
    this.#term.onData((typed) => {
      // Of whatever key it comes: Esc, or Ctrl and "[".
      const text = typed === "\x1b" ? ESC : typed;
      this.#attempt?.hears(text);
      this.#touch.hears(text);
      if (this.#after === undefined) void this.#write(text);
      else this.#after += text;
    });
    // xterm.js 6.0 marks an old selection again when the size changes.
    this.#term.onResize(() => this.#term.hasSelection() || this.#term.clearSelection());
    this.#term.attachCustomKeyEventHandler((e) => this.#key(e));
    this.#sight.observe(this.#holder);
    this.#under = new Under(this.#term, this.#holder, {
      wants: () => {
        const free = this.asked === null && !this.pasting && !this.link;
        // The folder is known to the Rust side once the program has been started.
        return { address: free && !!this.#openers.openAddress, file: free && !!this.#openers.openFile && this.#id !== undefined };
      },
      find: (paths) => bridge.findInFolder(this.#id!, paths),
      marks: (mark) => (this.mark = mark),
      pressed: (target) => this.#open(target),
    });
    this.#holder.addEventListener("paste", (e) => this.#pasted(e), true);
    this.#holder.addEventListener("contextmenu", (e) => this.#rightButton(e), true);
  }

  /** Takes the colours of the place where it is, and its letters. */
  paint() {
    if (!look) return;
    const theme = look.theme(this.#holder);
    this.#term.options.theme = theme;
    this.#term.options.minimumContrastRatio = look.contrast;
    this.#pale.textContent = paleRules(`.${this.#name}`, theme, look.contrast);
    this.ground = theme.background;
    // With other letters there is room for another number of them, and the program is told.
    if (this.#letters() && this.#seen && this.#term.element) this.#fitted();
  }

  /** Takes the size of the letters and the height of a row that the look gives at this place. The
   * answer is whether they are others. Out of the page no name can be read: `show` asks again. */
  #letters() {
    if (!this.#holder.isConnected) return false;
    const style = getComputedStyle(this.#holder);
    const { fontSize, lineHeight } = lettersOf((name) => style.getPropertyValue(name), heightOf, devicePixelRatio);
    const { options } = this.#term;
    if (options.fontSize === fontSize && options.lineHeight === lineHeight) return false;
    Object.assign(options, { fontSize, lineHeight });
    return true;
  }

  /** What the window wants for the text of this terminal, from now on. */
  keeps(how: Keeping) {
    this.#keeping = how;
  }

  /** Whether the program here is given pictures, from now on. */
  takes(pictures: boolean) {
    this.#pictures = pictures;
  }

  /** What the window says before the program here is ended, asked at each question. */
  warnsBy(endsToo?: () => Promise<string>) {
    this.#endsToo = endsToo;
  }

  /** What the window opens for this terminal, from now on. */
  opens(how: Openers) {
    this.#openers = how;
  }

  /** A press on what is marked. A file stays in the program; an address leaves it, so it is asked. */
  #open(target: Target) {
    if ("link" in target) this.link = target.link;
    else void this.#calls(() => this.#openers.openFile?.(target.file), W.file.notOpened);
  }

  /** The answer about an address. */
  answerLink(answer: "no" | "yes" | "copy") {
    const address = this.link?.page.href;
    this.link = null;
    this.focus();
    if (address === undefined || answer === "no") return;
    if (answer === "yes") void this.#calls(() => this.#openers.openAddress?.(address), W.link.notOpened);
    else void this.#calls(() => navigator.clipboard.writeText(address), W.link.notCopied, W.link.copied);
  }

  /** What went wrong is said without the reason: it can hold the address or the path. */
  async #calls(what: () => unknown, refused: string, done?: string) {
    try {
      await what();
      if (done) this.#tell(done, false);
    } catch {
      this.#tell(refused);
    }
  }

  /** Whether this part of the page is in the panel of this terminal. */
  has(part: Element | null) {
    return !!part && this.#holder.isConnected && !!this.#holder.closest("section")?.contains(part);
  }

  /** Shows the terminal in this place of the page. The answer takes it out again. The program
   * starts when the terminal is first seen, unless it `waits`. */
  show(place: HTMLElement, waits = false) {
    place.append(this.#holder);
    this.paint();
    let timer: ReturnType<typeof setTimeout> | undefined;
    const seen = new ResizeObserver(() => {
      clearTimeout(timer);
      if (this.#term.element) timer = setTimeout(() => this.#seen && this.#fitted(), PAUSE);
      else if (this.#hasRoom()) {
        Terminal.strings.promptLabel = W.terminal;
        this.#term.open(this.#holder);
        if (waits) this.#waited = this.#wait();
        else void this.start();
      }
    });
    seen.observe(place);
    return () => {
      clearTimeout(timer);
      seen.disconnect();
      [this.asked, this.link] = [null, null];
      this.#under.leave();
      this.#holder.remove();
    };
  }

  /** Shows the text from before, if there is any. No program runs, and nothing that is typed or
   * that the terminal says goes anywhere, now or later. */
  async #wait() {
    [this.stage, this.waiting] = ["ended", true];
    this.#deaf();
    try {
      this.#held = await this.#read("closing");
      if (this.#held) await this.#shows(this.#held);
    } catch (e) {
      this.earlier = { problem: String(e) };
    }
  }

  /** Nothing that is typed goes anywhere, and no cursor asks for it. */
  #deaf() {
    this.#term.options.disableStdin = true;
    this.#term.write("\x1b[?25l");
  }

  /** The kept text of this place, if there is any. */
  async #read(before: Held["before"]): Promise<Held | null> {
    if (!this.#keeping.keep) return null;
    const kept = await inTurn(this.#place, () => bridge.kept(this.#place));
    if (!kept?.text) return null;
    const { text, cut, at } = kept;
    return {
      text,
      cut,
      at,
      before,
      // In the language of the moment when it is written.
      get when() {
        return W.before.when(...dayAndHour(at));
      },
    };
  }

  async #shows({ text, at, cut }: Held, after?: Earlier["after"]) {
    this.earlier = { at, cut, after };
    // The line about it takes its room first.
    await tick();
    this.#fitted();
    await this.#written();
    this.#term.write(text.replaceAll("\n", "\r\n"));
  }

  /** After a start that did not work the text from before is shown again, and the words of the
   * program are said apart from it. The file was not touched. */
  async #back(held: Held, fate: Fate, code: number | null) {
    const words = await this.#words();
    // The terminal was closed meanwhile.
    if (!screens.has(this)) return;
    [this.#held, this.#changed, this.#above] = [held, false, false];
    this.#term.reset();
    this.#deaf();
    await this.#shows(held, { fate, code, words });
  }

  /** What the program of the last start has written, as text. */
  async #words() {
    await new Promise<void>((done) => this.#draw(done));
    const { active } = this.#term.buffer;
    const from = active.type === "normal" && this.#border && !this.#border.isDisposed ? this.#border.line + 1 : 0;
    return this.#lines(WORDS, from).join("\n").trim();
  }

  /** The program has ended, or did not begin. */
  #ended(code: number | null) {
    clearTimeout(this.#proof);
    const attempt = this.#attempt;
    const fate = attempt?.ends(code, performance.now());
    this.startFailed = fate === "failed";
    if (attempt?.earlier && fate && fate !== "worked") this.#waited = this.#back(attempt.earlier, fate, code);
    else void this.keep();
  }

  /** The start has lasted: its text takes the place of the one from before. */
  #proves() {
    const left = PROVEN_AFTER - (performance.now() - this.#since);
    if (this.#attempt?.lasts(performance.now())) void this.keep();
    // The two clocks do not agree to the millisecond.
    else if (this.running) this.#proof = setTimeout(() => this.#proves(), Math.max(1, left));
  }

  /** The end of the waiting: the text from before goes above the screen or away. */
  async #leave() {
    const held = this.#held;
    [this.waiting, this.earlier] = [false, null];
    await tick();
    // All of the text has gone through the terminal before a program can hear it.
    await this.#written();
    this.#fitted();
    await this.#written();
    const there = held && brought(held.text);
    this.#above = !!there || (this.#keeping.earlier === "above" && !!held);
    if (there && there.length < held.text.length) {
      // What is below it the program draws again by itself.
      this.#term.reset();
      this.#term.write(there.replaceAll("\n", "\r\n"));
    }
    if (this.#above) {
      const line = there ? "" : divided(held!);
      // The console of Windows begins with an empty screen: so all of it goes above that.
      this.#term.write(`\r\n${line}${"\r\n".repeat(this.#term.rows)}\x1b[H\x1b[?25h`);
    } else this.#term.reset();
    await this.#written();
    this.#term.options.disableStdin = false;
  }

  #written() {
    return new Promise<void>((done) => this.#sizes.write("", done));
  }

  /** Starts the program, also again after its end. What the earlier one left is ended. */
  async start() {
    const mine = ++this.#start;
    const keyboard = document.activeElement;
    const before = this.#id;
    [this.#id, this.#opening] = [undefined, false];
    [this.#typed, this.#after, this.#touch] = ["", undefined, new Touch()];
    this.link = null;
    this.#under.leave();
    this.hush();
    clearTimeout(this.#proof);
    [this.stage, this.code, this.left, this.problem, this.startFailed] = ["starting", null, 0, "", false];
    if (before !== undefined) await bridge.close(before).catch(() => {});
    await this.#waited;
    if (mine !== this.#start) return;
    // The text from before is on the screen, or it is in the file alone.
    const shown = this.waiting || !!this.earlier;
    if (!shown && !this.#left) {
      await this.keep();
      // One that cannot be read is told where a terminal waits, and is no reason not to start.
      this.#held = await this.#read("start").catch(() => null);
      if (mine !== this.#start) return;
    }
    [this.#kept, this.#keptBytes, this.#unkept, this.#changed] = [[], 0, false, false];
    await this.#sizes.forget();
    if (mine !== this.#start) return;
    if (shown) this.#left ??= this.#leave();
    if (this.#left) {
      await this.#left;
      this.#left = undefined;
      if (mine !== this.#start) return;
    } else {
      this.#above = false;
      this.#term.reset();
    }
    this.#fitted();
    await this.#written();
    if (mine !== this.#start) return;
    const { baseY, cursorY } = this.#term.buffer.active;
    this.#border?.dispose();
    this.#border = baseY ? this.#term.registerMarker(-1 - cursorY) : undefined;
    this.#since = performance.now();
    this.#attempt = new Attempt(this.#held, this.#since);
    if (this.#held) this.#proof = setTimeout(() => this.#proves(), PROVEN_AFTER);
    this.#held = null;
    this.#opening = true;
    const opened = bridge.open(this.#program, this.#term.cols, this.#term.rows, (message) => {
      if (mine !== this.#start) return;
      if (message instanceof ArrayBuffer) {
        this.#take(new Uint8Array(message), () => void opened.then(bridge.processed).catch(() => {}));
      } else {
        [this.stage, this.code] = [message.state, message.code];
        this.left = message.running ?? 0;
        if (message.state === "ended") this.#ended(message.code);
        else void this.keep();
      }
    });
    try {
      const id = await opened;
      if (mine !== this.#start) return void bridge.close(id);
      [this.#id, this.#opening] = [id, false];
      // A program that ends at once may have said so already.
      if (this.stage === "starting") this.stage = "alive";
      this.#fitted();
      void this.#write("");
    } catch (e) {
      if (mine === this.#start) {
        [this.stage, this.problem, this.#opening] = ["failed", String(e), false];
        this.#ended(null);
      }
    }
    if (mine === this.#start && this.#mayTake(keyboard)) this.focus();
  }

  /** Whether the end of a start may take the keyboard. A start lasts a second or more, and what is
   * typed meanwhile in a file must not go to the program: so only when the keyboard is still where
   * the start found it, or nowhere. A place to write in keeps it also when it had it before the
   * start: the window may ask about the account between the press and `start()`. */
  #mayTake(before: Element | null) {
    const now = document.activeElement;
    if (!now || now === document.body || this.#holder.contains(now)) return true;
    const writes = now.matches("input, textarea") || (now instanceof HTMLElement && now.isContentEditable);
    return now === before && !writes;
  }

  interrupt() {
    if (this.#id !== undefined) bridge.interrupt(this.#id).catch(() => {});
    this.focus();
  }

  /** How many programs, started by this one, would end with it. */
  async others() {
    if (this.#id === undefined) return 0;
    const { state, running } = await bridge.state(this.#id);
    return Math.max(0, (running ?? 0) - (state === "ended" ? 0 : 1));
  }

  /** Asks in the panel, over the terminal, and ends the program only on a "yes" there. The
   * panel must be on the page. */
  async askToEnd() {
    if (!this.canEnd) return;
    const [others, warning] = await Promise.all([this.others().catch(() => 0), this.#endsToo?.().catch(() => "")]);
    [this.asked, this.warning] = [others, warning ?? ""];
  }

  /** Ends the program with everything it started, and does not ask. */
  async end() {
    if (this.#id === undefined) return;
    const keyboard = document.activeElement;
    try {
      await bridge.end(this.#id);
      this.left = 0;
    } catch (e) {
      this.problem = String(e);
    }
    if (this.#mayTake(keyboard)) this.focus();
  }

  /** Keeps what the terminal shows now, if it has changed. `false` when it could not be written.
   * While a start can still fail the text from before stays in the file, and nothing is written
   * unless something was typed. */
  keep(): Promise<boolean> {
    clearTimeout(this.#timer);
    this.#timer = undefined;
    const attempt = this.#attempt;
    if (!this.#changed || !this.#keeping.keep || this.#unkept || attempt?.rests) return Promise.resolve(true);
    this.#changed = false;
    return inTurn(this.#place, async () => {
      await new Promise<void>((done) => this.#draw(done));
      const above = this.#above && this.#term.buffer.active.type === "normal";
      const shown = await textOf(this.#term);
      const { text, cut } = attempt?.whole(shown, above) ?? shown;
      try {
        this.#unkept = !(await bridge.keep(this.#place, text, cut));
        if (this.#failed) [this.#failed, this.problem] = [false, ""];
        return true;
      } catch (e) {
        // Tried again when more is written, and when the window asks.
        [this.#changed, this.#failed] = [true, true];
        this.problem = W.notKept(String(e));
        return false;
      }
    });
  }

  /** Ends the program, keeps the text and forgets the terminal. */
  close() {
    screens.delete(this);
    this.#start++;
    if (this.#id !== undefined) bridge.close(this.#id).catch(() => {});
    this.#id = undefined;
    this.#sight.disconnect();
    this.#under.dispose();
    clearTimeout(this.#proof);
    // The console owes no answer any more: a late one would reach a terminal that is gone.
    void this.#sizes.forget();
    this.hush();
    this.#holder.remove();
    void this.keep().finally(() => this.#term.dispose());
  }

  focus() {
    this.#term.focus();
  }

  paste(sure: boolean) {
    if (sure) this.#into(this.pasting);
    this.pasting = "";
    this.focus();
  }

  /** Puts a text into the program as one paste, and no Enter after it. */
  async put(text: string): Promise<Pasted> {
    const answer = await this.#hears();
    if (answer === "pasted") this.#into(text);
    return answer;
  }

  touched = () => this.#touch.now();

  /** The key alone. Whether anything there would take it for an answer is for the caller to know. */
  enter(): boolean {
    if (this.stage !== "alive") return false;
    this.#term.input("\r");
    return true;
  }

  /** What would become of a paste now. */
  async #hears(): Promise<Pasted> {
    // The word of the program can be in the output that waits for the panel to be seen.
    if (this.stage === "alive") await new Promise<void>((done) => this.#draw(done));
    if (this.stage !== "alive") return "notRunning";
    return this.#term.modes.bracketedPasteMode ? "pasted" : "notUnderstood";
  }

  /** Files that were dropped here from Windows, by their paths. */
  drop(paths: string[]) {
    const [path, ...more] = paths;
    if (path === undefined) return;
    this.focus();
    if (!this.#pictures) this.#tell(W.picture.onlyText);
    else if (more.length) this.#tell(W.picture.several);
    else if (!isPicture(path)) this.#tell(W.picture.notPicture);
    else void this.#give(async () => path, W.picture.dropped);
  }

  /** Files from the clipboard, which holds no text. A picture there has no path. */
  #files([file, ...more]: Blob[]) {
    if (!file) return;
    if (!this.#pictures) this.#tell(W.picture.onlyText);
    else if (more.length) this.#tell(W.picture.several);
    else if (!file.type.startsWith("image/")) this.#tell(W.picture.notPicture);
    else if (file.size > LARGEST) this.#tell(W.picture.tooLarge(LARGEST / 1024 / 1024));
    else void this.#give(async () => bridge.keepPicture(this.#place, await file.arrayBuffer()), W.picture.pasted);
  }

  /** Puts the path of a picture into the program as one paste, with no Enter. Nothing is asked
   * for a path when the program would not hear a paste: typed, a path could answer a question. */
  async #give(path: () => Promise<string>, done: string) {
    if (this.#after !== undefined) return this.#tell(W.picture.busy);
    this.#after = "";
    const mine = this.#start;
    let found = "";
    let refused = "";
    try {
      let answer = await this.#hears();
      if (answer === "pasted") {
        found = await path();
        // The program can have ended meanwhile.
        answer = await this.#hears();
      }
      if (answer !== "pasted") refused = W.picture[answer];
    } catch (e) {
      refused = W.picture.other(String(e));
    }
    if (mine !== this.#start) return;
    const after = this.#after;
    this.#after = undefined;
    if (!refused) this.#into(quoted(found));
    void this.#write(after);
    this.#tell(refused || done, !!refused);
  }

  #tell(text: string, refused = true) {
    this.hush();
    this.notice = { text, refused, low: this.#term.buffer.active.cursorY < this.#term.rows / 2 };
    if (!refused) this.#silence = setTimeout(() => this.hush(), SAID_FOR);
  }

  /** Takes away what is said over the terminal. */
  hush() {
    clearTimeout(this.#silence);
    this.notice = null;
  }

  /** The last lines of what is on the screen and above it, as marking and copying them would
   * give. What the program wrapped by itself is broken here too. */
  async lines(count: number): Promise<string> {
    // The newest can wait in the page for the panel to be seen.
    await new Promise<void>((done) => this.#draw(done));
    return this.#lines(count).join("\r\n");
  }

  /** The last ones that begin in the row `from` or under it. */
  #lines(count: number, from = 0) {
    const buffer = this.#term.buffer.active;
    const found: string[] = [];
    let below = "";
    for (let y = buffer.length - 1; y >= from && found.length < count; y--) {
      const line = buffer.getLine(y);
      if (!line) continue;
      below = line.translateToString(true) + below;
      if (line.isWrapped && y > from) continue;
      // Under the last text the screen is empty.
      if (below || found.length) found.push(below.replaceAll("\u00a0", " "));
      below = "";
    }
    return found.reverse();
  }

  /** The one way of a pasted text into the program. xterm.js 6.0 puts the marks around it and
   * leaves what is in it as it is. The mark for the end begins with ESC: without it no text can
   * end the paste. */
  #into(text: string) {
    this.#term.paste(text.replace(COMMANDS, ""));
  }

  /** `done` says that the next piece can come. */
  #take(piece: Uint8Array, done: () => void) {
    this.#changed = true;
    if (this.#keeping.keep && !this.#unkept) this.#timer ??= setTimeout(() => void this.keep(), KEEP_EVERY);
    this.#kept.push(piece);
    this.#keptBytes += piece.length;
    if (this.#seen || this.#keptBytes > KEPT) this.#draw(done);
    else done();
  }

  #draw(done: () => void) {
    const kept = this.#kept;
    [this.#kept, this.#keptBytes] = [[], 0];
    for (const piece of kept) this.#sizes.write(piece);
    this.#sizes.write("", done);
  }

  #see(seen: boolean) {
    this.#seen = seen;
    // The size changes only after the output that was written for the old one.
    if (seen && this.#term.element) this.#draw(() => this.#fitted());
  }

  #hasRoom() {
    return this.#holder.clientWidth > 0 && this.#holder.clientHeight > 0;
  }

  #fitted() {
    // On another screen of the computer a row of the same height is another number for xterm.js.
    this.#letters();
    const size = this.#hasRoom() && this.#fit.proposeDimensions();
    // While the console is made its size is given already. It hears of a new one after that.
    if (!size || !size.cols || !size.rows || this.#opening) return;
    if (this.#id !== undefined && this.running) this.#sizes.want(size);
    else this.#sizes.alone(size);
  }

  /** One piece at a time, so that the letters arrive in the order they were typed. */
  async #write(text: string) {
    this.#typed += text;
    if (this.#writing) return;
    this.#writing = true;
    try {
      while (this.#typed && this.#id !== undefined) {
        const piece = this.#typed;
        this.#typed = "";
        await bridge.write(this.#id, piece);
      }
    } catch {
      // The program has ended; its end is told by the bridge.
      this.#typed = "";
    } finally {
      this.#writing = false;
    }
  }

  /** The keys of Windows Terminal. `false` leaves the key to the page. */
  #key(e: KeyboardEvent) {
    if (e.type !== "keydown") return true;
    const alt = altKey(e);
    if (alt) {
      this.#term.input(alt);
      e.preventDefault();
      return false;
    }
    // It closes the window. xterm.js 6.0 would give it to the program and to nobody else.
    if (e.key === "F4" && e.altKey && !e.ctrlKey && !e.shiftKey) return false;
    if (e.altKey || e.metaKey) return true;
    // Another tab of the window, if it has tabs. In a console it is only a Tab.
    if (e.key === "Tab" && e.ctrlKey) return false;
    const letter = e.ctrlKey && /^Key[CV]$/.test(e.code) ? e.code.at(-1) : "";
    const insert = e.code === "Insert";
    // The browser pastes by itself, and #pasted gets the text.
    if (letter === "V" || (insert && e.shiftKey && !e.ctrlKey)) return false;
    const copies = letter === "C" || (insert && e.ctrlKey && !e.shiftKey);
    if (!copies) return true;
    // Without a selection Ctrl+C is for the program; the other two do nothing.
    if (letter === "C" && !e.shiftKey && !this.#term.hasSelection()) return true;
    e.preventDefault();
    this.#copy();
    return false;
  }

  #copy() {
    if (!this.#term.hasSelection()) return;
    navigator.clipboard.writeText(this.#term.getSelection()).catch((e) => (this.problem = String(e)));
    this.#term.clearSelection();
  }

  /** Copies when something is selected, pastes when not. */
  #rightButton(e: MouseEvent) {
    e.preventDefault();
    e.stopPropagation();
    // A program that uses the mouse gets the button itself; with Shift it is ours.
    if (this.#term.modes.mouseTrackingMode !== "none" && !e.shiftKey) return;
    if (this.#term.hasSelection()) return this.#copy();
    navigator.clipboard
      .readText()
      .then((text) => (text ? this.#ask(text) : this.#askPicture()))
      .catch((e) => (this.problem = String(e)));
  }

  /** The clipboard holds no text: a picture, or nothing. */
  async #askPicture() {
    for (const item of await navigator.clipboard.read()) {
      const type = item.types.find((type) => type.startsWith("image/"));
      if (type) return this.#files([await item.getType(type)]);
    }
  }

  #pasted(e: ClipboardEvent) {
    e.preventDefault();
    e.stopPropagation();
    const text = e.clipboardData?.getData("text/plain") ?? "";
    const files = [...(e.clipboardData?.files ?? [])];
    // A table or a part of a page can come with its picture too: then the text is meant.
    if (!text && files.length) this.#files(files);
    else this.#ask(text);
  }

  #ask(text: string) {
    if (!text || this.stage !== "alive") return;
    const line = text.trimEnd();
    if (!/[\r\n]/.test(line)) this.#into(line);
    // A program that knows what a paste is does not run the lines one by one.
    else if (this.#term.modes.bracketedPasteMode) this.#into(text);
    else this.pasting = text;
  }
}
