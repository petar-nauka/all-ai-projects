import { count, inBoth, language, NAME } from "../../../words/both.ts";
import type { End, How, Past, Permission, Piece, Wanted } from "./bridge";

// Every word that is not the library's own, in both languages. The three answers are those of question.rs there.
export const W = inBoth(
  {
    once: "Само този път",
    untilTheEnd: "До края на сесията",
    no: "Не",
    forServer: "Дай му ключа",
    withoutServer: "Без този сървър",
    without: "Ключът важи за този сървър, докато сесията върви. Без него сесията пак работи, но сървърът не тръгва.",
    fold: "Свий",
    unfold: "Отвори",
    next: "Следващият",
    command: "Ще се пусне",
    toTheEnd: "Прочети командата докрай. Тогава ще можеш да разрешиш.",

    which: "Коя команда",
    stop: "Спри",
    takeBack: "Отнеми разрешението",
    again: "Нека пита пак",
    read: "Разбрах",

    page: "Ползване на тайните",
    what: "Коя сесия с коя тайна е работила. Стойност не се записва никога.",
    loading: "Чета списъка…",
    empty: "Още никоя сесия не е искала тайна.",
    older: "Покажи по-старите",
    retry: "Опитай пак",
    notRead: "Списъкът не може да се прочете.",
    now: "Какво е разрешено и отказано сега",
    howTitle: "Какво се казва на сесията при старта ѝ",
    howText: "Програмата сама казва на всяка нова сесия с Claude Code, Codex или OpenCode какво има за нея: имената, адресите и бележките на тайните, MCP сървърите и помощниците, ако са включени. На друг модел казва и как да поиска имената в .env, без стойностите. Текстът е на английски, защото го чете моделът. Нищо не се пише в папката на проекта. Ред, който си слагал в CLAUDE.md или AGENTS.md, вече не е нужен.",
    howLater: "Разговор, започнат по-рано, може да не знае за нова тайна. Тогава кажи на сесията да пусне „desk-secret list“.",
    whoCan: "Тайна може да поиска само сесия с Claude Code, Codex или OpenCode. Обикновеният терминал не може.",
    whose: "Сесия",
    toldNothing: "На тази сесия не се казва нищо: тя още не може да иска тайна.",

    /** What the panel puts together. */
    said: {
      place: (project: string) => `Проект „${project}“, папка`,
      others: (questions: string) => `още ${questions}`,
      question: "въпрос чака",
      questions: "въпроса чакат",
      left: (minutes: string) => `Без отговор след ${minutes} мин. сесията получава отказ.`,
      lastMinute: "Без отговор до минута сесията получава отказ.",
      until: (many: boolean): string => `„До края на сесията“: сесията ще ползва ${many ? "тези тайни" : "тази тайна"} и в други команди, без да пита.`,
      wait: (n: string) => `Чакат ${n} въпроса.`,
      waits: "Чака отговора ти.",
      name: (name: string) => `„${name}“`,
      and: " и ",
      mixedMany: (words: string) => `В ${words} има букви от две азбуки. Думите може да не са тези, на които приличат.`,
      mixed: (word: string) => `В „${word}“ има букви от две азбуки. Думата може да не е тази, на която прилича.`,
      since: (hour: string) => `от ${hour}`,
      today: "днес",
      yesterday: "вчера",
      underSecond: "за по-малко от секунда.",
      seconds: (n: string) => `за ${n} сек.`,
      minutes: (n: string) => `за ${n} мин.`,
      hours: (n: string, minutes: string) => `за ${n} ч. и ${minutes} мин.`,
      done: (time: string) => `Завърши ${time}`,
      failed: (code: number, time: string) => `Завърши с грешка (код ${code}) ${time}`,
      notStarted: (why: string) => `Не е пусната: ${why}.`,
      used: (session: string, project: string) => `сесия „${session}“, проект „${project}“`,
      permission: (session: string, name: string) => `Сесия „${session}“ ползва „${name}“, без да пита.`,
    },
    stopped: {
      stopped_by_user: "Спряна от теб.",
      session_over: "Спряна, защото сесията приключи.",
      asker_gone: "Спряна, защото сесията се отказа от нея.",
      window_closed: `Спряна, защото ${NAME} се затвори.`,
      server_changed: "Спряна, защото MCP сървърът или ключът му е променен или махнат.",
    },
    end: {
      runs: "Върви сега.",
      saidNo: "Ти отказа. Не е пусната.",
      nobodyAnswered: "Без отговор. Не е пусната.",
      unknown: `Не се знае как е свършила: ${NAME} е бил прекъснат.`,
    },
    allowed: {
      once: "Разреши само този път.",
      until_the_end: "Разреши до края на сесията.",
      earlier: "Без въпрос: вече беше разрешено до края на сесията.",
      server: "За MCP сървър, който си разрешил.",
    },
  },
  {
    once: "Only this time",
    untilTheEnd: "Until the end of the session",
    no: "No",
    forServer: "Give it the key",
    withoutServer: "Without this server",
    without: "The key is for this server while the session runs. Without it the session still works, but the server does not start.",
    fold: "Collapse",
    unfold: "Open",
    next: "Next one",
    command: "What will run",
    toTheEnd: "Read the command to the end. Then you will be able to allow it.",

    which: "Which command",
    stop: "Stop",
    takeBack: "Take the permission back",
    again: "Let it ask again",
    read: "OK",

    page: "Use of the secrets",
    what: "Which session worked with which secret. A value is never written down.",
    loading: "Reading the list…",
    empty: "No session has asked for a secret yet.",
    older: "Show the older ones",
    retry: "Try again",
    notRead: "The list cannot be read.",
    now: "What is allowed and refused now",
    howTitle: "What a session is told at its start",
    howText: "The app itself tells each new session with Claude Code, Codex or OpenCode what there is for it: the names, addresses and notes of the secrets, the MCP servers, and the helpers if they are on. Another model is also told how to ask for the names in .env, without the values. The text is in English, because the model reads it. Nothing is written in the project folder. A line that you have put in CLAUDE.md or AGENTS.md is no longer needed.",
    howLater: "A conversation that began earlier may not know about a new secret. Then tell the session to run “desk-secret list”.",
    whoCan: "Only a session with Claude Code, Codex or OpenCode can ask for a secret. A plain terminal cannot.",
    whose: "Session",
    toldNothing: "This session is told nothing: it cannot ask for a secret yet.",

    said: {
      place: (project) => `Project “${project}”, folder`,
      others: (questions) => `${questions}`,
      question: "more question is waiting",
      questions: "more questions are waiting",
      left: (minutes) => `If you do not answer, the session is refused in ${minutes} min.`,
      lastMinute: "If you do not answer, the session is refused within a minute.",
      until: (many) => `“Until the end of the session”: the session will use ${many ? "these secrets" : "this secret"} in other commands too, without asking.`,
      wait: (n) => `${n} questions are waiting.`,
      waits: "It is waiting for your answer.",
      name: (name) => `“${name}”`,
      and: " and ",
      mixedMany: (words) => `${words} have letters from two alphabets. They may not be the words they look like.`,
      mixed: (word) => `“${word}” has letters from two alphabets. It may not be the word it looks like.`,
      since: (hour) => `since ${hour}`,
      today: "today",
      yesterday: "yesterday",
      underSecond: "in less than a second.",
      seconds: (n) => `in ${n} s.`,
      minutes: (n) => `in ${n} min.`,
      hours: (n, minutes) => `in ${n} h ${minutes} min.`,
      done: (time) => `Finished ${time}`,
      failed: (code, time) => `Ended with an error (code ${code}) ${time}`,
      notStarted: (why) => `Not started: ${why}.`,
      used: (session, project) => `session “${session}”, project “${project}”`,
      permission: (session, name) => `Session “${session}” uses “${name}” without asking.`,
    },
    stopped: {
      stopped_by_user: "Stopped by you.",
      session_over: "Stopped, because the session ended.",
      asker_gone: "Stopped, because the session cancelled it.",
      window_closed: `Stopped, because the app was closed.`,
      server_changed: "Stopped, because the MCP server or its key was changed or removed.",
    },
    end: {
      runs: "It is running now.",
      saidNo: "You refused. It was not started.",
      nobodyAnswered: "No answer. It was not started.",
      unknown: `It is not known how it ended: the app was interrupted.`,
    },
    allowed: {
      once: "You allowed it only this time.",
      until_the_end: "You allowed it until the end of the session.",
      earlier: "Without a question: it was already allowed until the end of the session.",
      server: "For an MCP server that you have allowed.",
    },
  },
);

export const placeWords = (project: string) => W.said.place(project);
export const othersWords = (others: number) => (others ? W.said.others(count(others, W.said.question, W.said.questions)) : "");
export const leftWords = (ms: number) => {
  const minutes = Math.ceil(ms / 60_000);
  return minutes > 1 ? W.said.left(`${minutes}`) : W.said.lastMinute;
};
export const untilWords = (secrets: Wanted[]) => W.said.until(secrets.length > 1);
/** What a reader of the screen says once for each question. */
export const aloud = (title: string, waiting: number) => `${title}. ${waiting > 1 ? W.said.wait(`${waiting}`) : W.said.waits}`;

/** The words with letters of two alphabets, each once. */
export const mixedIn = (command: Piece[][]) => [...new Set(command.flat().filter((piece) => piece.mixed).map((piece) => piece.text))];
export const mixedWords = (words: string[]) => (words.length > 1 ? W.said.mixedMany(namesWords(words)) : W.said.mixed(words[0] ?? ""));

/** The English is that of Britain. */
const formsIn = (place: string) => ({
  day: new Intl.DateTimeFormat(place, { day: "numeric", month: "long", year: "numeric" }),
  hour: new Intl.DateTimeFormat(place, { hour: "2-digit", minute: "2-digit" }),
});
const FORMS = { bg: formsIn("bg-BG"), en: formsIn("en-GB") };
export const hour = (ms: number) => FORMS[language()].hour.format(ms).replace(/\s*ч\.$/, "");
export const sinceWords = (ms: number) => W.said.since(hour(ms));
/** Today and yesterday by their names. */
export function when(ms: number, now = Date.now()) {
  const day = (of: number, back = 0) => {
    const it = new Date(of);
    return new Date(it.getFullYear(), it.getMonth(), it.getDate() - back).getTime();
  };
  const name = day(ms) === day(now) ? W.said.today : day(ms) === day(now, 1) ? W.said.yesterday : FORMS[language()].day.format(ms).replace(/\s*г\.$/, "");
  return `${name}, ${hour(ms)}`;
}

const lasted = (seconds: number) => {
  const minutes = Math.floor(seconds / 60);
  if (seconds < 1) return W.said.underSecond;
  if (minutes < 1) return W.said.seconds(`${seconds}`);
  return minutes < 60 ? W.said.minutes(`${minutes}`) : W.said.hours(`${Math.floor(minutes / 60)}`, `${minutes % 60}`);
};
export const endedWords = (how: How, seconds: number) => {
  if (typeof how === "string") return W.stopped[how];
  return how.exit === 0 ? W.said.done(lasted(seconds)) : W.said.failed(how.exit, lasted(seconds));
};
export const endWords = (end: End) => {
  if (typeof end === "string") return W.end[end];
  if ("notStarted" in end) return W.said.notStarted(end.notStarted);
  return endedWords(end.ended.how, end.ended.seconds);
};
export const allowedWords = (allowed: Past["allowed"]) => (allowed ? W.allowed[allowed] : "");

export const namesWords = (names: string[]) => names.map((name) => W.said.name(name)).join(", ");
/** The same in a sentence, as the library says it in a question. */
export const andWords = (names: string[]) => [names.slice(0, -1), names.slice(-1)].filter((some) => some.length).map(namesWords).join(W.said.and);
export const usedWords = ({ session, project }: Past) => W.said.used(session, project);
export const permissionWords = ({ sessionName, name }: Permission) => W.said.permission(sessionName, name);
/** One line for the list: the name of the program without its folder, then the arguments. */
export const shortCommand = ([program = "", ...rest]: string[]) => [program.split(/[\\/]/).at(-1), ...rest.map((one) => (/\s/.test(one) ? `"${one}"` : one))].join(" ").replace(/\s+/g, " ");
/** What was written down has no marks. */
export const plainPieces = (command: string[]): Piece[][] => command.map((text) => [{ text: text.replace(/\r?\n/g, "⏎"), mixed: false }]);
export const troubleWords = (why: unknown) => (why instanceof Error ? why.message : String(why));
