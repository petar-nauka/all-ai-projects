// How much larger the letters of an opened file are than its look gives: in the editor, in the comparisons
// and in the preview. The window keeps the number and says it here.
import { Compartment, type Extension } from "@codemirror/state";
import { EditorView, ViewPlugin } from "@codemirror/view";

/** In points, for the styles of the texts: `calc(14px + var(--files-letters-more, 0px))`. */
const MORE = "--files-letters-more";
const open = new Set<EditorView>();
/** CodeMirror measures its lines anew when its theme is another one. This one says nothing. */
const measured = new Compartment();

export const resized: Extension = [
  measured.of([]),
  ViewPlugin.define((view) => {
    open.add(view);
    return { destroy: () => void open.delete(view) };
  }),
];

export function filesLetters(more: number) {
  document.documentElement.style.setProperty(MORE, `${more}px`);
  for (const view of open) view.dispatch({ effects: measured.reconfigure(EditorView.theme({})) });
}
