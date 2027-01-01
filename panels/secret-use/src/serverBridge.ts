// The commands of the Rust side for the MCP servers (bridge/src/lib.rs), with its forms (bridge/src/servers.rs)
// and those of the library (crates/desk-secret-use: mcp.rs).
import { invoke } from "@tauri-apps/api/core";
import type { Piece } from "./bridge";

export type OfProject = { number: number; folder: string };
/** `into`: a variable of the program, or a header of the request; `bearer` only in a header. */
export type ServerKey = { secret: number; into: string; bearer: boolean };
export type ServerDraft = {
  name: string;
  /** For the clients: small Latin letters, digits and `-`. */
  short: string;
  /** The line of a program, or an address. */
  line: string;
  address: boolean;
  all: boolean;
  projects: OfProject[];
  claude: boolean;
  codex: boolean;
  key: ServerKey | null;
  /** Only a program: it works in the folder of the project, where a session writes too. */
  inProject: boolean;
};

export type McpTrouble =
  | { kind: "noName" | "nameTaken" | "badShort" | "shortTaken" | "noClient" | "noProject" | "throughCmd" | "cannotBeRead" | "unclear" | "fetchesInProject" | "keyInProject" }
  | { kind: "notAnAddress" | "openAddress" | "keyInAddress" | "noKey" | "changed" | "windows" }
  | { kind: "noProgram" | "notAProgram" | "signsForCmd" | "noVersion" | "badVariable" | "badHeader" | "notFull" | "noScript" | "badOption" | "runsAFolder" | "nobodyListens" | "severalListen" | "listenerUnknown"; more: string };
export type ServerTrouble = { kind: "server"; more: McpTrouble } | { kind: "badLine" | "noKey" | "gone" | "disk" };
export type Seen = "yes" | "never" | "changed";
export type Server = { number: number; server: ServerDraft; keyName: string | null; seen: Seen; trouble: ServerTrouble | null };
export type KeyOf = { number: number; name: string; eachTime: boolean; all: boolean; projects: OfProject[] };
export type Servers = { servers: Server[]; damaged: number; projects: (OfProject & { name: string })[]; keys: KeyOf[] };
/** One that runs now. `number`: for `stop` of ./bridge. `since` in milliseconds since 1970. */
export type RunningServer = { number: number; server: number; name: string; session: string; sessionName: string; since: number };
export type ServerLook = {
  /** The program with its full path and each argument by itself, or the address alone. */
  line: Piece[][];
  fetches: string | null;
  code: boolean;
  /** uv may fetch what the file or its folder names. */
  installs: boolean;
  /** Something of it lies in a project, where a session writes. */
  inAProject: boolean;
  /** The program that listens now at an address of this computer to which a key goes. */
  listens: string | null;
  /** Or the name of the Windows service. */
  service: string | null;
  watched: string[];
  notWatched: string[];
  /** Given back with his „Да“. */
  print: string;
};

const ask = <T>(name: string, what: Record<string, unknown> = {}) => invoke<T>(`plugin:desk-secret-use|${name}`, what);

export const servers = () => ask<Servers>("servers");
export const serverShort = (name: string) => ask<string>("server_short", { name });
/** Nothing is started and nothing is kept. */
export const lookAtServer = (number: number | null, draft: ServerDraft) => ask<ServerLook>("look_at_server", { number, draft });
/** His „Да“ for exactly what `lookAtServer` has shown. `sure`: the second one, to a key for something in a project. Gives the number. */
export const keepServer = (number: number | null, draft: ServerDraft, print: string, sure: boolean) => ask<number>("keep_server", { number, draft, print, sure });
export const removeServer = (number: number) => ask<void>("remove_server", { number });
export const runningServers = () => ask<RunningServer[]>("running_servers");
export { stop as stopServer } from "./bridge";
