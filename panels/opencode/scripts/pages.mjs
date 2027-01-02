// The pages of the panel drawn without a window, for `words.test.mjs`: each card and each line that the panel can show, with
// made-up things in it. The frame that every conversation has is not drawn, only what this panel puts in it.
import { join } from "node:path";
import { openPages as open } from "../../overview/scripts/pages.mjs";

const given = {
  files: {
    "": { "desk-talk/Panel.svelte": join(import.meta.dirname, "Frame.svelte") },
    "OpenCodePanel.svelte": { "./talk.svelte": "export class OpenCodeTalk { constructor() { return globalThis.deskGiven.talk; } }" },
  },
};
export const openPages = () => open(join(import.meta.dirname, ".."), given);

const alive = { stage: "alive" };
const ended = (more = {}) => ({ stage: "ended", code: 3, asked: false, lastWords: "", ...more });
const spent = { cost: 0, into: 0, out: 0, unknown: 0, unknownAtMost: 0 };
const none = { asks: 0, commands: 0, helpers: 0 };
const top = (more = {}) => ({
  server: alive, turn: null, rests: null, earlier: null, unread: null, missing: false, problem: null, waiting: 0, works: none, thinks: false, sleeps: false, wakes: false,
  paid: { model: "glm-5.3-flash", service: "Ollama", here: false, price: [150, 500], priced: "2026-12-31" }, conversation: { id: "c-1", model: "glm-5.3-flash", spent, partly: false },
  about: {}, last: null, why: null, noSearch: false, allowed: [], unknown: {}, ...more,
});
const problem = (kind, more = {}) => ({ problem: { kind, ...more }, server: ended() });
const failed = (why) => ({ last: "failed", why });
const about = (more = {}) => ({ helper: null, inScript: false, outside: false, background: false, session: null, ...more });
const heldBack = (why, place = "") => ({ kind: "heldBack", why, place });
const request = (number, what, command, more = {}) => ({
  kind: "request", number, what, reason: null, command, folder: "C:\\p", root: null, network: null, permissions: null, changes: [], elsewhere: false, raw: {}, state: "waiting", ...more,
});
/** Each tool that OpenCode asks for, as `view.rs` gives it. */
const REQUESTS = [
  ["grep", "n8n"], ["grep", "long ".repeat(20)], ["glob", "*.md"], ["read", ".npmrc"], ["webfetch", "https://example.com"], ["websearch", "a"], ["subagent", "b"],
  ["execute", "c"], ["external_directory", "C:\\o"],
].map(([what, command], n) => request(n + 1, what, command));
const ENTRIES = [
  ...REQUESTS.map((one) => ({ ...one, state: "accepted" })),
  { kind: "step", tool: "read", about: "config/.env", status: "failed" },
  { kind: "step", tool: "grep", about: "config/key.pem", status: "failed", shut: true },
  ...["completed", "failed", "declined"].map((status) => ({ kind: "step", tool: "read", about: "a.md", status })),
  { kind: "step", tool: "moon", about: "", status: "completed" },
  ...["works", "done", "stopped", "failed", "endUnknown"].map((state) => ({ kind: "helper", id: state, title: "a", state, why: "", steps: ["b"], text: "" })),
  { kind: "stoppedRest" },
  heldBack("network", "x"),
  heldBack("unclear", "y"),
  heldBack("notUnderstood"),
];

/** How each conversation stands, by a name for the message of a test, and what else it holds. */
const TALKS = {
  ready: [{}, { entries: ENTRIES }],
  written: [{ conversation: { id: "c", model: "m", spent: { ...spent, cost: 5_000_000, into: 9, out: 9, unknown: 1, unknownAtMost: 9_000_000 }, partly: true }, unknown: { moon: 2 } }, { written: true }],
  new: [{ rests: "new", server: ended(), conversation: null }],
  returns: [{ rests: "returns", server: ended(), earlier: { at: 1 } }, { written: true }],
  missing: [{ missing: true, server: ended() }],
  starting: [{ server: { stage: "starting" } }],
  failed: [{ server: { stage: "failed" } }],
  version: [problem("version", { found: "2.7.0", checked: "2.6.7" })],
  noVersion: [problem("version", { found: null, checked: "2.6.7" })],
  managed: [problem("managed", { place: "C:\\x" })],
  strayed: [problem("strayed"), { written: true }],
  key: [problem("key")],
  return: [problem("return", { why: "Session not found" }), { written: true }],
  returnNoWords: [problem("return", { why: "" }), { written: true }],
  other: [problem("other", { why: "late" })],
  ended: [{ server: ended({ lastWords: "bye" }) }, { written: true }],
  endedFresh: [{ server: ended() }],
  endedHere: [{ server: ended({ asked: true }) }, { written: true }],
  ...Object.fromEntries(["authentication_failed", "billing_error", "rate_limit", "model_not_found", "too_long", "server_ended", "moon"].map((why) => [why, [failed(why)]])),
  rest: [{ works: { asks: 1, commands: 2, helpers: 1 } }, { rest: true, written: true }],
  wakes: [{ wakes: true, turn: "1" }],
  thinks: [{ thinks: true, turn: "1" }],
  works: [{ turn: "1" }],
  stops: [{ turn: "stops" }],
  sleeps: [{ sleeps: true }],
  noSearch: [{ noSearch: true }],
  allowed: [{ allowed: [{ kind: "command", command: "npm test", folder: "C:\\p", seen: "1" }, { kind: "searches" }] }],
  asks: [
    { turn: "1", about: { 1: about({ helper: "a", outside: true }), 2: about({ inScript: true, background: true }), 3: about({ session: { kind: "command", command: "npm test", folder: "C:\\p", seen: "1" } }), 4: about({ helper: "a", session: { kind: "searches" } }) } },
    { waiting: REQUESTS },
  ],
};

/** What the window says of a start: nothing (the panel alone), the words for the account, or none because the account is gone. */
export const PAID = {
  alone: undefined,
  window: { words: { begin: "Start, $", goOn: "Continue, $", fresh: "New, $" }, busy: false, first: async () => true },
  "no account": { busy: false, first: async () => true },
};

/** Each page as `[name, file, props, given]`: `given` is put in it before it is drawn. */
export async function pagesOf(all) {
  const { conversationAt } = await all.load("above.svelte.ts");
  return Object.entries(TALKS).flatMap(([name, [how, more]]) =>
    Object.entries(PAID).flatMap(([from, paid]) =>
      [true, false].map((head) => {
        const talk = { top: top(how), entries: [], waiting: [], written: false, rest: false, start() {}, stop() {}, ...more };
        const place = `${name}, ${from}${head ? ", with its head" : ""}`;
        conversationAt(place).shows(talk);
        return [place, "OpenCodePanel.svelte", { program: "opencode", place, paid, head }, { talk }];
      }),
    ),
  );
}
