import { invoke } from "@tauri-apps/api/core";
import { P } from "./pageWords.ts";
import type { State, Trouble } from "./tasks";

// The shapes that src-tauri/src/main.rs and desk-core send.

export type Client = "claude-code" | "codex" | "opencode";

/** A model of another maker; the key by its number in „Тайни“. */
export interface OtherModel {
  service: string;
  model: string;
  key: number;
  keySince: number;
  workedWith: string | null;
}

export interface Profile {
  id: string;
  /** As the user calls it, without the program. */
  name: string;
  /** With it: „Claude · Личен“. */
  label: string;
  client: Client;
  provider: "anthropic" | "open-ai" | { other: string };
  settingsFolder: string;
  signIn: "login" | "key";
  /** Null for a login. */
  other: OtherModel | null;
  payment: "subscription" | "prepaid" | "per-use";
  /** It works with the login that is set in Windows, and not with the one in its folder. */
  fromWindows: boolean;
  /** When the user took it off the list, or null while it is offered. */
  offSince: number | null;
}

export interface Overview {
  profiles: Profile[];
  testFolders: string[];
  dataFolder: string;
  /** In it each account has its folder. */
  profilesFolder: string;
  /** Whether the stand-in for the two buttons is there. */
  testClient: boolean;
  /** Why Claude Code is not heard, if it is not. */
  claudeNotHeard: string | null;
  /** The number of this program, and when it was built. */
  version: string;
  made: number | null;
  /** The name under which Windows shows the notices, and why it is not ours. */
  noticesName: string;
  noticesWhy: string | null;
  /** When the data was changed by a newer program, and this one cannot open it. */
  older: Older | null;
}

/** Which program this is, and the data as it was before the newer one changed it. */
export interface Older {
  program: string;
  made: number | null;
  copy: string | null;
}

export interface Check {
  what: string;
  expected: string;
  seen: string;
  ok: boolean;
}

export interface Answer {
  profileId: string;
  outcome: { checks: Check[]; ok: boolean } | null;
  problem: string | null;
}

export const overview = () => invoke<Overview>("overview");

// For the picture of all sessions: see src-tauri/src/picture.rs.

/** The session that the page shows now, or null when it shows something else. */
export const sayFront = (session: number | null) => invoke<void>("say_front", { session });
/** The program of a session in a terminal is gone. */
/** With the exit code of its program. Without one Windows did not say it, or nothing began. */
export const sessionEnded = (id: number, code: number | null) => invoke<void>("session_ended", { id, code });
/** The code with which this program ends another one: `ENDED_BY_DESK` of the terminal. */
export const ENDED_HERE = 0xde5c;
/** How many processes live; null when nobody looks at the number. */
export const sayProcesses = (living: number | null) => invoke<void>("say_processes", { living });
/** How many processes the conversations have; null when Windows did not say. */
export const talkProcesses = () => invoke<number | null>("talk_processes");

/** What one place takes of the computer. In bytes; `part` is a share of the whole computer, from 0 to 1. */
export interface LoadRow {
  /** As the panels call it: `session-7`. Empty for what is of no place. */
  place: string;
  memory: number;
  asked: number;
  /** null until it was asked twice. */
  part: number | null;
  started: { name: string; count: number }[];
  /** Those of them that were not there when the first work of the session began. */
  left: { name: string; count: number }[] | null;
  /** Which program it is, of a row in `seconds`. */
  client: "claude-code" | "codex" | null;
}
export interface Load {
  computer: { memory: number; whole: number; part: number | null };
  places: LoadRow[];
  /** A second program of the same kind in the group of a place, which can be the one of a whole account. */
  seconds: LoadRow[];
  rest: LoadRow;
}
/** `anew`: nobody has looked for a while. null when Windows did not say. */
export const loadNow = (anew: boolean) => invoke<Load | null>("load_now", { anew });
/** The places in whose group a second program of the same kind works. null when Windows did not say. */
export const secondPrograms = () => invoke<{ place: string; client: LoadRow["client"] }[] | null>("second_programs");
/** Why the session is not stopped without a question, or null when nothing would be lost. */
export const mayStop = (id: number) => invoke<string | null>("may_stop", { id });

// For the tasks of the lead sessions: see src-tauri/src/tasks.rs.

export interface TasksStanding {
  /** Why there are no tasks, or what was refused last. */
  trouble: Trouble | null;
  /** The projects that can have none, because the data of the program is inside them. */
  around: number[];
  counts: [State, number][];
}

export const tasksStanding = () => invoke<TasksStanding>("tasks_standing");
/** How many tasks go when a project is removed. */
export const countTasks = (project: number) => invoke<number>("count_tasks", { project });
/** Fails with a sentence when the session is in the middle of something. */
export const sessionRests = (id: number) => invoke<void>("session_rests", { id });
/** After the page has interrupted it: not every client says so itself. */
export const sessionStopped = (id: number) => invoke<void>("session_stopped", { id });
export const startOne = (profileId: string, testFolder: string) =>
  invoke<Answer>("start_one", { profileId, testFolder });
/** Every account that is on the list. */
export const startAll = () => invoke<{ results: Answer[]; ranTogether: boolean }>("start_all");

export const clients: Record<Client, string> = { "claude-code": "Claude Code", codex: "Codex", opencode: "OpenCode" };

export function describe(p: Profile): [string, string][] {
  const provider =
    typeof p.provider === "object" ? p.provider.other : { anthropic: "Anthropic", "open-ai": "OpenAI" }[p.provider];
  const { facts, inProgram, logins, payments } = P.page;
  return [
    [facts.program, clients[p.client]],
    [facts.provider, provider],
    [facts.model, p.other?.model ?? inProgram],
    [facts.login, logins[p.signIn]],
    [facts.payment, payments[p.payment]],
  ];
}

/** What the test client looks at, by its name. */
export const checkName = (what: string) => (Object.hasOwn(P.page.checks, what) ? P.page.checks[what as keyof typeof P.page.checks] : what);

// Sessions: the shapes of desk-core/src/sessions.rs.

/** In a terminal, or as a conversation that Project Desk shows itself. */
export type Way = "terminal" | "conversation";

export interface Session {
  id: number;
  name: string;
  program: string;
  profile: string;
  way: Way;
  conversation: "none" | "known" | "in-the-program";
  lead: boolean;
  closed: boolean;
  used: number;
  /** The folder of its separate copy. Null: it works in the project itself. */
  copy: string | null;
}

export interface Sessions {
  sessions: Session[];
  /** The one that the panel shows; never a closed one. */
  chosen: number | null;
  /** What was started in the project, once for each program, the last one first. */
  used: { program: string; profile: string | null }[];
}

export interface Look {
  version: string | null;
  problem: string | null;
  warning: string | null;
  /** The newest version that was tried, when the one that is here is newer. */
  tried: string | null;
}

/** What would be started. Of the variables it holds only the names. */
export interface Plan {
  program: string;
  arguments: string[];
  folder: string;
  account: string;
  /** Set here and not inherited. */
  ownVariables: string[];
  otherVariables: string[];
  /** The names of his MCP servers that go with it, and of those that do not until he looks at them. */
  servers: string[];
  serversStay: string[];
  /** Those that Codex gets only in „Разговор“, when it starts in a terminal. */
  serversOnlyInTalk: string[];
  /** Of a session in a separate copy: they would work in the project itself, and do not go. */
  serversInProject: string[];
  /** Those of `.mcp.json`, and whether such a file cannot be read. */
  serversOfFiles: string[];
  serversOfFilesMore: number;
  serversUnread: boolean;
}

/** What is set in Windows for a proxy and for certificates, by name only, and whether it goes along to what
 * is started from here. */
export interface Network {
  goes: boolean;
  names: string[];
}
/** By name only: the login for Claude Code that is set in Windows. */
/** What is set in Windows for a login to Claude Code, by name only, and whether it is one by itself. */
export interface InWindows {
  names: string[];
  isLogin: boolean;
}
export const windowsLoginNames = () => invoke<InWindows>("windows_login_names");
export const networkStands = () => invoke<Network>("network_stands");
export const networkChoose = (goes: boolean) => invoke<Network>("network_choose", { goes });
/** The version of a program when it was asked before; nothing is started for it. */
export const knownVersion = (client: Client) => invoke<string | null>("known_version", { client });
export const lookForProgram = (client: Client) => invoke<Look>("look_for_program", { client });
export const addSession = (project: number, profile: string, way: Way) =>
  invoke<Sessions>("add_session", { project, profile, way });
export const setWay = (id: number, way: Way) => invoke<Sessions>("set_way", { id, way });
/** Another account, and with it perhaps another program, before the first start. */
export const changeAccount = (id: number, profile: string, way: Way) =>
  invoke<Sessions>("change_account", { id, profile, way });
/** The number by which a conversation outside a terminal is returned to. */
export const keepConversation = (id: number, number: string) => invoke<Sessions>("keep_conversation", { id, number });
export const renameSession = (id: number, name: string) => invoke<Sessions>("rename_session", { id, name });
/** What this session is told at its next start. Null: it cannot ask for a secret. */
export const toldAtStart = (id: number) => invoke<string | null>("told_at_start", { id });
/** The questions for the keys of the MCP servers, before the start that he pressed. It can take minutes. No: the
 * session is not to start. */
export const askServerKeys = (id: number) => invoke<boolean>("ask_server_keys", { id });
/** That start does not come. */
export const forgetServerKeys = (id: number, left: boolean) => invoke<void>("forget_server_keys", { id, left });
export const planSession = (id: number) => invoke<Plan>("plan_session", { id });
export const projectSessions = (project: number) => invoke<Sessions>("project_sessions", { project });
export const sessionChanges = {
  fresh: (id: number) => invoke<Sessions>("forget_conversation", { id }),
  choose: (id: number) => invoke<Sessions>("choose_session", { id }),
  lead: (id: number) => invoke<Sessions>("set_lead", { id, lead: true }),
  notLead: (id: number) => invoke<Sessions>("set_lead", { id, lead: false }),
  close: (id: number) => invoke<Sessions>("close_session", { id }),
  reopen: (id: number) => invoke<Sessions>("reopen_session", { id }),
  remove: (id: number) => invoke<Sessions>("remove_session", { id }),
};

/** "Личен" from "Claude · Личен", for places that name the program themselves. The same mark can
 * stand in the name too. */
export const accountName = (label: string) => label.replace(/^.*? · /, "");
export const programAndAccount = (s: Session, label: string) => `${s.program} · ${accountName(label)}`;

/** Whether there is a conversation to return to. It says nothing of the process. */
export const conversation = (s: Session) =>
  s.conversation === "in-the-program" ? P.session.inProgram(s.program) : P.session[s.conversation];

// The closing of the window: src-tauri/src/closing.rs.

/** How many programs run, and how many things a closing would cut short. */
export const sayLive = (live: number, reasons: number) => invoke<void>("say_live", { live, reasons });
export const closingHeard = () => invoke<void>("closing_heard");
export const closeNow = () => invoke<void>("close_now");
export const hideWindow = () => invoke<void>("hide_window");

/** Fails with the reason when no plain terminal can open for the project. */
export const checkTerminal = (project: number) => invoke<void>("check_terminal", { project });

// Projects, tabs and panels: the shapes of desk-core/src/projects.rs.

/** The three places of a project tab, from left to right: files, sessions, editor. */
export type Three<T> = [T, T, T];

export interface Panels {
  widths: Three<number>;
  folded: Three<boolean>;
}

export interface Project extends Sessions {
  id: number;
  name: string;
  group: string;
  folder: string;
  /** The default account. */
  profile: string;
  allowed: string[];
  panels: Panels;
  left: Left;
  /** Its place among the favourites, or null. */
  favourite: number | null;
  /** When it came to the front last, in milliseconds. */
  lastFront: number | null;
}

/** The left edge of the window, with the list of all projects. */
export interface Edge {
  shown: boolean;
  width: number;
  /** Above the list stand the sessions that wait. */
  waiting: boolean;
  worksOpen: boolean;
  /** The names of the folded groups. */
  folded: string[];
  /** Those that are folded in the row at the top. */
  row: string[];
  /** How a new session of each program begins, as he chose last. */
  ways: Partial<Record<Client, Way>>;
}

/** A tab in the row of a project; a plain terminal by its number. */
export type LeftTab = { session: number } | { terminal: number };

/** How a project stood on the page when it was seen last, beside its sessions and its files. */
export interface Left {
  plain: { number: number; name: string }[];
  /** The number of the plain terminal in front of the chosen session. */
  shown: number | null;
  /** The tasks stood in the place of the editor, or the changes, or the shared tables, or the board. */
  tasks: boolean;
  changes: boolean;
  table: boolean;
  board: boolean;
  /** The two tabs that stood side by side. The one in front is one of them. */
  halves: { left: LeftTab; right: LeftTab } | null;
  /** The part of the left half, in thousandths. It stays also when there is one session again. */
  part: number;
}

export interface Arrangement {
  projects: Project[];
  tabs: number[];
  front: number | null;
  startedAccounts: string[];
  /** Whether the texts of the sessions stay after the closing. */
  keepTexts: boolean;
  edge: Edge;
}

export const arrangement = () => invoke<Arrangement>("arrangement");
/** Opens the folder dialog of Windows. Answers null when it was cancelled. */
export const addProject = () => invoke<[number, Arrangement] | null>("add_project");
export const changeProject = (id: number, name: string, group: string, profile: string, allowed: string[]) =>
  invoke<Arrangement>("change_project", { id, name, group, profile, allowed });
/** Answers with what is left behind, if something is. */
export const removeProject = (id: number) => invoke<string | null>("remove_project", { id });
export const setTabs = (tabs: number[], front: number | null) => invoke<void>("set_tabs", { tabs, front });
/** All favourites at once, in their order. */
export const setFavourites = (ids: number[]) => invoke<void>("set_favourites", { ids });
/** An empty name takes the project out of its group. */
export const setGroup = (id: number, group: string) => invoke<void>("set_group", { id, group });
export const renameGroup = (from: string, to: string) => invoke<void>("rename_group", { from, to });
export const setEdge = (edge: Edge) => invoke<void>("set_edge", { edge });
export const setPanels = (id: number, panels: Panels) => invoke<void>("set_panels", { id, panels });

export const keepLeft = (id: number, left: Left) => invoke<void>("keep_left", { id, left });

// What the sessions showed: src-tauri/src/kept.rs.

/** With `false` all that was kept is removed too. */
export const setKeepTexts = (keep: boolean) => invoke<void>("set_keep_texts", { keep });
/** Whether a text stands in the place of a session that has no conversation here: it came from another
 * computer. */
export const hasText = (id: number) => invoke<boolean>("has_text", { id });
/** The texts and pictures of a project that was removed. Answers with what is left behind. */
export const forgetKept = (project: number) => invoke<string | null>("forget_kept", { project });

/** What was open in the files of a project. The paths are inside its folder, with "/". */
export interface OpenFiles {
  folders: string[];
  files: string[];
  front: string | null;
}

/** Allows the folder of a project whose tab is open; `root` is its number for the panel. */
export const openFiles = (project: number) => invoke<{ root: number; open: OpenFiles }>("open_files", { project });
export const keepOpenFiles = (project: number, open: OpenFiles) => invoke<void>("keep_open_files", { project, open });
/** The texts of a project that are not saved and are kept as drafts, also while its tab is closed. */
export const countDrafts = (project: number) => invoke<number>("count_drafts", { project });
/** After the "yes" to the question over the terminal. Rust looks once more at what it is. */
export const openAddress = (address: string) => invoke<void>("open_address", { address });
export const missingFolders = () => invoke<number[]>("missing_folders");
