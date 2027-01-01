// The tasks as the page has them, where the user is among them, and what he does with one. One
// for the whole page. The bridge tells what became different; nothing is asked on a timer.
import { SvelteMap } from "svelte/reactivity";
import { fromHere } from "../../keys/src/late";
import * as bridge from "./bridge";
import type { Detail, Draft, Field, Kept, Limits, Outcome, Problem, Project, Row, Run, Session, Trouble, Unapproved, Unfinished, Unsaved } from "./bridge";
import { type Keeper, keeper } from "./keeper";
import { alreadyTaken, couldNotHand, couldNotStop, lateWords, notKept, troubleWords, whyNot } from "./words";

/** A text for a session. The host puts it there as a paste, without Enter. `waits` says, when it is
 * there, whether the user still waits for it: only then the session comes to the front. */
export type HandOver = { task: number; session: number; text: string; waits: () => boolean };
export type Where = { project: number; session: number; task: number };

export type Host = {
  /** Refuses, with a sentence for the user, when the text did not get into the session. */
  handOver: (what: HandOver) => Promise<void>;
  /** Interrupts what the session does now. Refuses in the same way. */
  stopWork: (where: Where) => Promise<void>;
  /** Shows the session. */
  go: (where: Where) => void;
  /** Shows what is changed in the project. */
  changes?: () => void;
};

class Tasks {
  readonly rows = new SvelteMap<number, Row>();
  order = $state.raw<number[]>([]);
  projects = $state.raw(new Map<number, Project>());
  sessions = $state.raw(new Map<number, Session>());
  limits = $state.raw<Limits>({ total: 0, inProject: 0, taken: 0 });
  trouble = $state.raw<Trouble | null>(null);
  problem = $state("");
  /** Whether the bridge has told something already. */
  here = $state(false);
}
export const tasks = new Tasks();

let begun = false;
export function begin() {
  if (begun) return;
  begun = true;
  bridge
    .watch((now) => {
      if (now.whole) tasks.rows.clear();
      for (const number of now.gone) tasks.rows.delete(number);
      for (const row of now.rows) tasks.rows.set(row.number, row);
      if (now.order) tasks.order = now.order;
      if (now.projects) {
        tasks.projects = new Map(now.projects.map((one) => [one.number, one]));
        // Before the user opens one: the host asks whether a proposal is there already.
        for (const { number } of now.projects) void bringBack(number);
      }
      if (now.sessions) tasks.sessions = new Map(now.sessions.map((one) => [one.number, one]));
      if (now.limits) tasks.limits = now.limits;
      tasks.trouble = now.trouble;
      tasks.here = true;
    })
    .catch((why) => {
      begun = false;
      tasks.problem = troubleWords(why);
    });
}

export const rowOf = (task: number) => tasks.rows.get(task);
export const leadOf = (project: number) => tasks.projects.get(project)?.lead ?? null;
export const sessionsOf = (project: number) => [...tasks.sessions.values()].filter((one) => one.project === project);

/** In its turn, or before it when only the places that others will take hold it back. */
export function canHand(row: Row): boolean {
  if (row.group === "mayStart") return true;
  const { total, inProject, taken } = tasks.limits;
  const here = tasks.projects.get(row.project)?.taken ?? 0;
  const places = row.why.every((why) => "Total" in why || "Project" in why);
  return row.group === "queued" && places && taken < total && here < inProject;
}

/** A draft in the fields of the page. */
export type Editable = Unfinished & { id: number };
export type Shown = { key: string | null; text: string; ofText: Problem[]; ofDrafts: Problem[]; drafts: Editable[]; changed: boolean };

const linesOf = (text: string) => text.split("\n").map((one) => one.trim()).filter(Boolean);
export const draftOf = (one: Editable): Draft => ({
  name: one.name.trim(),
  goal: one.goal,
  expected: one.expected,
  files: linesOf(one.files),
  depends: linesOf(one.depends),
  accept: linesOf(one.accept),
});

export type Doing = "result" | "handOver" | "toLead" | "again" | "stop" | null;

/** Where the user is in one project. It is kept while the panel is not on the page. */
class Place {
  view = $state<"queue" | "create">("queue");
  chosen = $state<number | null>(null);
  #doing = $state<Doing>(null);
  /** Counts what was opened and closed, so that an answer that comes late closes only its own form. */
  opened = 0;
  get doing() {
    return this.#doing;
  }
  set doing(what: Doing) {
    this.opened++;
    this.#doing = what;
  }
  text = $state("");
  shown = $state<Shown | null>(null);
  /** A marked text that goes back as a result. */
  marked = $state<string | null>(null);
  /** The proposal of an earlier run of the program was asked for. Until then none is shown. */
  ready = $state(false);
  /** What is typed can be written down. */
  keeps = $state(false);
  /** When the proposal was written down, if that was in an earlier run. */
  from = $state<number | null>(null);
  /** Why the proposal is not being kept. */
  unkept = $state("");
  /** The drafts of a text that was just emptied: they are back when the same text is. */
  aside = $state.raw<Shown | null>(null);
  /** What was last given to be written down. */
  given = "null";
}
// Each is made once and stays, so the map itself need not tell of a change.
const places = new Map<number, Place>();
export function placeOf(project: number): Place {
  let place = places.get(project);
  if (!place) places.set(project, (place = new Place()));
  return place;
}

/** What was written before the page was made is of an earlier run of the program. */
export const isFromBefore = (time: number) => time < performance.timeOrigin;

const asked = new Map<number, Promise<void>>();
/** The proposal that was not approved when the program was closed. Asked for once. */
export function bringBack(project: number): Promise<void> {
  let one = asked.get(project);
  if (!one) asked.set(project, (one = ask(project)));
  return one;
}
async function ask(project: number) {
  const place = placeOf(project);
  try {
    const kept = await bridge.unapproved(project);
    // Else he has begun another one while this could not be read.
    if (kept && !place.text && !place.shown) await putBack(project, place, kept);
    place.keeps = true;
    place.unkept = "";
  } catch (why) {
    // What is there is not written over. The project may only not be known yet.
    asked.delete(project);
    place.unkept = notKept(troubleWords(why));
  }
  place.ready = true;
}
async function putBack(project: number, place: Place, { what, at }: Kept<Unapproved>) {
  let shown: Shown | null = null;
  if (what.drafts) {
    const text = what.read ?? what.text;
    const { key, problems } = await bridge.read(project, text);
    const ofText = problems.filter((one) => one.draft === null);
    const drafts = what.drafts.map((one) => ({ ...one, id: ++ids }));
    const ofDrafts = await bridge.check(project, drafts.map(draftOf));
    shown = { key: ofText.length ? null : (what.key ?? key), text, ofText, ofDrafts, drafts, changed: what.changed };
  }
  Object.assign(place, { text: what.text, shown, from: at });
  place.given = JSON.stringify(asKept(place));
  // Unless he was led to a task meanwhile.
  if (place.chosen === null) place.view = "create";
}

function asKept({ text, shown }: Place): Unapproved | null {
  if (!text.trim() && !shown) return null;
  return {
    text,
    read: shown && shown.text !== text ? shown.text : null,
    key: shown?.key ?? null,
    changed: shown?.changed ?? false,
    drafts: shown && shown.drafts.map(({ id, ...one }) => one),
  };
}

const proposals = new Map<number, Keeper<Unapproved>>();
function proposalKeeper(project: number): Keeper<Unapproved> {
  let one = proposals.get(project);
  if (!one) {
    const place = placeOf(project);
    one = keeper((what) =>
      (what ? bridge.keepUnapproved(project, what) : bridge.dropUnapproved(project)).then(
        () => void (place.unkept = ""),
        (why) => void (place.unkept = notKept(troubleWords(why))),
      ),
    );
    proposals.set(project, one);
  }
  return one;
}
/** After any change of the proposal: in an effect it runs again with each. */
export function remember(project: number) {
  const place = placeOf(project);
  if (!place.keeps) return;
  const what = asKept(place);
  const now = JSON.stringify(what);
  if (now === place.given) return;
  place.given = now;
  proposalKeeper(project).put(what);
}

/** The user has typed in the text. An emptied field takes the proposal away. */
export function textTyped(place: Place) {
  if (!place.text.trim()) {
    place.aside ??= place.shown;
    Object.assign(place, { shown: null, from: null });
  } else if (place.aside && !place.shown && place.text === place.aside.text) {
    place.shown = place.aside;
    place.aside = null;
  }
}

/** The results that are being typed, for this run of the program; `null` when it was saved or
 * left. What an earlier run kept comes with the task. */
const typed = new SvelteMap<number, { attempt: number; what: Unsaved } | null>();
/** Why the result of a task is not being kept. */
export const unkept = new SvelteMap<number, string>();
const results = new Map<number, Keeper<{ run: Run; what: Unsaved }>>();
function resultKeeper(task: number) {
  let one = results.get(task);
  if (!one) {
    one = keeper((now) =>
      (now ? bridge.keepUnsaved(now.run, now.what) : bridge.dropUnsaved(task)).then(
        () => void unkept.delete(task),
        (why) => void unkept.set(task, notKept(troubleWords(why))),
      ),
    );
    results.set(task, one);
  }
  return one;
}
/** What the user has typed for this task and not saved; `at` when it is of an earlier run. */
export function unsavedOf({ task, unsaved }: Detail): { what: Unsaved; at: number | null } | null {
  const now = typed.get(task.number);
  if (now === null) return null;
  if (now) return now.attempt === task.attempt ? { what: now.what, at: null } : null;
  return unsaved && { what: unsaved.what, at: isFromBefore(unsaved.at) ? unsaved.at : null };
}
export function keepResult(run: Run, what: Unsaved) {
  typed.set(run.task, { attempt: run.attempt, what });
  resultKeeper(run.task).put({ run, what });
}
/** It was saved, or he has left it. */
export function dropResult(task: number) {
  typed.set(task, null);
  resultKeeper(task).put(null);
}

let ids = 0;
export async function readText(project: number) {
  const place = placeOf(project);
  const text = place.text;
  const { key, drafts, problems } = await bridge.read(project, text);
  Object.assign(place, { from: null, aside: null });
  place.shown = {
    key,
    text,
    ofText: problems.filter((one) => one.draft === null),
    ofDrafts: problems.filter((one) => one.draft !== null),
    drafts: drafts.map((one) => ({
      id: ++ids,
      line: one.line,
      name: one.name,
      goal: one.goal,
      expected: one.expected,
      files: one.files.join("\n"),
      depends: one.depends.join("\n"),
      accept: one.accept.join("\n"),
      session: null,
      ownCopy: false,
    })),
    changed: false,
  };
}

let checks = 0;
/** After a change by the user: whether the whole still holds. */
export async function checkAgain(project: number) {
  const { shown } = placeOf(project);
  if (!shown) return;
  shown.changed = true;
  const mine = ++checks;
  const problems = await bridge.check(project, shown.drafts.map(draftOf));
  if (mine === checks) shown.ofDrafts = problems;
}

/** Those that depended on a draft by its name follow it to the new one. */
export function rename(shown: Shown, from: string, to: string) {
  if (!from || !to || shown.drafts.some((one) => one.name.trim() === from)) return;
  for (const one of shown.drafts) one.depends = one.depends.split("\n").map((d) => (d.trim() === from ? to : d)).join("\n");
}

export async function approve(project: number) {
  const place = placeOf(project);
  const { shown } = place;
  if (!shown?.key) return;
  // The approval takes away what is on the disk, so that has to be this one.
  await proposalKeeper(project).done();
  const orders = shown.drafts.map((one) => ({ draft: draftOf(one), session: one.session ?? 0, ownCopy: one.ownCopy }));
  try {
    const [first] = await bridge.approve(shown.key, project, orders);
    Object.assign(place, { shown: null, text: "", from: null, aside: null, view: "queue", chosen: first ?? null, doing: null });
  } catch (why) {
    const trouble = why as Trouble;
    if (trouble.kind === "Drafts") shown.ofDrafts = trouble.of;
    throw why;
  }
}

/** Why the last hand-over of a task did not happen. It stays with the task, because the
 * session may answer after the user has looked at something else. */
export const refused = new SvelteMap<number, string>();

/** The place in the queue first, then the text. What did not arrive is given back. */
export async function hand(host: Host, number: number, session: number, text: string): Promise<boolean> {
  refused.delete(number);
  const waits = fromHere();
  try {
    const took = await bridge.take(number);
    if ("Known" in took) throw alreadyTaken();
    if ("NotYet" in took) throw took.NotYet.map((why) => whyNot(why, rowOf)).join(". ");
    await host.handOver({ task: number, session, text, waits }).catch(async (why) => {
      await bridge.giveBack(took.Taken);
      throw couldNotHand(troubleWords(why));
    });
  } catch (why) {
    refused.set(number, troubleWords(why));
  }
  return !refused.has(number);
}

export const runOf = ({ task }: Detail): Run => ({ task: task.number, attempt: task.attempt });

export async function handToLead(host: Host, detail: Detail, lead: number, text: string) {
  await host.handOver({ task: detail.task.number, session: lead, text, waits: fromHere() });
  // The text is there, also when that could not be written down.
  await bridge.tellLead(runOf(detail)).catch(() => {});
}

export async function giveResult(detail: Detail, outcome: Outcome) {
  // Saving takes the typed text off the disk. Letters that are written after it would put it back.
  await resultKeeper(detail.task.number).done();
  if ((await bridge.result(runOf(detail), outcome)) === "Late") throw lateWords();
}

/** First the work itself, then the task: a task that says „спряна“ while its session goes on
 * would be untrue. */
export async function stop(host: Host, { task }: Detail) {
  // The row is told at once, and the detail is asked for after it: it can still be of before the hand-over.
  const { state, session } = rowOf(task.number) ?? { state: task.state, session: task.worker.session };
  if (state === "Working" || state === "Waiting") {
    const where = { project: task.project, session, task: task.number };
    try {
      await host.stopWork(where);
    } catch (why) {
      throw couldNotStop(troubleWords(why));
    }
  }
  await bridge.stop(task.number);
}

export const faultsAt = (shown: Shown, draft: number, field: Field) =>
  shown.ofDrafts.filter((one) => one.draft === draft && one.field === field);

/** „От предложение“ with this text: the answer of the lead session, or what the user has marked.
 * The host shows the panel. */
export async function showProposal(project: number, text: string) {
  const place = placeOf(project);
  await bringBack(project);
  Object.assign(place, { view: "create", text, shown: null, from: null });
  await readText(project);
  remember(project);
}

/** „Към водещата“ with a marked part of what the session wrote. Whether it has a task. */
export function showAnswer(session: number, text: string): boolean {
  const has = (row: Row) => row.session === session && ["handed", "works", "waits"].includes(row.group);
  const row = [...tasks.rows.values()].find(has);
  if (!row) return false;
  Object.assign(placeOf(row.project), { view: "queue", chosen: row.number, doing: "result", marked: text });
  return true;
}

/** For a row of the overview that is a task. The host shows the panel. */
export function showTask(project: number, task: number) {
  Object.assign(placeOf(project), { view: "queue", chosen: task, doing: null });
}
