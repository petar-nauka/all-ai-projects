// Every word of „Колко струва“, in both languages, and how its numbers are said.
import { count, inBoth, language, number } from "../../../../words/both.ts";

const PLACE = { bg: "bg", en: "en-GB" } as const;

export const C = inBoth(
  {
    title: "Колко струва",
    about: "Колко е работено по всеки проект, с колко сесии, токени и пари.",
    days: (n: number) => `${n} дни`,
    period: "За колко дни",
    copy: "Копирай",
    copied: "Копирано е като таблица. Постави го в Excel или друга таблица.",
    notCopied: "Не може да се копира.",
    notRead: (why: string) => `Не може да се прочете. ${why}`,
    empty: "През тези дни няма записана работа.",

    all: "Всички проекти",
    noProject: "премахнат проект",
    noAccount: "премахната сесия",
    helpers: "Помощници",
    byWindows: "входът в Windows",

    project: "Проект",
    time: "Работено",
    sessions: "Сесии",
    tokens: "Токени",
    money: "Пари",
    none: "няма",
    notKnown: "не се знае",
    atLeast: (what: string) => `поне ${what}`,
    hours: (n: number) => `${number(n)} ч`,
    minutes: (n: number) => `${n} мин`,
    underOne: "под минута",
    sessionsOf: (n: number) => count(n, "сесия", "сесии"),
    together: (long: string) => `общо ${long}`,
    turns: (n: number) => count(n, "ход", "хода"),
    subscriptions: "по абонамент",
    others: (tokens: string) => `други модели: ${tokens}, с повторените`,
    free: "безплатно",
    most: (money: string) => `и още най-много ${money}`,

    sent: (tokens: string) => `изпратени ${tokens}`,
    whole: (tokens: string) => `изпратени ${tokens}, с повторените`,
    answered: (tokens: string) => `отговорени ${tokens}`,
    cached: (tokens: string) => `повторени от паметта ${tokens}`,
    unknown: (n: number) => count(n, "въпрос без брой", "въпроса без брой"),
    before: "Преди броенето",
    beforeAbout: "Похарчено е преди програмата да започне да брои. Не се знае кога, затова не е в сумите.",

    since: (hours: string, tokens: string) => `Часовете се броят от ${hours}, а токените и парите от ${tokens}.`,
    sinceTokens: (tokens: string) => `Токените и парите се броят от ${tokens}.`,
    noHours: "Часове още не са записани.",
    whose: "Часовете са на сесиите, не твои. Две сесии едновременно в един проект се броят веднъж в „Работено“, а в „общо“ всяка за себе си. Работа по два проекта едновременно се брои и на двата.",
    said: "Токените са по думите на Claude Code и Codex. Терминалите не ги казват, затова там пише „поне“ или „не се знае“.",
    repeated: "Другите модели получават целия разговор отново на всяка стъпка, затова числото им не се сравнява с другото.",
    noBill: "Парите се смятат от броя токени, който услугата дава. Не е сметка за плащане. За абонаментите пари не се смятат.",
    helpersOut: "Помощниците на Codex в отделни разговори не се броят.",

    recordOff: "Дните не се записват, затова няма нови часове. Включва се от „Денят“.",
    countsOff: "Токените и парите не се броят.",
    switchOff: "Не брой токените и парите",
    switchOn: "Брой токените и парите",
    erase: "Изтрий токените и парите",
    eraseSure: "Да се изтрият ли преброените токени и пари за всички дни и проекти? Не може да се върне. Часовете се трият от „Денят“.",
    eraseYes: "Изтрий",
    cancel: "Откажи",
    erased: "Изтрити са.",
    notDone: (why: string) => `Не се получи. ${why}`,
    kept: "Пазят се 31 дни, само на този компютър: числа, без имена на проекти и без текст.",
    trouble: {
      newer: "Записано е от по-нова версия на програмата. Тук не се чете и не се променя.",
      damaged: "Записаното не се четеше и е оставено настрана. Броенето започна отначало.",
      notRead: (why: string) => `Записаното не може да се прочете. ${why}`,
      notWritten: (why: string) => `Новото не може да се запише. ${why}`,
    },

    table: {
      row: "Ред",
      rows: { all: "всички", project: "проект", account: "акаунт", model: "модел", before: "преди броенето" },
      account: "Акаунт",
      program: "Програма",
      platform: "Платформа",
      model: "Модел",
      from: "От",
      to: "До",
      hours: "Часове",
      sessions: "Сесии",
      together: "Часове на сесиите",
      turns: "Ходове",
      sent: "Изпратени",
      whole: "Изпратени с повторените",
      answered: "Отговорени",
      cached: "Повторени от паметта",
      money: "Долари",
      most: "Още най-много долари",
      unsure: "Не се знае",
    },
    unsure: { time: "часовете са поне", tokens: "токените са поне", money: "парите са поне" },
  },
  {
    title: "What it costs",
    about: "How much each project was worked on, with how many sessions, tokens and money.",
    days: (n: number) => `${n} days`,
    period: "For how many days",
    copy: "Copy",
    copied: "Copied as a table. Paste it into Excel or another sheet.",
    notCopied: "It cannot be copied.",
    notRead: (why: string) => `It cannot be read. ${why}`,
    empty: "No work was recorded in these days.",

    all: "All projects",
    noProject: "a removed project",
    noAccount: "a removed session",
    helpers: "Helpers",
    byWindows: "the login in Windows",

    project: "Project",
    time: "Worked",
    sessions: "Sessions",
    tokens: "Tokens",
    money: "Money",
    none: "none",
    notKnown: "not known",
    atLeast: (what: string) => `at least ${what}`,
    hours: (n: number) => `${number(n)} h`,
    minutes: (n: number) => `${n} min`,
    underOne: "under a minute",
    sessionsOf: (n: number) => count(n, "session", "sessions"),
    together: (long: string) => `${long} in all`,
    turns: (n: number) => count(n, "turn", "turns"),
    subscriptions: "by subscription",
    others: (tokens: string) => `other models: ${tokens}, with the repeated`,
    free: "free",
    most: (money: string) => `and at most another ${money}`,

    sent: (tokens: string) => `sent ${tokens}`,
    whole: (tokens: string) => `sent ${tokens}, with the repeated`,
    answered: (tokens: string) => `answered ${tokens}`,
    cached: (tokens: string) => `repeated from memory ${tokens}`,
    unknown: (n: number) => count(n, "question without a count", "questions without a count"),
    before: "Before the counting",
    beforeAbout: "This was spent before the app began to count. It is not known when, so it is not in the sums.",

    since: (hours: string, tokens: string) => `The hours are counted from ${hours}, and the tokens and the money from ${tokens}.`,
    sinceTokens: (tokens: string) => `The tokens and the money are counted from ${tokens}.`,
    noHours: "No hours are recorded yet.",
    whose: "The hours are those of the sessions, not yours. Two sessions at the same time in one project count once in “Worked”, and each for itself in the hours “in all”. Work on two projects at the same time counts for both.",
    said: "The tokens are what Claude Code and Codex report. Terminals do not report them, so it says “at least” or “not known” there.",
    repeated: "Other models get the whole conversation again at each step, so their number is not to be compared with the other one.",
    noBill: "The money is worked out from the number of tokens that the service gives. It is not a bill. For the subscriptions no money is worked out.",
    helpersOut: "The helpers of Codex in conversations of their own are not counted.",

    recordOff: "The days are not recorded, so there are no new hours. This is turned on in “Day”.",
    countsOff: "The tokens and the money are not counted.",
    switchOff: "Do not count the tokens and the money",
    switchOn: "Count the tokens and the money",
    erase: "Delete the tokens and the money",
    eraseSure: "Delete the counted tokens and money of all days and projects? They cannot be restored. The hours are deleted in “Day”.",
    eraseYes: "Delete",
    cancel: "Cancel",
    erased: "They are deleted.",
    notDone: (why: string) => `It did not work. ${why}`,
    kept: "Kept for 31 days, only on this computer: numbers, no names of projects and no text.",
    trouble: {
      newer: "This was written by a later version of the app. It is not read or changed here.",
      damaged: "What was written could not be read and was put aside. The counting has begun anew.",
      notRead: (why: string) => `What was written cannot be read. ${why}`,
      notWritten: (why: string) => `What is new cannot be written. ${why}`,
    },

    table: {
      row: "Row",
      rows: { all: "all", project: "project", account: "account", model: "model", before: "before the counting" },
      account: "Account",
      program: "Program",
      platform: "Platform",
      model: "Model",
      from: "From",
      to: "To",
      hours: "Hours",
      sessions: "Sessions",
      together: "Hours of the sessions",
      turns: "Turns",
      sent: "Sent",
      whole: "Sent with the repeated",
      answered: "Answered",
      cached: "Repeated from memory",
      money: "Dollars",
      most: "At most another, dollars",
      unsure: "Not known",
    },
    unsure: { time: "the hours are at least", tokens: "the tokens are at least", money: "the money is at least" },
  },
);

/** „41 ч 5 мин“. What is under a minute is not nothing. */
export function longWords(time: number): string {
  const minutes = Math.floor(time / 60_000);
  if (!minutes) return time > 0 ? C.underOne : C.minutes(0);
  const [hours, rest] = [Math.floor(minutes / 60), minutes % 60];
  return [hours && C.hours(hours), rest && C.minutes(rest)].filter(Boolean).join(" ");
}

/** „2,9 млн.“, in English “2.9M”. */
export const tokenWords = (n: number) =>
  new Intl.NumberFormat(PLACE[language()], { notation: "compact", maximumFractionDigits: 1 }).format(n);

/** From billionths of a dollar. What is under a cent keeps four digits, and no cost becomes 0. */
export function moneyWords(billionths: number): string {
  const sum = billionths / 1e9;
  const digits = sum > 0 && sum < 0.01 ? 4 : 2;
  const text = (sum > 0 ? Math.max(sum, 0.0001) : 0).toFixed(digits);
  return language() === "bg" ? `${text.replace(".", ",")} $` : `$${text}`;
}

export const dateWords = (date: string) => {
  const [year, month, day] = date.split("-").map(Number);
  return new Intl.DateTimeFormat(PLACE[language()], { day: "numeric", month: "long" }).format(new Date(year!, month! - 1, day!));
};
