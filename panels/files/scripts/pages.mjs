// The parts of the panel as a page draws them, each in the states that say something: for the check of the
// two languages. Made without a window, so what is asked of the Rust side is given here.
import { EditorState } from "@codemirror/state";

const nothing = () => {};
const made = (doc) => EditorState.create({ doc });
/** One tab, with the fields of `Doc` that the page reads. */
const tab = (path, more = {}) => ({
  path, name: path.split("/").pop(), as: "text", unsaved: false, saving: false, problem: null, conflict: null, news: null, followed: null, changed: null,
  face: "text", proposals: [], drafted: null, undrafted: null, restored: false, marked: false, bom: false, endings: "lf", why: "notUtf8", encoding: "utf-8",
  size: 2048, truncated: false, picture: false, odd: false, state: made("one\ntwo"), before: null, edits: 0, stamp: 0, missing: false, ...more,
});
const docs = (all, more = {}) => ({
  all, front: all[0] ?? null, root: 1, lost: null, asking: null, preview: false, drawn: false, paths: [], unsaved: all.filter((d) => d.unsaved), ...more,
});
const search = (more = {}) => ({ open: false, text: "", found: [], running: false, says: "", ...more });
const tree = (lines, more = {}) => ({ lines, selected: null, target: "", isOpen: () => false, ...more });
const files = (more = {}) => ({ root: 1, docs: docs([]), tree: tree([]), inside: search(), recipient: null, ...more });

const at = new Date(2026, 0, 2, 13, 45, 6);
const today = new Date(new Date().setHours(9, 5, 7));
const session = { id: "1", name: "Article", program: "Codex", account: "me", kind: "terminal" };
const talk = { ...session, id: "2", kind: "conversation" };
const offer = { by: "Article", text: "one\nthree", instead: null, original: null, dropped: 0 };
const passage = { line: 1, column: 0, text: "one" };
const row = (name, kind = "file") => ({ path: name, depth: 0, row: { name, kind, size: 1500, broken: false } });

/** The name of the part, and what it is given. */
export const pages = () => {
  const editor = (front, more, given = {}) => ["Editor", { files: files({ docs: docs(front ? [front] : [], more) }), recipients: [session], send: nothing, ...given }];
  const compare = (more) => ["Compare", { docs: docs([]), doc: tab("a.md", { before: made("zero").doc, ...more }) }];
  const conflict = (what) => ["Difference", { docs: docs([]), doc: tab("a.md"), conflict: what }];
  return [
    editor(null),
    editor(tab("a.md", { marked: true })),
    editor(tab("a.md", { as: "waiting" })),
    editor(tab("a.md", { saving: true })),
    editor(tab("a.html")),
    editor(tab("a.svg", { bom: true, endings: "mixed" })),
    editor(tab("a.svg"), { drawn: true }),
    editor(tab("a.html"), { drawn: true }),
    editor(tab("a.md"), { preview: true }),
    editor(tab("a.md", { unsaved: true, news: "changed", drafted: at, undrafted: "" })),
    editor(tab("a.md", { unsaved: true, news: "gone", drafted: today, restored: true })),
    editor(tab("a.md", { unsaved: true, undrafted: "", problem: "" })),
    editor(tab("a.md", { followed: at, changed: at, before: made("zero").doc })),
    editor(tab("a.md", { changed: today })),
    editor(tab("a.txt", { as: "view", news: "gone" })),
    editor(tab("a.txt", { as: "view", changed: at, truncated: true })),
    editor(tab("a.txt", { as: "view", why: "tooLarge", changed: at, encoding: "windows-1251" })),
    editor(tab("a.txt", { as: "failed" })),
    editor(tab("a.png", { odd: true })),
    editor(tab("a.png", { as: "view", picture: true })),
    editor(tab("a.md", { proposals: [offer] })),
    editor(tab("a.md", { face: "disk", before: made("zero").doc })),
    ...[{ damaged: 1, unreadable: 1 }, { damaged: 3, unreadable: 4 }].map((lost) => editor(null, { lost: { ...lost, problem: null } })),
    editor(tab("a.md", { unsaved: true }), { asking: tab("a.md") }),
    compare({ face: "disk" }),
    compare({ face: "disk", changed: at, unsaved: true }),
    compare({ face: "proposal", proposals: [offer] }),
    compare({ face: "proposal", proposals: [{ ...offer, instead: passage, dropped: 2 }, offer] }),
    compare({ face: "proposal", proposals: [offer, offer, offer, offer] }),
    conflict({ why: "changed", disk: { text: "zero", version: { modified: +at, size: 12 } } }),
    conflict({ why: "gone" }),
    conflict({ why: "unreadable" }),
    ["Delete", { files: files(), path: "docs/a.md", kind: "file", close: nothing }],
    ["FileTree", { files: files({ tree: tree([row("a.md"), row("docs", "folder"), row("away", "link"), { path: "b/", depth: 1, note: "" }], { selected: "a.md" }) }) }],
    ["FileTree", { files: files({ tree: tree([], { target: "docs" }), inside: search({ open: true }) }) }],
    ["GiveFile", { files: files(), sessions: [], file: { path: "a.md", picture: false }, hand: nothing, close: nothing }],
    ...[session, talk].flatMap((to) =>
      [false, true].map((picture) => ["GiveFile", { files: files({ docs: docs([tab("docs/a.md", { unsaved: true })]) }), sessions: [to], file: { path: "docs/a.md", picture }, hand: nothing, close: nothing }]),
    ),
    ["Recipients", { recipients: [session], chosen: "9", nobody: "" }],
    ["Menu", { items: [{ id: "a", words: "A" }], x: 0, y: 0, label: "A", pick: nothing, close: nothing }],
    ["OpenUnsaved", { docs: docs([]), doc: tab("a.md"), open: nothing, close: nothing }],
    ["QuickOpen", { files: files(), close: nothing }],
    ["SearchInside", { files: files({ inside: search({ running: true, found: [{ path: "docs/a.md", lines: [{ number: 2, column: 0, before: "", hit: "one", after: "" }], more: true }] }) }) }],
    ["SendExcerpt", { files: files(), recipients: [session], part: { doc: tab("a.md", { unsaved: true }), text: "one", dropped: 3 }, hand: nothing, close: nothing }],
    ...["Codex", ""].map((program) => ["SendExcerpt", { files: files(), recipients: [{ ...session, program }], part: { doc: tab("a.md"), text: "/review\nsee @a.md\u200b", dropped: 0 }, hand: nothing, close: nothing }]),
    ["SendExcerpt", { files: files(), recipients: [], part: { doc: tab("a.md"), text: "one ".repeat(4000), dropped: 0 }, hand: nothing, close: nothing }],
    ["Page", { docs: docs([]), doc: tab("a.html", { unsaved: true }) }],
    ["Picture", { docs: docs([]), doc: tab("a.svg") }],
    ["Preview", { docs: docs([]), doc: tab("a.md") }],
    ["Elsewhere", { root: 1, path: "a.md" }],
  ];
};
