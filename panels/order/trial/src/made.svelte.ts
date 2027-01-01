// The window that is not there: it holds made-up tabs and a made-up list, gives them a new order
// when the part asks for it, and writes down what it was told. Nothing is read or written.
import { moved } from "desk-order";

export interface Thing {
  id: string;
  name: string;
  /** So many sessions wait in it. */
  waits: number;
}
export const FIRST = "overview";

const NAMES = [
  "Пробен магазин", "Училищен сайт", "Архив", "Списание за градини", "Weather Station", "Рецепти", "Календар на клуба", "Map Editor", "Билки", "Семейно дърво",
  "Курс по рисуване", "Atlas", "Каталог на книги", "Летен лагер", "Ноти", "Дневник на пътуванията", "Little Studio", "Кръжок", "Снимки от планината", "Речник",
  "Градина", "Tools", "Стари карти", "Музикален албум", "Опити", "Справочник за птици", "Работилница", "Зимен поход", "Последен",
];
const STEPS = ["Чернова", "Снимки", "Превод", "Проверка на фактите", "Заглавие", "Корица", "Печат", "Известие", "Архив", "Отчет", "Благодарности", "Почивка", "Нов брой", "Планове"];

const tabs = (): Thing[] => [
  { id: FIRST, name: "Общ преглед", waits: 0 },
  ...NAMES.map((name, i) => ({ id: `t${i + 1}`, name, waits: i % 6 === 1 ? (i % 4) + 1 : 0 })),
];
const steps = (): Thing[] => STEPS.map((name, i) => ({ id: `s${i + 1}`, name, waits: i === 2 ? 1 : 0 }));

class Made {
  tabs = $state.raw(tabs());
  steps = $state.raw(steps());
  chosen = $state("t2");
  told = $state.raw<string[]>([]);
  refuses = $state(false);
  slow = $state(false);

  again() {
    Object.assign(this, { tabs: tabs(), steps: steps(), chosen: "t2", told: [], refuses: false, slow: false });
  }
  hear(words: string) {
    this.told = [...this.told, words];
  }
  nameOf = (id: string) => [...this.tabs, ...this.steps].find((one) => one.id === id)?.name ?? id;

  /** The wish of the part: the window gives the new order, later or not at all. */
  async move(which: "tabs" | "steps", id: string, to: number) {
    this.hear(`премести „${this.nameOf(id)}“ на място ${to + 1}`);
    if (this.slow) await new Promise((done) => setTimeout(done, 1500));
    if (this.refuses) return;
    this[which] = moved(this[which], this[which].find((one) => one.id === id)!, to);
  }
  choose(id: string) {
    this.hear(`избери „${this.nameOf(id)}“`);
    if (this.tabs.some((one) => one.id === id)) this.chosen = id;
  }
  close(id: string) {
    this.hear(`затвори „${this.nameOf(id)}“`);
    this.tabs = this.tabs.filter((one) => one.id !== id);
    if (this.chosen === id) this.chosen = this.tabs[1]?.id ?? FIRST;
  }
}
export const made = new Made();
