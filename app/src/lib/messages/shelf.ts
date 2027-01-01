// The messages of one file, one for a session. A message goes once or not at all: it stands on the disk as gone
// before it is given to a program, and what he takes away or changes goes no more, however far it has come.
// Needs no page: scripts/messages-go.test.mjs.

export interface Waiting {
  session: number;
  text: string;
  /** It is being sent. Read so from the disk, nobody knows whether it was. */
  goes?: boolean;
}

export class Shelf<T extends Waiting> {
  readonly all: Map<number, T>;
  readonly #write: (list: T[]) => Promise<unknown>;
  /** One after the other, each from what the one before it left. */
  #writes: Promise<unknown> = Promise.resolve();
  /** What he is changing, until the disk has answered. */
  readonly #changes = new Map<number, Promise<unknown>>();

  constructor(all: Map<number, T>, write: (list: T[]) => Promise<unknown>) {
    this.all = all;
    this.#write = write;
  }

  /** Whether it is still there, and still this one. */
  has = (one: T) => this.all.get(one.session) === one;

  #inTurn<R>(work: () => Promise<R>): Promise<R> {
    const done = this.#writes.then(work);
    this.#writes = done.catch(() => {});
    return done;
  }
  #writeWith = (one: T) => this.#write([...[...this.all.values()].filter((other) => other.session !== one.session), one]);

  /** His own, in the place of the one before it, which goes no more while `make` asks what belongs to the new
   * one. On the disk before it is seen. */
  async set(session: number, make: () => T | Promise<T>) {
    const change = this.#inTurn(async () => {
      const one = await make();
      await this.#writeWith(one);
      this.all.set(session, one);
    });
    this.#changes.set(session, change);
    try {
      await change;
    } finally {
      if (this.#changes.get(session) === change) this.#changes.delete(session);
    }
  }

  /** Gone from here at once. When the disk refuses, it is told, and after a closing it would be asked about once
   * more. */
  drop(session: number): Promise<void> {
    this.all.delete(session);
    return this.#inTurn(async () => {
      this.all.delete(session);
      await this.#write([...this.all.values()]);
    });
  }
  /** After it went. A new one of his that is just being written stays. */
  async done(one: T) {
    if (!this.has(one)) return;
    this.all.delete(one.session);
    await this.#inTurn(() => this.#write([...this.all.values()]));
  }

  /** Puts `next` in its place, unless he has changed or removed it meanwhile. Whether it did. */
  change(one: T, next: T): Promise<boolean> {
    return this.#inTurn(async () => {
      if (!this.has(one)) return false;
      await this.#writeWith(next);
      // What he did meanwhile is written after this.
      if (!this.has(one)) return false;
      this.all.set(one.session, next);
      return true;
    });
  }
  /** The same for one that stays here and does not go: also when the disk refuses, which is told. */
  async stays(one: T, next: T): Promise<boolean> {
    try {
      return await this.change(one, next);
    } catch (e) {
      if (this.has(one)) this.all.set(one.session, next);
      throw e;
    }
  }

  /** The one way out. `last` is asked right before it goes: what it answers is put into the message, and it stays.
   * Nothing: it did not go. What it throws comes before the giving. */
  async send<R>(one: T, give: () => Promise<R>, last?: () => Promise<Partial<T> | null>): Promise<{ gone: T; became: R } | null> {
    if (one.goes) return null;
    const gone = { ...one, goes: true };
    if (!(await this.change(one, gone))) return null;
    let not: Partial<T> | null;
    do {
      await this.#changes.get(one.session)?.catch(() => {});
      not = (await last?.()) ?? null;
    } while (this.#changes.has(one.session));
    if (!this.has(gone)) return null;
    if (not) {
      await this.stays(gone, { ...one, ...not });
      return null;
    }
    return { gone, became: await give() };
  }
}
