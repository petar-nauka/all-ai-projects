// The check of the account before a session works: src-tauri/src/accounts.rs and
// desk-core/src/accounts.rs. The words are those of project-desk/crates/desk-accounts/README.md.
import { invoke } from "@tauri-apps/api/core";
import { language } from "../../../words/both.ts";
import { L } from "./accountWords.ts";
import { accountName, clients, type Arrangement, type Client, type Profile } from "./desk";
import { F } from "./firstWords";
import type { Held } from "./otherModels";

/** A login as its client shows it. What it did not show is null. */
export interface Face {
  way: "subscription" | "console" | "key" | "key-helper" | "token" | "provider" | "unclear";
  email: string | null;
  organisation: string | null;
  plan: string | null;
}

export interface Seen {
  say: "go-on" | "ask" | "hold";
  code:
    | "same"
    | "same-new-plan"
    | "never-confirmed"
    | "not-enough"
    | "other"
    | "new-session"
    | "logged-out"
    | "refused"
    | "payer"
    | "other-folder"
    /** Paid with a key: `held` says why it does not start. */
    | "other-model";
  at: number;
  now: Face | null;
  confirmed: Face | null;
  /** The account with which the session began. */
  first: Face | null;
  payers: string[];
  firstUnknown: boolean;
  /** Yes for this session only, or that it is not the one. */
  answered: boolean | null;
  /** Its conversation outside a terminal was open. */
  open: boolean;
  /** Another account for which exactly this login is confirmed. Said with the first question. */
  also: string | null;
  held: Held | null;
}

/** What is kept with an account of Project Desk. */
export interface Account {
  profile: string;
  confirmed: Face | null;
  confirmedAt: number | null;
  lastCheck: number | null;
}

/** Before a start; to know; after the client was open for a login; while the session works. */
export type Moment = "start" | "look" | "visit" | "middle";

export const checkAccount = (id: number, moment: Moment) => invoke<Seen>("check_account", { id, moment });
export const confirmAccount = (id: number, at: number, yes: boolean) =>
  invoke<Seen>("confirm_account", { id, at, yes });
export const seenAccounts = () => invoke<[number, Seen][]>("seen_accounts");
export const accounts = () => invoke<Account[]>("accounts");
export const forgetAccount = (profile: string) => invoke<Account[]>("forget_account", { profile });

/** After a change of the list: which account it was, and all of it anew. */
export interface Listed {
  account: string;
  profiles: Profile[];
  arrangement: Arrangement;
}

/** `everywhere`: it may be used in every project, also in those added later. */
export const addAccount = (client: Client, name: string, everywhere: boolean) =>
  invoke<Listed>("add_account", { client, name, everywhere });
export const renameAccount = (account: string, name: string) => invoke<Listed>("rename_account", { account, name });
/** It is not offered any more. Its folder stays, with the login and the conversations in it. */
export const takeOffAccount = (account: string) => invoke<Listed>("take_off_account", { account });
export const putBackAccount = (account: string) => invoke<Listed>("put_back_account", { account });
/** It works with the login that is set in Windows, or with the one in its folder again. */
/** The sessions whose program was started last with the login of Windows. */
export const startedWithWindows = () => invoke<number[]>("started_with_windows");
export const useWindowsLogin = (account: string, yes: boolean) => invoke<Listed>("use_windows_login", { account, yes });
/** The client that was open for a login of this session is closed. */
export const visitEnded = (id: number) => invoke<void>("visit_ended", { id });
/** An open conversation with Codex is held by the bridge of its panel, which then asks Codex again. */
export const askInTalk = (place: string) => invoke<void>("plugin:desk-conversation|account_seen", { place });

/** The name of the terminal in which the client is open for a login (src-tauri/src/terminals.rs). */
export const loginOf = (session: number) => `login-${session}`;

/** Whether a login in the client can change the answer. */
export const canVisit = (seen: Seen) => !["payer", "other-folder", "other-model"].includes(seen.code);

/** Every part, also the one that is missing. `paid`: how it is paid when that is not by this login. */
export const parts = (face: Face, paid?: string): [string, string][] => [
  [L.check.email, face.email ?? L.check.noEmail],
  [L.check.organisation, face.organisation ?? L.check.noOrganisation],
  [L.check.plan, face.plan ?? L.check.noPlan],
  [L.check.payment, paid ?? L.check.ways[face.way]],
];

export interface Words {
  what: string;
  /** The same when the program of the session goes on: then nothing was stopped. */
  alone: string;
  todo: string;
  /** The logins that are shown, each under its heading. */
  faces: [string, Face][];
}

/** Nobody was ever confirmed for this account, and nobody is logged in: nothing was stopped, it only begins. */
export const isFirstLogin = (seen: Seen) => seen.code === "logged-out" && seen.answered !== false && !seen.confirmed && !seen.first;

/** Why the session does not start, and what the user can do. `own`: this was heard right after a login that
 * the user has made from here. */
export function words(seen: Seen, client: Client, label: string, own = false): Words {
  const c = clients[client];
  const T = L.check;
  const stopped = (why: string) => ({ what: T.stopped(why), alone: why[0]!.toUpperCase() + why.slice(1) });
  const asks = (what: string) => ({ what, alone: what });
  const faces = (...all: [string, Face | null][]) => all.filter((f): f is [string, Face] => f[1] !== null);
  const shown = faces([T.shows(c), seen.now]);
  if (seen.answered === false)
    return {
      ...stopped(T.notRight),
      todo: T.notRightTodo(c),
      faces: shown,
    };
  switch (seen.code) {
    case "never-confirmed":
      // Only with an address to know it by. Without one the screen of the program comes first.
      if (own && seen.now?.email)
        return { ...asks(T.neverConfirmed(c)), todo: F.yours, faces: shown };
      return {
        ...asks(T.neverConfirmed(c)),
        todo: T.neverConfirmedTodo(c, label),
        faces: shown,
      };
    case "not-enough":
      return seen.firstUnknown
        ? {
            ...asks(T.firstUnknown(c)),
            todo: T.firstUnknownTodo,
            faces: shown,
          }
        : {
            ...asks(T.notEnough(c)),
            todo: T.notEnoughTodo(c),
            faces: faces([T.confirmed, seen.confirmed], [T.now, seen.now]),
          };
    case "other":
      return {
        ...stopped(T.other),
        todo: T.otherTodo(c),
        faces: faces([T.confirmed, seen.confirmed], [T.now, seen.now]),
      };
    case "new-session":
      return {
        ...stopped(T.newSession),
        todo: T.newSessionTodo,
        faces: faces([T.began, seen.first], [T.now, seen.now]),
      };
    case "logged-out":
      if (isFirstLogin(seen)) return { ...asks(F.nobody(c, accountName(label))), todo: F.login(c), faces: [] };
      return { ...stopped(T.loggedOut(c)), todo: T.loggedOutTodo(c), faces: [] };
    case "refused":
      return {
        ...stopped(T.refused(c)),
        todo: T.refusedTodo(c),
        faces: [],
      };
    case "payer":
      return {
        ...stopped(T.payer(seen.payers.join(", "))),
        todo: T.payerTodo(seen.payers.join(", ")),
        faces: shown,
      };
    case "other-folder":
      return {
        ...stopped(T.otherFolder(c)),
        todo: T.otherFolderTodo,
        faces: shown,
      };
    default:
      return { ...asks(""), todo: "", faces: [] };
  }
}

/** The dates are in the language of the window; the English is that of Britain. */
const place = () => (language() === "bg" ? "bg" : "en-GB");

/** With the day in words: „27 декември 2026 г., 15:19“. */
export const fullTime = (at: number): string =>
  `${day(at)}, ${new Date(at).toLocaleTimeString(place(), { hour: "2-digit", minute: "2-digit" })}`;

/** „29 декември 2026 г.“ */
export const day = (at: number): string =>
  new Date(at).toLocaleDateString(place(), { day: "numeric", month: "long", year: "numeric" });

/** Today only the hour. */
export function when(at: number): string {
  const [then, now] = [new Date(at), new Date()];
  const hour = then.toLocaleTimeString(place(), { hour: "2-digit", minute: "2-digit" });
  return then.toDateString() === now.toDateString() ? hour : `${then.toLocaleDateString(place())} ${hour}`;
}
