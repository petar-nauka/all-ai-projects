import type { Paper } from "./paper";
import { asWritten } from "./visible";
import { W } from "./words";

/** Puts this text in the clipboard, after a press of the person. */
export function copy(text: string): boolean {
  let done = false;
  const give = (e: ClipboardEvent) => {
    e.stopImmediatePropagation();
    e.preventDefault();
    e.clipboardData?.setData("text/plain", text);
    done = true;
  };
  document.addEventListener("copy", give, { capture: true });
  document.execCommand("copy");
  document.removeEventListener("copy", give, { capture: true });
  return done;
}

/** The same, and the button says it for a moment. */
export function copyBy(button: HTMLElement, text: string) {
  const words = button.dataset.words ?? button.textContent ?? "";
  button.dataset.words = words;
  button.textContent = copy(text) ? W.copied : W.notCopied;
  setTimeout(() => (button.textContent = words), 1500);
}

/** What is copied of a selection inside `text` is what the program wrote, not what the page made of it. */
export function copyWritten(e: ClipboardEvent, text: string, paper?: Paper) {
  const selection = getSelection();
  if (!selection?.rangeCount || selection.isCollapsed || !e.clipboardData) return;
  const range = selection.getRangeAt(0);
  // A selection over several texts is left to the browser.
  if (!(e.currentTarget as Element).contains(range.commonAncestorContainer)) return;
  e.clipboardData.setData("text/plain", paper?.source(range) ?? asWritten(selection.toString(), text));
  e.preventDefault();
}
