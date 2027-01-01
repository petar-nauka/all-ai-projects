import { stop, type Far, type Tell, type Work as Which } from "./bridge";

/** One long work in Rust: how far it is, and its stop. */
export class Work {
  far = $state.raw<Far>({ done: 0, all: 0 });
  runs = $state(false);
  /** He pressed „Спри“, and it has not ended yet. */
  stops = $state(false);
  private which: Which;

  constructor(which: Which) {
    this.which = which;
  }

  async run<T>(start: (tell: Tell) => Promise<T>): Promise<T> {
    this.far = { done: 0, all: 0 };
    this.stops = false;
    this.runs = true;
    try {
      return await start((far) => (this.far = far));
    } finally {
      this.runs = false;
    }
  }

  stop() {
    this.stops = true;
    void stop(this.which);
  }
}
