import { history, historyKeymap, defaultKeymap, indentWithTab } from "@codemirror/commands";
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { highlightSelectionMatches, search, searchKeymap } from "@codemirror/search";
import { EditorState, type Extension } from "@codemirror/state";
import {
  drawSelection,
  dropCursor,
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  keymap,
  lineNumbers,
  ViewPlugin,
  type ViewUpdate,
} from "@codemirror/view";
import { tags } from "@lezer/highlight";
import cross from "../../../theme/signs/close.svg?raw";
import { resized } from "./letters";
import { W } from "./words";

const MARKED = "color-mix(in srgb, var(--accent) 28%, transparent)";
const HERE = "color-mix(in srgb, var(--accent) 7%, transparent)";

// The colours are the names of `project-desk/theme`. Behind each name that a window without a
// colours file does not have stands what was there before; that goes away with the last such window.
const theme = EditorView.theme({
  "&": { height: "100%", color: "var(--on-editor, var(--text))", backgroundColor: "var(--editor, var(--card))" },
  "&.cm-focused": { outline: "none" },
  ".cm-scroller": { font: 'calc(14px + var(--files-letters-more, 0px))/1.55 "Cascadia Mono", Consolas, monospace' },
  ".cm-content": { caretColor: "var(--editor-caret, var(--text))" },
  ".cm-cursor, .cm-dropCursor": { borderLeftColor: "var(--editor-caret, var(--text))" },
  ".cm-selectionBackground": { backgroundColor: `var(--editor-marked-idle, ${MARKED})` },
  "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground": {
    backgroundColor: `var(--editor-marked, ${MARKED})`,
  },
  // The other places of the marked word. The value behind is that of CodeMirror.
  ".cm-selectionMatch": { backgroundColor: "var(--editor-marked-same, #99ff7780)" },
  // The line beside the numbers is not seen with the colours file: it has the colour of the ground.
  ".cm-gutters": {
    color: "var(--editor-number, var(--soft))",
    backgroundColor: "var(--editor, var(--card))",
    borderRight: "1px solid var(--editor, var(--line))",
  },
  // See-through: CodeMirror draws this line over the marking.
  ".cm-activeLine": { backgroundColor: `var(--editor-line-here, ${HERE})` },
  ".cm-activeLineGutter": {
    color: "var(--editor-number-here, var(--soft))",
    backgroundColor: `var(--editor-line-here, ${HERE})`,
  },
  // The search is a box of the window: its letters and its fields. Its buttons: `dressed`.
  ".cm-panel.cm-search": { padding: "6px 30px 6px 10px", fontSize: "13px", lineHeight: "1.9" },
  ".cm-panel.cm-search input, .cm-panel.cm-search label": { margin: "2px 6px 2px 0", fontSize: "13px" },
  ".cm-panel.cm-search button": { margin: "2px var(--control-space) 2px 0", verticalAlign: "middle" },
  ".cm-panel.cm-search label": { display: "inline-flex", alignItems: "center", verticalAlign: "middle", whiteSpace: "nowrap" },
  ".cm-panels [data-do=close]": { position: "absolute", top: "4px", right: "4px", margin: "0" },
  // Drawn here: the frame of the browser's own box is pale on a light ground.
  ".cm-panel.cm-search input[type=checkbox]": {
    appearance: "none",
    display: "inline-grid",
    placeContent: "center",
    width: "15px",
    height: "15px",
    border: "1px solid var(--soft)",
    borderRadius: "3px",
    backgroundColor: "var(--field, var(--card))",
    cursor: "pointer",
  },
  ".cm-panel.cm-search input[type=checkbox]:checked": { borderColor: "var(--button, var(--accent))", backgroundColor: "var(--button, var(--accent))" },
  ".cm-panel.cm-search input[type=checkbox]:checked::before": { content: "'✓'", fontSize: "12px", lineHeight: "1", color: "var(--on-button, var(--on-accent))" },
  ".cm-panels": { color: "var(--text)", backgroundColor: "var(--float, var(--page))" },
  ".cm-panels.cm-panels-top": { borderBottom: "1px solid var(--float-line, var(--line))" },
  ".cm-textfield": {
    padding: "3px 8px",
    borderRadius: "6px",
    color: "var(--on-field, var(--text))",
    backgroundColor: "var(--field, var(--card))",
    border: "1px solid var(--field-line, var(--line))",
  },
  ".cm-searchMatch": { backgroundColor: "var(--editor-found-other, color-mix(in srgb, #d9a400 38%, transparent))" },
  ".cm-searchMatch-selected": { backgroundColor: "var(--editor-found, color-mix(in srgb, #d9a400 75%, transparent))" },
  ".cm-collapsedLines": { color: "var(--soft)", background: "var(--page)" },
});

// A part that has two of these takes the colour of the later one: the sign of a heading is
// a sign first, and the address of a link is an address first.
const colours = HighlightStyle.define([
  { tag: tags.heading, fontWeight: "700", color: "var(--md-heading)" },
  { tag: tags.strong, fontWeight: "700", color: "var(--md-strong)" },
  { tag: tags.emphasis, fontStyle: "italic", color: "var(--md-emphasis)" },
  { tag: tags.strikethrough, textDecoration: "line-through" },
  { tag: tags.monospace, color: "var(--md-code)" },
  { tag: tags.quote, color: "var(--md-quote)" },
  { tag: tags.link, color: "var(--md-link)" },
  { tag: tags.url, color: "var(--on-editor)", textDecoration: "underline" },
  { tag: [tags.processingInstruction, tags.contentSeparator], color: "var(--md-mark)" },
  { tag: tags.comment, color: "var(--code-comment)" },
  { tag: [tags.keyword, tags.definitionKeyword, tags.modifier], color: "var(--code-keyword)" },
  { tag: [tags.controlKeyword, tags.moduleKeyword], color: "var(--code-control)" },
  { tag: tags.string, color: "var(--code-string)" },
  { tag: tags.number, color: "var(--code-number)" },
  { tag: [tags.bool, tags.null, tags.atom], color: "var(--code-constant)" },
  { tag: [tags.function(tags.variableName), tags.function(tags.propertyName)], color: "var(--code-function)" },
  { tag: [tags.typeName, tags.className, tags.namespace], color: "var(--code-type)" },
  { tag: tags.variableName, color: "var(--code-variable)" },
  { tag: tags.propertyName, color: "var(--code-property)" },
  { tag: tags.tagName, color: "var(--code-tag)" },
  { tag: tags.attributeName, color: "var(--code-attribute)" },
  { tag: tags.regexp, color: "var(--code-regexp)" },
  { tag: tags.escape, color: "var(--code-escape)" },
  { tag: tags.operator, color: "var(--code-operator)" },
  { tag: tags.invalid, color: "var(--code-invalid)" },
]);

/** For a window without a colours file, as `MARKED` and `HERE` are. */
const coloursBefore = HighlightStyle.define([
  { tag: tags.heading, fontWeight: "700", color: "var(--accent)" },
  { tag: tags.strong, fontWeight: "700" },
  { tag: tags.emphasis, fontStyle: "italic" },
  { tag: tags.strikethrough, textDecoration: "line-through" },
  { tag: [tags.link, tags.url], color: "var(--accent)" },
  { tag: [tags.monospace, tags.quote, tags.processingInstruction, tags.contentSeparator], color: "var(--soft)" },
]);

/** Asked when a text is opened: by then the window has its colours, if it has any. */
const parts = () =>
  syntaxHighlighting(getComputedStyle(document.documentElement).getPropertyValue("--md-heading") ? colours : coloursBefore);

/** Its texts are those of the language of now each time the package asks for one. */
const phrases = EditorState.phrases.of(W.phrases);

/** The package draws the buttons of its boxes (the search, "Към ред") by a class and by the name
 * of the one that closes. Without the two they take the forms of the theme, like every other. */
function dress(view: EditorView) {
  for (const button of view.dom.querySelectorAll<HTMLElement>(".cm-panels button:not([data-control])")) {
    const closes = button.matches("[name=close], .cm-dialog-close");
    button.dataset.control = closes ? "sign" : "quiet";
    button.classList.remove("cm-button", "cm-dialog-close");
    if (!closes) continue;
    button.removeAttribute("name");
    button.dataset.do = "close";
    button.title = view.state.phrase("close");
    button.innerHTML = cross;
  }
}
const dressed = ViewPlugin.fromClass(
  class {
    constructor(view: EditorView) {
      queueMicrotask(() => dress(view));
    }
    /** A box is opened by an effect. It is on the page when the update is over, and not yet drawn. */
    update({ view, transactions }: ViewUpdate) {
      if (transactions.some((t) => t.effects.length)) queueMicrotask(() => dress(view));
    }
  },
);

const shared = (): Extension => [theme, parts(), phrases, EditorView.lineWrapping, lineNumbers(), resized];
const locked: Extension = [EditorState.readOnly.of(true), EditorView.contentAttributes.of({ "aria-readonly": "true" })];

/** The extensions of a text in the editor. */
export function extensions(name: string, readOnly: boolean): Extension {
  return [
    shared(),
    /\.(md|markdown)$/i.test(name) ? markdown({ base: markdownLanguage }) : [],
    readOnly ? locked : [history(), dropCursor()],
    drawSelection(),
    highlightActiveLine(),
    highlightActiveLineGutter(),
    highlightSelectionMatches(),
    search({ top: true }),
    dressed,
    keymap.of([...searchKeymap, ...historyKeymap, ...defaultKeymap, indentWithTab]),
    EditorView.contentAttributes.of(() => ({ "aria-label": W.editor.textOf(name), spellcheck: "false" })),
  ];
}

/** The extensions of the two texts in a comparison. */
export const compared = (label: string): Extension => [
  shared(),
  locked,
  EditorView.editable.of(false),
  EditorView.contentAttributes.of({ "aria-label": label, tabindex: "0" }),
];
