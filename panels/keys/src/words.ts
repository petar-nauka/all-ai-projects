// Every word of the page, in both languages: also the names of the commands, and why a key is refused. The
// rules themselves are in `keys.ts`.
import { inBoth } from "../../../words/both.ts";
import type { Command, Keys } from "./keys";

export const W = inBoth(
  {
    page: "Клавиши",
    search: "Търси команда или клавиш",
    clear: "Изчисти търсенето",
    byKey: "Търси по клавиш",
    pressAny: "Натисни клавиша, който търсиш. Esc отказва.",
    all: "Върни всички първоначални",
    allNow: "Върни всички",
    allTitle: "Да върна ли всички първоначални клавиши?",
    none: "няма клавиш",
    notFound: "Няма такава команда.",
    change: "Смени",
    remove: "Махни клавиша",
    first: "Върни първоначалния",
    press: "Натисни новия клавиш. Esc отказва.",
    still: "Натисни друг, или Esc за отказ.",
    take: "Вземи го",
    cancel: "Откажи",
    everywhere: "навсякъде",
    outside: "не и докато терминалът е отпред",
    only: (where: string) => `само ${where}`,
    sign: "С десния Alt се пишат знаци. Ползвай левия.",
    unknown: "Програмата не познава този клавиш.",
    allBack: "Всички клавиши са пак първоначалните.",
    aside: "Остави го настрана и започни отначало",

    quoted: (name: string) => `„${name}“`,
    andLast: (before: string, last: string) => `${before} и ${last}`,
    count: (found: number, all: number) => `Намерени: ${found} от ${all}`,
    noneOnKey: (key: string) => `Никоя команда не е на ${key}.`,
    allWords: (n: number) => `${n === 1 ? "Ще се смени 1 клавиш." : `Ще се сменят ${n} клавиша.`} Твоите промени се губят.`,
    taken: (key: string, names: string, name: string, many: boolean) =>
      `${key} е на ${names}. Да го взема ли за „${name}“? ${many ? "Другите остават" : "Другата остава"} без клавиш.`,
    notKept: (why: string) => `Промяната не е запазена: ${why}`,
    notAside: (why: string) => `Старият запис не е преместен: ${why}`,
    broken: (why: string) =>
      `Запазените клавиши не могат да се прочетат, затова сега важат първоначалните. ${why} Старият запис стои непроменен. Докато е така, клавиш не може да се смени.`,
    noLonger: (why: string) => `Избраният преди клавиш вече не се ползва. ${why}`,
    firstIsOn: (key: string, names: string) => `Първоначалният му клавиш ${key} е на ${names}.`,
    chosenIsOn: (key: string, names: string) => `Избраният клавиш ${key} е на ${names}.`,
    nowOn: (name: string, key: string) => `„${name}“ вече е на ${key}.`,
    nowNone: (name: string) => `„${name}“ вече е без клавиш.`,
    lost: (names: string, many: boolean) => `${names} ${many ? "останаха" : "остана"} без клавиш.`,
    againOn: (name: string, key: string) => `„${name}“ пак е на ${key}.`,
  },
  {
    page: "Keys",
    search: "Find a command or a key",
    clear: "Clear the search",
    byKey: "Find by key",
    pressAny: "Press the key that you are looking for. Esc cancels.",
    all: "Restore all default keys",
    allNow: "Restore all",
    allTitle: "Restore all the default keys?",
    none: "no key",
    notFound: "There is no such command.",
    change: "Change",
    remove: "Remove the key",
    first: "Restore the default",
    press: "Press the new key. Esc cancels.",
    still: "Press another one, or Esc to cancel.",
    take: "Take it",
    cancel: "Cancel",
    everywhere: "everywhere",
    outside: "not while the terminal is in front",
    only: (where) => `only ${where}`,
    sign: "The right Alt is for typing characters. Use the left one.",
    unknown: "The app does not recognise this key.",
    allBack: "All keys are back to their defaults.",
    aside: "Put it aside and start afresh",

    quoted: (name) => `“${name}”`,
    andLast: (before, last) => `${before} and ${last}`,
    count: (found, all) => `Found: ${found} of ${all}`,
    noneOnKey: (key) => `No command is on ${key}.`,
    allWords: (n) => `${n === 1 ? "1 key will change." : `${n} keys will change.`} Your changes will be lost.`,
    taken: (key, names, name, many) => `${key} belongs to ${names}. Use it for “${name}”? The ${many ? "others" : "other one"} will have no key.`,
    notKept: (why) => `The change was not saved: ${why}`,
    notAside: (why) => `The old record was not moved: ${why}`,
    broken: (why) => `The saved keys cannot be read, so the default ones are used now. ${why} The old record is unchanged. Until this is settled, no key can be changed.`,
    noLonger: (why) => `The key chosen earlier is no longer used. ${why}`,
    firstIsOn: (key, names) => `Its default key ${key} belongs to ${names}.`,
    chosenIsOn: (key, names) => `The chosen key ${key} belongs to ${names}.`,
    nowOn: (name, key) => `“${name}” is now on ${key}.`,
    nowNone: (name) => `“${name}” now has no key.`,
    lost: (names, many) => `${names} ${many ? "have" : "has"} no key any more.`,
    againOn: (name, key) => `“${name}” is on ${key} again.`,
  },
);

/** The parts of the list, the places where a command works, and its name, by its id. */
export const C = inBoth(
  {
    groups: { window: "Прозорец", sessions: "Сесии", files: "Файлове", projects: "Проекти", talks: "Разговори" },
    places: {
      tabs: "върху таб на проект",
      tree: "в дървото",
      changes: "в промените",
      projects: "в списъка с проекти",
      talk: "в разговор",
      codex: "в разговор с Codex",
      line: "в реда за писане",
    },
    names: {
      "window.overview": "Общ преглед",
      "window.waiting": "Първото решение, което чака",
      "window.quick": "Бърз избор на проект или сесия",
      "window.edge": "Всички проекти вляво",
      "window.changes": "Промени в проекта",
      "window.secrets": "Тайни",
      "window.idea": "Нова идея",
      "window.question": "Към въпроса за тайна",
      "letters.larger": "По-големи букви в терминала или във файла",
      "letters.smaller": "По-малки букви в терминала или във файла",
      "letters.first": "Първоначалната големина на буквите",
      "tabs.next": "Следващ таб",
      "tabs.previous": "Предишен таб",
      "tabs.left": "Премести таба наляво",
      "tabs.right": "Премести таба надясно",
      "sessions.new": "Нова сесия",
      "sessions.next": "Следваща сесия",
      "sessions.previous": "Предишна сесия",
      "sessions.menu": "Меню на сесията",
      "messages.menu": "Готово съобщение до сесията",
      "sessions.split": "Две сесии една до друга, или само едната",
      "sessions.left": "Към лявата от двете сесии",
      "sessions.right": "Към дясната от двете сесии",
      "files.open": "Отвори файл по име",
      "files.save": "Запиши файла",
      "files.send": "Изпрати откъса",
      "files.preview": "Преглед",
      "files.inside": "Търси във файловете",
      "tree.rename": "Преименувай файл или папка",
      "tree.delete": "Изтрий файл или папка",
      "changes.refresh": "Обнови промените",
      "projects.rename": "Преименувай групата",
      "projects.up": "Любим проект по-нагоре",
      "projects.down": "Любим проект по-надолу",
      "talk.queue": "На опашка",
      "talk.quote": "Цитирай избраното",
      "codex.earlier": "По-ранни разговори",
    },
    sessionNumber: (n: number) => `Сесия номер ${n}`,
  },
  {
    groups: { window: "Window", sessions: "Sessions", files: "Files", projects: "Projects", talks: "Conversations" },
    places: {
      tabs: "on the tab of a project",
      tree: "in the tree",
      changes: "in the changes",
      projects: "in the list of projects",
      talk: "in a conversation",
      codex: "in a conversation with Codex",
      line: "in the input line",
    },
    names: {
      "window.overview": "Overview",
      "window.waiting": "The first decision that is waiting",
      "window.quick": "Quick choice of a project or session",
      "window.edge": "All projects on the left",
      "window.changes": "Changes in the project",
      "window.secrets": "Secrets",
      "window.idea": "New idea",
      "window.question": "Go to the question about a secret",
      "letters.larger": "Larger letters in the terminal or the file",
      "letters.smaller": "Smaller letters in the terminal or the file",
      "letters.first": "The first size of the letters",
      "tabs.next": "Next tab",
      "tabs.previous": "Previous tab",
      "tabs.left": "Move the tab left",
      "tabs.right": "Move the tab right",
      "sessions.new": "New session",
      "sessions.next": "Next session",
      "sessions.previous": "Previous session",
      "sessions.menu": "Menu of the session",
      "messages.menu": "Ready message to the session",
      "sessions.split": "Two sessions side by side, or only one",
      "sessions.left": "Go to the session on the left",
      "sessions.right": "Go to the session on the right",
      "files.open": "Open a file by name",
      "files.save": "Save the file",
      "files.send": "Send the excerpt",
      "files.preview": "Preview",
      "files.inside": "Search in the files",
      "tree.rename": "Rename a file or folder",
      "tree.delete": "Delete a file or folder",
      "changes.refresh": "Refresh the changes",
      "projects.rename": "Rename the group",
      "projects.up": "Move a favourite project up",
      "projects.down": "Move a favourite project down",
      "talk.queue": "Add to the queue",
      "talk.quote": "Quote the selection",
      "codex.earlier": "Earlier conversations",
    },
    sessionNumber: (n) => `Session number ${n}`,
  },
);

/** Why a key cannot be given to a command. `key` is how it is shown. */
export const R = inBoth(
  {
    unknown: "Програмата не познава този клавиш.",
    win: (key: string) => `${key} не може: клавишите с Win са за самия Windows.`,
    printScreen: (key: string) => `${key} не може: с него Windows снима екрана.`,
    /** Kept by Windows, or by the window through it; or used by the editor: `does` is one of those below. */
    does: (key: string, does: string) => `${key} не може: ${does}.`,
    alone: (key: string) => `${key} не може сам: нужен е за писане и за движение. Добави Ctrl или Alt.`,
    writing: (key: string, does: string) => `${key} не може: навсякъде ${does}.`,
    moves: (key: string) => `${key} не може: нужен е при писане, за движение, маркиране и триене по думи.`,
    altNumber: (key: string) => `${key} не може: с Alt и цифрите вдясно Windows пише знак по номера му.`,
    editor: (key: string, does: string) => `${key} не може: в редактора ${does}.`,
    terminal: {
      copies: (key: string) => `${key} не може: в терминала копира, а тази команда работи и докато терминалът е отпред.`,
      pastes: (key: string) => `${key} не може: в терминала поставя, а тази команда работи и докато терминалът е отпред.`,
      signs: (key: string) => `${key} не може: в терминала така се пишат знаци с десния Alt, а тази команда работи и докато терминалът е отпред.`,
      alt: (key: string) => `${key} не може: клавишите с Alt са за програмата в терминала, а тази команда работи и докато терминалът е отпред.`,
      control: (key: string) => `${key} не може: нужен е на програмите в терминала, а тази команда работи и докато терминалът е отпред. Опитай със Shift.`,
    },
    kept: {
      "Alt+F4": "затваря прозореца",
      "Alt+Tab": "сменя прозореца отпред",
      "Shift+Alt+Tab": "сменя прозореца отпред",
      "Ctrl+Alt+Tab": "показва всички отворени прозорци",
      "Alt+Escape": "сменя прозореца отпред",
      "Shift+Alt+Escape": "сменя прозореца отпред",
      "Alt+Space": "отваря менюто на прозореца",
      "Ctrl+Escape": "отваря менюто „Старт“",
      "Ctrl+Shift+Escape": "отваря диспечера на задачите",
      "Ctrl+Alt+Delete": "отваря екрана за сигурност",
      "Shift+F10": "отваря менюто, което е и на десния бутон на мишката",
    },
    inFields: {
      "Ctrl+KeyC": "копира, а в терминала спира програмата",
      "Ctrl+Insert": "копира",
      "Ctrl+KeyV": "поставя",
      "Ctrl+KeyX": "изрязва",
      "Ctrl+KeyZ": "връща последната промяна в текста",
      "Ctrl+KeyY": "прави пак върнатата промяна в текста",
      "Ctrl+KeyA": "маркира всичко",
    },
    inEditor: {
      "Ctrl+KeyF": "търси в отворения файл",
      F3: "отива на следващото намерено",
      "Shift+F3": "отива на предишното намерено",
      "Ctrl+BracketLeft": "мести реда наляво",
      "Ctrl+BracketRight": "мести реда надясно",
      "Alt+ArrowUp": "мести реда нагоре",
      "Alt+ArrowDown": "мести реда надолу",
    },
    /** Two keys that have no sign of their own. */
    leftOfShift: "\\ (до левия Shift)",
    menuKey: "клавиша за меню",
  },
  {
    unknown: "The app does not recognise this key.",
    win: (key) => `${key} cannot be used: the keys with Win are for Windows itself.`,
    printScreen: (key) => `${key} cannot be used: Windows takes a screenshot with it.`,
    does: (key, does) => `${key} cannot be used: it ${does}.`,
    alone: (key) => `${key} cannot be used alone: it is needed for typing and moving. Add Ctrl or Alt.`,
    writing: (key, does) => `${key} cannot be used: everywhere it ${does}.`,
    moves: (key) => `${key} cannot be used: it is needed while typing, to move, select and delete word by word.`,
    altNumber: (key) => `${key} cannot be used: with Alt and the numeric keypad, Windows types a character by its number.`,
    editor: (key, does) => `${key} cannot be used: in the editor it ${does}.`,
    terminal: {
      copies: (key) => `${key} cannot be used: in the terminal it copies, and this command also works while the terminal is in front.`,
      pastes: (key) => `${key} cannot be used: in the terminal it pastes, and this command also works while the terminal is in front.`,
      signs: (key) => `${key} cannot be used: in the terminal this is how characters are typed with the right Alt, and this command also works while the terminal is in front.`,
      alt: (key) => `${key} cannot be used: the keys with Alt are for the program in the terminal, and this command also works while the terminal is in front.`,
      control: (key) => `${key} cannot be used: the programs in the terminal need it, and this command also works while the terminal is in front. Try with Shift.`,
    },
    kept: {
      "Alt+F4": "closes the window",
      "Alt+Tab": "switches to another window",
      "Shift+Alt+Tab": "switches to another window",
      "Ctrl+Alt+Tab": "shows all open windows",
      "Alt+Escape": "switches to another window",
      "Shift+Alt+Escape": "switches to another window",
      "Alt+Space": "opens the menu of the window",
      "Ctrl+Escape": "opens the Start menu",
      "Ctrl+Shift+Escape": "opens Task Manager",
      "Ctrl+Alt+Delete": "opens the security screen",
      "Shift+F10": "opens the right-click menu",
    },
    inFields: {
      "Ctrl+KeyC": "copies, and in the terminal it stops the program",
      "Ctrl+Insert": "copies",
      "Ctrl+KeyV": "pastes",
      "Ctrl+KeyX": "cuts",
      "Ctrl+KeyZ": "undoes the last change in the text",
      "Ctrl+KeyY": "redoes the undone change in the text",
      "Ctrl+KeyA": "selects everything",
    },
    inEditor: {
      "Ctrl+KeyF": "searches in the open file",
      F3: "goes to the next match",
      "Shift+F3": "goes to the previous match",
      "Ctrl+BracketLeft": "moves the line to the left",
      "Ctrl+BracketRight": "moves the line to the right",
      "Alt+ArrowUp": "moves the line up",
      "Alt+ArrowDown": "moves the line down",
    },
    leftOfShift: "\\ (next to the left Shift)",
    menuKey: "the menu key",
  },
);
/** One of the texts under these keys, or nothing. */
export const under = (texts: Record<string, string>, key: string) => (Object.hasOwn(texts, key) ? texts[key] : undefined);

/** „a“, „a и b“, and more than two only with commas. */
const quoted = (all: string[]) => {
  const names = all.map((one) => W.quoted(one));
  return names.length === 2 ? W.andLast(names[0]!, names[1]!) : names.join(", ");
};
const namesOf = (keys: Keys, ids: string[]) => quoted(ids.map((id) => keys.command(id).words));

export const whereWords = ({ where }: Command) => (where === "everywhere" ? W.everywhere : where === "outside-terminal" ? W.outside : W.only(where.words));
export const countWords = (found: number, all: number) => W.count(found, all);
export const noneOnKey = (key: string) => W.noneOnKey(key);
export const allWords = (n: number) => W.allWords(n);
export const takenWords = (keys: Keys, key: string, by: string[], id: string) => W.taken(key, namesOf(keys, by), keys.command(id).words, by.length > 1);
const said = (why: unknown) => (why instanceof Error ? why.message : String(why));
export const notKept = (why: unknown) => W.notKept(said(why));
export const notAside = (why: unknown) => W.notAside(said(why));
export const brokenWords = (why: string) => W.broken(why);

/** Why a command has not the key that it should have. */
export function missingWords(keys: Keys, id: string, shown: (key: string) => string) {
  const missing = keys.missing(id);
  if (!missing) return "";
  if (missing.why) return W.noLonger(missing.why);
  return (missing.key === keys.command(id).first ? W.firstIsOn : W.chosenIsOn)(shown(missing.key), namesOf(keys, missing.has ?? []));
}

/** What a change did: to the command itself, and to each other one that lost or got back its key. */
export function newsWords(before: Keys, after: Keys, id: string) {
  const own = after.shown(id);
  const name = after.command(id).words;
  const others = before.commands.filter((c) => c.id !== id && before.key(c.id) !== after.key(c.id));
  const lost = others.filter((c) => !after.key(c.id)).map((c) => c.words);
  return [
    own ? W.nowOn(name, own) : W.nowNone(name),
    lost.length ? W.lost(quoted(lost), lost.length > 1) : "",
    ...others.filter((c) => after.key(c.id)).map((c) => W.againOn(c.words, after.shown(c.id))),
  ]
    .filter(Boolean)
    .join(" ");
}
