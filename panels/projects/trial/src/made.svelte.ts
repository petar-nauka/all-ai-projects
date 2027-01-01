// The window that is not there: it holds made-up projects, does what the panel asks for, and
// writes down what it was told. Nothing here is read from the disk or written to it.
import type { Host, Project } from "desk-projects-panel";
import { moved } from "../../../order/src";
import { groupsOf } from "../../src/list";
import { sessions } from "./sessions.svelte";
import { SvelteMap } from "svelte/reactivity";

const TWELVE: [string, string | null][] = [
  ["Пробен магазин", "Сайтове"],
  ["Училищен сайт", "Сайтове"],
  ["Списание за градини", "Сайтове"],
  ["Архив със снимки", "Клуб"],
  ["Календар на клуба", "Клуб"],
  ["Weather Station", "Клуб"],
  ["Курс по рисуване", "Уроци"],
  ["Речник на билките", "Уроци"],
  ["Map Editor", "Уроци"],
  ["Рецепти", null],
  ["Семейно дърво", null],
  ["Каталог на книги", null],
];
const FIVE: [string, string | null][] = [
  ["Пробен магазин", "Сайтове"],
  ["Училищен сайт", "Сайтове"],
  ["Архив със снимки", null],
  ["Списание за градини", null],
  ["Рецепти", null],
];
const GROUPS = ["Сайтове", "Клуб", "Уроци", "Игри", "Музика", "Градина", "Tools", "Опити"];
const FIRST = ["Пробен", "Малък", "Нов", "Стар", "Летен", "Зимен", "Weather", "Little", "Общ", "Втори"];
const SECOND = ["магазин", "каталог", "Atlas", "дневник", "архив", "речник", "Studio", "календар", "албум", "справочник за дълги имена на проекти"];

const MINUTE = 60_000;
const start = Date.now();
let last = 0;

function project(name: string, group: string | null): Project {
  const id = ++last;
  return { id, name, folder: `C:\\Проба\\${group ?? "Други"}\\${name}`, group, favourite: null, lastFront: null, open: false, front: false };
}
function make(count: number): Project[] {
  if (count === 5) {
    const five = FIVE.map(([name, group]) => project(name, group));
    Object.assign(five[4]!, { favourite: 1 });
    [2, 1].forEach((at, i) => Object.assign(five[at]!, { lastFront: start - (i + 1) * 7 * MINUTE, open: true }));
    Object.assign(five[0]!, { lastFront: start, open: true, front: true });
    return five;
  }
  const all = count === 12
    ? TWELVE.map(([name, group]) => project(name, group))
    : Array.from({ length: count }, (_, i) => project(`${FIRST[i % 10]} ${SECOND[Math.trunc(i / 10) % 10]} ${i + 1}`, i % 9 === 8 ? null : GROUPS[i % 9]!));
  // The three favourites are not in the order of the alphabet, and one was in front too.
  [9, 0, 4].forEach((at, place) => (all[at]!.favourite = place + 1));
  [10, 1, 7, 3, 8, 5].forEach((at, i) => Object.assign(all[at]!, { lastFront: start - (i + 1) * 7 * MINUTE, open: i < 3 }));
  Object.assign(all[0]!, { lastFront: start, open: true, front: true });
  return all;
}

export type Numbers = { works: number; waits: number };
class Made {
  projects = $state.raw<Project[]>(make(5));
  folded = $state.raw<string[]>([]);
  numbers = new SvelteMap<number, Numbers>();
  /** How many sessions each has. The window counts them for the list, and not from what stands above it. */
  many = new SvelteMap<number, number>();
  /** What the window would have been told, the newest last. */
  told = $state.raw<string[]>([]);
  refuses = $state(false);
  slow = $state(false);
  /** For the script: the window gives the sums of a folded group, or it does not. */
  sums = $state(true);
  /** For the script: the window can put the favourites in order, or it cannot. */
  orders = $state(true);
  /** The groups begin folded. */
  shut = $state(false);
  /** For the script: the window gives the colour, the letter and the sessions of a project, or not. */
  more = $state(true);
  /** Another number is another panel, drawn from the beginning. */
  round = $state(0);

  constructor() {
    this.fill();
  }

  use(count: number) {
    last = 0;
    this.projects = make(count);
    this.foldAll(this.shut);
    this.fill();
    this.told = [];
    this.round++;
  }

  foldAll(shut: boolean) {
    this.shut = shut;
    this.folded = shut ? groupsOf(this.projects) : [];
  }

  /** Among the twelve: in „Сайтове“ one waits, in „Клуб“ some only work, in „Уроци“ nothing happens. */
  fill() {
    this.numbers.clear();
    this.many.clear();
    if (this.projects.length === 5) {
      sessions.nine();
      return this.projects.forEach(({ id }) => this.count(id));
    }
    this.projects.forEach(({ id }, i) => {
      if (i % 3 === 0 && i !== 6) this.numbers.set(id, { works: (i % 4) + 1, waits: 0 });
    });
    this.numbers.set(2, { works: 1, waits: 1 });
    sessions.from(this.numbers);
    this.projects.forEach(({ id }) => this.many.set(id, sessions.many(id)));
  }

  /** The numbers by the name of a project are those of its sessions. */
  count(project: number) {
    this.numbers.set(project, sessions.numbers(project));
    this.many.set(project, sessions.many(project));
  }

  /** One event of a session: the first that is in the first state goes into the second. */
  turn(from: "works" | "waits", to: "works" | "waits" | "failed" | "over") {
    const one = sessions.first(from);
    if (!one) return;
    sessions.become(one.session, to);
    this.count(one.project);
  }

  /** A press on a row of a session. One that has ended is then seen, and leaves the overview. */
  goTo = ({ project, session }: { project: number; session: number }) => {
    const one = sessions.of(session);
    this.told = [...this.told, `покажи сесията „${one?.name}“ в „${this.nameOf(project)}“`];
    this.projects = this.projects.map((p) => (p.id === project ? { ...p, open: true, front: true, lastFront: Date.now() } : p.front ? { ...p, front: false } : p));
    if (one?.state === "over") sessions.become(session, "rests", { words: "Готово", short: "Готово" });
  };

  /** So many numbers become others, each of another project. */
  change(many: number) {
    for (let i = 0; i < many; i++) {
      const { id } = this.projects[Math.trunc(Math.random() * this.projects.length)]!;
      const { works = 0, waits = 0 } = this.numbers.get(id) ?? {};
      this.numbers.set(id, Math.random() < 0.7 ? { works: (works + 1) % 4, waits } : { works, waits: (waits + 1) % 3 });
      sessions.follow(id, this.numbers.get(id)!);
      this.many.set(id, sessions.many(id));
    }
  }

  /** As the window does it: a number from 1 to 10 that stays with the project, and the first letter. */
  chipOf = (id: number) => ({ colour: ((id - 1) % 10) + 1, letter: this.nameOf(id).slice(0, 1).toLocaleUpperCase("bg") });
  shown = $derived(this.more ? this.projects.map((one) => ({ ...one, ...this.chipOf(one.id), sessions: this.many.get(one.id) ?? 0 })) : this.projects);

  nameOf = (id: number) => this.projects.find((one) => one.id === id)?.name ?? `${id}`;

  async #hear(words: string) {
    this.told = [...this.told, words];
    if (this.slow) await new Promise((done) => setTimeout(done, 1500));
    if (this.refuses) throw "Прозорецът не можа да го направи. Нищо не е променено.";
  }
  #with(id: number, what: Partial<Project>) {
    this.projects = this.projects.map((one) => (one.id === id ? { ...one, ...what } : one));
  }

  host: Host = {
    open: async (id) => {
      await this.#hear(`отвори „${this.nameOf(id)}“`);
      this.projects = this.projects.map((one) => (one.id === id ? { ...one, open: true, front: true, lastFront: Date.now() } : one.front ? { ...one, front: false } : one));
    },
    add: async () => {
      await this.#hear("добави проект: тук се избира папка");
      this.projects = [...this.projects, project(`Нов проект ${last + 1}`, null)];
    },
    setFavourite: async (id, favourite) => {
      await this.#hear(`${favourite ? "добави в любими" : "махни от любими"} „${this.nameOf(id)}“`);
      this.#with(id, { favourite: favourite ? Math.max(0, ...this.projects.map((one) => one.favourite ?? 0)) + 1 : null });
    },
    moveFavourite: async (id, to) => {
      await this.#hear(`премести „${this.nameOf(id)}“ на място ${to + 1} в любими`);
      const order = this.projects.filter((one) => one.favourite !== null).sort((a, b) => a.favourite! - b.favourite!);
      const now = moved(order.map((one) => one.id), id, to);
      this.projects = this.projects.map((one) => (one.favourite === null ? one : { ...one, favourite: now.indexOf(one.id) + 1 }));
    },
    setGroup: async (id, group) => {
      await this.#hear(group === null ? `извади „${this.nameOf(id)}“ от групата` : `премести „${this.nameOf(id)}“ в група „${group}“`);
      this.#with(id, { group });
    },
    renameGroup: async (from, to) => {
      await this.#hear(`преименувай групата „${from}“ на „${to}“`);
      this.projects = this.projects.map((one) => (one.group === from ? { ...one, group: to } : one));
      this.folded = this.folded.map((one) => (one === from ? to : one));
    },
    foldGroup: async (group, folded) => {
      await this.#hear(`${folded ? "сгъни" : "разгъни"} групата „${group}“`);
      this.folded = folded ? [...this.folded, group] : this.folded.filter((one) => one !== group);
    },
    goesWith: async (id) => {
      await this.#hear(`какво отива с „${this.nameOf(id)}“?`);
      return "От програмата излизат сесиите му, черновите и задачите му.\nПапката и файловете в нея остават.";
    },
    remove: async (id) => {
      await this.#hear(`премахни „${this.nameOf(id)}“`);
      this.projects = this.projects.filter((one) => one.id !== id);
    },
  };
}
export const made = new Made();
