// The commands of the Rust side for the helpers (bridge/src/lib.rs), with its forms
// (bridge/src/helpers.rs) and those of the libraries (crates/desk-secret-use: uses/helper.rs;
// crates/desk-helper: ledger.rs). Every sum is in billionths of a dollar.
import { invoke } from "@tauri-apps/api/core";

export type HelperHow = "whole" | "cut_by_most" | "cut_by_service" | "not_sent" | "stopped" | { refused: number };
/** `into`, `out`: what the service counted, if it did. */
export type HelperEnd = { how: HelperHow; into: number | null; out: number | null; cost: number; seconds: number };
export type HelperQuestion = {
  number: number;
  session: string;
  sessionName: string;
  projectName: string;
  model: string;
  /** All that would be sent. What is not seen stands in it as U+… */
  task: string;
  /** So many signs would be sent; whether some of them are not seen. */
  signs: number;
  marked: boolean;
  worst: number;
  left: number;
  /** So many tokens the answer may have: a yes until the end is for this model and up to this. */
  most: number;
  untilTheEnd: boolean;
  /** When nobody has answered by then it is refused. */
  until: number;
};
/** Of a task that he gave himself `session` and `sessionName` are empty. */
export type HelperRun = { number: number; session: string; sessionName: string; model: string; firstLine: string; worst: number; since: number; notAsked: boolean };
export type HelperEnded = HelperRun & { end: HelperEnd; at: number };
/** `waiting`: allowed, and two others are with a model. */
export type HelpersNow = { questions: HelperQuestion[]; waiting: HelperRun[]; running: HelperRun[]; ended: HelperEnded[] };

export type HelperGone = "nobody_answered" | "session_over" | "session_stopped_asking" | "window_closed";
/** Only what he is told of. */
export type NoHelp =
  | "not_its_own"
  | "no_key"
  | "bad_key"
  | "secrets_locked"
  | "secrets_closed"
  | "no_ledger"
  | { secret_inside: { name: string } }
  | { too_much: { left: number; worst: number; ahead: boolean } }
  | { ledger_lost: { was: number; shows: number } }
  | { plan_low: { left: number; least: number } }
  | { plan_not_known: { status: number } };
export type HelperNote = { sessionName: string; what: "may_not_ask" | { gone: HelperGone } | { refused: NoHelp } };

/** As „Тайни“ knows a project: both have to be the same. */
export type OfProject = { number: number; folder: string };
export type Choice = { models: string[]; key: number | null; asks: boolean; leastOfPlan: number | null };
/** In thousandths of a dollar for a million tokens. */
export type Price = { name: string; input: number; output: number };
export type HelperPast = {
  at: number;
  number: number;
  session: string;
  project: string;
  model: string;
  firstLine: string;
  worst: number;
  works: boolean;
  end: HelperEnd | null;
};
export type Helpers = {
  models: Price[];
  readOn: string;
  keys: { number: number; name: string; eachTime: boolean }[];
  choice: Choice;
  day: number | null;
  damaged: boolean;
  /** In the last 24 hours. `lost`: the record shows less than was spent, and nothing is sent until he
   * says so. `ahead`: some of it has an hour that has not come yet. */
  spent: { read: { sum: number; ahead: boolean } } | { lost: { was: number; shows: number } } | "notRead";
  past: HelperPast[];
  more: boolean;
  allowed: { session: string; sessionName: string; models: { model: string; most: number }[] }[];
};
export type NotKept = "noSuchModel" | "noKey" | "badDay" | "badPlan" | "disk";

const ask = <T>(name: string, what: Record<string, unknown> = {}) => invoke<T>(`plugin:desk-secret-use|${name}`, what);

export const helpers = (project: OfProject, count: number) => ask<Helpers>("helpers", { project, count });
export const keepHelpers = (project: OfProject, choice: Choice) => ask<void>("keep_helpers", { project, choice });
export const keepDay = (day: number | null) => ask<void>("keep_helper_day", { day });
/** False: it could not be written. */
export const goOn = () => ask<boolean>("helpers_go_on");
export const takeHelperBack = (session: string) => ask<boolean>("take_helper_back", { session });
/** A task that he gives himself. */
export type OwnTask = { project: OfProject; projectName: string; model: string; task: string; /** By it one alone is stopped. */ name?: string };
export type Look = { signs: number; unseen: boolean; worst: number; left: number };
export type OwnAnswer = { text: string; unseen: boolean; end: HelperEnd };
/** The open session of the project: `put` puts a text into its field and sends nothing. `helped`: whether
 * it may ask for a helper itself. */
export type Into = { name: string; helped: boolean; put: (text: string) => Promise<unknown> };
/** How long it is and the most that it costs. Nothing is sent. */
export const lookAtTask = (task: OwnTask) => ask<Look>("look_at_task", { task });
/** Sends it. The answer can take minutes. */
export const askHelper = (task: OwnTask) => ask<OwnAnswer>("ask_helper", { task });
export const stopOwnTask = (name: string) => ask<boolean>("stop_own_task", { name });
/** What this session asked in the last 24 hours. */
export const helped = (session: string) => ask<{ count: number; cost: number }>("helped", { session });
