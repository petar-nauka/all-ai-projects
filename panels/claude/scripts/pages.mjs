// The pages of the panel drawn without a window, for `words.test.mjs`: each with made-up things to
// show, so that every sentence of the panel stands on one of them. The frame that every conversation
// has is not drawn, only what this panel puts in it.
import { join } from "node:path";
import { openPages as open } from "../../overview/scripts/pages.mjs";

/** The conversation that is given to a page, in place of one from the bridge. */
const given = {
  files: {
    "": { "desk-talk/Panel.svelte": join(import.meta.dirname, "Frame.svelte") },
    "ClaudePanel.svelte": { "./talk.svelte": "export class ClaudeTalk { constructor() { return globalThis.deskGiven.talk; } }" },
  },
};
export const openPages = () => open(join(import.meta.dirname, ".."), given);

const AT = Date.now();
const alive = { stage: "alive" };
const ended = (more = {}) => ({ stage: "ended", code: 3, asked: false, lastWords: "", ...more });
const conversation = { id: "c-1", folder: "C:\\Trial\\Shop", version: "2.1.280", model: "opus", mode: "default" };
const top = (more = {}) => ({
  server: alive, turn: null, rests: null, earlier: null, unread: null, unkept: null, missing: false, asksTrust: null, problem: null, conversation, service: null, waiting: 0,
  unknown: {}, notices: {}, last: null, why: null, choice: { model: null, effort: null }, askedModel: null, who: "person", askedWho: null, late: false, afterTurn: false, background: 0, commands: [], models: [], limits: [], ...more,
});
const command = (name, more = {}) => ({ name, description: `About ${name}`, hint: "", terminal: false, ...more });
const COMMANDS = [command("compact", { hint: "[words]" }), command("login", { terminal: true })];
const limit = (more = {}) => ({ status: "allowed", kind: "five_hour", used: 0.4, resetsAt: AT / 1000 + 60, needsCredits: false, ...more });
const later = AT / 1000 + 3 * 86_400;
const problem = (kind, more = {}) => ({ problem: { kind, ...more } });

/** How each conversation stands, by a name for the message of a test, and what else it holds. */
const TALKS = {
  ready: [{ models: [{ value: "opus", name: "Opus", efforts: ["low", "max"] }, { value: "fable", name: "fable", efforts: [] }], commands: COMMANDS }],
  missing: [{ missing: true, server: ended() }],
  handed: [{}, { handed: true }],
  trust: [{ asksTrust: "C:\\Trial\\Shop", rests: "new" }],
  trustByItself: [{ asksTrust: "C:\\Trial\\Shop", rests: "new", who: "claude" }],
  gone: [problem("gone"), { written: true }],
  goneEmpty: [problem("gone")],
  mode: [problem("mode", { mode: "acceptEdits" })],
  modeNoName: [{ ...problem("mode", { mode: "" }), who: "claude" }],
  modeAsks: [{ ...problem("mode", { mode: "default" }), who: "claude" }],
  notByItself: [{ ...problem("notByItself", { words: "no" }), who: "claude" }],
  account: [problem("account")],
  accountOfService: [{ ...problem("account"), service: "Ollama" }],
  start: [problem("start", { why: "late" })],
  starting: [{ server: { stage: "starting" }, conversation: null }],
  failed: [{ server: { stage: "failed" }, conversation: null }],
  brought: [{ rests: "returns", server: ended(), earlier: { at: 1, brought: true } }],
  kept: [{ rests: "returns", server: ended(), earlier: { at: 1 } }],
  before: [{ rests: "returns", server: ended(), earlier: { at: AT + 1e9 } }],
  fresh: [{ rests: "new", server: ended(), conversation: null }],
  endedHere: [{ server: ended({ asked: true }) }, { said: true }],
  endedItself: [{ server: ended({ lastWords: "bye" }) }, { said: true }],
  endedSomehow: [{ server: ended({ code: null }) }],
  stops: [{ turn: "stops" }],
  waits: [{ turn: "works", waiting: 1 }, { waiting: [{ kind: "request", number: 1 }, { kind: "question", number: 2 }, { kind: "cannot", number: 3 }] }],
  late: [{ askedWho: "claude", late: true }],
  lateBackground: [{ askedWho: "person", who: "claude", late: true, background: 2 }],
  changesWho: [{ askedWho: "claude" }],
  byItselfInTurn: [{ who: "claude", turn: "works" }],
  afterTurn: [{ who: "claude", turn: "works", afterTurn: true }],
  afterTurnBackground: [{ who: "claude", turn: "works", afterTurn: true, background: 1 }],
  works: [{ turn: "works", askedModel: "sonnet" }],
  sent: [{ turn: "asked" }],
  plans: [{ conversation: { ...conversation, mode: "plan" } }],
  silent: [{ conversation: { ...conversation, version: null, model: null, mode: null } }],
  counted: [{ unknown: { moon: 3 }, notices: { rose: 2 } }],
  byItself: [{ who: "claude", background: 1, choice: { model: "opus[1m]", effort: "high" } }, { model: "opus[1m]" }],
  service: [{ service: "Ollama" }],
  serviceFailed: [{ service: "Ollama", last: "failed", why: "authentication_failed" }],
  serviceLimit: [{ service: "Ollama", last: "failed", why: "rate_limit" }],
  file: [{}, { draft: { text: "", files: [{}] } }],
  rests: [{ rests: "new", server: ended() }, { alive: false }],
  ...Object.fromEntries(
    ["authentication_failed", "billing_error", "rate_limit", "overloaded", "server_error", "model_not_found", "max_output_tokens", "server_ended", "moon"].map((why) => [why, [{ last: "failed", why }]]),
  ),
  ...Object.fromEntries(Object.entries({ all: "/", some: "/log", none: "/moon", terminal: "/login now" }).map(([name, text]) => [`commands ${name}`, [{ commands: COMMANDS }, { draft: { text, files: [] } }]])),
  limits: [{ limits: [limit(), limit({ kind: "seven_day", resetsAt: later }), limit({ kind: "seven_day_opus", used: null }), limit({ kind: "seven_day_sonnet", resetsAt: null }), limit({ kind: null }), limit({ kind: "moon" })] }],
  little: [{ limits: [limit({ status: "allowed_warning", used: 0.9 })] }],
  reached: [{ limits: [limit({ status: "rejected", used: null, needsCredits: true }), limit({ kind: "overage" })] }],
};
export const ENTRIES = [
  { kind: "helper", text: "Below." },
  { kind: "words", words: "not now" },
  { kind: "refused", name: "moon", words: "no" },
  { kind: "stillAsks", words: "no" },
  { kind: "blocked", tool: "Bash", check: true, why: "late" },
  { kind: "blocked", tool: "Bash", check: false, why: "" },
  { kind: "notRead", text: "stop" },
  { kind: "handed", back: true },
  { kind: "handed", back: false },
  { kind: "cut" },
  { kind: "unnamed", who: "claude" },
  { kind: "unnamed", who: "person" },
  { kind: "unseen", other: true },
  { kind: "unseen", other: false },
  { kind: "strange", names: { moon: 1 }, broken: 0 },
  { kind: "strange", names: { moon: 2, rose: 1 }, broken: 1 },
  { kind: "strange", names: {}, broken: 4 },
];

const talkOf = (top, more = {}) => ({
  top, alive: top.server.stage === "alive", ready: true, handed: false, written: false, said: false, model: top.choice.model, entries: [], waiting: [], words: {}, draft: { text: "", files: [] }, ...more,
});

/** What the window says of a start where it is paid. It has a head of its own. */
export const PAID = { words: { goOn: "Continue, $", begin: "Start, $", fresh: "New, $" }, busy: false, first: async () => true };

/** Each page as `[name, file, props, given]`: `given` is put in it before it is drawn. */
export async function pagesOf(all) {
  const { conversationAt } = await all.load("above.svelte.ts");
  const pages = [];
  for (const [name, [how, more]] of Object.entries(TALKS))
    for (const paid of [undefined, PAID]) {
      const talk = talkOf(top(how), { entries: name === "ready" ? ENTRIES : [], ...more });
      const place = `${name}-${!!paid}`;
      conversationAt(place).shows(talk);
      pages.push([`panel, ${place}`, "ClaudePanel.svelte", { program: "claude", place, paid, head: !paid, stopped: paid && name === "works" ? "late" : undefined }, { talk }]);
    }
  return pages;
}
