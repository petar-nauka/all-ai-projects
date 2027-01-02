// Every text of the day, in both languages.
import { count, inBoth, language, NAME } from "../../../words/both.ts";

const each = { bg: "bg", en: "en-GB" } as const;
const place = () => each[language()];

/** `2026-12-31`, as a day of the calendar here. */
const dayOf = (date: string) => {
  const [year, month, day] = date.split("-").map(Number);
  return new Date(year!, month! - 1, day!);
};
/** „сряда, 31 декември“, and with the year for a text that leaves the page. */
export const dateWords = (date: string, year = false) =>
  new Intl.DateTimeFormat(place(), { weekday: "long", day: "numeric", month: "long", ...(year && { year: "numeric" }) }).format(dayOf(date));
/** By the clock on the wall, always with four digits. */
export const hour = (at: number) => new Intl.DateTimeFormat(place(), { hour: "2-digit", minute: "2-digit", hourCycle: "h23" }).format(at);

/** „2 ч 14 мин“. Down to the minute; what is under one is not nothing. */
export const longWords = (time: number) => {
  const minutes = Math.floor(time / 60_000);
  if (!minutes) return time > 0 ? W.underOne : W.minutes(0);
  const [hours, rest] = [Math.floor(minutes / 60), minutes % 60];
  return [hours && W.hours(hours), rest && W.minutes(rest)].filter(Boolean).join(" ");
};

export const W = inBoth(
  {
    page: "Денят",
    today: "Днес",
    yesterday: "Вчера",
    earlier: "Предишният ден",
    later: "Следващият ден",
    again: "Обнови",
    copy: "Копирай",
    copied: "Копирано е.",
    notCopied: "Не може да се копира.",
    story: "Направи разказ…",
    did: "Какво стана",
    back: "Назад",

    hours: (n: number) => `${n} ч`,
    minutes: (n: number) => `${n} мин`,
    underOne: "под минута",

    recorded: (from: string, to: string) => `Записвано от ${from} до ${to}.`,
    closed: (from: string, to: string) => `Между ${from} и ${to} програмата беше затворена.`,
    unseen: (from: string, to: string) => `Между ${from} и ${to} няма запис: компютърът е спал или програмата е спряла внезапно.`,
    off: (from: string, to: string) => `Между ${from} и ${to} записът беше спрян.`,
    damaged: "Част от записа за деня не се чете.",
    notRead: "Записът за деня не може да се прочете.",
    notWritten: "Записът не се получава. Мястото на диска или правата за папката с данните може да са причината.",
    /** The hours are those of the sessions. Stands on the page itself and in every text made of it. */
    whose: `Часовете са на сесиите, не твои: от твоето съобщение до края на хода. Дали работата е добра и за какво е била, ${NAME} не знае.`,
    empty: `През този ден ${NAME} не е видял работа.`,

    waiting: (n: number) => `Чакат те сега: ${n}`,
    see: "Виж ги",

    noProject: "премахнат проект",
    noSession: "премахната сесия",
    shut: "затворена",
    atLeastOne: (long: string) => `поне една сесия работи ${long}`,
    turns: (n: number) => count(n, "ход", "хода"),
    underWay: "ходът още тече",
    notOver: "един ход не свърши този ден",
    failed: (n: number) => `${n} с грешка`,
    stopped: (n: number) => (n === 1 ? "1 спрян от теб" : `${n} спрени от теб`),
    broken: (n: number) => (n === 1 ? "1 прекъснат" : `${n} прекъснати`),
    waited: (long: string) => `чака те ${long}`,
    open: (long: string) => `отворена ${long}; какво е правила, не се знае`,

    accepted: "Приети",
    task: (number: number, name: string) => `задача ${number} „${name}“`,

    files: (n: number, more: boolean) =>
      `${more ? "поне " : ""}${n === 1 ? "1 променен файл, пипнат днес и незаписан" : `${count(n, "", "променени файла")}, пипнати днес и незаписани`}`,
    commits: (n: number) => count(n, "записване днес", "записвания днес"),
    commitsThen: (n: number) => count(n, "записване този ден", "записвания този ден"),
    whoseChanges: "Кой ги е направил, не се знае.",
    changes: "Промени",
    asking: "Питам Git…",
    noGit: "Git не е намерен на този компютър, затова не се знае кои файлове са променени.",
    noRepository: "Не е в Git, затова не се знае кои файлове са променени.",
    gitSilent: "Git не отговори за този проект.",

    kept: "Кога точно е работила всяка сесия се пази 14 дни, а колко часа и токени, 31 дни. Само на този компютър, без имена и без текст.",
    recordOff: "Дните не се записват.",
    switchOff: "Не записвай дните",
    switchOn: "Записвай дните",
    erase: "Изтрий записаното",
    eraseSure: "Да се изтрие ли записаното за всички дни, и за днес? Не може да се върне.",
    eraseYes: "Изтрий",
    cancel: "Откажи",
    erased: "Записаното е изтрито.",
    notDone: "Не се получи. Опитай пак.",

    storyTitle: "Разказ за деня",
    storyAbout: "Тук нищо не се праща. Текстът се слага в полето на сесията, а ти го четеш и натискаш Enter.",
    storyLeaves: "Имената на проектите, сесиите и задачите отиват при избраната сесия. Харчи се от нейния лимит.",
    storyTo: "Сесия",
    storyAll: "Всички проекти",
    storyText: "Текстът",
    storyPut: "Сложи в полето",
    storyNoOne: "Няма пусната сесия, която да го вземе. Пусни една и опитай пак.",
    ask: "Направи кратък разказ за деня от данните отдолу: какво е свършено, какво остава и какво чака мен. Не добавяй нищо, което го няма в тях или в папката на проекта. Където не се знае, кажи го. Не променяй файлове.",
  },
  {
    page: "Day",
    today: "Today",
    yesterday: "Yesterday",
    earlier: "The day before",
    later: "The next day",
    again: "Refresh",
    copy: "Copy",
    copied: "Copied.",
    notCopied: "It cannot be copied.",
    story: "Write a summary…",
    did: "What happened",
    back: "Back",

    hours: (n) => `${n} h`,
    minutes: (n) => `${n} min`,
    underOne: "under a minute",

    recorded: (from, to) => `Recorded from ${from} to ${to}.`,
    closed: (from, to) => `Between ${from} and ${to} the app was closed.`,
    unseen: (from, to) => `Between ${from} and ${to} nothing was recorded: the computer was asleep or the app stopped suddenly.`,
    off: (from, to) => `Between ${from} and ${to} the record was off.`,
    damaged: "Part of the record of this day cannot be read.",
    notRead: "The record of this day cannot be read.",
    notWritten: "The record is not being written. There may be no room on the disk, or no permission to write in the data folder.",
    whose: `The hours are those of the sessions, not yours: from your message to the end of the turn. Whether the work is good and what it was about, the app does not know.`,
    empty: `The app saw no work on this day.`,

    waiting: (n) => `Waiting for you now: ${n}`,
    see: "See them",

    noProject: "removed project",
    noSession: "removed session",
    shut: "closed",
    atLeastOne: (long) => `at least one session worked for ${long}`,
    turns: (n) => count(n, "turn", "turns"),
    underWay: "the turn is still going on",
    notOver: "one turn did not end on this day",
    failed: (n) => `${n} with an error`,
    stopped: (n) => `${n} stopped by you`,
    broken: (n) => `${n} interrupted`,
    waited: (long) => `needed you for ${long}`,
    open: (long) => `open for ${long}; what it did is not known`,

    accepted: "Accepted",
    task: (number, name) => `task ${number} “${name}”`,

    files: (n, more) =>
      `${more ? "at least " : ""}${n === 1 ? "1 changed file, touched today and not committed" : `${count(n, "", "changed files")}, touched today and not committed`}`,
    commits: (n) => count(n, "commit today", "commits today"),
    commitsThen: (n) => count(n, "commit on this day", "commits on this day"),
    whoseChanges: "Who made them is not known.",
    changes: "Changes",
    asking: "Asking Git…",
    noGit: "Git was not found on this computer, so it is not known which files were changed.",
    noRepository: "It is not in Git, so it is not known which files were changed.",
    gitSilent: "Git did not answer for this project.",

    kept: "When exactly each session worked is kept for 14 days, and how many hours and tokens for 31 days. Only on this computer, without names and without text.",
    recordOff: "The days are not recorded.",
    switchOff: "Do not record the days",
    switchOn: "Record the days",
    erase: "Delete the record",
    eraseSure: "Delete the record of all days, today as well? It cannot be restored.",
    eraseYes: "Delete",
    cancel: "Cancel",
    erased: "The record is deleted.",
    notDone: "It did not work. Try again.",

    storyTitle: "A summary of the day",
    storyAbout: "Nothing is sent from here. The text is put in the session’s field; you read it and press Enter.",
    storyLeaves: "The names of the projects, the sessions and the tasks go to the chosen session. Its limit is used.",
    storyTo: "Session",
    storyAll: "All projects",
    storyText: "The text",
    storyPut: "Put it in the field",
    storyNoOne: "No session is running that could take it. Start one and try again.",
    ask: "Write a short summary of the day from the data below: what was done, what is left and what is waiting for me. Add nothing that is not in the data or in the project folder. Where something is not known, say so. Do not change files.",
  },
);
