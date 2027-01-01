// The items of a row or of a list are moved by dragging and by keys. The order belongs to the
// caller: from here it only hears which item goes to which place, and gives the new order itself.
import { landing, pull, type Spot, stepTo } from "./place";
import { W } from "./words";

export interface Options {
  /** The attribute that every item has, with what tells it from the others: `data-tab`. */
  item: string;
  /** The items stand one under the other. Without it they lie side by side. */
  stands?: boolean;
  /** The item goes to this place in the row, the first being 0. Whoever gives the new order later
   * returns a promise that is kept when the order is on the page. */
  move: (id: string, to: number) => void | Promise<void>;
  /** The name of an item, for a reader of the screen. */
  name: (id: string) => string;
  /** The items that keep their place. None goes past them. */
  stays?: (id: string) => boolean;
  /** Which way a key moves the item that has the keyboard. Without it Ctrl+Shift with an arrow. */
  key?: (e: KeyboardEvent) => -1 | 1 | null;
}

export interface Order {
  /** For the element that holds the items: `{@attach order.row}`. */
  row: (row: HTMLElement) => () => void;
  /** One place back or forward, as the keys do it: for a menu. */
  step: (id: string, by: -1 | 1) => Promise<void>;
}

/** So far the mouse goes with the button held before it is a drag, in points. Windows itself takes
 * 4; a hand that presses quickly goes a little further. */
const FAR = 6;
/** So far beside the row an item can still be let go into it. */
const BESIDE = 20;
/** How fast the row goes on at its very end, in points for a second. */
const FAST = 900;
/** What stands on an item and is pressed for itself. */
const OWN = "[data-control], input, textarea, select, a[href], [contenteditable]";

let teller: HTMLElement | undefined;
function tell(words: string) {
  if (!teller?.isConnected) {
    teller = document.createElement("div");
    teller.dataset.orderWords = "";
    teller.role = "status";
    document.body.append(teller);
  }
  // The same words again are heard only when they were gone.
  teller.textContent = "";
  const place = teller;
  setTimeout(() => (place.textContent = words), 50);
}

const frame = () => new Promise((done) => requestAnimationFrame(done));

export function ordered(options: Options): Order {
  const { item, stands = false, move, name, stays } = options;
  const [back, on] = stands ? ["ArrowUp", "ArrowDown"] : ["ArrowLeft", "ArrowRight"];
  const byArrows = (e: KeyboardEvent) => (e.ctrlKey && e.shiftKey && !e.altKey && !e.metaKey ? (e.key === back ? -1 : e.key === on ? 1 : null) : null);
  const key = options.key ?? byArrows;

  let row: HTMLElement | undefined;
  const all = () => (row ? [...row.querySelectorAll<HTMLElement>(`[${item}]`)] : []);
  const idOf = (e: HTMLElement) => e.getAttribute(item)!;
  const find = (id: string) => all().find((e) => idOf(e) === id);
  const itemAt = (target: EventTarget | null) => {
    const found = (target as Element | null)?.closest<HTMLElement>(`[${item}]`);
    return found && row?.contains(found) ? found : null;
  };

  /** Asks for the move. The item can be taken off the page for a moment, and the keyboard with it. */
  async function go(id: string, to: number) {
    const had = document.activeElement;
    const inside = had instanceof HTMLElement && !!find(id)?.contains(had);
    await move(id, to);
    await frame();
    const now = all().map(idOf);
    if (inside && had.isConnected && document.activeElement === document.body) had.focus({ preventScroll: true });
    // Refused: whoever refused says why.
    if (now[to] !== id) return;
    find(id)?.scrollIntoView({ block: "nearest", inline: "nearest" });
    tell(W.place(name(id), to + 1, now.length));
  }

  async function step(id: string, by: -1 | 1) {
    const now = all().map(idOf);
    const to = stepTo(now, id, by, stays);
    if (to !== null) return go(id, to);
    if (now.includes(id)) tell(W.stays(name(id), now.indexOf(id) + 1, now.length));
  }

  function attach(place: HTMLElement) {
    row = place;
    let pressed: { id: string; pointer: number; x: number; y: number } | null = null;
    /** The drag that goes on now: where the mouse is, and where the item would land. */
    let drag: { id: string; x: number; y: number; to: number | null; mark: HTMLElement; view: HTMLElement; last: number } | null = null;
    let ticking = 0;

    /** What scrolls the items: the row itself, or something around it. */
    function viewOf(e: HTMLElement): HTMLElement {
      for (let one: HTMLElement | null = e; one; one = one.parentElement)
        if (/auto|scroll/.test(getComputedStyle(one)[stands ? "overflowY" : "overflowX"])) return one;
      return e;
    }
    const along = (box: DOMRect): [number, number] => (stands ? [box.top, box.bottom] : [box.left, box.right]);
    const across = (box: DOMRect): [number, number] => (stands ? [box.left, box.right] : [box.top, box.bottom]);

    function look() {
      if (!drag) return;
      const items = all();
      const moves = items.find((e) => idOf(e) === drag!.id);
      if (!moves) return stop(); // it was closed meanwhile
      for (const e of items) if (e !== moves) delete e.dataset.orderMoves;
      moves.dataset.orderMoves = "";

      const spots = items.map((e): Spot => {
        const [from, to] = along(e.getBoundingClientRect());
        return { id: idOf(e), from, to };
      });
      // The part of the row that is seen.
      const [box, seen] = [place.getBoundingClientRect(), drag.view.getBoundingClientRect()];
      const [from, to] = [Math.max(along(box)[0], along(seen)[0]), Math.min(along(box)[1], along(seen)[1])];
      const [low, high] = across(box);
      const [at, side] = stands ? [drag.y, drag.x] : [drag.x, drag.y];
      const within = at >= from - BESIDE && at <= to + BESIDE && side >= low - BESIDE && side <= high + BESIDE;
      const where = within ? landing(spots, drag.id, Math.min(to, Math.max(from, at)), stays) : null;
      drag.to = where?.to ?? null;
      document.documentElement.dataset.orderDrag = within ? "in" : "out";
      drag.mark.hidden = !where;
      if (where) {
        const middle = Math.min(to - 2, Math.max(from + 2, where.mark));
        const [x, y, width, height] = stands ? [low, middle - 1.5, high - low, 3] : [middle - 1.5, low, 3, high - low];
        Object.assign(drag.mark.style, { left: `${x}px`, top: `${y}px`, width: `${width}px`, height: `${height}px` });
      }

      // Near an end it goes on, as long as there is something more there.
      const hard = within ? pull(at, from, to) : 0;
      const { view } = drag;
      const [gone, whole] = stands ? [view.scrollTop, view.scrollHeight - view.clientHeight] : [view.scrollLeft, view.scrollWidth - view.clientWidth];
      const rest = hard > 0 ? Math.min(whole - gone, view === place ? Infinity : spots.at(-1)!.to - to) : Math.min(gone, view === place ? Infinity : from - spots[0]!.from);
      const more = hard !== 0 && rest >= 1;
      if (more && !ticking) {
        drag.last = performance.now();
        ticking = requestAnimationFrame(goOn);
      }
      return more ? hard : 0;
    }
    function goOn(now: number) {
      ticking = 0;
      if (!drag) return;
      const took = Math.min(50, Math.max(0, now - drag.last));
      const hard = look();
      if (!hard || !drag) return;
      drag.last = now;
      const by = (hard * FAST * took) / 1000;
      drag.view.scrollBy({ [stands ? "top" : "left"]: Math.sign(by) * Math.max(1, Math.abs(by)), behavior: "instant" });
    }

    function begin(e: PointerEvent) {
      const mark = document.createElement("div");
      mark.dataset.orderMark = "";
      mark.hidden = true;
      document.body.append(mark);
      drag = { id: pressed!.id, x: e.clientX, y: e.clientY, to: null, mark, view: viewOf(place), last: 0 };
      // The row holds the mouse and not the item, which can leave the page meanwhile.
      place.setPointerCapture(e.pointerId);
      addEventListener("scroll", look, true);
      addEventListener("keydown", escape, true);
      addEventListener("contextmenu", hush, true);
      addEventListener("blur", stop);
    }
    /** The drag is over and nothing is moved by it. */
    function end() {
      if (!drag) return;
      cancelAnimationFrame(ticking);
      ticking = 0;
      drag.mark.remove();
      for (const e of all()) delete e.dataset.orderMoves;
      delete document.documentElement.dataset.orderDrag;
      drag = null;
      removeEventListener("scroll", look, true);
      removeEventListener("keydown", escape, true);
      removeEventListener("contextmenu", hush, true);
      removeEventListener("blur", stop);
      if (pressed && place.hasPointerCapture(pressed.pointer)) place.releasePointerCapture(pressed.pointer);
      pressed = null;
    }
    const hush = (e: Event) => (e.stopPropagation(), e.preventDefault());
    /** Letting go after a drag is no press. */
    function swallow() {
      addEventListener("click", hush, { capture: true, once: true });
      setTimeout(() => removeEventListener("click", hush, true));
    }
    /** As `end`, while the button is still held. */
    function stop() {
      if (!drag) return;
      end();
      addEventListener("pointerup", swallow, { capture: true, once: true });
      // Let go outside the window, it is never heard of, and the next press is a press.
      addEventListener("pointerdown", () => removeEventListener("pointerup", swallow, true), { capture: true, once: true });
    }
    function escape(e: KeyboardEvent) {
      if (e.key !== "Escape") return;
      e.preventDefault();
      e.stopPropagation();
      stop();
    }

    function down(e: PointerEvent) {
      if (pressed) return;
      const found = itemAt(e.target);
      // A finger scrolls the row, as before.
      if (e.button !== 0 || e.pointerType === "touch" || !found) return;
      const own = (e.target as Element).closest(OWN);
      if ((own && found.contains(own)) || stays?.(idOf(found))) return;
      pressed = { id: idOf(found), pointer: e.pointerId, x: e.clientX, y: e.clientY };
    }
    function moves(e: PointerEvent) {
      if (!pressed || e.pointerId !== pressed.pointer) return;
      // Let go where nobody saw it.
      if (!(e.buttons & 1)) return drag ? end() : void (pressed = null);
      if (!drag) {
        if (Math.abs(stands ? e.clientY - pressed.y : e.clientX - pressed.x) < FAR) return;
        begin(e);
      }
      Object.assign(drag!, { x: e.clientX, y: e.clientY });
      look();
    }
    function up(e: PointerEvent) {
      if (!pressed || e.pointerId !== pressed.pointer) return;
      if (!drag) return void (pressed = null);
      Object.assign(drag, { x: e.clientX, y: e.clientY });
      look();
      if (!drag) return;
      const { id, to } = drag;
      end();
      swallow();
      if (to !== null) void go(id, to);
    }
    function keys(e: KeyboardEvent) {
      const by = key(e);
      const found = itemAt(e.target);
      if (!by || !found || drag || (e.target as Element).matches("input, textarea, select")) return;
      e.preventDefault();
      e.stopPropagation();
      void step(idOf(found), by);
    }
    // A picture or a link on an item would begin a drag of the browser.
    const still = (e: DragEvent) => pressed && e.preventDefault();
    const away = () => (drag ? stop() : (pressed = null));
    // A finger and a pen are held by the item at first, and it loses them when the row takes them.
    const lost = (e: PointerEvent) => e.target === place && away();

    const heard = { pointerdown: down, pointercancel: away, lostpointercapture: lost, keydown: keys, dragstart: still } as Record<string, (e: never) => void>;
    for (const [what, does] of Object.entries(heard)) place.addEventListener(what, does as EventListener);
    // Before the button is far enough the mouse can leave the row.
    addEventListener("pointermove", moves);
    addEventListener("pointerup", up);
    return () => {
      end();
      for (const [what, does] of Object.entries(heard)) place.removeEventListener(what, does as EventListener);
      removeEventListener("pointermove", moves);
      removeEventListener("pointerup", up);
      if (row === place) row = undefined;
    };
  }

  return { row: attach, step };
}
