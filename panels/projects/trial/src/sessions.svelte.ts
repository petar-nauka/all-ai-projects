// The made-up sessions of the made-up projects: what the overview panel would give the part above
// the list. In the real window its picture stands here, and nothing is counted twice.
import type { GroupId, Mark, Row } from "../../../overview/src/bridge";

type State = "rests" | "works" | "waits" | "failed" | "over";
type Session = {
  session: number;
  project: number;
  name: string;
  task: string | null;
  account: string;
  state: State;
  words: string;
  short: string;
  question: string | null;
  /** When it came into this state; the older ones stand first. */
  since: number;
  /** Remembered from an earlier start of the program. */
  kept?: boolean;
};

const MINUTE = 60_000;
const SAYS: Record<State, [words: string, short: string]> = {
  rests: ["Не е пускана", "Не е пускана"],
  works: ["Работи", "Работи"],
  waits: ["Чака те: разрешение за Bash", "Разрешение"],
  failed: ["Грешка: лимитът е достигнат", "Грешка"],
  over: ["Готово", "Готово"],
};
const ASKS = "Да изпълня ли „npm test“ в папката?";
const NAMES = ["Търсене", "Плащания", "Текстове", "Преглед", "Поправки", "Снимки"];
const CODEX = "Codex, служебен";
const accountOf = (session: number) => (session % 5 === 3 ? CODEX : session % 2 ? "Claude, личен" : "Claude, служебен");
/** The words of a state, and what a session with Codex says when it waits. */
const saysOf = (state: State, account: string) => (state === "waits" && account === CODEX ? ["Чака те: искане от Codex", "Искане"] as const : SAYS[state]);
const GROUPS: [GroupId, State][] = [["waits", "waits"], ["failed", "failed"], ["works", "works"], ["review", "over"]];

/** The nine of the five projects: two wait, four work, three rest. */
const NINE: [project: number, name: string, state: State, minutes: number, task?: string][] = [
  [1, "Търсене", "works", 12],
  [1, "Текстове", "waits", 9, "Класиране на продуктите"],
  [2, "Плащания", "works", 31],
  [2, "Начална страница", "rests", 0],
  [3, "Стари албуми", "waits", 4],
  [3, "Надписи", "works", 3],
  [4, "Пролетен брой", "works", 55, "Списък на растенията"],
  [4, "Корици", "rests", 0],
  [5, "Мерни единици", "rests", 0],
];

class Sessions {
  all = $state.raw<Session[]>([]);
  #last = 0;

  #new(project: number, name: string, state: State, since: number, task: string | null = null): Session {
    const session = ++this.#last;
    const account = accountOf(session);
    const [words, short] = saysOf(state, account);
    return { session, project, name, task, account, state, words, short, question: state === "waits" ? ASKS : null, since };
  }

  nine() {
    this.#last = 0;
    const now = Date.now();
    this.all = NINE.map(([project, name, state, minutes, task]) => this.#new(project, name, state, now - minutes * MINUTE, task));
    this.become(2, "waits", { words: "Чака те: отговор", short: "Въпрос", question: "Да включим ли съвместими продукти в класирането, или само точните съвпадения?" });
  }

  /** As many as the numbers of each project say. */
  from(numbers: Iterable<[number, { works: number; waits: number }]>) {
    this.#last = 0;
    this.all = [];
    for (const [project, its] of numbers) this.follow(project, its);
  }

  /** The sessions of a project after its numbers have changed: one that worked begins to wait
   * before a new one comes. */
  follow(project: number, { works, waits }: { works: number; waits: number }) {
    const now = Date.now();
    const its = this.all.filter((one) => one.project === project);
    const of = (state: State) => its.filter((one) => one.state === state);
    const turn = (one: Session | undefined, state: State) => {
      const at = one ? its.indexOf(one) : its.length;
      its[at] = one ? { ...this.#new(project, one.name, state, now, one.task), session: one.session, account: one.account } : this.#new(project, NAMES[its.length % NAMES.length]!, state, now);
    };
    while (of("waits").length > waits) turn(of("waits")[0], "works");
    while (of("waits").length < waits) turn(of("works")[0] ?? of("rests")[0], "waits");
    while (of("works").length > works) turn(of("works").at(-1), "rests");
    while (of("works").length < works) turn(of("rests")[0], "works");
    this.all = [...this.all.filter((one) => one.project !== project), ...its].sort((a, b) => a.session - b.session);
  }

  become(session: number, state: State, more: Partial<Session> = {}) {
    const [words, short] = saysOf(state, accountOf(session));
    const question = state === "waits" ? ASKS : null;
    this.all = this.all.map((one) =>
      one.session === session ? { ...one, state, words, short, question, since: one.state === state ? one.since : Date.now(), ...more } : one,
    );
  }
  close(session: number) {
    this.all = this.all.filter((one) => one.session !== session);
  }

  /** The first that is in this state, the oldest first. */
  first = (state: State) => this.all.filter((one) => one.state === state).sort((a, b) => a.since - b.since || a.session - b.session)[0];
  many = (project: number) => this.all.filter((one) => one.project === project).length;
  of = (session: number) => this.all.find((one) => one.session === session);
  numbers = (project: number) => {
    const count = (state: State) => this.all.filter((one) => one.project === project && one.state === state).length;
    return { works: count("works"), waits: count("waits") };
  };

  /** In the order of „Общ преглед“. */
  rows(nameOf: (project: number) => string): Row[] {
    return GROUPS.flatMap(([group, state]) =>
      this.all
        .filter((one) => one.state === state)
        .sort((a, b) => a.since - b.since || a.session - b.session)
        .map((one) => ({
          key: `s${one.session}`,
          group,
          where: { project: one.project, session: one.session, task: null },
          projectName: nameOf(one.project),
          sessionName: one.name,
          accountName: one.account,
          taskName: one.task,
          question: one.question,
          words: one.words,
          short: one.short,
          since: one.since,
          kept: one.kept ?? false,
        })),
    );
  }

  markOf = (session: number): Mark | undefined => {
    const one = this.of(session);
    if (!one) return undefined;
    const look = one.state === "rests" ? "not-started" : one.state;
    return { session, class: one.state === "rests" ? "not-known" : one.state, look, kept: one.kept ?? false, words: one.words, short: one.short, since: one.since, behind: [], own: null, rests: false };
  };
}
export const sessions = new Sessions();
