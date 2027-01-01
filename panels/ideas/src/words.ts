// Every text of the ideas, in both languages.
import { count, inBoth, language, NAME } from "../../../words/both.ts";
import type { Fault, Why } from "./ideas.svelte.ts";

export const W = inBoth(
  {
    page: "Идеи",
    add: "Нова идея",
    all: "Всички",
    none: "Без проект",
    show: "Кои идеи да се виждат",
    text: "Идеята",
    forWhom: "За",
    hint: "Enter запазва · Shift+Enter нов ред · Esc затваря",
    saved: "Идеята е запазена.",
    savedFor: (project: string) => `Идеята е запазена за „${project}“.`,
    see: "Виж идеите",
    empty: "Още няма идеи.",
    emptyKey: (key: string) => `Още няма идеи. Запиши първата с ${key}, откъдето и да си в програмата.`,
    emptyHere: "Още няма идеи за този проект.",
    onlyHere: `Пазят се само в ${NAME}.`,
    toFile: "Пази ги във файл на проекта…",
    openFile: "Отвори файла",
    stop: "Спри да ги пазиш там",
    reading: "Чета файла…",
    other: "Във файла има и друг текст. Виж го с „Отвори файла“.",
    notRead: (why: string) => `Файлът не може да се прочете: ${why}.`,
    waits: (n: number, why: string) => `${count(n, "идея не влезе", "идеи не влязоха")} във файла${why ? `: ${why}` : ""}.`,
    again: "Опитай пак",
    toSession: "Дай на сесия…",
    toTask: "Направи задача…",
    change: "Промени",
    save: "Запази",
    cancel: "Откажи",
    remove: "Махни",
    undo: "Върни",
    removed: "Идеята е махната.",
    move: "Премести в проект…",
    noSessions: (project: string) => `В „${project}“ няма пусната сесия, която да я вземе.`,
    noSessionsAtAll: "Няма пусната сесия, която да я вземе.",
    given: (session: string) => `Беше сложена в полето на „${session}“. Дали си я изпратил, тук не се знае.`,
    removeGiven: "Махни я от идеите",
    aside: "Започни нов файл",
    asideHint: "Повреденият остава цял в папката с данните, под друго име.",

    fileTitle: (project: string) => `Файл за идеите на „${project}“`,
    fresh: "Нов файл",
    name: "Име на новия файл",
    first: "идеи.md",
    existing: "Съществуващ",
    choose: "Избери…",
    chooseTitle: "Избери файл за идеите",
    adds: `${NAME} добавя само в края на файла. Написаното от теб или от друг не се променя.`,
    partOf: "Файлът е част от проекта: влиза в Git и във файла от „Запази проекта…“. Не пиши в него пароли и ключове.",
    keepThere: "Пази ги там",
    today: (time: string) => `днес ${time}`,
  },
  {
    page: "Ideas",
    add: "New idea",
    all: "All",
    none: "No project",
    show: "Which ideas to show",
    text: "The idea",
    forWhom: "For",
    hint: "Enter saves · Shift+Enter new line · Esc closes",
    saved: "The idea is saved.",
    savedFor: (project) => `The idea is saved for “${project}”.`,
    see: "See the ideas",
    empty: "No ideas yet.",
    emptyKey: (key) => `No ideas yet. Write the first one with ${key}, wherever you are in the program.`,
    emptyHere: "No ideas for this project yet.",
    onlyHere: `They are kept only in the app.`,
    toFile: "Keep them in a file of the project…",
    openFile: "Open file",
    stop: "Stop keeping them there",
    reading: "Reading the file…",
    other: "The file has other text too. See it with “Open file”.",
    notRead: (why) => `The file cannot be read: ${why}.`,
    waits: (n, why) => `${count(n, "idea", "ideas")} did not get into the file${why ? `: ${why}` : ""}.`,
    again: "Try again",
    toSession: "Give to a session…",
    toTask: "Make a task…",
    change: "Change",
    save: "Save",
    cancel: "Cancel",
    remove: "Remove",
    undo: "Undo",
    removed: "The idea is removed.",
    move: "Move to a project…",
    noSessions: (project) => `No session is running in “${project}” that could take it.`,
    noSessionsAtAll: "No session is running that could take it.",
    given: (session) => `It was put in the field of “${session}”. Whether you sent it is not known here.`,
    removeGiven: "Remove it from the ideas",
    aside: "Start a new file",
    asideHint: "The damaged one stays whole in the data folder, under another name.",

    fileTitle: (project) => `A file for the ideas of “${project}”`,
    fresh: "New file",
    name: "Name of the new file",
    first: "ideas.md",
    existing: "Existing",
    choose: "Choose…",
    chooseTitle: "Choose a file for the ideas",
    adds: `The app only adds at the end of the file. What you or others wrote is not changed.`,
    partOf: "The file is part of the project: it goes into Git and into the file made by “Save project…”. Do not write passwords or keys in it.",
    keepThere: "Keep them there",
    today: (time) => `today ${time}`,
  },
);

/** Why a file does not take the ideas. They stand after a colon. */
export const WHY = inBoth(
  {
    "no-right": "няма право за запис",
    gone: "файлът или папката ги няма",
    unsaved: "файлът е отворен тук с незаписани промени",
    "not-text": "не е обикновен текст (UTF-8)",
    "too-large": "по-голям е от 1 MB",
    "disk-full": "дискът е пълен",
    busy: "друга програма го държи или го променя в момента",
    "not-markdown": "трябва да е файл .md",
    "bad-name": "името не може да се ползва или файлът е извън папката на проекта",
    taken: "вече има файл с това име",
    other: "Windows отказа",
  },
  {
    "no-right": "no permission to write",
    gone: "the file or the folder is gone",
    unsaved: "the file is open here with unsaved changes",
    "not-text": "it is not plain text (UTF-8)",
    "too-large": "it is larger than 1 MB",
    "disk-full": "the disk is full",
    busy: "another program is using it or changing it now",
    "not-markdown": "it has to be a .md file",
    "bad-name": "the name cannot be used, or the file is outside the project folder",
    taken: "there is already a file with this name",
    other: "Windows refused",
  },
);

export const F = inBoth(
  {
    empty: "Напиши нещо.",
    "too-long": "Идеята е твърде дълга: най-много 10 000 знака.",
    "too-many": `В ${NAME} има вече 2000 идеи. Махни някои или ги пази във файл на проекта.`,
    "bad-hour": "Часът на компютъра не може да се прочете.",
    changed: "Тази идея вече е променена. Отвори страницата наново.",
    changedInFile: "Тази идея вече е променена във файла. Махни я там.",
    damaged: "Файлът, в който програмата пази идеите, е повреден. Нищо не се записва върху него.",
    newer: `Идеите са записани от по-нова версия на ${NAME}. Тази не ги променя.`,
    disk: (said: string) => `Windows отказа: ${said}`,
    file: (why: string) => `Не стана: ${why}.`,
    taken: "Вече има файл с това име. Избери друго име, или него самия от „Съществуващ“.",
    unknown: "Не стана.",
  },
  {
    empty: "Write something.",
    "too-long": "The idea is too long: 10,000 characters at most.",
    "too-many": `There are already 2,000 ideas in the app. Remove some, or keep them in a file of the project.`,
    "bad-hour": "The clock of the computer cannot be read.",
    changed: "This idea has been changed. Open the page again.",
    changedInFile: "This idea has been changed in the file. Remove it there.",
    damaged: "The file in which the program keeps the ideas is damaged. Nothing is written over it.",
    newer: `The ideas were written by a newer version of the app. This one does not change them.`,
    disk: (said) => `Windows refused: ${said}`,
    file: (why) => `It was not done: ${why}.`,
    taken: "There is already a file with this name. Choose another name, or that file under “Existing”.",
    unknown: "It was not done.",
  },
);

export const whyWords = (why: Why | null) => (why ? WHY[why] : "");

/** What was not done, a sentence. Something else than a fault of the program comes as it is. */
export function faultWords(fault: unknown): string {
  if (typeof fault === "string") return fault;
  if (fault instanceof Error) return fault.message;
  const one = fault as Fault;
  if (one?.kind === "disk") return F.disk(one.said);
  if (one?.kind === "file") return one.why === "taken" ? F.taken : F.file(whyWords(one.why));
  return one?.kind && one.kind in F ? F[one.kind] : F.unknown;
}

/** The hour as it stands in a file, by the clock of the user. */
export function hourOf(now: Date): string {
  const two = (n: number) => `${n}`.padStart(2, "0");
  return `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())} ${two(now.getHours())}:${two(now.getMinutes())}`;
}

/** The same for a person: short today, without the year in this one. */
export function hourWords(at: string, now: Date): string {
  const [day, time] = at.split(" ") as [string, string];
  if (hourOf(now).startsWith(day)) return W.today(time);
  const [year, month, date] = day.split("-").map(Number) as [number, number, number];
  const place = language() === "bg" ? "bg" : "en-GB";
  const other = year === now.getFullYear() ? {} : ({ year: "numeric" } as const);
  return `${new Intl.DateTimeFormat(place, { day: "numeric", month: "short", ...other }).format(new Date(year, month - 1, date))} ${time}`;
}
