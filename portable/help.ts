// „Помощ“: the questions and their answers, read from help-bg.txt and help-en.txt. The page in the program and
// the middle of „Прочети ме“ are made from the same text. A question looks like this:
//
//   # A group
//   ## name > page        the page it leads to, where there is one
//   The question?
//   ? other words by which one looks for it
//   What it is for, in one sentence.
//   1) The steps, at most six.
//   ! What has to be said: a trial, paid, goes to another company.
//   - The rare case, in one line.
//   ~ 6                   it is said whole in that part of „Прочети ме“, and there the question is left out
//
// A name between quotation marks is that of a button or a page: help.test.mjs looks for it among the words of
// the program.

export interface Question {
  id: string;
  group: string;
  /** The page that it leads to. */
  page?: string;
  title: string;
  also: string;
  about: string;
  steps: string[];
  told: string[];
  rare?: string;
  /** The part of „Прочети ме“ that says all of it. */
  part?: number;
}

/** Whatever is not understood is an error, and not a line of the page. */
export function questionsFrom(source: string): Question[] {
  const all: Question[] = [];
  let group = "";
  let now: Question | undefined;
  const wrong = (why: string, line: string) => new Error(`${why}: ${line}`);
  const set = (name: "title" | "also" | "about" | "rare", text: string) => {
    if (!now || now[name]) throw wrong(`Two times ${name}`, text);
    now[name] = text;
  };
  for (const line of source.replaceAll("\r\n", "\n").split("\n").filter((one) => one.trim())) {
    const [, sign, text] = /^(##?|[?!~-]|[1-9]\)) (.+)$/.exec(line) ?? [, "", line];
    if (sign === "#") group = text!;
    else if (sign === "##") {
      const [, id, page] = /^([a-z-]+)(?: > ([a-z-]+))?$/.exec(text!) ?? [];
      if (!id || !group || all.some((one) => one.id === id)) throw wrong("Not a name of a question", line);
      now = { id, group, page, title: "", also: "", about: "", steps: [], told: [] };
      all.push(now);
    } else if (!now) throw wrong("Before the first question", line);
    else if (sign === "?") set("also", text!);
    else if (sign === "!") now.told.push(text!);
    else if (sign === "-") set("rare", text!);
    else if (sign === "~") now.part = Number(text);
    else if (sign) {
      if (sign !== `${now.steps.length + 1})`) throw wrong("The steps are not in order", line);
      now.steps.push(text!);
    } else if (!now.title) now.title = text!;
    else set("about", text!);
  }
  for (const one of all) if (!one.title || !one.also || !one.about) throw wrong("Something is missing", one.id);
  return all;
}

/** The questions for „Прочети ме“, where the marks are those of every keyboard. */
export function asText(all: Question[]): string {
  const lines: string[] = [];
  let group = "";
  for (const one of all.filter(({ part }) => !part)) {
    if (one.group !== group) lines.push(`${(group = one.group).toUpperCase()}`, "");
    lines.push(one.title, one.about, ...one.steps.map((step, n) => `${n + 1}) ${step}`), ...one.told, ...(one.rare ? [one.rare] : []), "");
  }
  return lines.join("\n").trimEnd().replace(/[„“”]/g, '"');
}

const plain = (text: string) => text.toLowerCase().replace(/[„“”"’.,:;!?()…]/g, " ");
/** Words that say nothing of what is looked for. */
const EMPTY = new Set("как какво кой коя кое кои къде кога защо да се си ми ме ли на за от с със в във и или не е са мога може искам how what where when why who do does can i to the a an my me is are of for in on and or with it want".split(" "));
/** Without the end of a longer word: „ключове“ finds „ключ“, „модели“ finds „модел“. */
const begin = (word: string) => (word.length > 7 ? word.slice(0, -3) : word.length > 5 ? word.slice(0, -2) : word.length > 4 ? word.slice(0, -1) : word);

/** Those that have all these words: first by the question itself, then by the other words for it, then by the
 * answer; a word that only begins so stands after all that have it whole. `short`: not by the answer. */
export function search(all: Question[], typed: string, short = false): Question[] {
  const written = plain(typed).split(/\s+/).filter(Boolean);
  if (!written.length) return short ? [] : all;
  const words = written.filter((word) => !EMPTY.has(word));
  if (!words.length) return all.filter(({ title }) => written.every((word) => ` ${plain(title)} `.includes(` ${word} `)));
  const at = (one: Question) => {
    const places = [one.title, one.also, ...(short ? [] : [[one.about, ...one.steps, ...one.told, one.rare ?? ""].join(" ")])].map(plain);
    let sum = 0;
    for (const word of words) {
      // At the beginning of a word, so that „ход“ is not found in „разход“.
      const whole = places.findIndex((place) => ` ${place}`.includes(` ${word}`));
      const begun = whole < 0 ? places.findIndex((place) => ` ${place}`.includes(` ${begin(word)}`)) : -1;
      if (whole < 0 && begun < 0) return null;
      sum += whole < 0 ? begun + 3 : whole;
    }
    return sum;
  };
  return all
    .map((one) => ({ one, far: at(one) }))
    .filter((found): found is { one: Question; far: number } => found.far !== null)
    .sort((a, b) => a.far - b.far)
    .map(({ one }) => one);
}

/** A line in its pieces, so that the names of buttons can be drawn in their own way. */
export const piecesOf = (line: string) => line.split(/([„“][^„“”]+[“”])/).filter(Boolean).map((text) => ({ text, name: /^[„“].+[“”]$/.test(text) }));
