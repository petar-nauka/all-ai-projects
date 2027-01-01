// The conversations outside a terminal, from the panels in project-desk/panels/codex, claude and
// opencode. The program of a session decides which of them it has; the page
// asks here, so that nothing else has to know.
import * as claude from "desk-claude-panel";
import * as codex from "desk-codex-panel";
import * as opencode from "desk-opencode-panel";
// Not among what the panels offer.
import { end as endClaude, stop as stopClaude } from "../../../panels/claude/src/bridge";
import { end as endCodex, stop as stopCodex } from "../../../panels/codex/src/bridge";
import { end as endOpenCode, stop as stopOpenCode } from "../../../panels/opencode/src/bridge";
import { type Client, clients, type Project, type Session } from "./desk";
import { W } from "./words";

export type Standing = codex.Standing | claude.Standing | opencode.Standing;
/** How one stands; null until it is heard of for the first time. */
export type Talk = Standing | null;
export type Talking = { project: Project; session: Session; talk: Talk };

export type Panel = Pick<typeof codex, "addPicture" | "closeConversation" | "forgetConversation" | "keepConversations" | "nameFile" | "putInto"> & {
  conversations: () => Promise<Standing[]>;
  watch: (take: (all: Standing[]) => void) => () => void;
  stop: (place: string) => Promise<void>;
  /** Ends its program with all that it started. The conversation stays to be read. */
  end: (place: string) => Promise<void>;
};

const panels: Record<Client, Panel> = {
  "claude-code": { ...claude, watch: claude.watchConversations, stop: stopClaude, end: endClaude },
  codex: { ...codex, watch: codex.watchConversations, stop: stopCodex, end: endCodex },
  opencode: { ...opencode, watch: opencode.watchConversations, stop: stopOpenCode, end: endOpenCode },
};
/** All, for what is asked of every place: each knows only its own. */
export const everyPanel = Object.values(panels);

export const isClaude = (s: Session) => s.program === clients["claude-code"];
export const isOpenCode = (s: Session) => s.program === clients.opencode;
export const panelOf = (s: Session): Panel => panels[isClaude(s) ? "claude-code" : isOpenCode(s) ? "opencode" : "codex"];

/** Whether its server runs, or is just being started. */
export const runs = (t: Talk) => !t || t.server.stage === "starting" || t.server.stage === "alive";
export const waits = (t: Talk) => t?.waiting ?? 0;
/** Whether its end would cut something short. */
export const isBusy = (t: Talk) => !!t && (!!t.turn || waits(t) > 0 || goesOn(t));
/** OpenCode: a helper or a command works after the turn, and can still ask the model. */
const goesOn = (t: Standing) => "afterTurn" in t && t.afterTurn;

export const requests = (n: number) => W.asksYou(n);
/** With whom these conversations are, each program once. */
export const withWhom = (all: Talking[]) => Object.values(clients).filter((name) => all.some((t) => t.session.program === name)).join(` ${W.and} `);

/** What is known of its server. What the conversation does is said by its mark. */
export function talkStanding(t: Talk | undefined): string {
  const { starts, failed, terminal: S } = W.stands;
  if (t === undefined) return S.none;
  if (!t) return starts;
  return { starting: starts, alive: S.alive, failed, ended: S.stopped }[t.server.stage];
}
