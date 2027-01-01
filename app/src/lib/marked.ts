// What the user has marked in a session, for the tasks of the lead session.

/** What a panel gives to a copy from here, for what is marked now; `null` when it leaves that to
 * the browser. Nothing of this reaches the clipboard of Windows. */
function copiedFrom(place: Element): string | null {
  const data = new DataTransfer();
  const taken = !place.dispatchEvent(new ClipboardEvent("copy", { clipboardData: data, bubbles: true, cancelable: true }));
  return taken ? data.getData("text/plain") : null;
}

/** What is marked in the terminal or in the conversation in this place, or nothing. With
 * `written` whole blocks of an answer come as they were written and not as they are drawn, which
 * is too much to ask at each step of the mouse. */
export function markedIn(area: HTMLElement, written = false): string {
  const terminal = area.querySelector(".xterm");
  if (terminal) {
    // The panel does not offer what is marked, but xterm gives it to every copy on the page.
    return tidy(copiedFrom(terminal) ?? "");
  }
  const now = getSelection();
  if (!now?.rangeCount || now.isCollapsed) return "";
  const inside = now.getRangeAt(0).commonAncestorContainer;
  const from = inside instanceof Element ? inside : inside.parentElement;
  const talk = from?.closest(".talk");
  if (!from || !talk || !area.contains(talk)) return "";
  return tidy((written ? copiedFrom(from) : null) ?? now.toString());
}

/** The last whole answer of a conversation as it was written, or nothing. The panel gives that
 * text to a copy of all of it, so it is marked for a moment. Called when nothing is marked. */
export function lastAnswer(area: HTMLElement): string {
  const answer = [...area.querySelectorAll(".talk .answer")].at(-1)?.querySelector(".page, .exact");
  const now = getSelection();
  if (!answer || !now) return "";
  const [before, line] = [now.rangeCount ? now.getRangeAt(0).cloneRange() : null, document.activeElement];
  const caret = line instanceof HTMLTextAreaElement ? ([line.selectionStart, line.selectionEnd] as const) : null;
  now.selectAllChildren(answer);
  const text = copiedFrom(answer);
  now.removeAllRanges();
  if (before) now.addRange(before);
  // The user may be in the middle of a line.
  if (caret) (line as HTMLTextAreaElement).setSelectionRange(...caret);
  return text?.trim() ?? "";
}

const BULLET = /^[⏺●•] /u;
/** The lines with which a proposal begins and ends (crates/desk-tasks/src/form.rs). Both languages are read
 * always: a session may answer to what was asked before the language of the page was changed. */
export const BEGIN = { bg: "=== ЗАДАЧИ ===", en: "=== TASKS ===" };
export const END = { bg: "=== КРАЙ ===", en: "=== END ===" };
const isOne = (of: typeof BEGIN, line: string) => Object.values(of).includes(line.trimStart());
const indent = (line: string) => line.length - line.trimStart().length;

/** Without what a client draws round its answer in a terminal: a sign before the first line and
 * the same margin before all lines. What stands further in stays so. A marking that began above
 * the answer has lines without a margin; a proposal in it then says itself how wide it is. */
export function tidy(text: string): string {
  const lines = text.replaceAll("\r", "").split("\n").map((line) => line.trimEnd());
  // The first can begin in the middle of a line, where the user began to mark.
  const [first = "", ...rest] = lines;
  const begin = rest.findLast((line) => isOne(BEGIN, line));
  const margin = begin ? indent(begin) : Math.min(...rest.filter(Boolean).map(indent), 40);
  const without = (line: string) => line.slice(Math.min(indent(line), margin));
  return [first.replace(BULLET, ""), ...rest].map(without).join("\n").replace(/^\n+|\n+$/g, "");
}

/** The last proposal in what a terminal shows, from its first line to its last. Nothing is
 * guessed: one that has no end is not taken, nor an older one in its place. `examples` are
 * the forms that the window itself sends with its request, which a client may show again. */
export function lastProposal(shown: string, examples: string[]): { text: string } | { missing: "all" | "end" } {
  const lines = shown.replaceAll("\r", "").split("\n").map((line) => line.trimEnd());
  const bare = (text: string) => text.replace(/\s+/g, "");
  for (let from = lines.length - 1; from >= 0; from--) {
    if (!isOne(BEGIN, lines[from]!)) continue;
    const to = lines.findIndex((line, i) => i > from && isOne(END, line));
    if (to < 0) return { missing: "end" };
    const text = tidy(lines.slice(from, to + 1).join("\n"));
    if (!examples.some((one) => bare(one) === bare(text))) return { text };
  }
  return { missing: "all" };
}
