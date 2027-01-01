// One conversation as the page sees it. The conversation itself lives in the bridge; here is
// only a copy for the time in which a panel shows it, and what is typed and not yet sent. What
// happens comes from the maker, and what the person decides goes to it: nothing here answers
// a request by itself.
import { tick } from "svelte";
import { withName, type Name } from "./names";
import { isWhy, kindOf, MOST, MOST_BYTES, refusal, tooMany, type Why } from "./pictures";
import type { Cannot, Decision, Drag, Entry, Found, Kind, Line, Maker, Opening, Picture, Question, Request, Search, Top, Update } from "./view";
import { visible } from "./visible";
import { hourOf, W } from "./words";

/** A picture that waits to be sent, and where the page itself draws it from. */
export type Attached = Picture & { shown: string; width: number; height: number; bytes: number };
/** A picture that must first be fetched. */
export type Coming = { name: string; file: () => Promise<File> };
/** What is typed in a place, also while its panel is not on the page. */
type Draft = { text: string; answers: Record<string, string>; pictures: Attached[]; skills: string[]; files: Name[] };
/** A message that is on its way out of the line, or back into it. */
type Typed = Omit<Draft, "answers">;
/** What was found for these letters, or why nothing could be looked for. */
export type Hunt = { letters: string } & (Search | { why: string });
/** What is typed goes to the disk so long after the first change, in milliseconds. */
const LATER = 1_000;
/** So long the first word of a bridge is waited for, before something that cannot go without it. */
const AT_MOST = 2_000;

/** So many letters of a conversation are drawn in one go, the newest first: with a long one the
 * page would stand still until all of it is drawn. */
const AT_ONCE = 40_000;

/** Pictures are left out, and so are the answers that were begun. */
const lineOf = ({ text, skills, files }: Line): Line => $state.snapshot({ text, skills, files });

/** Where the person types in a field with this text. Gives what brings the caret back there: a text that is
 * put in from outside takes it to its end. */
function caret(text: string) {
  const field = document.activeElement;
  if (!(field instanceof HTMLTextAreaElement) || field.value !== text) return () => {};
  const { selectionStart: from, selectionEnd: to, selectionDirection: way } = field;
  return () => field.setSelectionRange(from, to, way);
}

/** What is typed in one place and not sent, and what the bridge has of it for the disk. Every panel of
 * the place has the same one, also after another has left the page. */
class Field {
  readonly draft: Draft = $state({ text: "", answers: {}, pictures: [], skills: [], files: [] });
  /** The line that the bridge has, as far as the page knows; "" when that is not known. At first an
   * empty one: a field in which nothing was typed is never written over a line of before the closing
   * that is still to come. */
  #told = JSON.stringify({ text: "", skills: [], files: [] } satisfies Line);
  /** The line of before the closing is in the field, or was: it is taken once. */
  #taken = false;
  /** The page has taken a line or given one: what a panel that is opened from now on is told of it is
   * no news. */
  #knows = false;
  /** What the page gave while a first word was still to come: that word can hold it already. */
  readonly #own = new Set<string>();
  /** What is given to the bridge goes one after another, so that the last one stays. */
  #telling: Promise<void> = Promise.resolve();
  /** The panels that wait for the first word of the bridge. */
  readonly #waiting = new Set<Promise<void>>();
  readonly #give: (line: Line, moved: boolean) => Promise<void>;

  constructor(give: (line: Line, moved: boolean) => Promise<void>) {
    this.#give = give;
  }

  /** A panel is being opened. What this gives is told the line that comes with each word of the bridge,
   * also when that panel is no longer on the page: the bridge can have given it to no other. `null`:
   * there was none, or there will be no word. */
  opens(): (typed: Line | null) => void {
    let came = () => {};
    const word = new Promise<void>((done) => (came = done));
    const early = !this.#knows;
    this.#waiting.add(word);
    return (typed) => {
      if (typed && early && !this.#taken && !this.#own.has(typed.text)) this.#take(typed);
      if (!this.#waiting.delete(word)) return;
      if (this.#waiting.size) return came();
      this.#own.clear();
      // What was typed before that word is given now: its panel can have left without giving it.
      void (this.draft.text ? this.tell().catch(() => {}) : this.#telling).then(came);
    };
  }

  /** Takes the line of before the closing. What was typed meanwhile stands above it. */
  #take(kept: Line) {
    if (!this.#knows) this.#told = JSON.stringify(lineOf(kept));
    this.#taken = this.#knows = true;
    const now = this.draft;
    const same = now.text === kept.text;
    const above = same || !now.text || now.text.endsWith("\n") ? now.text : `${now.text}\n`;
    const files = kept.files.map((one) => ({ ...one, at: one.at + (same ? 0 : above.length) }));
    // In an empty field one goes on after the line, as the browser does it.
    const back = now.text ? caret(now.text) : undefined;
    now.files = [...now.files, ...files.filter((one) => !now.files.some((own) => own.at === one.at))];
    now.skills = [...new Set([...now.skills, ...kept.skills])];
    now.text = same ? now.text : above + kept.text;
    if (back) void tick().then(back);
  }

  /** Waits until every panel that is being opened has its first word, and what that changed is given. A
   * word that does not come is waited for no longer than this. */
  async settled() {
    if (this.#waiting.size) await Promise.race([Promise.all(this.#waiting), new Promise((over) => setTimeout(over, AT_MOST))]);
  }

  /** Gives the bridge the line as it is now, when that is news for it, and waits until it has it.
   * `moved`: see `Maker.typed`. */
  async tell(moved = false) {
    const line = lineOf(this.draft);
    const now = JSON.stringify(line);
    if (now === this.#told && !moved) return this.#telling;
    this.#told = now;
    this.#knows = true;
    if (this.#waiting.size) this.#own.add(line.text);
    const given = this.#telling.then(() => this.#give(line, moved));
    this.#telling = given.catch(() => void (this.#told = ""));
    await given;
  }
}

export type Waiting = Request | Question | Cannot;
export const waits = (e: Entry | Kind): e is Waiting => "state" in e && e.state === "waiting";

/** `T` and `Own` are what only the program of this maker has. Its panel adds what else is asked of
 * the program in a class of its own. */
export class Talk<T extends Top = Top, Own extends Kind = never> {
  top = $state.raw<T | null>(null);
  entries = $state<(Entry | Own)[]>([]);
  /** What waits for the person, the oldest first. */
  waiting: Waiting[] = $derived((this.entries as (Entry | Kind)[]).filter(waits));
  problem = $state("");
  /** Why the last message was not added to the turn. Its text is in the line again. */
  notAdded = $state("");
  hunt = $state.raw<Hunt | null>(null);
  draft: Draft;

  /** The letters that are looked for now, and those that came meanwhile. */
  #seeks: string | null = null;
  #wanted: string | null = null;
  /** What stands before this one is not drawn yet. */
  first = $state(0);
  /** The person has ticked that the text of another computer goes with the first message. */
  gives = $state(false);
  /** The turns whose steps the person has opened, by the entry before which the line stands. */
  opened = $state.raw<ReadonlySet<number>>(new Set());
  /** Which pictures were not taken, and why. */
  refused = $state<string[]>([]);
  /** So many times pictures came and are still being read. */
  reading = $state(0);
  #refusedAt = -Infinity;
  /** Taken before everything on the page is replaced; gives what brings the reading back. */
  hold: (() => (() => void) | undefined) | null = null;
  /** Names a file at the caret, while the line for writing is on the page. */
  name: ((file: Found) => void) | null = null;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** A message is on its way from the line to the queue: until it is there, the disk has it in the line. */
  #toQueue = false;
  readonly #room: Room<T, Own>;
  readonly #field: Field;
  readonly place: string;

  constructor(room: Room<T, Own>, place: string) {
    this.#room = room;
    this.place = place;
    this.#field = room.field(place);
    this.draft = this.#field.draft;
  }

  get #maker() {
    return this.#room.maker;
  }

  // ---- What the class of a panel says of its program ----

  /** Whether the program can take a message now, as far as only this maker knows: one that begins
   * a turn, or with `adds` one for the turn that goes on. */
  protected free(adds: boolean) {
    void adds;
    return true;
  }
  /** Why the pictures that wait cannot go with the next message. Empty when they can. */
  get blind() {
    return "";
  }
  /** What a menu shows and may come a moment after it is opened. */
  get lists(): unknown {
    return null;
  }
  /** How a skill is called in the text of a message. */
  protected called(skill: string) {
    return skill;
  }
  /** Whether this is a command of the program itself and no message to it. */
  isCommand(text: string) {
    void text;
    return false;
  }
  /** Another word of how the conversation stands has come. */
  protected told(top: T) {
    if (top.server.stage !== "alive") this.hunt = null;
  }

  /** Shows what the bridge has, or starts it. The answer is for leaving the page. */
  show(program: string, how: Opening = {}) {
    let here = true;
    const typed = this.#field.opens();
    const take = (update: Update<T, Own>) => {
      typed(update.typed);
      if (here) this.#take(update);
    };
    const opened = this.#maker.open(this.place, program, take, how);
    opened.catch((e) => {
      typed(null);
      this.problem = String(e);
    });
    this.#room.live.add(this);
    return () => {
      here = false;
      this.#room.live.delete(this);
      void this.tell();
      opened.then((panel) => this.#maker.leave(this.place, panel)).catch(() => {});
    };
  }

  /** One more part of what is older. */
  older() {
    this.first = partOf(this.entries, this.first);
  }

  /** Gives the bridge what is typed, soon after each change. */
  remember() {
    void lineOf(this.draft);
    // Before the first word of the bridge its own line of before the closing may still come.
    if (this.top) this.#timer ??= setTimeout(() => void this.tell(), LATER);
  }

  /** The same at once. `moved`: see `Maker.typed`. */
  async tell(moved = false) {
    clearTimeout(this.#timer);
    this.#timer = undefined;
    if ((this.#toQueue && !moved) || !this.top) return;
    await this.#field.tell(moved).catch((e) => (this.problem = String(e)));
  }

  #take({ whole, top, entries, added }: Update<T, Own>) {
    // The line about before the closing goes, or all that is read is replaced.
    const moves = whole || (top && (top.rests !== this.top?.rests || !top.earlier !== !this.top?.earlier));
    const back = moves && this.entries.length ? this.hold?.() : undefined;
    if (back) void tick().then(back);
    if (whole) {
      this.opened = new Set();
      const all = entries.map(([, entry]) => entry);
      // Whoever reads further up needs it whole, to find the same place again.
      this.first = back ? 0 : partOf(all, all.length);
      this.entries = all;
    } else {
      for (const [at, entry] of entries) this.entries[at] = entry;
    }
    if (top) {
      this.top = top;
      if (!top.above) this.gives = false;
      this.told(top);
    }
    for (const [at, more] of added) {
      const entry = this.entries[at];
      if (entry && isAnswer(entry)) entry.text += more;
    }
  }

  /** Whether a line can be sent now. */
  get ready() {
    const t = this.top;
    return !!t && t.server.stage === "alive" && this.free(false) && !t.turn;
  }

  get #something() {
    return !!this.draft.text.trim() || this.draft.pictures.length > 0 || this.reading > 0;
  }

  get canSay() {
    return this.ready && !this.#moves && !this.blind && this.#something;
  }

  /** The text of another computer that can go with the message that is sent now. */
  get offers() {
    const t = this.top;
    return (t?.server.stage === "alive" && !t.turn && t.above) || null;
  }

  /** A message that begins a turn. */
  #says: Maker<T, Own>["add"] = (place, text, ...more) =>
    this.gives && this.offers && !this.isCommand(text) ? this.#maker.say(place, text, ...more, true) : this.#maker.say(place, text, ...more);

  async say() {
    if (!this.canSay || !(await this.#read()) || !this.canSay) return;
    this.problem = this.notAdded = "";
    this.#send(this.#says).catch((e) => (this.problem = String(e)));
  }

  /** Whether a line can be added to the turn that goes on. */
  get takesMore() {
    const t = this.top;
    return !!t && t.server.stage === "alive" && t.turn === "works" && this.free(true);
  }

  get canAdd() {
    return this.takesMore && !this.#moves && this.#something;
  }

  async add() {
    if (!this.canAdd || !(await this.#read()) || !this.canAdd) return;
    this.problem = this.notAdded = "";
    this.#send((...what) => this.#maker.add(...what)).catch((e) => (this.notAdded = String(e)));
  }

  // ---- The message that waits for the end of the turn ----

  /** Whether the maker has a queue. Without one the page says nothing of it. */
  get queues() {
    return !!this.#maker.queue && !!this.#maker.unqueue;
  }

  /** Whether there is a turn whose end a message can wait for. There is place for one. */
  get takesQueued() {
    const t = this.top;
    return this.queues && !!t && t.server.stage === "alive" && (t.turn === "asked" || t.turn === "works") && !t.queued;
  }

  get canQueue() {
    return this.takesQueued && !this.#moves && this.#something;
  }

  /** Puts what is typed on the queue. When it goes is decided by the bridge, never here. */
  async queue() {
    if (!this.canQueue || !(await this.#read()) || !this.canQueue) return;
    this.problem = this.notAdded = "";
    this.#toQueue = true;
    const what = this.#out();
    const { text, skills, files, pictures } = what;
    try {
      await this.#maker.queue!(this.place, { text, skills, files }, pictures.map(({ name, url }) => ({ name, url })));
      pictures.forEach(forget);
    } catch (e) {
      this.#back(what);
      this.notAdded = String(e);
    }
    this.#toQueue = false;
    void this.tell();
  }

  /** Whether the message on the queue can go at a press. */
  get canSendQueued() {
    const one = this.top?.queued;
    return !!one && !one.goes && !!(one.text.trim() || (one.pictures.length && !one.lost)) && (this.ready || this.takesMore);
  }

  /** A message that was on the queue is on its way. Nothing else is sent before it: what is typed
   * meanwhile stays in the line. */
  #moves = $state(false);
  /** Takes the message off the queue for a press of the person. */
  async #off(then: (what: Typed) => unknown) {
    if (this.#moves || !this.top?.queued) return;
    this.#moves = true;
    this.problem = this.notAdded = "";
    try {
      const { line, pictures } = await this.#maker.unqueue!(this.place);
      const all: Attached[] = [];
      for (const { name, url } of pictures) {
        const file = async () => new File([Uint8Array.from(atob(url.slice(url.indexOf(",") + 1)), (one) => one.charCodeAt(0))], name);
        await attached({ name, file }, false).then((one) => all.push(one), (why) => this.refused.push(why));
      }
      await then({ ...line, pictures: all });
    } catch (e) {
      this.problem = String(e);
    } finally {
      this.#moves = false;
      // Also when it could not be sent: then it is in the line again.
      void this.tell(true);
    }
  }

  /** Back into the line, before what is typed there. */
  changeQueued = () => this.#off((what) => this.#back(what));
  dropQueued = () => this.#off(({ pictures }) => pictures.forEach(forget));
  /** As if it was typed and sent now. What cannot be sent comes back into the line. */
  sendQueued() {
    if (!this.canSendQueued) return;
    return this.#off((what) =>
      this.takesMore
        ? this.#send((...one) => this.#maker.add(...one), what).catch((e) => (this.notAdded = String(e)))
        : this.#send(this.#says, what),
    );
  }

  /** Takes what is typed out of the line. */
  #out(): Typed {
    const { text, pictures, files } = $state.snapshot(this.draft) as Draft;
    // One whose name was taken out of the text again does not go.
    const skills = this.draft.skills.filter((name) => text.split(/\s+/).includes(this.called(name)));
    Object.assign(this.draft, { text: "", pictures: [], skills: [], files: [] });
    this.refused = [];
    // At once: what was sent must not come back after a sudden end.
    void this.tell();
    return { text, pictures, files, skills };
  }

  /** Nothing that was typed is lost, also what was typed meanwhile. */
  #back({ text, pictures, files, skills }: Typed) {
    const now = this.draft;
    const before = now.text && text ? `${text}\n` : text;
    now.files = [...files, ...now.files.map((one) => ({ ...one, at: one.at + before.length }))];
    now.text = before + now.text;
    now.skills = [...new Set([...skills, ...now.skills])];
    now.pictures = [...pictures, ...now.pictures];
  }

  /** Gives what is typed away, and brings it back when it was not taken. */
  async #send(how: Maker<T, Own>["add"], what = this.#out()) {
    const { text, pictures, files, skills } = what;
    const given = pictures.map(({ name, url }) => ({ name, url }));
    const named = files.map(({ at, name, path }) => ({ at, name, path }));
    try {
      await how(this.place, text, given, skills, named);
      pictures.forEach(forget);
    } catch (e) {
      this.#back(what);
      throw e;
    }
  }

  /** Looks for files by these letters: one search at a time, and after it only the last letters
   * that came meanwhile. */
  seek(letters: string) {
    if (!letters) return void (this.#wanted = this.hunt = null);
    if (this.#seeks !== null) return void (this.#wanted = letters === this.#seeks ? null : letters);
    if (this.hunt?.letters === letters) return;
    this.#seeks = letters;
    const take = (found: Search | { why: string }) => {
      const next = this.#wanted;
      this.#seeks = this.#wanted = null;
      this.hunt = { letters, ...found };
      if (next) this.seek(next);
    };
    this.#maker.findFiles(this.place, letters).then(take, (e) => take({ why: String(e) }));
  }

  /** The list is closed: an answer that still comes is no news. */
  noSeek() {
    this.#wanted = this.hunt = null;
  }

  /** A message waits for the pictures that are still being read. One that was refused only now
   * holds the message: the person has not seen yet that it goes without it. */
  async #read() {
    await this.#room.added(this.place);
    return !this.refused.length || performance.now() - this.#refusedAt > 1500;
  }

  /** Takes pictures for the message, in the order in which they came. What is not taken is told
   * in `refused`, and nothing else of the message changes. */
  attach(files: Iterable<File | Coming>, pasted = false) {
    const all = [...files];
    if (!all.length) return;
    if (!this.reading) this.refused = [];
    this.reading++;
    void this.#room.next(this.place, async () => {
      let left = 0;
      for (const one of all) {
        if (this.draft.pictures.length >= MOST) left++;
        else await this.#attach(one, pasted);
      }
      if (left) this.refused.push(tooMany(left));
      if (this.refused.length) this.#refusedAt = performance.now();
      this.reading--;
    });
  }

  async #attach(given: File | Coming, pasted: boolean) {
    try {
      this.draft.pictures.push(await attached(given, pasted));
    } catch (why) {
      this.refused.push(why as string);
    }
  }

  /** Adds what the window gives after the pictures that are still being read. From now on a message
   * waits for it as for them. */
  after<T>(add: () => Promise<T>) {
    this.reading++;
    return this.#room.next(this.place, add).finally(() => this.reading--);
  }

  detach(picture: Attached) {
    this.refused = [];
    this.draft.pictures = this.draft.pictures.filter((one) => one.shown !== picture.shown);
    forget(picture);
  }

  /** Writes the name of the skill at the beginning, where the program looks for it. */
  useSkill(name: string) {
    if (!this.draft.skills.includes(name)) this.draft.skills.push(name);
    const before = `${this.called(name)} `;
    if (this.draft.text.split(/\s+/).includes(before.trimEnd())) return;
    this.draft.files = this.draft.files.map((one) => ({ ...one, at: one.at + before.length }));
    this.draft.text = before + this.draft.text;
  }

  watchDrops = (take: (drag: Drag) => void) => this.#maker.watchDrops(take);
  takeDropped = (number: number) => this.#maker.takeDropped(number);
  openLink = (address: string) => this.do(this.#maker.openLink(address));

  decide = (number: number, decision: Decision) => this.do(this.#maker.decide(this.place, number, decision));
  reply = (number: number, answers: Record<string, string>) => this.do(this.#maker.reply(this.place, number, answers));
  start = (fresh: boolean) => this.do(this.#maker.start(this.place, fresh));
  stop = () => this.do(this.#maker.stop(this.place));
  end = () => this.do(this.#maker.end(this.place));

  protected do(asked: Promise<void>) {
    this.problem = "";
    asked.catch((e) => (this.problem = String(e)));
  }
}

const isAnswer = (e: Entry | Kind): e is Extract<Entry, { kind: "answer" }> => e.kind === "answer";

/** Where the part begins that ends before `end`. */
function partOf(all: unknown[], end: number) {
  let letters = 0;
  while (end > 0 && letters < AT_ONCE) letters += JSON.stringify(all[--end]).length;
  return end;
}

/** The picture as it waits to be sent, or words on why it is not taken. */
async function attached(given: File | Coming, pasted: boolean): Promise<Attached> {
  let name = given.name;
  let shown = "";
  try {
    const file = given instanceof File ? given : await given.file();
    name = file.name;
    if (file.size > MOST_BYTES) throw "size";
    const kind = kindOf(new Uint8Array(await file.slice(0, 12).arrayBuffer()));
    if (!kind) throw "kind";
    const picture = new Blob([file], { type: kind });
    shown = URL.createObjectURL(picture);
    const image = new Image();
    image.src = shown;
    // A program can leave out one that it cannot open, and tell only the model.
    await image.decode().catch(() => Promise.reject("broken"));
    const url = await new Promise<string>((done, failed) => {
      const reader = new FileReader();
      reader.onload = () => done(reader.result as string);
      reader.onerror = () => failed("unread");
      reader.readAsDataURL(picture);
    });
    const [width, height] = [image.naturalWidth, image.naturalHeight];
    // The browser gives every picture of the clipboard this name.
    const called = pasted && name === "image.png" ? W.picture.pastedAt(hourOf(new Date())) : visible(name);
    return { name: called, url, shown, width, height, bytes: file.size };
  } catch (why) {
    if (shown) URL.revokeObjectURL(shown);
    throw why instanceof Barred ? why.message : refusal(name, (typeof why === "string" ? why : "unread") as Why);
  }
}

/** The bridge says in words why the file itself is not given. */
class Barred extends Error {}

/** Adds a picture that the window gives to what waits in a place. */
async function join(draft: Draft, picture: Coming) {
  if (draft.pictures.length >= MOST) throw tooMany(1);
  draft.pictures.push(await attached(picture, false));
}

const forget = (picture: Attached) => URL.revokeObjectURL(picture.shown);

/** All conversations of one maker in this window: what is typed in them, and what the window does
 * with one that may not be on the page. */
export class Room<T extends Top = Top, Own extends Kind = never> {
  /** By the place, also while no panel shows it. */
  readonly #fields = new Map<string, Field>();
  /** Those that are on the page. */
  readonly live = new Set<Talk<T, Own>>();
  /** The last of the pictures that are being added in each place, also while no panel shows it. */
  readonly #adding = new Map<string, Promise<unknown>>();

  readonly maker: Maker<T, Own>;

  constructor(maker: Maker<T, Own>) {
    this.maker = maker;
  }

  /** What is typed in this place. */
  field(place: string) {
    let field = this.#fields.get(place);
    if (!field) this.#fields.set(place, (field = new Field((line, moved) => this.maker.typed(place, line, moved))));
    return field;
  }

  /** Adds pictures in this place after those that came before them: a small one does not overtake a
   * large one. */
  next<R>(place: string, add: () => Promise<R>): Promise<R> {
    const adding = this.#adding.get(place) ?? Promise.resolve();
    const added = adding.then(add);
    this.#adding.set(place, added.catch(() => {}));
    return added;
  }

  /** Waits for the pictures that came to this place until now. */
  added = (place: string) => this.#adding.get(place);

  #here(place: string) {
    return [...this.live].find((talk) => talk.place === place);
  }

  /** What is typed in a place whose server runs. A line of before the closing that is still to come is
   * waited for: what the window adds stands beside it, and not in its place. */
  async #fieldOf(place: string) {
    const here = (await this.maker.standing()).find((one) => one.place === place);
    const field = here?.server.stage === "alive" ? this.#fields.get(place) : undefined;
    await field?.settled();
    return field && this.#has(place, field) ? field : undefined;
  }

  /** Whether the place was not closed meanwhile. */
  #has = (place: string, field: Field) => this.#fields.get(place) === field;

  /** Names a file of the project in the line of this place that is not sent yet, as a choice from the
   * list of `@` does: at the caret, or at the end when the panel is not on the page. Sends nothing.
   * `path` is in the folder of the project, or whole. What `@` leaves out is refused: an `Error` says
   * in words why. */
  nameFile = async (place: string, path: string): Promise<"put" | "notRunning"> => {
    const field = await this.#fieldOf(place);
    if (!field) return "notRunning";
    const file = await this.maker.nameFile(place, path).catch((why) => Promise.reject(new Error(String(why))));
    // Closed while it was looked at.
    if (!this.#has(place, field)) return "notRunning";
    const talk = this.#here(place);
    if (talk?.name) talk.name(file);
    else {
      const { draft } = field;
      const { text, names } = withName(draft.text, draft.files, draft.text.length, file);
      Object.assign(draft, { text, files: names });
    }
    await field.tell().catch(() => {});
    return "put";
  };

  /** Adds a picture of the project to the message of this place that is not sent yet, as a dropped one
   * is added. Sends nothing. `path` as above. One that is not taken is an `Error` with the words of a
   * dropped one. */
  addPicture = async (place: string, path: string): Promise<"put" | "notRunning"> => {
    const name = path.slice(Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")) + 1);
    const file = () =>
      this.maker.projectPicture(place, path).then(
        (bytes) => new File([bytes], name),
        (why) => Promise.reject(isWhy(why) ? why : new Barred(`${visible(name)}: ${why}`)),
      );
    const add = async () => {
      const field = await this.#fieldOf(place);
      if (!field) return "notRunning";
      await join(field.draft, { name, file });
      if (this.#has(place, field)) return "put";
      // Closed while it was read: nobody else lets go of it.
      field.draft.pictures.forEach(forget);
      return "notRunning";
    };
    return (this.#here(place)?.after(add) ?? this.next(place, add)).catch((why) => Promise.reject(new Error(String(why))));
  };

  /** Adds a text to the line of this place that is not sent yet, below what is typed there. Sends
   * nothing. Line breaks and tabs arrive, every other control character is left out. */
  putInto = async (place: string, text: string): Promise<"put" | "notRunning"> => {
    const field = await this.#fieldOf(place);
    if (!field) return "notRunning";
    const { draft } = field;
    const clean = text.replace(/\r\n?/g, "\n").replace(/[^\P{Cc}\n\t]/gu, "");
    const apart = draft.text && !draft.text.endsWith("\n") ? "\n" : "";
    draft.text += apart + clean;
    // Its panel may be off the page.
    await field.tell().catch(() => {});
    return "put";
  };

  /** Writes all conversations of this window with what is typed in them, for a window that is about
   * to close. Gives the places that could not be written. */
  keepConversations = async (): Promise<string[]> => {
    await Promise.all([...this.#fields.values()].map((field) => field.settled()));
    await Promise.all([...this.live].map((talk) => talk.tell()));
    return this.maker.keep();
  };

  /** Removes what is kept of this place, for a session that is removed for good. After
   * `closeConversation(place)`: one that is open is written again. */
  forgetConversation = (place: string) => this.maker.forget(place);

  /** Ends the server of this place and forgets the conversation here. The program keeps its own copy, and
   * what is kept on the disk stays. */
  closeConversation = async (place: string) => {
    const field = this.#fields.get(place);
    if (field?.draft.text) await field.settled();
    await field?.tell().catch(() => {});
    field?.draft.pictures.forEach(forget);
    this.#fields.delete(place);
    this.#adding.delete(place);
    await this.maker.close(place);
  };
}
