import { tick } from "svelte";
import { K } from "./copies/words";
import * as desk from "./desk";
import * as accounts from "./accounts";
import { First } from "./first.svelte";
import type { Moment, Seen } from "./accounts";
import { changeNotes } from "./changeNotes";
import { canTalk, wayOfNew } from "./firstSteps";
import { type FoundPage, nameOfPage, type PageName } from "./pageNames";
import { handOver, takeBack } from "desk-claude-panel";
import { forTerminal, type TreeFile } from "../../../panels/files/src";
import { showWaiting, type Where } from "desk-overview-panel";
import { closeTerminal, forget, forgetPictures, keepTerminals, type OpenFile, pasteInto, terminalAt } from "desk-terminal-panel";
import { fromHere } from "../../../panels/keys/src/late";
import { moved } from "../../../panels/order/src";
import { asTrouble, draftsGo, unsavedWords } from "../../../panels/parcel/src";
import { sizes } from "./look.svelte";
import { type Doc, Opened } from "./files.svelte";
import { orderOf, partsOf, type Placed } from "./groups";
import { harness } from "./harness.svelte";
import { refusal } from "./hand";
import { everyPanel, isBusy, isClaude, type Panel, panelOf, runs, type Standing, type Talk, type Talking } from "./talks";
import { ownOf, secretUses } from "../../../panels/secret-use/src";
import { behindOf } from "./behind";
import { begin as beginTasks, showTask, tasks, troubleWords, unapproved } from "./tasks";
import { keepTables, newOpinions } from "./tables";
import { isLive, isPlainLive, placeOf, type Plain, type Terminal, terminalOf } from "./terminals";
import { paidTo, serviceId, type Service, services } from "./otherModels";
import { choosePlaceModel, modelPlaces, type Place } from "./modelPlaces";
import { PROGRAMS, type Program } from "./programs";
import { Q } from "./sessionWords";
import type { Client, Panels, Profile, Project, Session, Sessions, Way } from "./desk";

const inOrder = new Intl.Collator("bg", { numeric: true, sensitivity: "base" });

/** A conversation that was let open is known to the Rust side much sooner. */
const LATE = 1000;
/** Between two questions about a folder that is not there. */
const LOOK_AGAIN = 2000;

/** For a disk that does not answer. While the window closes it is a little less than
 * src-tauri/src/closing.rs waits. */
const LAST_WORDS = 5000;
/** Of that, for a step after which the next one is made in any case. */
const ONE_STEP = 1000;
const atMost = <T, U>(ms: number, work: Promise<T>, instead: U) =>
  Promise.race([work, new Promise<U>((r) => setTimeout(() => r(instead), ms))]);

/** In points: a narrower window has no room for the left edge beside the three places of a project. */
const NARROW = 1000;

/** Where one writes to a session: in its terminal, or in the line of its conversation. */
export const LINE = ":is(.terminal, .talk) textarea";
/** That of the session in front: with two side by side, of the half that has the keyboard. */
export const FRONT_LINE = `[data-half][data-front] ${LINE}`;

/** No half of the place of the sessions is narrower, in points: about 37 letters of a terminal. */
export const HALF = 300;
const EQUAL = 500;

/** The places of the two tabs that stand side by side. */
export type Halves = { left: string; right: string };

/** What may stand on the right in the room of the editor. */
export type Beside = "tasks" | "changes" | "table" | "board";

/** The client, open so that the user logs in or looks who is logged in, and what was known
 * when it was opened. The Rust side decides by the same answer which of the two it is. */
export type Visit = { terminal: Terminal; since: number; why: "login" | "look" };

/** What stands in the row under the projects: a session that is not closed, or a plain terminal. */
export type Tab = { place: string; name: string } & (
  | { session: Session; plain?: undefined }
  | { session?: undefined; plain: Plain }
);

/** What waits for an answer because something is not saved or not finished. */
export type Leaving = "window" | { project: Project; how: "close" | "remove" | "bring" };

const without = (all: ReadonlySet<number>, id: number): ReadonlySet<number> => new Set([...all].filter((one) => one !== id));

/** What a check answered, or what is wrong with the asking itself. */
type Said = { seen: Seen | null; problem: string };

const noAccount = (client: Client, listed: Profile[]) =>
  listed.every((p) => p.client !== client)
    ? Q.room.noneListed(desk.clients[client])
    : Q.room.noneAllowed(desk.clients[client]);

/**
 * What the window shows: the projects, the row of tabs and what is in front. A change is
 * drawn at once and written after it, one write at a time and in order, so that the last
 * one written is the last one made.
 */
/** A place where he was: a page under the first tab, or a project that was in front. `at`: the button
 * there that led on. */
interface Stood {
  page: PageName;
  project: number | null;
  at?: string;
}

/** Pages that show one project and go with it. */
const OF_A_PROJECT: ReadonlySet<PageName> = new Set(["helpers", "versions", "copies"]);

class Room {
  ready = $state(false);
  projects = $state.raw<Project[]>([]);
  /** Ids of the open projects, in the order of the tabs. */
  tabs = $state.raw<number[]>([]);
  /** The project in front; null is the fixed first tab. */
  front = $state<number | null>(null);
  /** All accounts, also those off the list: a session keeps the name of its account. */
  profiles = $state.raw<Profile[]>([]);
  /** Those that are offered. */
  listed = $derived(this.profiles.filter((p) => p.offSince === null));
  /** From which another model can come. */
  services = $state.raw<Service[]>([]);
  /** The places of „Други модели“, by what is on this computer. Nobody is asked for them. */
  places = $state.raw<Place[]>([]);
  /** New sessions in which he pressed „Друг модел“ and has chosen none yet. */
  wantsOther = $state.raw<ReadonlySet<number>>(new Set());
  profilesFolder = $state("");
  /** The number of this program. */
  version = $state("");
  missing = $state.raw<ReadonlySet<number>>(new Set());
  problem = $state("");
  /** The project added last, to be shown in the list. */
  added = $state<number | null>(null);
  /** The database did not open, so nothing can be added to it. */
  shut = $state(false);
  /** Why it did not, when the data is of a newer program. */
  older = $state.raw<desk.Older | null>(null);
  /** What stands under the first tab. */
  page = $state<PageName>("projects");
  /** Where he was before each page that was opened over another, the last one at the end. */
  #trail = $state.raw<readonly Stood[]>([]);
  /** The nearest of them that is still there, or the overview. */
  #nearest = $derived(this.#trail.findLastIndex(({ page, project }) =>
    project !== null ? this.tabs.includes(project) : !OF_A_PROJECT.has(page) || this.projects.some((p) => p.id === (page === "helpers" ? this.helpersOf : page === "copies" ? this.copiesOf : this.versionsOf)),
  ));
  /** The way back of every page: to where he came from, by its name. */
  back = $derived.by(() => {
    const to = this.#trail[this.#nearest];
    const project = this.projects.find((p) => p.id === to?.project);
    return { words: `← ${project?.name ?? nameOfPage(to?.page ?? "projects")}`, go: this.goBack };
  });
  /** The last project on that way, or null. */
  cameFrom = $derived(this.#trail.findLast(({ project }) => project !== null)?.project ?? null);
  /** The sessions that were begun in a terminal because of the version of their Codex, with that version. */
  otherCodex = $state.raw<ReadonlyMap<number, string>>(new Map());
  /** What Codex said last. A new session goes by it at once, and by the answer when that is another. */
  #codex: string | null = null;
  /** For „Първи стъпки“: the project that was added there, or the one that was in front last. */
  firstProject = $derived(
    this.projects.find((p) => p.id === this.added) ?? [...this.projects].sort((a, b) => (b.lastFront ?? 0) - (a.lastFront ?? 0))[0] ?? null,
  );
  /** By session, the answer after a login that was made from here: „Твоят ли е?“ is asked of it alone. */
  #ownLogins = $state.raw<ReadonlyMap<number, number>>(new Map());
  /** The project that the page of the helpers is of. */
  helpersOf = $state<number | null>(null);
  /** And that of the versions. */
  versionsOf = $state<number | null>(null);
  /** And that of the separate copies. */
  copiesOf = $state<number | null>(null);
  /** The page of the uses was opened for the line there. */
  toLine = false;
  /** Whose ideas the page of them shows; `undefined` is all, null is those for no project. */
  ideasOf = $state<number | null | undefined>();
  /** The account that the page of the accounts was opened for. */
  account = $state<string | null>(null);
  /** The session that was being started when a new account was asked for: the page of the accounts
   * then opens with that form, and leads back to it. */
  #asks = $state.raw<{ project: number; session: number } | null>(null);
  /** The same, while there is such a session. */
  asksFor = $derived.by(() => {
    const project = this.projects.find((p) => p.id === this.#asks?.project);
    const session = project?.sessions.find((s) => s.id === this.#asks?.session && !s.closed);
    return project && session ? { project, session } : null;
  });
  /** The project whose settings are asked for from another place, and whether they lead back to it. */
  wantsSettings = $state.raw<{ project: number; leadsBack: boolean } | null>(null);
  /** The terminals of the started sessions, by session. They go on when nobody sees them. */
  terminals = $state.raw<ReadonlyMap<number, Terminal>>(new Map());
  /** The conversations outside a terminal that were opened, by session. They too go on. */
  talks = $state.raw<ReadonlyMap<number, Talk>>(new Map());
  /** The last answer about the account of each session. */
  seen = $state.raw<ReadonlyMap<number, Seen>>(new Map());
  /** The sessions whose client is asked now who is logged in. */
  checking = $state.raw<ReadonlySet<number>>(new Set());
  visits = $state.raw<ReadonlyMap<number, Visit>>(new Map());
  /** The conversations with Claude Code that are on their way to a terminal, or back from one. */
  readonly #crossing = new Set<number>();
  /** The numbers of conversations that were given to the database since the start. */
  #kept = new Map<number, string>();
  /** Whether the texts of the sessions stay after the closing. */
  keepTexts = $state(true);
  /** How often what stands in a place was closed under it: its view is then made anew. */
  #rounds = $state.raw<ReadonlyMap<string, number>>(new Map());
  /** The sessions that are being removed: nothing of them is opened any more. */
  parting = $state.raw<ReadonlySet<number>>(new Set());
  /** The session whose view wants the question about a new conversation, which its tab asks. */
  wantsFresh = $state<number | null>(null);
  /** What the database has of each project, to write only what has changed. */
  #left = new Map<number, string>();
  /** The user has read that the last texts could not be kept. */
  #lostTold = false;
  /** The page „Запази проекта“, in the middle or folded beside the tabs, and what it says of the
   * texts that are not saved. */
  saves = $state.raw<{ project: number; name: string; note: string } | null>(null);
  /** Its file is being written now. */
  saveRuns = $state(false);
  /** The page „Вземи проект“ is open. */
  brings = $state(false);
  /** The name of the project that is being changed by it now. */
  changes = $state<string | null>(null);
  /** What an end of the program would cut, in the words of the question about it. */
  parcels = $derived([
    ...(this.saves && this.saveRuns ? [Q.room.saves(this.saves.name)] : []),
    ...(this.changes === null
      ? []
      : [Q.room.brings(this.changes)]),
  ]);
  #agreed: ((yes: boolean) => void) | null = null;
  #came: Promise<void> = Promise.resolve();
  /** The plain terminals. After a restart they stand in their tabs and nothing runs in them. */
  plain = $state.raw<Plain[]>([]);
  /** By project, the plain terminal that stands in place of the chosen session. */
  #shown = $state.raw<ReadonlyMap<number, string>>(new Map());
  /** By project, the two tabs that the user wants side by side. The one with the keyboard is the
   * one in front, `tabOf`, and it is always one of the two. */
  #halves = $state.raw<ReadonlyMap<number, Halves>>(new Map());
  /** By project, the part of the left half in thousandths. */
  #parts = $state.raw<ReadonlyMap<number, number>>(new Map());
  /** By project, the tab that was in front before the one that is now. */
  #before = new Map<number, string>();
  /** By project, the two that stood side by side last. */
  #lastTwo = new Map<number, Halves>();
  /** By project, how often a session was chosen. An answer to what was asked before the last time
   * does not know of it. */
  #choices = new Map<number, number>();
  /** How wide the place of the sessions is, in the project in front. */
  placeWidth = $state(0);
  /** The tab that was opened last, and whether the keyboard goes with it. Without a place it
   * is the one that comes next: a new session has no number before the Rust side gives it. */
  #opened: { place: string; keyboard: boolean; may?: () => boolean } | null = null;
  /** The questions for a version that have no answer yet. */
  #looks = new Map<Client, Promise<desk.Look>>();
  #checks = new Map<number, { moment: Moment; one: First<Seen>; said: Promise<Said> }>();
  /** The presses on „Пусни“ that have no answer yet, by session. Here and not in the view: who goes away
   * and comes back finds the same one, and no button that would start a second time. */
  waiting = $state.raw<ReadonlyMap<number, Pick<First<unknown>, "late" | "over" | "again">>>(new Map());
  /** The sessions of which a press waits for his word on the key of an MCP server. By press: a later one is
   * another. */
  asksKey = $state.raw<ReadonlyMap<number, symbol>>(new Map());
  /** Before the start, for later Claude Code would not wait long for him. `start` runs while the press still
   * stands here: between the two the field for what he types would be gone, and his next letter with it. */
  async askKeys<T>(id: number, start: () => T | Promise<T>): Promise<T | false> {
    if (this.asksKey.has(id)) return false;
    const mine = Symbol();
    this.asksKey = new Map(this.asksKey).set(id, mine);
    const holds = () => this.asksKey.get(id) === mine;
    try {
      // Without an answer of the program the servers ask when they start.
      return (await desk.askServerKeys(id).catch(() => true)) && holds() && start();
    } finally {
      if (holds()) this.#noKeyAsked(id);
    }
  }
  #noKeyAsked(id: number) {
    this.asksKey = new Map([...this.asksKey].filter(([other]) => other !== id));
  }
  /** The start does not come. `left`: he has gone from the panel that would start, and is told so. */
  forgetKeys(id: number, left = false) {
    this.#noKeyAsked(id);
    void desk.forgetServerKeys(id, left).catch(() => {});
  }
  /** By project, the files of the open tabs that were in front at least once. */
  files = $state.raw<ReadonlyMap<number, Opened>>(new Map());
  /** Why the folder of a project cannot be shown. */
  filesProblem = $state.raw<ReadonlyMap<number, string>>(new Map());
  #opening = new Map<number, symbol>();
  /** Whether there are tasks; null until the Rust side has said. */
  work = $state.raw<desk.TasksStanding | null>(null);
  /** By project, what its place on the right shows and not the editor. */
  beside = $state.raw<ReadonlyMap<number, Beside>>(new Map());
  /** How many places of sessions are on the page: one, or none. For a moment two, when the project in
   * front changes. */
  sessionPlaces = $state(0);
  leaving = $state.raw<Leaving | null>(null);
  /** The left edge, as it is kept. The Rust side has the first one. */
  edge = $state.raw<desk.Edge>({ shown: false, width: 240, waiting: true, worksOpen: false, folded: [], row: [], ways: {} });
  /** How wide the window is. */
  width = $state(innerWidth);
  narrow = $derived(this.width < NARROW);
  /** In a narrow window the edge lies over the rest, and only while it is wanted. */
  #over = $state(false);
  edgeSeen = $derived(this.ready && !this.shut && (this.narrow ? this.#over : this.edge.shown));
  /** A third of the window stays the most that it takes. */
  widestEdge = $derived(Math.floor(this.width / 3));
  /** The projects in which a terminal or a conversation had the keyboard last. */
  readonly inSession = new Set<number>();
  /** The accounts that were started from here at least once. */
  startedAccounts = $state.raw<ReadonlySet<string>>(new Set());

  #writes: Promise<unknown> = Promise.resolve();
  #byId = $derived(new Map(this.projects.map((p) => [p.id, p])));

  #favourites = $derived(
    this.projects.filter((p) => p.favourite !== null).sort((a, b) => a.favourite! - b.favourite!).map((p) => p.id),
  );
  /** Projects in no group come last. */
  groups = $derived(
    [...new Set(this.projects.map((p) => p.group))].sort((a, b) => Number(!a) - Number(!b) || inOrder.compare(a, b)),
  );
  open = $derived(this.tabs.flatMap((id) => this.#byId.get(id) ?? []));
  /** A project whose tab is being moved, and the group that it would be in there. */
  #moved = $state.raw<{ id: number; group: string } | null>(null);
  /** The row at the top, with its groups. */
  row = $derived.by(() => {
    const moved = this.#moved;
    const open = moved ? this.open.map((p) => (p.id === moved.id ? { ...p, group: moved.group } : p)) : this.open;
    return partsOf(open, this.edge.row, [this.front, moved?.id]);
  });
  /** The sessions with a program that closing would end. */
  live = $derived(new Set([...this.terminals].filter(([, t]) => isLive(t)).map(([id]) => id)));
  /** Everything that runs in a terminal, by project, in the order of the lists. */
  running = $derived(
    this.projects.flatMap((p) => [
      ...p.sessions.filter((s) => this.live.has(s.id)).map((s) => ({ project: p, place: placeOf(s.id), name: s.name })),
      ...p.sessions
        .filter((s) => this.visits.has(s.id))
        .map((s) => ({ project: p, place: accounts.loginOf(s.id), name: Q.room.loginFrom(s.program, s.name) })),
      ...this.plain
        .filter((t) => t.project === p.id && isPlainLive(t))
        .map((t) => ({ project: p, place: t.place, name: t.name })),
    ]),
  );
  /** The opened conversations, in the same order. */
  talking = $derived<Talking[]>(
    this.projects.flatMap((project) =>
      project.sessions.flatMap((session) => {
        const talk = this.talks.get(session.id);
        return talk === undefined ? [] : [{ project, session, talk }];
      }),
    ),
  );
  /** What goes on in this session beside its turn, in words. */
  behind = (s: Session): string[] => behindOf(placeOf(s.id), this.talks.get(s.id), secretUses.now);
  /** Whether its end would cut something short, also when no turn works. A terminal is asked by itself: `live`. */
  cuts = (s: Session): boolean => isBusy(this.talks.get(s.id) ?? null) || this.behind(s).length > 0;
  /** The conversations of which this is so. */
  busy = $derived(this.talking.filter((t) => this.cuts(t.session)));
  programs = $derived(this.running.length + this.talking.filter((t) => runs(t.talk)).length);
  /** The files with text that is not saved, in the order of the tabs. */
  unsaved = $derived(
    this.open.flatMap((project) =>
      (this.files.get(project.id)?.files.docs.unsaved ?? []).map((doc) => ({ project, doc })),
    ),
  );
  /** How many programs run in a project, also without its tab. */
  liveIn = (id: number) =>
    this.running.filter((r) => r.project.id === id).length + this.talking.filter((t) => t.project.id === id && runs(t.talk)).length;
  current = $derived(this.front === null ? undefined : this.#byId.get(this.front));
  /** The session that is on the page, or null: the overview, a plain terminal, a list alone. */
  inSight = $derived.by(() => {
    const p = this.current;
    if (!p || p.chosen === null || p.panels.folded[1] || this.#shown.has(p.id)) return null;
    return p.sessions.some((s) => s.id === p.chosen && !s.closed) ? p.chosen : null;
  });

  inGroup(group: string): Project[] {
    return this.projects.filter((p) => p.group === group).sort((a, b) => inOrder.compare(a.name, b.name));
  }

  profileLabel(id: string): string {
    return this.profiles.find((p) => p.id === id)?.label ?? id;
  }

  /** The service that an account is paid at; null for a login. */
  serviceOf(profile: string): Service | null {
    const own = this.profiles.find((p) => p.id === profile);
    if (!own?.other) return null;
    const id = serviceId(own.other.service);
    const service = this.services.find((s) => s.id === id);
    // A platform that he wrote has only the name that he gave it.
    return service ? { ...service, name: service.name || own.name } : null;
  }

  placeOfAccount = (profile: string): Place | null => this.places.find((one) => one.accounts.includes(profile)) ?? null;

  /** Again after an account came or went. */
  async readPlaces() {
    // Without them the page of the places says itself what is wrong.
    this.places = await modelPlaces().catch(() => this.places);
  }

  /** It works with the login that is set in Windows, which is paid at each start. */
  isFromWindows = (profile: string) => !!this.profiles.find((p) => p.id === profile)?.fromWindows;

  /** By the last start of each. */
  #withWindows = $state.raw<ReadonlySet<number>>(new Set());
  #hears = 0;
  /** Who is paid for what this session does now. The one place that says it: whatever tells the user of
   * money, or sends something in his place, asks here and not the account. */
  paidTo = (s: Session) =>
    paidTo({ service: !!this.serviceOf(s.profile), tick: this.isFromWindows(s.profile), works: this.takesText(s), with: this.#withWindows.has(s.id) });
  pays = (s: Session): boolean => this.paidTo(s) !== null;
  /** It is paid only because its program was started so: the tick is gone. Nothing goes into it but by a
   * press of the user. */
  paysOn = (s: Session): boolean => this.paidTo(s) === "windows" && !this.isFromWindows(s.profile);
  /** In it Codex asks nobody and has no sandbox, by his choice: only his own press sends there. */
  allowsAll = (s: Session): boolean => !s.closed && this.approvesIn(s) === "all";
  /** Who approves in a conversation with Codex, as far as the page knows. */
  approvesIn = (s: Session) => {
    const talk = this.talks.get(s.id);
    return (talk && "approves" in talk && talk.approves) || "person";
  };

  async load() {
    try {
      const [{ profiles, profilesFolder, older, version }, a, offered] = await Promise.all([
        desk.overview(),
        desk.arrangement().catch((e) => {
          this.problem = String(e);
          this.shut = true;
          return { projects: [], tabs: [], front: null, startedAccounts: [], keepTexts: false, edge: this.edge };
        }),
        services(),
      ]);
      this.services = offered;
      void this.readPlaces();
      this.profiles = profiles;
      this.profilesFolder = profilesFolder;
      this.older = older;
      this.version = version;
      this.projects = a.projects;
      this.tabs = a.tabs;
      this.front = a.front;
      this.startedAccounts = new Set(a.startedAccounts);
      this.keepTexts = a.keepTexts;
      this.edge = a.edge;
      this.#bringBack(a.projects);
      for (const panel of everyPanel) panel.watch((all) => void this.#take(all, panel));
    } catch (e) {
      this.problem = String(e);
    }
    this.ready = true;
  }

  /** The plain terminals in their tabs, and the tasks where they stood. Starts nothing. */
  #bringBack(projects: Project[]) {
    this.plain = [
      ...this.plain,
      ...projects.flatMap(({ id, left }) =>
        left.plain.map(({ number, name }) => ({ place: `terminal-${id}-${number}`, project: id, number, name, rests: true })),
      ),
    ];
    this.#shown = new Map([
      ...this.#shown,
      ...projects.flatMap(({ id, left }): [number, string][] => (left.shown === null ? [] : [[id, `terminal-${id}-${left.shown}`]])),
    ]);
    this.beside = new Map([
      ...this.beside,
      ...projects.flatMap(({ id, left }) => (["tasks", "changes", "table", "board"] as const).filter((what) => left[what]).map((what): [number, Beside] => [id, what])),
    ]);
    this.#parts = new Map([...this.#parts, ...projects.map(({ id, left }): [number, number] => [id, left.part])]);
    this.#halves = new Map([
      ...this.#halves,
      ...projects.flatMap((p): [number, Halves][] => {
        if (!p.left.halves) return [];
        const [left, right] = [p.left.halves.left, p.left.halves.right].map((t) =>
          "session" in t ? placeOf(t.session) : `terminal-${p.id}-${t.terminal}`,
        ) as [string, string];
        // Only as it was: both are there, and one of them is in front.
        const there = new Set(this.tabsOf(p).map((t) => t.place));
        const front = this.tabOf(p);
        return there.has(left) && there.has(right) && [left, right].includes(front!) ? [[p.id, { left, right }]] : [];
      }),
    ]);
    for (const { id } of projects) this.#left.set(id, JSON.stringify(this.#leftOf(id)));
  }

  #leftOf(id: number): desk.Left {
    const halves = this.#halves.get(id);
    const tab = (place: string): desk.LeftTab => {
      const plain = this.plain.find((t) => t.place === place);
      return plain ? { terminal: plain.number } : { session: Number(place.slice(placeOf(0).length - 1)) };
    };
    return {
      plain: this.plain.filter((t) => t.project === id).map(({ number, name }) => ({ number, name })),
      shown: this.plainOf(id)?.number ?? null,
      tasks: this.beside.get(id) === "tasks",
      changes: this.beside.get(id) === "changes",
      table: this.beside.get(id) === "table",
      board: this.beside.get(id) === "board",
      halves: halves ? { left: tab(halves.left), right: tab(halves.right) } : null,
      part: this.partOf(id),
    };
  }

  #keepLeft(id: number) {
    const left = this.#leftOf(id);
    const now = JSON.stringify(left);
    if (!this.#byId.has(id) || this.#left.get(id) === now) return;
    this.#left.set(id, now);
    this.#write(() => desk.keepLeft(id, left)).catch((e) => (this.problem = String(e)));
  }

  #folders = 0;
  #lookAgain: ReturnType<typeof setTimeout> | undefined;
  /** Which folders are not there. While one is missing this asks again by itself, so that what is
   * said about it goes when it is back: the files tell of it only while they are on the page, and
   * only if they saw it go. */
  async lookForFolders() {
    const mine = ++this.#folders;
    // The list of projects already says why the database does not answer.
    const missing = await desk.missingFolders().then((all) => new Set(all), () => this.missing);
    // One that was asked later knows better.
    if (mine !== this.#folders) return;
    // The same answer again is no news to who asks when this changes.
    if (missing.size !== this.missing.size || [...missing].some((id) => !this.missing.has(id))) this.missing = missing;
    clearTimeout(this.#lookAgain);
    if (missing.size) this.#lookAgain = setTimeout(() => void this.lookForFolders(), LOOK_AGAIN);
  }

  async add() {
    this.problem = "";
    await this.addProject().catch((e) => (this.problem = String(e)));
  }

  /** Throws what is wrong, for who asked. */
  async addProject() {
    const answer = await desk.addProject();
    if (!answer) return;
    const [id, { projects }] = answer;
    this.#keepFirstSteps();
    this.projects = projects;
    this.added = id;
    // „Първи стъпки“ has the next step on it, so there he stays.
    if (this.front === null && this.page === "first-steps") this.#arrange([...this.tabs, id], null);
    else this.show(id);
    void harness.ask();
    void this.lookAtTasks();
  }

  /** With the first project the page stays: the session is still to come. */
  #keepFirstSteps() {
    if (this.projects.length || this.front !== null || this.page !== "projects") return;
    this.page = "first-steps";
    this.#trail = [];
  }

  /** The first session, from „Първи стъпки“. Of a client nothing starts but the question for the version
   * of Codex. Answers with what is wrong, or with nothing. */
  beginFirst = async (program: Program): Promise<string> => {
    const project = this.firstProject;
    if (!project) return "";
    let version: string | null = null;
    if (program === "codex") {
      const look = await this.lookFor(program);
      if (look.problem) return look.problem;
      version = look.version;
    }
    const other = program === "codex" && !canTalk(version);
    if (version) this.#codex = version;
    const problem = await this.begin(project, program, other ? "terminal" : undefined);
    if (problem) return problem;
    const session = this.#byId.get(project.id)?.chosen;
    if (other && version && session) this.#sayOther(session, version);
    if (this.page === "first-steps") this.page = "projects";
    this.show(project.id);
    return "";
  };

  /** What the window has of a project in its memory only, on the disk. Answers with the texts that no
   * draft keeps. */
  async #writeDown(id: number): Promise<Doc[]> {
    await atMost(ONE_STEP, this.#hear(), null);
    await atMost(ONE_STEP, this.#writes, null);
    const texts = Promise.all([keepTerminals(), keepTables(), ...everyPanel.map((p) => p.keepConversations())]);
    const [lost] = await Promise.all([this.files.get(id)?.files.docs.keepNow() ?? [], atMost(LAST_WORDS, texts, null)]);
    return lost;
  }

  /** Opens the page that makes a file of the project. Throws what is wrong, for who asked. */
  save = async (id: number) => {
    const project = this.#byId.get(id);
    if (!project) return;
    if (this.saves) throw Q.room.savingNow(this.saves.name);
    const lost = await this.#writeDown(id);
    const unsaved = this.files.get(id)?.files.docs.unsaved ?? [];
    // What goes in is said by the library that makes the file: from what is on the disk now.
    const drafts = unsaved.length ? await draftsGo(id).catch((why) => Promise.reject(asTrouble(why).words)) : [];
    const goes = new Map(drafts.map((one) => [one.path, one.goes]));
    const note = unsavedWords(unsaved.map((doc) => ({ name: doc.name, goes: lost.includes(doc) ? "lost" : (goes.get(doc.path) ?? "lost") })));
    this.saves = { project: id, name: project.name, note };
  };

  /** Before a file comes into a project of the list. What the window holds of it is written and let
   * go, or it would be written later over what came. Answers no when he keeps his unsaved text: then
   * nothing has changed. */
  makeWay = async (id: number): Promise<boolean> => {
    const project = this.#byId.get(id);
    // The Rust side refuses both, and says why.
    if (!project || this.liveIn(id)) return true;
    if (this.files.get(id)?.files.docs.unsaved.length) {
      const yes = await new Promise<boolean>((answer) => {
        this.#agreed = answer;
        this.leaving = { project, how: "bring" };
      });
      if (!yes) {
        // A text that was not saved is in front, with the reason.
        if (this.front === id) this.brings = false;
        return false;
      }
    }
    // What was pressed here was not pressed for what the file brings.
    for (const s of project.sessions) this.#forgetPress(s.id);
    await this.#writeDown(id);
    if (this.front === id) this.toOverview();
    this.#dropFiles(id);
    // Without kept texts none come in, and what is on the screen is the only one.
    if (this.keepTexts) await Promise.all(project.sessions.map((s) => this.endSession(s.id)));
    return true;
  };

  /** Puts a question away without an answer. */
  stay = () => {
    this.leaving = null;
    this.#agreed?.(false);
    this.#agreed = null;
  };

  /** Something came into a project, or a new one came: what is open stays as it is. */
  came(id: number) {
    const read = async () => {
      const [{ profiles }, a] = await Promise.all([desk.overview(), desk.arrangement()]);
      const isNew = !this.#byId.has(id);
      if (isNew) this.#keepFirstSteps();
      this.profiles = profiles;
      this.projects = a.projects;
      this.startedAccounts = new Set(a.startedAccounts);
      if (isNew) {
        this.#bringBack(a.projects.filter((p) => p.id === id));
        this.added = id;
        this.#arrange([...this.tabs, id], this.front);
      }
      void this.lookForFolders();
      void this.lookAtTasks();
    };
    this.#came = read().catch((e) => void (this.problem = String(e)));
  }

  /** To the project that came a moment ago. */
  async showCame(id: number) {
    await this.#came;
    this.show(id);
  }

  setFavourite(id: number, favourite: boolean) {
    const others = this.#favourites.filter((one) => one !== id);
    return this.#keepFavourites(favourite ? [...others, id] : others);
  }

  moveFavourite = (id: number, to: number) => this.#keepFavourites(moved(this.#favourites, id, to));

  async #keepFavourites(ids: number[]) {
    await this.#write(() => desk.setFavourites(ids));
    this.projects = this.projects.map((p) => ({ ...p, favourite: ids.includes(p.id) ? ids.indexOf(p.id) : null }));
  }

  /** An empty name takes it out. */
  async setGroup(id: number, group: string) {
    await this.#write(() => desk.setGroup(id, group));
    this.projects = this.projects.map((p) => (p.id === id ? { ...p, group } : p));
  }

  async renameGroup(from: string, to: string) {
    await this.#write(() => desk.renameGroup(from, to));
    this.projects = this.projects.map((p) => (p.group === from ? { ...p, group: to } : p));
    // The Rust side has done the same with what is kept.
    const named = (names: string[]) => names.map((name) => (name === from ? to : name));
    this.edge = { ...this.edge, folded: named(this.edge.folded), row: named(this.edge.row) };
  }

  /** The names of groups that are gone are forgotten on the way. */
  foldGroup(group: string, folded: boolean) {
    this.keepEdge({ folded: this.#foldedWith(this.edge.folded, group, folded) });
  }

  /** The same in the row at the top. It is folded there by itself, and not with the list. */
  foldInRow(group: string, folded: boolean) {
    this.keepEdge({ row: this.#foldedWith(this.edge.row, group, folded) });
  }

  #foldedWith(names: string[], group: string, folded: boolean) {
    const others = names.filter((name) => name !== group && this.groups.includes(name));
    return folded ? [...others, group] : others;
  }

  /** Into a group from the row, or out of it, with what went wrong said on the page. */
  async toGroup(id: number, group: string) {
    try {
      await this.setGroup(id, group);
    } catch (e) {
      this.problem = String(e);
    }
  }

  keepEdge(change: Partial<desk.Edge>) {
    const edge = { ...this.edge, ...change };
    this.edge = edge;
    this.#write(() => desk.setEdge(edge)).catch((e) => (this.problem = String(e)));
  }

  /** After a place with models was connected or removed: its account came or went with it, in every project. */
  async readProfiles() {
    const [{ profiles }, { projects }] = await Promise.all([desk.overview(), desk.arrangement(), this.readPlaces()]);
    this.profiles = profiles;
    this.projects = projects;
  }

  /** One more account, another name, off the list or back on it. Answers with the id of the
   * account, and throws what is wrong. */
  async changeAccounts(work: () => Promise<accounts.Listed>): Promise<string> {
    const { account, profiles, arrangement } = await this.#write(work);
    this.profiles = profiles;
    this.projects = arrangement.projects;
    return account;
  }

  /** Shows the left edge or hides it. */
  turnEdge() {
    if (this.narrow) this.#over = !this.#over;
    else this.keepEdge({ shown: !this.edge.shown });
  }

  /** Only what lies over the rest. */
  closeEdge = () => (this.#over = false);

  /** Answers with what is wrong, or with nothing. */
  async change(id: number, name: string, group: string, profile: string, allowed: string[]): Promise<string> {
    try {
      const { projects } = await this.#write(() => desk.changeProject(id, name, group, profile, allowed));
      this.projects = projects;
      return "";
    } catch (e) {
      return String(e);
    }
  }

  /** Asks first, when something in the project is not saved or not finished. */
  remove(id: number) {
    void this.takeOut(id).catch((e) => (this.problem = String(e)));
  }

  /** The same, and throws what is wrong, for who asked. */
  async takeOut(id: number) {
    if (this.saveRuns && this.saves?.project === id) throw Q.room.stillSaved;
    if (!this.#mustAsk(id, "remove")) await this.#remove(id);
  }

  async #remove(id: number) {
    this.problem = "";
    const docs = this.files.get(id)?.files.docs;
    const left = await this.#write(async () => {
      await docs?.keepNow(); // a draft that is still being written would outlive the others
      return desk.removeProject(id);
    });
    const sessions = this.projects.find((p) => p.id === id)?.sessions ?? [];
    this.projects = this.projects.filter((p) => p.id !== id);
    this.tabs = this.tabs.filter((t) => t !== id);
    if (this.front === id) this.front = null;
    this.#dropFiles(id);
    changeNotes.forget(id).catch((e) => (this.problem = String(e)));
    for (const t of this.plain) if (t.project === id) closeTerminal(t.place);
    this.plain = this.plain.filter((t) => t.project !== id);
    try {
      await Promise.all(sessions.map((s) => this.endSession(s.id)));
      // What they wrote at their end goes too.
      const kept = await desk.forgetKept(id);
      this.problem = left ?? kept ?? "";
    } catch (e) {
      // The project is gone all the same.
      this.problem = String(e);
    }
  }

  /** From a row of the overview or a notice to its session and to its task. The keyboard goes
   * where the next word of the user is: to a session that works or waits, or to the task. */
  go = ({ project: id, session, task }: Where) => {
    const project = this.#byId.get(id);
    const open = !!project?.sessions.some((s) => s.id === session && !s.closed);
    const ofTask = task !== null && !this.noTasks(id);
    if (!project || (!open && !ofTask)) return;
    this.show(id);
    if (open) {
      this.choose(project, session);
      this.unfold(id, 1);
    }
    if (ofTask) {
      showTask(id, task);
      this.showTasks(id);
    }
    const toTask = ofTask && (!open || !["handed", "works", "waits"].includes(tasks.rows.get(task)?.group ?? ""));
    // It may be on the page already, in a window that was hidden.
    void tick().then(() => {
      if (!toTask) return this.lineInFront()?.focus();
      document.querySelector<HTMLElement>(`[data-task="${task}"]`)?.focus();
      // In a narrow place the list is not on the page, only the way back to it.
      if (!document.activeElement?.closest(".tasks")) document.querySelector<HTMLElement>(".tasks [data-do=back]")?.focus();
    });
  };

  /** Asks whether there are tasks, and begins to hear of them. */
  async lookAtTasks() {
    this.work = await desk.tasksStanding().catch(() => null);
    if (this.work && !this.work.trouble) beginTasks();
  }

  /** Why a project can have no tasks, in the words for the user, or nothing. */
  noTasks(id: number): string {
    if (this.work?.trouble) return troubleWords(this.work.trouble);
    return this.work?.around.includes(id) ? troubleWords({ kind: "InsideProject" }) : "";
  }

  showTasks = (id: number) => this.showBeside(id, "tasks");

  showBeside(id: number, what: Beside) {
    this.beside = new Map(this.beside).set(id, what);
    this.#keepLeft(id);
    this.unfold(id, 2);
  }

  /** The editor again, if there is a file in it. */
  hideBeside(id: number) {
    const rest = new Map(this.beside);
    rest.delete(id);
    this.beside = rest;
    this.#keepLeft(id);
  }

  showEditor(id: number) {
    if (this.beside.has(id)) this.hideBeside(id);
    this.unfold(id, 2);
  }

  /** Whether it is on the page when the project is in front. */
  seesBeside = (p: Project, what: Beside) => this.beside.get(p.id) === what && !p.panels.folded[2];

  /** What is changed in a project, with the keyboard in the list. */
  toChanges(id: number) {
    this.show(id);
    this.showBeside(id, "changes");
    // The view of the project would else give the keyboard to the session that had it.
    this.inSession.delete(id);
    void this.#keyboardTo(".changes");
  }

  /** The shared tables of a project, with the keyboard at them. */
  toTables(id: number) {
    this.show(id);
    this.showBeside(id, "table");
    this.inSession.delete(id);
    void this.#keyboardTo(".table-place");
  }

  /** The board of a project, with the keyboard at it. */
  toBoard(id: number) {
    this.show(id);
    this.showBeside(id, "board");
    this.inSession.delete(id);
    void this.#keyboardTo(".board-place");
  }

  /** A new question for independent opinions, which stand on the page of the tables. */
  toOpinions(id: number) {
    newOpinions(id);
    this.toTables(id);
  }

  /** Shows it, or puts it away and goes back to the session. */
  changesByKey(project: Project) {
    if (!this.seesBeside(project, "changes")) return this.toChanges(project.id);
    this.hideBeside(project.id);
    void this.#keyboardTo(FRONT_LINE);
  }

  /** After a box over the window, if there is one, is gone. */
  async #keyboardTo(...places: string[]) {
    do await new Promise((r) => setTimeout(r));
    while (document.querySelector("dialog[open]"));
    for (const place of places.filter(Boolean)) {
      const found = document.querySelector<HTMLElement>(place);
      if (found) return found.focus();
    }
  }

  /** The overview, with the keyboard on the first decision that waits. */
  toWaiting() {
    this.toOverview();
    showWaiting();
  }

  toOverview() {
    this.page = "projects";
    this.#trail = [];
    this.show(null);
  }

  #isAt = (page: PageName) => this.front === null && this.page === page;

  /** Opens a page under the first tab and keeps where he was. `keyboard`: where it goes there, `at`: where
   * it goes when he comes back here. One that is open further back is gone back to. */
  #open(page: PageName, keyboard?: string, at?: string) {
    const isOpen = this.#isAt(page);
    const before = this.front === null && this.page !== "projects" ? this.#trail : [];
    const again = before.findIndex((one) => one.project === null && one.page === page);
    if (page === "projects" || (!isOpen && again < 0)) this.#trail = [...before, { page: this.page, project: this.front, at }];
    else if (!isOpen) this.#trail = before.slice(0, again);
    this.page = page;
    this.show(null);
    if (keyboard) void this.#keyboardTo(keyboard);
  }

  goBack = () => {
    const to = this.#trail[this.#nearest];
    this.#trail = this.#trail.slice(0, Math.max(this.#nearest, 0));
    this.page = to?.project == null ? (to?.page ?? "projects") : "projects";
    if (to?.project != null) return this.show(to.project);
    void this.#keyboardTo(to?.at ?? "", "#front [data-do=back]");
  };

  /** A page by its name, for the quick choice. */
  toPage(page: FoundPage) {
    // In a narrow window the column lies over the page: a press in its menu shows the page, also the same one.
    if (this.front === null && this.page === page) return this.closeEdge();
    const to: Record<FoundPage, () => void> = {
      projects: () => this.toOverview(),
      "first-steps": this.toFirstSteps,
      accounts: () => this.toAccounts(null),
      limits: () => this.toLimits(),
      costs: () => this.toCosts(),
      models: () => this.toModels(),
      secrets: () => this.toSecrets(),
      "secret-uses": () => this.toSecretUses(false),
      servers: this.toServers,
      ideas: () => this.toIdeas(),
      day: () => this.toDay(),
      "start-day": () => this.toStartDay(),
      ending: () => this.toEnding(),
      settings: this.toOwnSettings,
      keys: this.toKeys,
      messages: () => this.toMessages(),
      diagnostics: this.toDiagnostics,
      help: () => this.toHelp(),
    };
    to[page]();
  }

  toFirstSteps = () => this.#open("first-steps", "#front [data-do=back]");
  toKeys = () => this.#open("keys", undefined, "#keys");
  toDiagnostics = () => this.#open("diagnostics", "#front [data-do=back]", "#diagnostics");
  /** Those of the window. The ones of a project: `toSettings`. */
  toOwnSettings = () => this.#open("settings", "#front [data-do=back]");

  /** The question of „Помощ“ whose answer is open: it is still open when one comes back. */
  helpOn = $state<string | null>(null);
  toHelp(question?: string) {
    if (question) this.helpOn = question;
    if (this.front === null && this.page === "help") return;
    this.#open("help", question ? `.help [data-question="${question}"] button` : ".help [data-field=search]");
  }

  /** Who is confirmed for each account, with this one in sight. */
  toAccounts(profile: string | null) {
    this.#asks = null;
    this.account = profile;
    if (this.#isAt("limits") || this.#isAt("costs")) return this.toPart("accounts");
    this.#open("accounts");
  }

  /** The form for a new account, from the page on which this session is started. */
  toNewAccount(project: Project, session: Session) {
    this.toAccounts(null);
    this.#asks = { project: project.id, session: session.id };
  }

  /** The new account for that session, which stays as it is in all else. Throws what is wrong. */
  async takeNewAccount({ project, session }: { project: Project; session: Session }, account: string, everywhere: boolean) {
    const now = () => this.#byId.get(project.id);
    const client = this.profiles.find((p) => p.id === account)?.client;
    const before = this.profiles.find((p) => p.id === session.profile)?.client;
    if (!everywhere) {
      const { name, group, profile, allowed } = now() ?? project;
      const problem = await this.change(project.id, name, group, profile, [...allowed, account]);
      if (problem) throw problem;
    }
    // Another program has another way that comes first, as when it is chosen on that page.
    const way = client === before ? (now()?.sessions.find((s) => s.id === session.id)?.way ?? session.way) : this.#wayOfNew(client ?? "claude-code");
    const problem = await this.changeAccount(now() ?? project, session, account, way);
    if (problem) throw problem;
    if (client === "codex" && client !== before) void this.#byCodex(project.id, session.id, way);
  }

  /** Back to that session, unless he has gone elsewhere meanwhile. The keyboard goes to the account
   * that is chosen, or to the button that he came from. */
  fromNewAccount(chosen: boolean) {
    const back = this.asksFor;
    this.#asks = null;
    if (this.page !== "accounts") return;
    if (!back && this.front === null) return this.goBack();
    this.page = "projects";
    if (!back || this.front !== null) return;
    const { project, session } = back;
    this.show(project.id);
    const tab = this.tabsOf(project).find((t) => t.session?.id === session.id);
    if (tab) this.openTab(project, tab, false);
    void this.#keyboardTo(`article[data-of="${session.id}"] ${chosen ? "input[name=account]:checked" : "[data-do=new-account]"}`);
  }

  /** The settings of a project, which stand in its row of the overview. */
  toSettings(project: number) {
    const leadsBack = this.front !== null || this.page !== "projects";
    if (leadsBack) this.#open("projects");
    this.wantsSettings = { project, leadsBack };
  }

  /** The ready messages, from their list over a session. */
  toMessages() {
    this.#open("messages", ".messages [data-do=back]");
  }

  /** The keys and passwords. The key that opens them goes back too. */
  toSecrets() {
    if (this.shut) return;
    if (this.front === null && this.page === "secrets") return this.goBack();
    this.#open("secrets", ".secrets [data-do=back]");
  }

  /** The ideas of all, of a project, or of none. */
  toIdeas(of?: number | null) {
    if (this.shut) return;
    this.ideasOf = of;
    this.#open("ideas", ".ideas [data-do=back]");
  }

  /** „Денят“ opens at what was done; „Започни деня“ and „Край на деня“ are its other parts. */
  toDay = () => this.#toDayPart("day", ".day [data-do=back]");
  toStartDay = () => this.#toDayPart("start-day", ".start [data-do=back]");
  toEnding = () => this.#toDayPart("ending", ".ending [data-do=back]");
  #toDayPart(part: PageName, keyboard: string) {
    if (this.shut) return;
    if ((["day", "start-day", "ending"] as const).some((one) => one !== part && this.#isAt(one))) return this.toPart(part);
    this.#open(part, keyboard);
  }

  /** From one part to the other: the way back stays, and the keyboard is on the same press. */
  toPart(part: PageName) {
    this.closeEdge();
    this.page = part;
    void this.#keyboardTo(`#front [data-part-of="${part}"]`);
  }

  /** A text in the field of a session that runs, whichever project it is in. He sends it. */
  giveIdea = async (id: string, text: string) => {
    const project = this.projects.find((p) => p.sessions.some((s) => `${s.id}` === id));
    const session = project?.sessions.find((s) => `${s.id}` === id);
    if (!project || !session) throw new Error(Q.room.noSession);
    await this.hand(project, session, text, () => true);
    this.show(project.id);
    void this.#keyboardTo(FRONT_LINE);
  };

  /** What the sessions used, and back to the button in „Тайни“ that opened it. */
  toSecretUses = (line: boolean) => {
    this.toLine = line;
    // „Към реда“ is there only when the list has come; this one always is, and leads to the same page.
    this.#open("secret-uses", line ? ".uses [data-how] summary" : ".uses [data-do=back]", ".secrets [data-do=uses]");
  };

  /** The MCP servers, from „Тайни“ and back to the button that opened them, or from over a session. */
  toServers = () => this.#open("servers", ".servers [data-do=back]", ".secrets [data-do=servers]");

  /** The limits of all accounts. */
  toLimits() {
    if (this.shut) return;
    if (this.front === null && this.page === "limits") return this.goBack();
    if (this.#isAt("accounts") || this.#isAt("costs")) return this.toPart("limits");
    this.#open("limits", ".all-limits [data-do=back]");
  }

  /** What each project costs. */
  toCosts() {
    if (this.shut) return;
    if (this.#isAt("accounts") || this.#isAt("limits")) return this.toPart("costs");
    this.#open("costs", ".costs [data-do=back]");
  }

  /** „Други модели“. */
  toModels() {
    if (this.shut) return;
    if (this.front === null && this.page === "models") return this.goBack();
    this.#open("models", ".model-places [data-do=back]");
  }

  /** Which cheaper models the sessions of a project may ask: from its row, or from over a session. `task`:
   * he wants to ask one himself, with this text, which can be empty. */
  toHelpers(project: number, task?: string) {
    if (this.shut) return;
    this.helpersOf = project;
    // The field is drawn only when the page has read what is chosen, and takes the keyboard itself.
    if (task !== undefined) ownOf(project).take(task);
    this.#open("helpers", task === undefined ? ".helpers [data-do=back]" : undefined, `li[data-project="${project}"] [data-do=more]`);
  }

  /** What was kept of the files of a project, and the way back to it. */
  toVersions(project: number) {
    if (this.shut) return;
    this.versionsOf = project;
    this.#open("versions", ".versions [data-do=back]", `li[data-project="${project}"] [data-do=more]`);
  }

  /** The separate copies for the sessions of a project. */
  toCopies(project: number) {
    if (this.shut) return;
    this.copiesOf = project;
    this.#open("copies", ".copies [data-do=back]", `li[data-project="${project}"] [data-do=more]`);
  }

  /** A session of it has got its copy. */
  gotCopy = (project: number, sessions: Sessions) => this.#merge(project, sessions);

  /** Brings a project to the front, and opens its tab if it has none. */
  show(id: number | null) {
    this.closeEdge();
    if (id === this.front) return;
    const tabs = id === null || this.tabs.includes(id) ? this.tabs : [...this.tabs, id];
    this.#arrange(tabs, id);
  }

  /** Opens its tab, if it has none, and leaves in front what is there. */
  openBehind(id: number) {
    if (!this.tabs.includes(id)) this.#arrange([...this.tabs, id], this.front);
  }

  /** Closes a tab, or asks first, when something in the project is not saved or not finished. */
  close(id: number) {
    if (!this.#mustAsk(id, "close")) this.#close(id);
  }

  #close(id: number) {
    // As they stand in the row, where a group is together.
    const all = orderOf(this.row);
    const at = all.indexOf(id);
    const tabs = all.filter((t) => t !== id);
    const beside = tabs[at] ?? tabs[at - 1] ?? null;
    const docs = this.files.get(id)?.files.docs;
    // After the tab is written as closed, the Rust side takes no draft any more.
    this.#arrange(tabs, this.front === id ? beside : this.front, () => docs?.keepNow());
    this.#dropFiles(id);
  }

  #mustAsk(id: number, how: "close" | "remove"): boolean {
    const project = [...this.unsaved, ...this.busy].find((one) => one.project.id === id)?.project;
    if (project) this.leaving = { project, how };
    return !!project;
  }

  /** The projects with a proposal for tasks that is not approved yet. */
  async proposals(of: Leaving): Promise<Project[]> {
    const projects = of === "window" ? this.projects : [of.project];
    const kept = await Promise.all(projects.map((p) => unapproved(p.id).catch(() => null)));
    return projects.filter((_, i) => kept[i]);
  }

  /** Writes the drafts that are still to be written, and removes those of what was just saved.
   * Answers with the texts that are neither saved nor in a draft. */
  async keepDrafts(of: Leaving): Promise<Doc[]> {
    const opened = of === "window" ? [...this.files.values()] : [this.files.get(of.project.id)];
    return (await Promise.all(opened.map((o) => o?.files.docs.keepNow() ?? []))).flat();
  }

  /** After the user agreed, or when everything is saved. What is not saved stays as a draft,
   * but not of a project that is removed. */
  async leave(what: Leaving) {
    if (what === "window") {
      const kept = await this.#lastWords();
      if (!kept && !this.#lostTold) {
        this.#lostTold = true;
        throw Q.room.notKept;
      }
      await desk.closeNow();
    } else if (what.how === "bring") {
      this.#agreed?.(true);
      this.#agreed = null;
    } else if (what.how === "close") this.#close(what.project.id);
    else await this.#remove(what.project.id);
  }

  /** For a window over which nothing is asked. */
  async closeQuietly() {
    await this.#lastWords().catch(() => false);
    await desk.closeNow();
  }

  /** All that has to be on the disk before the programs end, in the time of LAST_WORDS. Answers
   * whether the drafts and the texts of the sessions are. */
  #lastWords(): Promise<boolean> {
    const words = async () => {
      const drafts = this.keepDrafts("window");
      // What was written a moment ago may have given a conversation its number.
      await atMost(ONE_STEP, this.#hear(), null);
      await atMost(ONE_STEP, this.#writes, null);
      const texts = [keepTerminals(), keepTables(), ...everyPanel.map((p) => p.keepConversations())];
      const [lost] = await Promise.all([Promise.all(texts), drafts]);
      return !lost.flat().length;
    };
    return atMost(LAST_WORDS, words(), false).catch(() => false);
  }

  /** Saves the texts of one project or of all. Answers no, and shows the file, when one of
   * them was not saved. */
  async saveAll(of: Leaving): Promise<boolean> {
    const ids = of === "window" ? [...this.files.keys()] : [of.project.id];
    for (const id of ids) {
      const docs = this.files.get(id)?.files.docs;
      if (!docs) continue;
      while (docs.all.some((d) => d.saving)) await new Promise((r) => setTimeout(r, 50));
      if (await docs.saveAll()) continue;
      this.show(id);
      this.showEditor(id);
      this.problem = Q.room.notSaved(docs.front?.name);
      return false;
    }
    return true;
  }

  /** Reads the folder of a project whose tab is open, and opens what was open the last time. */
  async openFiles(id: number) {
    if (this.files.has(id) || this.#opening.has(id)) return;
    const turn = Symbol();
    this.#opening.set(id, turn);
    // The Rust side allows it only after it has written that the tab is open.
    await this.#writes;
    let problem = "";
    try {
      const { root, open } = await desk.openFiles(id);
      if (this.#opening.get(id) !== turn) return;
      const keep = (now: desk.OpenFiles) =>
        this.#write(() => desk.keepOpenFiles(id, now)).catch((e) => (this.problem = String(e)));
      const opened = new Opened(root, open, () => this.showEditor(id), keep, () => void this.lookForFolders());
      this.files = new Map(this.files).set(id, opened);
      // As the mark of the first frame in App.svelte: read by the trial.
      void opened.restored.then(() => requestAnimationFrame(() => setTimeout(() => performance.mark("files"))));
    } catch (e) {
      problem = String(e);
    }
    if (this.#opening.get(id) !== turn) return;
    this.#opening.delete(id);
    this.filesProblem = new Map(this.filesProblem).set(id, problem);
    // The folder has gone or has come back since it was looked for: the sessions wait for this.
    if (problem || this.missing.has(id)) void this.lookForFolders();
  }

  /** The Rust side forgets the folder by itself, when the tab is closed. */
  #dropFiles(id: number) {
    this.#opening.delete(id);
    this.files.get(id)?.end();
    const rest = new Map(this.files);
    rest.delete(id);
    this.files = rest;
  }

  /** Moves a tab, also into a group or out of it, without writing: called many times while it is dragged. */
  place(id: number, { tabs, group }: Placed) {
    this.tabs = tabs;
    this.#moved = { id, group };
  }
  placeAll(tabs: number[]) {
    this.tabs = tabs;
  }
  /** It was carried back to where it was taken from: as if it was never moved. */
  placeBack(tabs: number[]) {
    this.tabs = tabs;
    this.#moved = null;
  }

  /** What was moved stays so: the order, and the group. */
  async keepPlace() {
    this.#arrange(this.tabs, this.front);
    const moved = this.#moved;
    if (moved && this.#byId.get(moved.id)?.group !== moved.group) await this.toGroup(moved.id, moved.group);
    if (this.#moved === moved) this.#moved = null;
  }

  /** Goes round the tabs that are there now, the fixed first one among them. */
  step(by: 1 | -1) {
    const all = [null, ...this.row.flatMap((part) => part.shown.map((p) => p.id))];
    this.show(all[(all.indexOf(this.front) + by + all.length) % all.length] ?? null);
  }

  /** Shows one of the three places, if it is folded away. */
  unfold(id: number, place: 0 | 1 | 2) {
    const panels = this.#byId.get(id)?.panels;
    if (!panels?.folded[place]) return;
    const folded: typeof panels.folded = [...panels.folded];
    folded[place] = false;
    this.keepPanels(id, { ...panels, folded });
  }

  /** Folds one of them away. */
  foldAway(id: number, place: 0 | 2) {
    const panels = this.#byId.get(id)?.panels;
    if (!panels) return;
    const folded: typeof panels.folded = [...panels.folded];
    folded[place] = true;
    this.keepPanels(id, { ...panels, folded });
  }

  keepPanels(id: number, panels: Panels) {
    this.projects = this.projects.map((p) => (p.id === id ? { ...p, panels } : p));
    this.#write(() => desk.setPanels(id, panels)).catch((e) => (this.problem = String(e)));
  }

  /** The row of a project: the lead session, the others as they were made, the plain terminals. */
  tabsOf(project: Project): Tab[] {
    return [
      ...project.sessions.filter((s) => !s.closed).map((session) => ({ place: placeOf(session.id), name: session.name, session })),
      ...this.plain.filter((t) => t.project === project.id).map((plain) => ({ place: plain.place, name: plain.name, plain })),
    ];
  }

  /** The place of the tab in front, if there is one. */
  tabOf(project: Project): string | null {
    return this.plainOf(project.id)?.place ?? (project.chosen === null ? null : placeOf(project.chosen));
  }

  /** How many times a tab of a project was asked for, also the one that is in front already. */
  presses = (project: number): number => this.#presses.get(project) ?? 0;
  #presses = new Map<number, number>();

  /** Shows a tab: in the half that has the keyboard, if there are two. One that is in the other
   * half stays there, and the keyboard goes to it. Starts nothing. */
  openTab(project: Project, tab: Tab, keyboard = true) {
    this.#presses.set(project.id, this.presses(project.id) + 1);
    this.unfold(project.id, 1);
    if (this.tabOf(project) === tab.place) return;
    const there = this.seesTwo(project) && this.inHalves(project.id, tab.place);
    if (!there) this.#opened = { place: tab.place, keyboard };
    this.#toFront(project, tab);
    if (there && keyboard) void this.toFrontHalf();
  }

  #toFront(project: Project, tab: Tab) {
    if (tab.plain) this.showPlain(tab.plain);
    else this.choose(project, tab.session.id);
  }

  /** The two tabs that the user wants side by side. The place can be too narrow for them. */
  halvesOf = (project: number): Halves | undefined => this.#halves.get(project);

  inHalves(project: number, place: string): boolean {
    const halves = this.#halves.get(project);
    return !!halves && [halves.left, halves.right].includes(place);
  }

  /** The narrowest place that is cut in two. */
  two = $derived(2 * HALF + sizes.between);

  /** Whether both are on the page, when the project is in front. */
  seesTwo = (project: Project): boolean => this.#halves.has(project.id) && !project.panels.folded[1] && this.placeWidth >= this.two;

  partOf = (project: number): number => this.#parts.get(project) ?? EQUAL;

  /** The part of the left half, in thousandths; without one the two are equal. */
  setPart(project: number, part = EQUAL) {
    this.#parts = new Map(this.#parts).set(project, Math.max(1, Math.min(999, Math.round(part))));
    this.#keepLeft(project);
  }

  /** Puts a tab at the right, beside the one in front. The one in front itself goes to the right,
   * and at the left comes the one that was seen before it. The keyboard stays where it was: in
   * the same session, or in the half in which another one comes. Ends and starts nothing.
   * Answers with what is wrong, or with nothing. */
  showRight(project: Project, tab: Tab): string {
    const tabs = this.tabsOf(project);
    if (tabs.length < 2) return Q.room.noOther;
    this.unfold(project.id, 1);
    const front = this.tabOf(project);
    if (front === null) {
      this.openTab(project, tab);
      return "";
    }
    if (tab.place !== front) {
      const halves = this.#halves.get(project.id);
      if (halves?.right === front) this.openTab(project, tab);
      else this.#setHalves(project.id, { left: front, right: tab.place });
      return "";
    }
    const at = tabs.findIndex((t) => t.place === front);
    const before = tabs.find((t) => t.place === this.#before.get(project.id) && t.place !== front);
    const left = before ?? tabs[at - 1] ?? tabs[at + 1]!;
    this.#setHalves(project.id, { left: left.place, right: front });
    return "";
  }

  /** By the key: the two that stood side by side last, as they were, when the one in front is one of
   * them. Else that one goes to the right. */
  showTwo(project: Project): string {
    const tabs = this.tabsOf(project);
    const front = tabs.find((t) => t.place === this.tabOf(project)) ?? tabs[0];
    if (!front) return Q.room.noTwo;
    const last = this.#lastTwo.get(project.id);
    const both = last && [last.left, last.right];
    if (!both?.includes(front.place) || !both.every((place) => tabs.some((t) => t.place === place))) return this.showRight(project, front);
    this.unfold(project.id, 1);
    this.#setHalves(project.id, last!);
    return "";
  }

  /** One session again, with the whole place: this one, or the one that has the keyboard. The other
   * goes on as a hidden tab does. */
  showOne(project: Project, place = this.tabOf(project)) {
    const tab = this.tabsOf(project).find((t) => t.place === place);
    this.#setHalves(project.id, null);
    if (tab && this.tabOf(project) !== place) this.#toFront(project, tab);
  }

  #setHalves(project: number, halves: Halves | null) {
    const all = new Map(this.#halves);
    if (halves) {
      all.set(project, halves);
      this.#lastTwo.set(project, halves);
    } else all.delete(project);
    this.#halves = all;
    this.#keepLeft(project);
  }

  /** What is closed leaves its half first, and the other one has the whole place. */
  #leavesHalf(id: number, place: string) {
    const [project, halves] = [this.#byId.get(id), this.#halves.get(id)];
    if (project && halves && this.inHalves(id, place)) this.showOne(project, halves.left === place ? halves.right : halves.left);
  }

  /** Whatever changes the tab in front goes through here. With two side by side the new one comes
   * in the half of the one before, unless it is in the other half already. */
  #changesFront(id: number, change: () => void) {
    const front = () => {
      const project = this.#byId.get(id);
      return project ? this.tabOf(project) : null;
    };
    const before = front();
    change();
    const now = front();
    if (before === null || before === now) return;
    this.#before.set(id, before);
    const halves = this.#halves.get(id);
    if (!halves || now === null || this.inHalves(id, now)) return;
    const next = { left: halves.left === before ? now : halves.left, right: halves.right === before ? now : halves.right };
    this.#setHalves(id, this.inHalves(id, before) ? next : null);
  }

  /** The keyboard moves into one of the halves, or into the other one. */
  toHalf(project: Project, side: keyof Halves) {
    const place = this.#halves.get(project.id)?.[side];
    const tab = this.tabsOf(project).find((t) => t.place === place);
    if (!tab) return;
    if (this.tabOf(project) !== place) this.#toFront(project, tab);
    void this.toFrontHalf();
  }

  /** Something in a half got the keyboard, by a press or by the Tab key. */
  hasKeyboard(project: Project, place: string) {
    if (this.tabOf(project) === place || !this.seesTwo(project) || !this.inHalves(project.id, place)) return;
    const tab = this.tabsOf(project).find((t) => t.place === place);
    if (tab) this.#toFront(project, tab);
  }

  /** Where one writes to the session in front. */
  lineInFront = () => document.querySelector<HTMLTextAreaElement>(FRONT_LINE);

  /** The keyboard goes to the session in front: to its line, or to the button that starts it. */
  async toFrontHalf() {
    await tick();
    const inside = (what: string) => document.querySelector<HTMLElement>(`[data-half][data-front] ${what}`);
    (this.lineInFront() ?? inside("[data-do=start]:not(:disabled)") ?? inside("button:not(:disabled)"))?.focus();
  }

  /** Asked once by what stands in a tab, when it is drawn: whether its tab was opened with the
   * keyboard or without it. Null when it is on the page for another reason. One that comes beside
   * the session in front never takes the keyboard from it. */
  takeKeyboard(place: string): boolean | null {
    if (this.current && this.tabOf(this.current) !== place) return false;
    const opened = this.#opened;
    this.#opened = null;
    return opened && ["", place].includes(opened.place) ? opened.keyboard && (opened.may?.() ?? true) : null;
  }

  /** The account with which a program was started last in a project. */
  lastAccount = (project: Project, client: Client) => project.used.find((u) => u.program === desk.clients[client])?.profile;

  /** The accounts that a project allows for a program: the one used last, the default one, the rest.
   * One of a model with a key is never among them: it is chosen by its model. */
  accountsFor(project: Project, client: Client): Profile[] {
    const last = this.lastAccount(project, client);
    const first = (p: Profile) => (p.id === last ? 0 : p.id === project.profile ? 1 : 2);
    return this.listed
      .filter((p) => p.client === client && !p.other && project.allowed.includes(p.id))
      .sort((a, b) => first(a) - first(b));
  }

  /** The program started last in a project, or that of its default account. A new session never begins with a
   * model of a key by itself: he chooses it each time. */
  lastProgram(project: Project): Program {
    const used = project.used.find((one) => one.program !== desk.clients.opencode);
    const last = PROGRAMS.find((p) => p.stored === used?.program)?.id;
    return last ?? this.profiles.find((p) => p.id === project.profile)?.client ?? "claude-code";
  }

  /** A new tab for a program, or for the one started last. Of a client nothing starts but the question
   * for the version of Codex; a plain
   * terminal has nothing to be chosen and starts at once. Answers with what is wrong, or with
   * nothing. */
  async begin(project: Project, wanted?: Program, how?: Way): Promise<string> {
    const may = fromHere();
    if (wanted === "terminal") return this.#openPlain(project, may);
    // A start is written before one can write to its program, and is heard of here a little later:
    // without this question the new tab could get the account that was used before it.
    const problem = await this.#sessions(project.id, () => desk.projectSessions(project.id));
    if (problem) return problem;
    const now = this.#byId.get(project.id) ?? project;
    const program = wanted ?? this.lastProgram(now);
    if (program === "terminal") return this.#openPlain(now, may);
    const other = program === "opencode";
    // Until he chooses a model the session has a login of his, and nothing of it starts.
    const account = other ? (this.accountsFor(now, "claude-code")[0] ?? this.accountsFor(now, "codex")[0] ?? this.listed.find((p) => p.client === "opencode" && p.other && now.allowed.includes(p.id))) : this.accountsFor(now, program)[0];
    if (!account) return noAccount(other ? "claude-code" : program, this.listed);
    const way = how ?? this.#wayOfNew(program);
    const wrong = await this.#showNew(now.id, () => desk.addSession(now.id, account.id, way), may);
    const made = this.#byId.get(now.id)?.chosen;
    if (!wrong && other && made) this.wantsOther = new Set(this.wantsOther).add(made);
    if (!wrong && !how && program === "codex" && made) void this.#byCodex(now.id, made, way);
    return wrong;
  }

  #sayOther(session: number, version: string) {
    this.otherCodex = new Map(this.otherCodex).set(session, version);
  }

  otherCodexRead(session: number) {
    this.otherCodex = new Map([...this.otherCodex].filter(([one]) => one !== session));
  }

  /** As he chose last for this program, where that can be. */
  #wayOfNew = (client: Client): Way => wayOfNew(client, this.#codex, this.edge.ways[client]);

  /** The version of Codex is asked when its tab is there, and the tab does not wait for it: after an
   * update the first answer takes seconds. By it the way is put right, unless he has chosen one or
   * started the session meanwhile. */
  async #byCodex(project: number, id: number, given: Way) {
    const version = await this.lookFor("codex").then((look) => look.version, () => null);
    if (!version) return;
    this.#codex = version;
    const way = this.#wayOfNew("codex");
    // After an update what was said of the earlier one holds for no session.
    if (canTalk(version)) this.otherCodex = new Map();
    const session = this.#byId.get(project)?.sessions.find((s) => s.id === id);
    const begun = !session || session.conversation !== "none" || this.waiting.has(id) || this.pressedTalks.has(id) || this.terminals.has(id) || this.talks.has(id);
    if (begun || session.way !== given || !this.isCodex(session)) return;
    if (way !== given && (await this.#sessions(project, () => desk.setWay(id, way)))) return;
    // Whoever chose a terminal is given no other reason for it.
    if (!canTalk(version) && this.edge.ways.codex !== "terminal") this.#sayOther(id, version);
  }

  isCodex = (session: Session) => this.profiles.find((p) => p.id === session.profile)?.client === "codex";

  /** For each project the last session that was asked for, made or opened again: whether it has come. */
  #coming = new Map<number, Promise<boolean>>();

  /** Whether a session that was asked for has come to the front, when that is known; no when none was. */
  comes = (project: number): Promise<boolean> => this.#coming.get(project) ?? Promise.resolve(false);

  /** The Rust side chooses the session that it makes or opens again. */
  async #showNew(project: number, work: () => Promise<Sessions>, may = fromHere()): Promise<string> {
    this.#opened = { place: "", keyboard: true, may };
    const asked = this.#sessions(project, work);
    const mine = asked.then((problem) => !problem);
    this.#coming.set(project, mine);
    const problem = await asked;
    if (this.#coming.get(project) === mine) this.#coming.delete(project);
    if (problem) this.#opened = null;
    else {
      this.#showPlain(project, null);
      this.unfold(project, 1);
    }
    return problem;
  }

  /** Another account for a session that was never started. What was heard was of the earlier one. */
  async changeAccount(project: Project, session: Session, profile: string, way: Way): Promise<string> {
    const problem = await this.#sessions(project.id, () => desk.changeAccount(session.id, profile, way));
    if (problem) return problem;
    const rest = new Map(this.seen);
    rest.delete(session.id);
    this.seen = rest;
    return "";
  }

  /** His choice from the list „Друг модел“. Answers with what is wrong, or with nothing. */
  async chooseModel(session: Session, place: string, model: string, client: Client): Promise<string> {
    try {
      await this.changeAccounts(async () => (await choosePlaceModel(session.id, place, model, client)).listed);
    } catch (why) {
      return String(why);
    }
    const rest = new Map(this.seen);
    rest.delete(session.id);
    this.seen = rest;
    // The first choice of a model on this computer makes its account.
    void this.readPlaces();
    return "";
  }

  /** Another client for a session that was never started. */
  async changeClient(project: Project, session: Session, client: Client): Promise<string> {
    if (client === "opencode") {
      this.wantsOther = new Set(this.wantsOther).add(session.id);
      return "";
    }
    this.wantsOther = new Set([...this.wantsOther].filter((one) => one !== session.id));
    const account = this.accountsFor(project, client)[0];
    if (!account) return noAccount(client, this.listed);
    const way = this.#wayOfNew(client);
    const problem = await this.changeAccount(project, session, account.id, way);
    if (!problem && client === "codex") void this.#byCodex(project.id, session.id, way);
    return problem;
  }

  /** Which version of a program is here. The Rust side starts it to say that, and not again until its
   * file is another one. A question without an answer is asked anew only when `again` says so. */
  lookFor(client: Client, again = false): Promise<desk.Look> {
    const asked = this.#looks.get(client);
    if (asked && !again) return asked;
    const one = desk.lookForProgram(client);
    this.#looks.set(client, one);
    const forget = () => void (this.#looks.get(client) === one && this.#looks.delete(client));
    one.then(forget, forget);
    return one;
  }

  /** The same session in a terminal or as a conversation. Starts nothing. */
  async changeWay(project: number, id: number, way: Way) {
    this.#forgetPress(id);
    await this.#hear();
    const session = this.#byId.get(project)?.sessions.find((s) => s.id === id);
    // A conversation with Claude Code is one and the same in both. Here it ends before a terminal can
    // go on with it, and that is on the disk: nobody writes in it from two places.
    const crosses = way === "terminal" && !!session && isClaude(session) && session.conversation !== "none";
    if (crosses) {
      this.#crossing.add(id);
      this.problem = await handOver(placeOf(id)).then(() => "", String);
    } else this.problem = "";
    if (!this.problem) {
      this.problem = await this.#sessions(project, () => desk.setWay(id, way));
      if (this.problem && crosses) await takeBack(placeOf(id)).catch(() => {});
    }
    this.#crossing.delete(id);
    if (this.problem) return;
    // Chosen for a new session, it is for the next ones too. One that has begun is only carried over.
    const client = session?.conversation === "none" && this.profiles.find((p) => p.id === session.profile)?.client;
    if (client && client !== "opencode") this.keepEdge({ ways: { ...this.edge.ways, [client]: way } });
    this.#dropVisit(id);
    if (way === "conversation") this.endTerminal(id);
    else await this.#endTalk(id);
  }

  renameSession(project: number, id: number, name: string): Promise<string> {
    return this.#sessions(project, () => desk.renameSession(id, name));
  }

  /** These are being closed, removed or emptied just now. */
  #leaving = new Set<number>();
  /** What was pressed in it before is of a session that is another one by now, also when it is opened again. */
  #forgetPress(id: number) {
    this.waiting = new Map([...this.waiting].filter(([other]) => other !== id));
    this.pressedTalks = without(this.pressedTalks, id);
    if (this.asksKey.has(id)) this.forgetKeys(id);
  }
  async changeSession(project: number, change: keyof typeof desk.sessionChanges, id: number) {
    // To be chosen or to lead takes nothing from a session: „Пусни“ is pressed right after its tab.
    if (!["close", "remove", "fresh"].includes(change)) return this.#changeSession(project, change, id);
    this.#leaving.add(id);
    this.#forgetPress(id);
    await this.#changeSession(project, change, id).finally(() => this.#leaving.delete(id));
  }
  async #changeSession(project: number, change: keyof typeof desk.sessionChanges, id: number) {
    // What was written a moment ago may have given the conversation its number.
    if (change === "close" && this.talks.has(id)) await this.#hear();
    if (change === "remove" && !(await this.#forgetAll(id))) return;
    if (change === "close" || change === "remove") this.#leavesHalf(project, placeOf(id));
    const work = () => desk.sessionChanges[change](id);
    // The answer brings the form on the page before the old text is away. Until it is, the form stands
    // alone and „Пусни“ waits: else the text comes over it once more, and the button moves away from
    // under the pointer.
    if (change === "fresh") this.parting = new Set(this.parting).add(id);
    try {
      this.problem = await (change === "reopen" ? this.#showNew(project, work) : this.#sessions(project, work));
      // From here the list says it itself, and one that is opened again may be pressed again.
      this.#leaving.delete(id);
      if (change !== "fresh") this.parting = without(this.parting, id);
      if (this.problem || !["close", "fresh"].includes(change)) return;
      await this.endSession(id);
      // The earlier conversation stays with its program; what was shown of it here goes.
      if (change !== "fresh") return;
      await this.#forgetTexts(id).catch((e) => (this.problem = String(e)));
      if (!this.terminals.has(id) && !this.talks.has(id)) this.#again([placeOf(id)]);
    } finally {
      this.parting = without(this.parting, id);
    }
  }

  /** Before a session is removed for good: while the Rust side still knows whose it is. */
  async #forgetAll(id: number): Promise<boolean> {
    this.parting = new Set(this.parting).add(id);
    try {
      await this.endSession(id);
      await this.#forgetTexts(id);
      await forgetPictures(placeOf(id));
      return true;
    } catch (e) {
      this.problem = Q.room.notRemoved(String(e));
      this.parting = without(this.parting, id);
      return false;
    }
  }

  #forgetTexts = (id: number) => Promise.all([forget(placeOf(id)), ...everyPanel.map((p) => p.forgetConversation(placeOf(id)))]);

  /** For the views of a place: another number after what stood in it was closed. */
  round = (place: string) => this.#rounds.get(place) ?? 0;

  #again(places: string[]) {
    const now = new Map(this.#rounds);
    for (const place of places) now.set(place, this.round(place) + 1);
    this.#rounds = now;
  }

  /** The conversations that would end when the texts are kept no more. */
  toEnd = $derived(this.talking.filter((t) => runs(t.talk)));

  /** Keeps the texts of the sessions from now on, or removes them all and keeps none. An open
   * conversation goes on being written where it began, so it is closed first; its program has it.
   * Answers with what is wrong, or with nothing. */
  async chooseTexts(keep: boolean): Promise<string> {
    const sessions = this.projects.flatMap((p) => p.sessions);
    const talks = () => this.projects.flatMap((p) => p.sessions).filter((s) => s.way === "conversation" && !(keep && this.talks.has(s.id)));
    const closeTalks = () => Promise.all(talks().map((s) => this.#closeTalk(s.id)));
    const resting = [
      ...sessions.filter((s) => s.way === "terminal" && !this.terminals.has(s.id)).map((s) => placeOf(s.id)),
      ...this.plain.filter((t) => t.rests).map((t) => t.place),
    ];
    try {
      await this.#hear();
      await this.#writes;
      await Promise.all([keepTerminals(), closeTalks()]);
      await desk.setKeepTexts(keep);
      // Another tab that was pressed meanwhile has opened its conversation as it was before: with its
      // text, and to be written again. What its closing writes now is removed too.
      await closeTalks();
      if (!keep) await desk.setKeepTexts(keep);
      this.keepTexts = keep;
      return "";
    } catch (e) {
      this.keepTexts = await desk.arrangement().then((a) => a.keepTexts, () => this.keepTexts);
      return String(e);
    } finally {
      resting.forEach(closeTerminal);
      this.#again([...resting, ...talks().map((s) => placeOf(s.id))]);
    }
  }

  /** It is on the list of its project, was not closed, and is not on its way out. */
  isHere(project: number, session: number): boolean {
    if (this.#leaving.has(session) || this.parting.has(session)) return false;
    return !!this.projects.find((p) => p.id === project)?.sessions.some((s) => s.id === session && !s.closed);
  }

  /** Asks the client who is logged in. Answers with what is wrong with the asking itself. */
  async check(id: number, moment: Moment): Promise<string> {
    return this.checking.has(id) ? "" : (await this.checkFor(id, moment)).problem;
  }

  /** For a start: with the answer itself, never with one from before. `again`: the one that is on its way
   * may never come. Then another goes after it, and the first answer counts. */
  async checkFor(id: number, moment: Moment, again = false): Promise<Said> {
    const now = this.#checks.get(id);
    if (now?.moment === moment) {
      if (again) now.one.again();
      return now.said;
    }
    if (now && !again) {
      await now.said;
      return this.checkFor(id, moment);
    }
    const one = new First(() => accounts.checkAccount(id, moment));
    const said = this.#heard(id, moment, one);
    this.#checks.set(id, { moment, one, said });
    this.checking = new Set(this.checking).add(id);
    return said;
  }

  async #heard(id: number, moment: Moment, one: First<Seen>): Promise<Said> {
    // One that waited in vain, and another was asked in its place, says nothing any more.
    const counts = () => this.#checks.get(id)?.one === one;
    try {
      const seen = await one.answer;
      if (counts()) this.seen = new Map(this.seen).set(id, seen);
      // The other sessions of this account were decided about too.
      if (counts() && moment === "visit") await this.hearAccounts();
      return { seen, problem: "" };
    } catch (e) {
      return { seen: null, problem: String(e) };
    } finally {
      if (counts()) {
        this.#checks.delete(id);
        this.checking = without(this.checking, id);
      }
    }
  }

  /** The words of the user about the check that is shown. Answers with what is wrong. */
  async answerAccount(id: number, yes: boolean): Promise<string> {
    const at = this.seen.get(id)?.at;
    if (at === undefined) return "";
    try {
      this.seen = new Map(this.seen).set(id, await accounts.confirmAccount(id, at, yes));
      return "";
    } catch (e) {
      await this.hearAccounts();
      return String(e);
    }
  }

  /** The Rust side says that it has decided. A conversation that was not let open is closed:
   * in its place stands the reason. */
  async hearAccounts() {
    const mine = ++this.#hears;
    const [all, paid] = await Promise.all([accounts.seenAccounts(), accounts.startedWithWindows()]).catch(() => [null, []]);
    // Two can be asked at once, and the first answer can come last.
    if (!all || mine !== this.#hears) return;
    this.#withWindows = new Set(paid);
    this.seen = new Map(all);
    for (const [id, one] of all) if (one.say !== "go-on" && !one.open && this.talks.has(id)) void this.#endTalk(id);
  }

  /** Opens the client of a session, so that the user logs in. Only a button calls this. */
  visit(id: number) {
    const place = accounts.loginOf(id);
    const seen = this.seen.get(id);
    const why = seen?.say === "ask" ? "look" : "login";
    this.visits = new Map(this.visits).set(id, { terminal: terminalAt(place, place), since: seen?.at ?? 0, why });
  }

  /** Closes it, and asks who is logged in now. */
  async endVisit(id: number) {
    const why = this.visits.get(id)?.why;
    if (!this.#dropVisit(id)) return;
    const before = this.seen.get(id)?.at;
    const problem = await this.check(id, "visit");
    if (problem) this.problem = problem;
    const at = this.seen.get(id)?.at;
    if (why === "login" && !problem && at !== undefined && at !== before) this.#ownLogins = new Map(this.#ownLogins).set(id, at);
    const talking = this.talking.find((t) => t.session.id === id);
    // Claude Code in a conversation asks for the login by itself, at its next turn.
    if (this.seen.get(id)?.open && talking && this.isCodex(talking.session)) await accounts.askInTalk(placeOf(id)).catch(() => {});
  }

  /** Whether what is known of it was heard right after a login that the user has made from here. */
  isOwnLogin = (id: number) => this.#ownLogins.has(id) && this.#ownLogins.get(id) === this.seen.get(id)?.at;

  #dropVisit(id: number): boolean {
    if (!this.visits.has(id)) return false;
    closeTerminal(accounts.loginOf(id));
    void accounts.visitEnded(id).catch(() => {});
    const rest = new Map(this.visits);
    rest.delete(id);
    this.visits = rest;
    return true;
  }

  /** Only a button calls this. The Rust side decides again what may start. */
  start(id: number) {
    const terminal = terminalAt(placeOf(id), placeOf(id));
    const again = this.terminals.get(id) === terminal && terminal.canStart;
    this.terminals = new Map(this.terminals).set(id, terminal);
    // One that shows the text from before waits for this, and so does one whose program has ended; a
    // new one starts when it is seen.
    if (terminal.waiting || again) void terminal.start();
  }

  /** The conversations that were pressed while nobody has their view on the page. Such a view takes it from
   * here, as a terminal starts when it is seen: until then there is no panel that could start anything. */
  pressedTalks = $state.raw<ReadonlySet<number>>(new Set());
  pressTalk(id: number) {
    this.pressedTalks = new Set(this.pressedTalks).add(id);
  }
  /** „Започни деня“ asks for the press of „Продължи“ in this session. Its view makes it, once what stands in the
   * way is known, and tells what came of it. `wanted`: nobody waits for it any more when it says no. */
  goesOn = $state.raw<{ session: number; wanted: () => boolean; tell: (answer: { go: boolean; why: string }) => void } | null>(null);
  /** A press of „Започни деня“ that took too long: nothing starts by it later. While no view has taken it, what waits
   * there is his own press, and it stays. */
  takeBack(id: number) {
    if (this.goesOn?.session === id) this.goesOn = null;
    else this.#forgetPress(id);
  }
  /** From the view of the session, as soon as it is there. */
  takePressedTalk(id: number) {
    if (!this.pressedTalks.has(id)) return;
    this.pressedTalks = without(this.pressedTalks, id);
    this.startTalk(id);
  }

  /** Opens the conversation of a session. The panel starts its server when it comes on the
   * page; again only a button calls this, and the Rust side decides what may start. */
  startTalk(id: number) {
    this.talks = new Map(this.talks).set(id, null);
    void this.#wasRefused(id);
  }

  /** Nobody tells of a conversation that was not let open. When two answers do not know of it,
   * the view of the session takes its place and asks for the reason. */
  async #wasRefused(id: number) {
    for (let i = 0; i < 2; i++) {
      await new Promise((r) => setTimeout(r, LATE));
      if (this.talks.get(id) !== null) return;
      await this.#hear();
    }
    if (this.talks.get(id) === null) await this.#endTalk(id);
  }

  /** The user said no to the question of Claude Code about the folder, or the account was not let to
   * work: it rests again, as before its start, and so does its view. Between the "yes" and the start
   * it seems so for a moment, so it is asked once more. */
  async #restsAgain(id: number, before: Talk) {
    await new Promise((r) => setTimeout(r, LATE));
    if (this.talks.get(id) !== before) return;
    const place = placeOf(id);
    const all = await Promise.all(everyPanel.map((p) => p.conversations())).catch(() => null);
    if (all && this.talks.get(id) === before && !all.flat().some((t) => t.place === place)) await this.#endTalk(id);
  }

  /** The database decides whether it is in a terminal. The mark on the conversation is older when
   * the window ended between the two. */
  async #backFromTerminal(id: number) {
    this.#crossing.add(id);
    await takeBack(placeOf(id)).catch((e) => (this.problem = String(e)));
    this.#crossing.delete(id);
  }

  /** For the moments in which what was told a moment ago may still be on its way. */
  async #hear() {
    if (!this.talks.size) return;
    const take = (all: Standing[] | null, panel: Panel) => all && this.#take(all, panel);
    await Promise.all(everyPanel.map(async (p) => take(await p.conversations().catch(() => null), p)));
  }

  /** From one of the panels: how its conversations stand, and nothing of the other's. */
  async #take(all: Standing[], panel: Panel) {
    for (const one of all) {
      if (!("handed" in one && one.handed)) continue;
      const session = this.projects.flatMap((p) => p.sessions).find((s) => placeOf(s.id) === one.place);
      if (session?.way === "conversation" && !this.#crossing.has(session.id)) void this.#backFromTerminal(session.id);
    }
    for (const { session, talk } of this.talking) {
      const gone = talk && isClaude(session) && panelOf(session) === panel && !all.some((t) => t.place === placeOf(session.id));
      if (gone) void this.#restsAgain(session.id, talk);
    }
    // Only those that are open here: one may have been closed meanwhile.
    const now = new Map(this.talks);
    for (const id of this.talks.keys()) {
      const one = all.find((t) => t.place === placeOf(id));
      if (one) now.set(id, one);
    }
    if (JSON.stringify([...now]) === JSON.stringify([...this.talks])) return;
    const before = this.talks;
    this.talks = now;
    // An account that was let to work is the one that a new tab offers first.
    const opened = this.talking.filter((t) => t.talk?.server.stage === "alive" && before.get(t.session.id)?.server.stage !== "alive");
    if (opened.length) this.startedAccounts = new Set([...this.startedAccounts, ...opened.map((t) => t.session.profile)]);
    for (const t of opened) await this.refresh(t.project.id);
    await Promise.all(this.talking.map((t) => this.#keep(t)));
  }

  /** The number by which the conversation is found after the program was closed. */
  async #keep({ project, session, talk }: Talking) {
    const number = talk?.conversation;
    if (!number || this.#kept.get(session.id) === number) return;
    this.#kept.set(session.id, number);
    const problem = await this.#sessions(project.id, () => desk.keepConversation(session.id, number));
    if (problem) this.problem = problem;
    else this.startedAccounts = new Set([...this.startedAccounts, session.profile]);
  }

  /** Ends the server of a conversation with all it started. Its program keeps the conversation. */
  async #endTalk(id: number) {
    await this.#closeTalk(id).catch((e) => (this.problem = String(e)));
    this.#again([placeOf(id)]);
  }

  /** Also one that only shows what was kept, and that nobody tells of. */
  #closeTalk(id: number): Promise<void> {
    const rest = new Map(this.talks);
    if (rest.delete(id)) this.talks = rest;
    this.#kept.delete(id);
    return Promise.all(everyPanel.map((p) => p.closeConversation(placeOf(id)))).then(() => {});
  }

  async endSession(id: number) {
    this.endTerminal(id);
    this.#dropVisit(id);
    await this.#endTalk(id);
  }

  /** After a start: the session may have a conversation now, and its account was used. */
  async refresh(project: number) {
    this.problem = await this.#sessions(project, () => desk.projectSessions(project));
    const started = this.projects.flatMap((p) => p.sessions.filter((s) => s.conversation !== "none"));
    this.startedAccounts = new Set([...this.startedAccounts, ...started.map((s) => s.profile)]);
  }

  /** Ends its program, if one runs, and forgets the screen. Its text stays on the disk. */
  endTerminal(id: number) {
    closeTerminal(placeOf(id));
    if (!this.terminals.has(id)) return;
    void desk.sessionEnded(id, desk.ENDED_HERE);
    const rest = new Map(this.terminals);
    rest.delete(id);
    this.terminals = rest;
  }

  /** How many processes the terminals and the conversations have, with what those started; null
   * when Windows did not say. A terminal that has ended counts only with what it left. */
  async processes(): Promise<number | null> {
    const terminals = this.running.map((r) => terminalAt(r.place, r.place));
    const each = terminals.map(async (t) => (t.stage === "ended" ? 0 : 1) + (await t.others()));
    const talks = this.talking.length ? desk.talkProcesses() : 0;
    const all = await Promise.all([talks, ...each]).catch(() => [null]);
    return all.reduce((a, b) => (a === null || b === null ? null : a + b), 0);
  }

  /** The plain terminal in front of the sessions of a project, if there is one. */
  plainOf(project: number): Plain | undefined {
    return this.plain.find((t) => t.place === this.#shown.get(project));
  }

  /** Makes one. It starts when its tab is drawn. Answers with what is wrong, or with nothing. */
  async #openPlain(project: Project, may: () => boolean): Promise<string> {
    const problem = await desk.checkTerminal(project.id).then(() => "", String);
    if (problem) return problem;
    const number = Math.max(0, ...this.plain.filter((t) => t.project === project.id).map((t) => t.number)) + 1;
    const [place, name] = [`terminal-${project.id}-${number}`, Q.room.terminal(number)];
    const plain: Plain = { place, project: project.id, number, name, rests: false };
    this.plain = [...this.plain, plain];
    this.openTab(project, { place, name, plain }, may());
    this.#keepLeft(project.id);
    return "";
  }

  /** One from before the closing, under the text that it showed then. Only a button calls this. */
  async startPlain(one: Plain): Promise<string> {
    const problem = await desk.checkTerminal(one.project).then(() => "", String);
    if (problem) return problem;
    this.plain = this.plain.map((t) => (t.place === one.place ? { ...t, rests: false } : t));
    await terminalOf(one).start();
    return "";
  }

  /** Answers with what is wrong, or with nothing. */
  renamePlain(place: string, given: string): string {
    const name = given.trim();
    if (!name || name.length > 80) return Q.room.badName;
    this.plain = this.plain.map((t) => (t.place === place ? { ...t, name } : t));
    const project = this.plain.find((t) => t.place === place)?.project;
    if (project !== undefined) this.#keepLeft(project);
    return "";
  }

  showPlain(one: Plain) {
    this.#showPlain(one.project, one.place);
  }

  /** For good: there is no list of closed ones, so its text goes with it. */
  closePlain(one: Plain) {
    this.#leavesHalf(one.project, one.place);
    closeTerminal(one.place);
    forget(one.place).catch((e) => (this.problem = String(e)));
    this.plain = this.plain.filter((t) => t.place !== one.place);
    if (this.#shown.get(one.project) === one.place) this.#showPlain(one.project, null);
    this.#keepLeft(one.project);
  }

  #showPlain(project: number, place: string | null) {
    this.#changesFront(project, () => this.#setShown(project, place));
    this.#keepLeft(project);
  }

  #setShown(project: number, place: string | null) {
    const shown = new Map(this.#shown);
    if (place) shown.set(project, place);
    else shown.delete(project);
    this.#shown = shown;
  }

  /** Whether a session can take a text now: its terminal runs, or the server of its conversation. */
  takesText = (s: Session): boolean =>
    s.way === "terminal"
      ? this.terminals.get(s.id)?.stage === "alive"
      : this.talks.get(s.id)?.server.stage === "alive";

  /** Hands a text to a session and shows the session. A terminal gets it as a paste without
   * Enter, a conversation in the line that is not sent yet: nothing is sent from here. When it
   * is not taken, throws the words for the user and changes nothing. `waits` says, when the text
   * is there, whether he still waits for it: who has gone on elsewhere stays there. Answers whether
   * the session was shown. */
  hand(project: Project, session: Session, text: string, waits: () => boolean): Promise<boolean> {
    return this.#taken(project, session, waits, (session.way === "terminal" ? pasteInto : panelOf(session).putInto)(placeOf(session.id), text));
  }

  /** The same for a file of the tree: a terminal gets its path, a conversation its name or, of a
   * picture, the picture itself. */
  handFile(project: Project, session: Session, file: TreeFile, waits: () => boolean): Promise<boolean> {
    // By its path it would read the file of the project, and not its own.
    if (session.copy) return Promise.reject(new Error(K.notHanded));
    const place = placeOf(session.id);
    const answer =
      session.way === "terminal"
        ? pasteInto(place, forTerminal(session.program, file, project.folder))
        : panelOf(session)[file.picture ? "addPicture" : "nameFile"](place, file.path);
    return this.#taken(project, session, waits, answer);
  }

  async #taken(project: Project, { id }: Session, waits: () => boolean, answer: Promise<Parameters<typeof refusal>[0]>) {
    const why = refusal(await answer);
    if (why) throw new Error(why);
    if (!waits()) return false;
    this.choose(project, id);
    this.unfold(project.id, 1);
    return true;
  }

  /** A file that a program names in a terminal, at its line. Without a line it is only brought to
   * the front. */
  openFile(project: number, { path, line, column }: Omit<OpenFile, "whole">) {
    const docs = this.files.get(project)?.files.docs;
    if (!docs) throw new Error("the files are not open yet");
    void docs.open(path, line === null ? undefined : { number: line, column: Math.max(0, (column ?? 1) - 1), length: 0 });
  }

  /** The same for a text of the tasks, and only to a session in the middle of nothing: its
   * next word is then about this text. */
  async give(of: number, id: number, text: string, waits: () => boolean): Promise<boolean> {
    const project = this.#byId.get(of);
    const session = project?.sessions.find((s) => s.id === id && !s.closed);
    if (!project || !session) throw new Error(Q.room.isClosed);
    await desk.sessionRests(id);
    return this.hand(project, session, text, waits);
  }

  /** Interrupts what the session does now, as "Стоп" in its panel. The program goes on. */
  async interrupt(id: number) {
    // One that does nothing would take it for a wish to leave.
    if (await desk.sessionRests(id).then(() => true, () => false)) return;
    const terminal = this.terminals.get(id);
    if (terminal?.stage === "alive") terminal.interrupt();
    else if (this.talks.get(id)?.turn) {
      const talking = this.talking.find((t) => t.session.id === id);
      if (talking) await panelOf(talking.session).stop(placeOf(id));
    }
    await desk.sessionStopped(id);
  }

  choose(given: Project, id: number) {
    const project = this.#byId.get(given.id) ?? given;
    const other = project.chosen !== id;
    this.#changesFront(project.id, () => {
      this.#setShown(project.id, null);
      if (other) this.#put(project.id, { sessions: project.sessions, chosen: id, used: project.used });
    });
    this.#keepLeft(project.id);
    if (!other) return;
    this.#choices.set(project.id, this.#chosenSo(project.id) + 1);
    void this.changeSession(project.id, "choose", id);
  }

  #chosenSo = (project: number) => this.#choices.get(project) ?? 0;

  async #sessions(project: number, work: () => Promise<Sessions>): Promise<string> {
    const asked = this.#chosenSo(project);
    try {
      const now = await this.#write(work);
      const kept = this.#byId.get(project)?.chosen ?? null;
      // Another one was chosen after this was asked: the answer is of before it.
      const late = asked !== this.#chosenSo(project) && now.sessions.some((s) => s.id === kept && !s.closed);
      this.#merge(project, late ? { ...now, chosen: kept } : now);
      return "";
    } catch (e) {
      return String(e);
    }
  }

  #merge(project: number, sessions: Sessions) {
    this.#changesFront(project, () => this.#put(project, sessions));
  }

  #put(project: number, sessions: Sessions) {
    this.projects = this.projects.map((p) => (p.id === project ? { ...p, ...sessions } : p));
  }

  #arrange(tabs: number[], front: number | null, before?: () => Promise<unknown> | undefined) {
    if (front !== null && front !== this.front) this.projects = this.projects.map((p) => (p.id === front ? { ...p, lastFront: Date.now() } : p));
    this.tabs = tabs;
    this.front = front;
    const write = async () => {
      await before?.();
      return desk.setTabs(tabs, front);
    };
    this.#write(write).catch((e) => (this.problem = String(e)));
  }

  /** Whether all that was changed until now has been written, when it has; or no, when the disk does
   * not answer. */
  written = () => atMost(LAST_WORDS, this.#writes.then(() => true), false);

  #write<T>(work: () => Promise<T>): Promise<T> {
    const mine = this.#writes.then(work);
    this.#writes = mine.catch(() => {});
    return mine;
  }
}

export const room = new Room();
