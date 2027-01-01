// Writes down what is being typed: the first change at once, the next ones at most every
// `WAIT`, always the newest and one after the other. So a sudden end costs what was typed in
// the last quarter of a second, and the writing itself.
export const WAIT = 250;

export type Keeper<T> = {
  /** `null`: nothing is to be kept any more. */
  put(what: T | null): void;
  /** Writes what still waits, and answers when it is on the disk. */
  done(): Promise<void>;
};

/** `write` tells of its own failure and does not refuse. */
export function keeper<T>(write: (what: T | null) => Promise<void>): Keeper<T> {
  let next: { what: T | null } | undefined;
  let last = Promise.resolve();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let from = -Infinity;
  function done() {
    clearTimeout(timer);
    timer = undefined;
    from = performance.now();
    // Taken when its turn comes: what was typed during a slow writing is written once.
    return (last = last.then(() => {
      const now = next;
      next = undefined;
      return now && write(now.what);
    }));
  }
  return {
    put(what) {
      next = { what };
      timer ??= setTimeout(done, Math.max(0, from + WAIT - performance.now()));
    },
    done,
  };
}
