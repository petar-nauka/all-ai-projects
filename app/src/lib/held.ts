/** A tab is as wide as its words. While the mouse is on a row of them each stays as wide as it is: a word or a
 * number that changes must not bring another tab, or a ×, under a mouse that is about to press. One that stands
 * still is on the row too, so this lasts until it leaves, and not for a time. */
export const held = (tabs: string) => (row: HTMLElement) => {
  const all = () => [...row.querySelectorAll<HTMLElement>(tabs)];
  const hold = () => {
    const free = all().filter((tab) => !tab.style.width);
    // Every one is measured before the first is written.
    const widths = free.map((tab) => tab.getBoundingClientRect().width);
    free.forEach((tab, n) => (tab.style.width = `${widths[n]}px`));
  };
  const letGo = () => all().forEach((tab) => (tab.style.width = ""));
  const events = { pointerenter: hold, pointermove: hold, pointerleave: letGo };
  for (const [name, does] of Object.entries(events)) row.addEventListener(name, does);
  return () => {
    for (const [name, does] of Object.entries(events)) row.removeEventListener(name, does);
  };
};
