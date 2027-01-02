// The notes beside the lines of a text that is only read: which lines are chosen, and where a note is drawn.
// What a note looks like is the matter of who gives it (`put`).
import { standardKeymap } from "@codemirror/commands";
import { type Chunk, getChunks, uncollapseUnchanged } from "@codemirror/merge";
import { EditorSelection, type EditorState, type Extension, Prec, StateEffect, StateField } from "@codemirror/state";
import { Decoration, type DecorationSet, drawSelection, EditorView, keymap, lineNumbers, WidgetType } from "@codemirror/view";
import type { Which } from "./notes.ts";

/** Lines that are chosen: the first and the last, from 1. */
export interface Chosen {
  side: Which;
  from: number;
  to: number;
}
/** What stands beside a line: `key` is another when it has to be drawn anew. */
export interface Beside {
  key: string;
  side: Which;
  /** The last of its lines. */
  line: number;
  put: (place: HTMLElement) => () => void;
}

/** As an excerpt counts them: whole lines are marked up to the beginning of the next one. */
function chosenIn({ doc, selection }: EditorState, side: Which): Chosen {
  const { from, to } = selection.main;
  const [first, last] = [doc.lineAt(from).number, doc.lineAt(to)];
  return { side, from: first, to: to > from && to === last.from ? last.number - 1 : last.number };
}

class Put extends WidgetType {
  constructor(readonly beside: Beside) {
    super();
  }
  override eq(other: Put) {
    return other.beside.key === this.beside.key;
  }
  override toDOM(view: EditorView) {
    const place = document.createElement("div");
    place.dataset.beside = this.beside.key;
    // The editor measures a box without what stands out of it: with the margin of a card outside, a press under
    // the cards would choose the next line.
    place.style.display = "flow-root";
    const gone = this.beside.put(place);
    // It grows while he writes, and the text beside it has to follow.
    const eyes = new ResizeObserver(() => view.requestMeasure());
    eyes.observe(place);
    ends.set(place, () => (eyes.disconnect(), gone()));
    return place;
  }
  override destroy(place: HTMLElement) {
    ends.get(place)?.();
    ends.delete(place);
  }
  /** Its keys and its mouse are its own. */
  override ignoreEvent() {
    return true;
  }
  override get estimatedHeight() {
    return 64;
  }
}
const ends = new WeakMap<HTMLElement, () => void>();

const drawn = StateEffect.define<DecorationSet>();
const field = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update: (now, { effects }) => effects.reduce((all, one) => (one.is(drawn) ? one.value : all), now),
  provide: (f) => EditorView.decorations.from(f),
});

/** For a text in which lines are chosen. `enter` answers whether it took the key. */
export function choosing(side: Which, pick: (chosen: Chosen) => void, enter: (chosen: Chosen) => boolean): Extension {
  return [
    field,
    drawSelection(),
    lineNumbers({
      domEventHandlers: {
        mousedown(view, line, event) {
          const { button, shiftKey } = event as MouseEvent;
          if (button) return false;
          const { anchor } = view.state.selection.main;
          const end = Math.min(line.to + 1, view.state.doc.length);
          view.dispatch({ selection: shiftKey ? EditorSelection.range(Math.min(anchor, line.from), Math.max(anchor, end)) : EditorSelection.range(line.from, end) });
          view.focus();
          event.preventDefault();
          return true;
        },
      },
    }),
    Prec.high(keymap.of([{ key: "Enter", run: ({ state }) => enter(chosenIn(state, side)) }])),
    keymap.of(standardKeymap),
    EditorView.updateListener.of(({ view, state, selectionSet, focusChanged }) => {
      if (selectionSet || (focusChanged && view.hasFocus)) pick(chosenIn(state, side));
    }),
  ];
}

type Doc = EditorState["doc"];
/** The lines of the last commit that a change took away. At the end of a file a change takes the line before it
 * too, and that one is not removed. */
function removedIn(old: Doc, now: Doc, { fromA, toA, endA, fromB, toB, endB }: Chunk): { from: number; to: number } | null {
  if (toA <= fromA) return null;
  let [from, to] = [old.lineAt(fromA).number, old.lineAt(Math.max(fromA, endA)).number];
  if (toB > fromB) {
    let [start, end] = [now.lineAt(fromB).number, now.lineAt(Math.max(fromB, endB)).number];
    for (; from <= to && start <= end && old.line(from).text === now.line(start).text; start++) from++;
    for (; from <= to && start <= end && old.line(to).text === now.line(end).text; end--) to--;
  }
  return from > to ? null : { from, to };
}

/** Those that stood where the cursor is, in a place with one text. */
export function removedAt(state: EditorState, old: Doc) {
  const line = state.doc.lineAt(state.selection.main.from);
  const chunk = getChunks(state)?.chunks.find(({ fromA, toA, fromB, toB }) => toA > fromA && line.to >= fromB && (toB > fromB ? line.from < toB : line.from <= fromB));
  return chunk ? removedIn(old, state.doc, chunk) : null;
}

/** Whether some of these lines of the last commit are no longer on the disk. */
export const isRemoved = (state: EditorState, old: Doc, now: Doc, chosen: { from: number; to: number }) =>
  (getChunks(state)?.chunks ?? []).some((chunk) => {
    const gone = removedIn(old, now, chunk);
    return !!gone && gone.from <= chosen.to && gone.to >= chosen.from;
  });

const MARGIN = 3;
/** Opens the lines that are put together because nothing in them is changed, where `pos` is among them. */
function open(views: EditorView[], view: EditorView, pos: number) {
  const now = getChunks(view.state);
  if (!now) return;
  const before = now.chunks.filter((one) => (now.side === "a" ? one.toA : one.toB) <= pos).length;
  for (const one of views) {
    const { chunks = [], side } = getChunks(one.state) ?? {};
    const last = chunks[before - 1];
    const { doc } = one.state;
    const first = last ? doc.lineAt(Math.min(doc.length, side === "a" ? last.toA : last.toB)).number + MARGIN : 1;
    if (first <= doc.lines) one.dispatch({ effects: uncollapseUnchanged.of(doc.line(first).from) });
  }
}

/** Where a line of the last commit is in a place with one text: under the removed lines and over what came in
 * their place, or under the same line of the disk. */
function besideOld(view: EditorView, old: EditorState["doc"], line: number): { at: number; above: boolean } {
  const { doc } = view.state;
  const from = old.line(line).from;
  let shift = 0;
  for (const { fromA, toA, fromB, toB } of getChunks(view.state)?.chunks ?? []) {
    if (from < fromA) break;
    if (from < toA) return { at: Math.min(fromB, doc.length), above: true };
    shift = toB - toA;
  }
  return { at: doc.lineAt(Math.min(from + shift, doc.length)).to, above: false };
}

/** Draws these beside their lines. `views`: the two texts, or the one that has both; `old` is then the text of
 * the last commit, whose lines are no lines of the view. */
export function drawBeside(views: { side: Which; view: EditorView }[], all: Beside[], old?: EditorState["doc"]) {
  for (const { side, view } of views) {
    const { doc } = view.state;
    const puts = all.flatMap((beside) => {
      const widget = new Put(beside);
      if (beside.side === side) {
        if (beside.line > doc.lines) return [];
        return [{ at: doc.line(beside.line).to, deco: Decoration.widget({ widget, block: true, side: 1 }) }];
      }
      if (!old || views.length > 1 || beside.line > old.lines) return [];
      const { at, above } = besideOld(view, old, beside.line);
      return [{ at, deco: Decoration.widget({ widget, block: true, side: above ? -0.5 : 1 }) }];
    });
    for (const { at } of puts) open(views.map((one) => one.view), view, at);
    view.dispatch({ effects: drawn.of(Decoration.set(puts.map(({ at, deco }) => deco.range(at)), true)) });
  }
}

/** Brings a line into sight, with the cursor on it. */
export function goTo(views: { side: Which; view: EditorView }[], side: Which, line: number, old?: EditorState["doc"]) {
  const own = views.find((one) => one.side === side);
  const { view } = own ?? views[0]!;
  const { doc } = view.state;
  const within = (text: EditorState["doc"]) => Math.min(Math.max(line, 1), text.lines);
  const at = own || !old ? doc.line(within(doc)).from : doc.lineAt(besideOld(view, old, within(old)).at).from;
  open(views.map((one) => one.view), view, at);
  view.dispatch({ selection: { anchor: at }, effects: EditorView.scrollIntoView(at, { y: "center" }) });
  view.focus();
}
