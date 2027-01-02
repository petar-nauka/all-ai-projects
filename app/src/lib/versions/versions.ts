// „Версии“ of a project: what src-tauri/src/versions.rs answers, and what of it is said on the page. The page names
// a project and a version by their numbers, and never a folder.
import { Channel, invoke } from "@tauri-apps/api/core";
import { V } from "./words.ts";

export interface Is {
  len: number;
  sum: string;
}
export interface Change {
  path: string;
  /** Its name now, when only the size of its letters is another. */
  was: string | null;
  now: Is | null;
  then: Is | null;
}
export type Why = "key" | "large" | "database" | "ignored" | "madeAgain" | "repository" | "link" | "program" | "name" | "unread" | "late";
export interface Left {
  path: string;
  folder: boolean;
  why: Why;
}
export type Middle = "merge" | "rebase" | "pick" | "revert" | "bisect" | "locked";
export interface Difference {
  gone: Change[];
  changed: Change[];
  come: Change[];
  same: number;
  stays: Left[];
  blocked: Left[];
  /** Of the version. */
  branch: string | null;
  commit: string | null;
  /** Of now; null: Git does not keep the project. */
  git: { branch: string | null; commit: string | null; middle: Middle | null } | null;
}
/** The press belongs to the list with this number. */
export type Compared = Difference & { number: number };

export interface About {
  /** Also its hour. */
  number: number;
  name: string;
  /** What is there only for a separate copy stands on the page of the copies. */
  kind: { is: "asked" } | { is: "before" | "beforeTaking"; version: number; name: string } | { is: "forCopy" | "fromCopy"; name: string };
  branch: string | null;
  commit: string | null;
  files: number;
  bytes: number;
  frees: number;
}
export interface Unfinished {
  version: number;
  before: number;
  /** They are neither as before nor as in the version. */
  paths: string[];
  /** The last commit is another. */
  commit: boolean;
  /** The name of the copy from which files were taken: such a one is not finished, he takes them again. */
  taking: string | null;
}
export interface Settled {
  how: "finished" | "takenBack";
  version: number;
  before: number;
  /** The name of the copy from which files were taken. Null: it was a return. */
  taking: string | null;
}
export interface Seen {
  listed: { versions: About[]; damaged: number[]; bytes: number };
  stopped: Unfinished | null;
  trouble: Trouble | null;
  settled: Settled | null;
  /** One is still in the middle: nothing is kept and nothing goes back until he chooses. */
  half: boolean;
  busy: boolean;
  /** They belong to a separate copy and go with it. */
  ofCopies: number[];
}
export interface Done {
  number: number;
  files: number;
  added: number;
  left: Left[];
  perhaps: string[];
  moved: string[];
}
export interface Went {
  before: number;
  gone: number;
  changed: number;
  come: number;
  rest: boolean;
}
export type Refused =
  | { state: "stopped" | "noFolder" | "ofTheProgram" | "nothing" | "noVersion" | "damaged" | "newer" | "same" }
  | { state: "git"; why: string }
  | { state: "unread" | "blocked" | "held" | "moved"; paths: string[] }
  | { state: "fromCopy"; name: string }
  | { state: "otherThree"; now: unknown }
  | { state: "rest"; folders: string[] }
  | { state: "much"; bytes: number }
  | { state: "noRoom"; needed: number; free: number }
  | { state: "other"; now: Difference }
  | { state: "middle"; what: Middle }
  | { state: "unfinished"; what: Unfinished }
  | { state: "half"; paths: string[]; folder: string; before: number }
  | { state: "disk"; code: number };
export type Trouble =
  | { state: "refused"; why: Refused }
  | { state: "said"; words: string }
  | { state: "busy" | "notRead" }
  | { state: "works"; sessions: string[]; stopped: string[] }
  | { state: "unsaved"; paths: string[] }
  | { state: "near"; project: string };

export interface Step {
  packs: boolean;
  done: number;
  all: number;
}
export type Side = { is: "nothing" | "other" } | { is: "text"; text: string };
export type Returned = { is: "went"; went: Went } | { is: "other"; compared: Compared };
type Far = (step: Step) => void;

function heard(far: Far) {
  const channel = new Channel<Step>();
  channel.onmessage = far;
  return channel;
}
export const bridge = {
  read: (project: number) => invoke<Seen>("versions_of", { project }),
  keep: (project: number, ask: { name: string; without: string[]; much: boolean }, far: Far) => invoke<Done>("keep_version", { project, ...ask, far: heard(far) }),
  left: (project: number, version: number) => invoke<Left[]>("left_of_version", { project, version }),
  compare: (project: number, version: number, far: Far) => invoke<{ compared: Compared; terminals: string[]; trouble: Trouble | null }>("compare_version", { project, version, far: heard(far) }),
  file: (project: number, number: number, path: string) => invoke<{ now: Side; then: Side }>("file_of_version", { project, number, path }),
  back: (project: number, version: number, number: number, far: Far) => invoke<Returned>("go_back_to_version", { project, version, number, far: heard(far) }),
  stop: (project: number) => invoke<void>("stop_version", { project }),
  remove: (project: number, version: number) => invoke<number>("remove_version", { project, version }),
  leave: (project: number) => invoke<void>("leave_version", { project }),
};

/** For the question before a project is removed. */
export const countVersions = (project: number) => invoke<{ count: number; bytes: number }>("count_versions", { project });

/** What a command threw: one of ours, or a text of the window itself. */
export const troubleOf = (e: unknown): Trouble => (typeof e === "object" && e && "state" in e ? (e as Trouble) : { state: "said", words: String(e) });

/** So many names are said; of the others only how many. */
const SAID = 6;
export const named = (paths: string[]) => (paths.length > SAID ? V.andMore(paths.slice(0, SAID).join(", "), paths.length - SAID) : paths.join(", "));

/** The sentence for the page. Empty: he has stopped it himself. */
export function saidOf(trouble: Trouble): string {
  const T = V.trouble;
  switch (trouble.state) {
    case "said":
      return trouble.words;
    case "busy":
    case "notRead":
      return T[trouble.state];
    case "works":
      return [trouble.sessions.length ? T.works(named(trouble.sessions)) : "", trouble.stopped.length ? T.broke(named(trouble.stopped)) : ""].filter(Boolean).join(" ");
    case "unsaved":
      return trouble.paths.length ? T.unsaved(named(trouble.paths)) : T.unsavedUnknown;
    case "near":
      return T.near(trouble.project);
    case "refused":
      return ofRefused(trouble.why);
  }
}

function ofRefused(why: Refused): string {
  const T = V.refused;
  switch (why.state) {
    case "stopped":
      return "";
    case "git":
      return why.why;
    case "unread":
    case "blocked":
    case "held":
    case "moved":
      return T[why.state](named(why.paths));
    case "rest":
      return T.rest(named(why.folders));
    case "much":
      return T.much(sizeOf(why.bytes));
    case "noRoom":
      return T.noRoom(sizeOf(why.needed), sizeOf(why.free));
    case "fromCopy":
      return T.fromCopy(why.name);
    case "other":
    case "otherThree":
      return V.trouble.notRead;
    case "middle":
      return V.middle[why.what];
    case "unfinished":
      return why.what.taking ? V.stopped.titleTaking(why.what.taking) : V.stopped.title;
    case "half":
      return T.half(named(why.paths), why.folder);
    case "disk":
      return T.disk(why.code);
    default:
      return T[why.state];
  }
}

const MB = 1024 * 1024;
/** What is under a MB is not nothing. */
export function sizeOf(bytes: number): string {
  if (bytes >= 1024 * MB) return `${V.tenths(bytes / MB / 1024)} GB`;
  return bytes > 0 && bytes < MB / 10 ? V.underTenth : `${V.tenths(bytes / MB)} MB`;
}

/** After a return through one of these the packages may have to be installed again. */
const LISTS = /^(package(-lock)?\.json|npm-shrinkwrap\.json|pnpm-lock\.yaml|yarn\.lock|bun\.lockb?|composer\.(json|lock)|requirements[^/]*\.txt|pyproject\.toml|poetry\.lock|uv\.lock|pipfile(\.lock)?|gemfile(\.lock)?|cargo\.(toml|lock)|go\.(mod|sum))$/i;
export const packagesAmong = (paths: string[]) => paths.filter((path) => LISTS.test(path.slice(path.lastIndexOf("/") + 1)));
export const packagesIn = (list: Difference) => packagesAmong([...list.gone, ...list.changed, ...list.come].map((one) => one.path));

/** What is only for a separate copy: nobody goes back to it. */
export const ofCopy = ({ kind }: About) => kind.is === "forCopy" || kind.is === "fromCopy";
/** Without what a copy still needs. One that no copy knows was left by a sudden end: it takes room, and he may remove it. */
export const ofHis = (all: About[], ofCopies: number[]) => all.filter((one) => !ofCopies.includes(one.number));

export const isSame = (list: Difference) => !list.gone.length && !list.changed.length && !list.come.length;

/** Why the press is not offered for this list, whatever else stands in the way. */
export function whyNot(list: Difference): string {
  if (list.git?.middle) return V.middle[list.git.middle];
  if (list.blocked.length) return V.refused.blocked(named(list.blocked.map((one) => one.path)));
  return "";
}

/** What was left out, by reason: the keys first, and the longest lists last. */
const ORDER: Why[] = ["key", "database", "large", "unread", "late", "link", "repository", "name", "program", "ignored", "madeAgain"];
export const byReason = (left: Left[]) =>
  ORDER.map((why) => ({ why, paths: left.filter((one) => one.why === why).map((one) => (one.folder ? `${one.path}/` : one.path)) })).filter((one) => one.paths.length);

/** What a comparison on the page needs: the older text first. Null: it cannot be shown. */
export type Texts = { side: "old" | "new"; label: string; text: string }[];
export function textsOf({ now, then }: { now: Side; then: Side }): Texts | null {
  if (now.is === "other" || then.is === "other") return null;
  const texts: Texts = [];
  if (now.is === "text") texts.push({ side: "old", label: V.now, text: now.text });
  if (then.is === "text") texts.push({ side: "new", label: V.then, text: then.text });
  return texts;
}
