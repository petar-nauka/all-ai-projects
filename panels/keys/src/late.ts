/** How often somebody has pressed a key or a button of the mouse. A key held down is one press. */
let presses = 0;
for (const what of ["keydown", "pointerdown"])
  globalThis.addEventListener?.(what, (e) => void ((e as KeyboardEvent).repeat || presses++), true);

/** What a press asks for can come a second later or more, and by then its user may be writing somewhere
 * else: what comes must not take the keyboard from there, or the rest of the words goes into it, and
 * an Enter presses its button. To be called at the press; the answer says, when the thing is there,
 * whether it may take the keyboard. It may when the keyboard is in the place of the thing itself,
 * still where the press left it, or nowhere; and in a line to write in, or nowhere, only if nothing
 * was pressed meanwhile. */
export function fromHere(): (place?: Element | null) => boolean {
  let left: { at: Element | null; presses: number } | undefined;
  // After what the press itself does: a box that it closes gives the keyboard back.
  setTimeout(() => (left = { at: document.activeElement, presses }));
  return (place) => {
    if (!left) return true;
    const now = document.activeElement;
    if (now && place?.contains(now)) return true;
    const nowhere = !now || now === document.body;
    const writes = !!now && (now.matches("input, textarea") || (now instanceof HTMLElement && now.isContentEditable));
    return (nowhere || now === left.at) && (!(nowhere || writes) || presses === left.presses);
  };
}
