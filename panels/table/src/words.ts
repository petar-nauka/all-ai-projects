// Every word of the panel, in both languages. What is written into a table is in crates/desk-table/src/words.rs.
import { inBoth, number } from "../../../words/both.ts";
import type { Session, Strayed, Trouble, View } from "./bridge";

/** What a session does now: it works, it waits for an answer of the user's (a permission or a
 * question), it is not started, or it is free. */
export type Stand = "works" | "waits" | "off" | "free";

export const W = inBoth(
  {
    tables: "Маси",
    none: "Още няма маси. На една маса няколко сесии мислят в един файл върху един твой въпрос, една след друга. Кой пише и кога решаваш ти.",
    make: "Нова маса",
    where: "Файлът е",
    closed: "затворена",
    waits: "чака се ход",
    question: "Въпросът",
    questionHint: "Напиши го така, че да се разбира без разговора ти досега.",
    who: "Кой сяда на масата",
    whoHint: "Поне две сесии на проекта. Тук нищо не се пуска: сесията работи в своя раздел.",
    fewSessions: "В този проект няма две сесии. Пусни ги и се върни тук.",
    name: "Как да пише за теб",
    nameHint: "Под това име стоят твоите редове на масата, и сесиите го четат. Важи за новите маси: всяка друга остава с името, с което е започната.",
    begin: "Сложи масата",
    cancel: "Откажи",
    back: "Всички маси",
    readOnly: "не пише във файлове",
    makerUnknown: "неизвестен производител",

    makersFirst: "На тази маса има модели на различни производители, а в този проект това не е разрешено.",
    makersAsk: "Реши…",
    makersTitle: "Да четат ли двама производители едни и същи думи?",
    makers: (makers: string) =>
      `На тази маса сядат модели на ${makers}. Всичко, което се напише на нея, се чете от всяко място. Значи думите от единия модел, твоите редове и каквото е цитирано от проекта отиват и при другия производител.`,
    andLast: (before: string, last: string) => `${before} и ${last}`,
    makersYes: "Да, в този проект може",
    makersNo: "Не",
    makersKept: "Изборът се пази за този проект. Можеш да го изключиш по всяко време: тогава на такава маса не се дава ход.",
    makersOff: "Изключи",
    allowedNow: "Ти разреши: в този проект модели на различни производители четат една маса.",

    give: "Дай ход…",
    giveTitle: (turn: number, name: string) => `Ход ${turn} · ${name}`,
    giveNow: "Подай хода",
    giveAgain: "Подай пак",
    giveHint: "Текстът се поставя в сесията и не се изпраща. Ти натискаш Enter там.",
    exact: "Ще се подаде точно този текст:",
    note: "Бележка за този ход (по желание)",
    notHanded: (why: string) => `Заглавието на хода е записано, но текстът не е поставен: ${why}`,
    news: (signs: string) => `Сложи в текста и новото от последния му ход (${signs} знака)`,
    marksHint: "Отбелязаното в текста може да не бъде прието просто като думи. Нищо не е променено: текстът отива точно така.",
    signTitle: "Знак, който не се вижда или обръща посоката на буквите",
    signsHint: "С ⟨U+…⟩ са показани знаци, които не се виждат или обръщат посоката на буквите.",

    answerFirst: "Сесията чака твой отговор. Първо ѝ отговори: текст, поставен сега, може да мине за него.",
    startFirst: "Сесията не е пусната. Пусни я и се върни за хода.",
    worksNow: "Сесията работи. Текстът ще стои на реда ѝ, докато свърши.",
    asksNow: "Сесията чака твой отговор, преди да продължи с хода.",

    keptUnread: (why: string) => `Къде беше и какво беше написал тук не можа да се прочете. Нищо не е записано върху него. ${why}`,
    notKept: (why: string) => `Написаното тук и недадено на масата не се пази след затваряне. ${why}`,

    seeText: "Виж текста пак…",
    take: "Вземи написаното",
    takeHint: "Частта няма ред за край. Вземи я, ако е цяла.",
    stop: "Прекрати хода",
    go: "Към сесията",
    answer: "Сложи отговора…",
    answerTitle: "Отговорът на тази сесия",
    answerHint: "Тази сесия не може да пише във файла. Това ще се запише под нейното заглавие, точно както стои тук.",
    answerTalk: "Последният отговор в разговора ѝ. Виж дали е за този ход. Ще се запише под нейното заглавие, точно както стои тук.",
    answerStill: "Сесията още пише. Изчакай отговора ѝ.",
    answerNone: "Отговорът ѝ още не е тук. Копирай го от сесията и го постави.",
    answerNow: "Запиши на масата",

    strayedSeen: "Видях го, остава така",
    strayedHint: "Нищо не е върнато назад. Ако нещо трябва да се поправи, поправи го във файла.",
    strayedMark: "в този ход е променено и друго",
    show: "Покажи",

    sit: "Избери сесия за мястото",
    gone: "Сесията е затворена",
    own: "Твой ред на масата",
    ownNow: "Запиши",
    close: "Затвори масата…",
    closeTitle: "Затваряне на масата",
    closeHint: "След това на нея не се дава ход. Файлът остава в проекта. С обобщението можеш да започнеш нова маса.",
    summary: "Обобщение (по желание)",
    closeNow: "Затвори масата",
    closedNow: "Масата е затворена. На нея повече не се дава ход.",
    new: "ново",
    rest: "Правила и места",

    noName: "сесия без име",
    turns: (n: number) => (n === 1 ? "1 ход" : `${n} хода`),
    size: (signs: string, pages: number) =>
      `${signs} знака, около ${pages === 1 ? "1 страница" : `${pages} страници`}. При всеки ход сесията чете цялата маса.`,
    long: (size: string) => `Масата стана дълга: ${size} По-добре я затвори с кратко обобщение и започни нова с него.`,
    since: {
      now: "от по-малко от минута",
      minutes: (n: number) => (n === 1 ? "от 1 минута" : `от ${n} минути`),
      hours: (n: number) => (n === 1 ? "от 1 час" : `от ${n} часа`),
    },
    turn: {
      ended: "Частта е готова. Ходът свършва, щом видиш промяната.",
      begun: "Вече пише във файла.",
      notMarked: "Не е отбелязано, че текстът е стигнал. Виж сесията, преди да го подадеш пак.",
      putThere: "Текстът е поставен в сесията. Натисни Enter там, а после сложи отговора оттук.",
      putHere: "Текстът е поставен в сесията. Натисни Enter там. Частта ще се появи тук сама.",
    },
    strayed: {
      inTurn: (name: string) => `В хода на „${name}“ е променено повече от неговата част.`,
      noTurn: "Файлът е променен отвън, без ход.",
      atTop: "в началото на файла",
      under: (heading: string) => `в „${heading}“`,
      heading: (line: number, place: string) => `Ред ${line}, ${place}: заглавие като тези на масата, писано от сесията.`,
      changed: (line: number, place: string, n: number) => `Ред ${line}, ${place}: ${n === 1 ? "1 ред променен" : `${n} реда променени`}.`,
      lines: (line: number, place: string, what: string) => `Ред ${line}, ${place}: ${what}.`,
      added: (n: number) => (n === 1 ? "1 ред нов" : `${n} реда нови`),
      gone: (n: number) => (n === 1 ? "1 ред махнат" : `${n} реда махнати`),
    },
    troubles: {
      noProject: "Проектът не е отворен в програмата.",
      noSession: "Тази сесия вече я няма в проекта. Избери друга за мястото.",
      noTable: "Файлът на масата го няма. Може да е преместен или изтрит.",
      notATable: "Това вече не е маса: въпросът, правилата или местата липсват във файла.",
      notUtf8: "Файлът на масата не е в UTF-8 и не се чете.",
      tooLarge: "Файлът на масата е над 2 MB и не се отваря тук.",
      noQuestion: "Напиши въпроса.",
      noName: "Така не може да пише за теб. Избери друго име, с поне една буква.",
      empty: "Няма какво да се запише.",
      fewSeats: "Избери поне две сесии.",
      manySeats: "Избери най-много осем сесии.",
      noOpinions: "Този въпрос вече го няма.",
      awaited: "Още се чака отговор. Дотогава нищо от другите не се показва.",
      seatEnded: "Този отговор вече е приключил.",
      makers: "На масата има модели на различни производители, а това не е разрешено в този проект.",
      otherKind: "Сесията вече е с друга програма, акаунт или производител. На това място може да седне само същата.",
      closed: "Масата е затворена.",
      underWay: "Има ход, който още не е свършил.",
      noTurn: "Този ход вече е свършил.",
      unseen: "Във файла има промяна, която още не си видял. Виж я горе.",
      changed: "Файлът се промени междувременно. Погледни го и опитай пак.",
      nothingThere: "Сесията още нищо не е написала.",
      written: "Сесията вече е писала. Ходът не може да се прекрати, но написаното може да се вземе.",
    },
    reserved: (line: string) => `Редът „${line}“ прилича на заглавие на масата. Промени го, например с „###“ отпред.`,
    fileTrouble: (why: string) => `Файлът не можа да се прочете или запише (${why}).`,
    keptTrouble: (why: string) => `Данните на програмата за масите не можаха да се прочетат или запишат (${why}).`,
  },
  {
    tables: "Tables",
    none: "No tables yet. At a table, several sessions think in one file about one question of yours, one after another. You decide who writes and when.",
    make: "New table",
    where: "The file is",
    closed: "closed",
    waits: "waiting for a turn",
    question: "The question",
    questionHint: "Write it so that it can be understood without your conversation so far.",
    who: "Who sits at the table",
    whoHint: "At least two sessions of the project. Nothing is started here: a session works in its own tab.",
    fewSessions: "This project does not have two sessions. Start them and come back here.",
    name: "What it calls you",
    nameHint: "Your lines on the table appear under this name, and the sessions read it. It is for new tables: every other one keeps the name it was begun with.",
    begin: "Create the table",
    cancel: "Cancel",
    back: "All tables",
    readOnly: "does not write to files",
    makerUnknown: "unknown provider",

    makersFirst: "This table has models of different providers, and that is not allowed in this project.",
    makersAsk: "Decide…",
    makersTitle: "May two providers read the same words?",
    makers: (makers) =>
      `The models at this table come from ${makers}. Everything written on it is read from every seat. So the words of one model, your own lines and whatever is quoted from the project also go to the other provider.`,
    andLast: (before, last) => `${before} and ${last}`,
    makersYes: "Yes, in this project",
    makersNo: "No",
    makersKept: "The choice is kept for this project. You can turn it off at any time: then no turn is given at such a table.",
    makersOff: "Turn off",
    allowedNow: "You allowed it: in this project, models of different providers read one table.",

    give: "Give a turn…",
    giveTitle: (turn, name) => `Turn ${turn} · ${name}`,
    giveNow: "Hand over the turn",
    giveAgain: "Hand over again",
    giveHint: "The text is put into the session and is not sent. You press Enter there.",
    exact: "Exactly this text will be handed over:",
    note: "Note for this turn (optional)",
    notHanded: (why) => `The heading of the turn is written, but the text was not put into the session: ${why}`,
    news: (signs) => `Also put in what is new since its last turn (${signs} characters)`,
    marksHint: "What is marked in the text may be taken as more than plain words. Nothing has been changed: the text goes in exactly as it is.",
    signTitle: "A character that is invisible or reverses the direction of the text",
    signsHint: "⟨U+…⟩ shows characters that are invisible or reverse the direction of the text.",

    answerFirst: "The session needs an answer from you. Answer it first: a text put in now may be taken for that answer.",
    startFirst: "The session is not started. Start it and come back for the turn.",
    worksNow: "The session is working. The text will stay in its input line until it finishes.",
    asksNow: "The session needs an answer from you before it goes on with the turn.",

    keptUnread: (why) => `Where you were and what you had written here could not be read. Nothing was written over it. ${why}`,
    notKept: (why) => `What is written here and not put on the table will not be kept after closing. ${why}`,

    seeText: "See the text again…",
    take: "Take what is written",
    takeHint: "The part has no closing line. Take it if it is complete.",
    stop: "End the turn",
    go: "Go to the session",
    answer: "Put in the answer…",
    answerTitle: "The answer of this session",
    answerHint: "This session cannot write to the file. This will be written under its heading, exactly as it stands here.",
    answerTalk: "The last answer in its conversation. Check that it is for this turn. It will be written under its heading, exactly as it stands here.",
    answerStill: "The session is still writing. Wait for its answer.",
    answerNone: "Its answer is not here yet. Copy it from the session and paste it.",
    answerNow: "Write on the table",

    strayedSeen: "I have seen it, leave it so",
    strayedHint: "Nothing was put back. If something needs correcting, correct it in the file.",
    strayedMark: "something else was changed in this turn too",
    show: "Show",

    sit: "Choose a session for the seat",
    gone: "The session is closed",
    own: "Your line on the table",
    ownNow: "Write",
    close: "Close the table…",
    closeTitle: "Closing the table",
    closeHint: "After this no turn is given at it. The file stays in the project. You can begin a new table with the summary.",
    summary: "Summary (optional)",
    closeNow: "Close the table",
    closedNow: "The table is closed. No more turns are given at it.",
    new: "new",
    rest: "Rules and seats",

    noName: "session without a name",
    turns: (n) => (n === 1 ? "1 turn" : `${n} turns`),
    size: (signs, pages) => `${signs} characters, about ${pages === 1 ? "1 page" : `${pages} pages`}. At every turn the session reads the whole table.`,
    long: (size) => `The table has become long: ${size} It is better to close it with a short summary and begin a new one with that.`,
    since: {
      now: "for less than a minute",
      minutes: (n) => (n === 1 ? "for 1 minute" : `for ${n} minutes`),
      hours: (n) => (n === 1 ? "for 1 hour" : `for ${n} hours`),
    },
    turn: {
      ended: "The part is ready. The turn ends once you have seen the change.",
      begun: "It is already writing in the file.",
      notMarked: "It is not recorded that the text arrived. Look at the session before you hand it over again.",
      putThere: "The text is in the session. Press Enter there, and then put in the answer from here.",
      putHere: "The text is in the session. Press Enter there. The part will appear here by itself.",
    },
    strayed: {
      inTurn: (name) => `In the turn of “${name}” more than its own part was changed.`,
      noTurn: "The file was changed from outside, without a turn.",
      atTop: "at the beginning of the file",
      under: (heading) => `under “${heading}”`,
      heading: (line, place) => `Line ${line}, ${place}: a heading like those of the table, written by the session.`,
      changed: (line, place, n) => `Line ${line}, ${place}: ${n === 1 ? "1 line changed" : `${n} lines changed`}.`,
      lines: (line, place, what) => `Line ${line}, ${place}: ${what}.`,
      added: (n) => (n === 1 ? "1 new line" : `${n} new lines`),
      gone: (n) => (n === 1 ? "1 line removed" : `${n} lines removed`),
    },
    troubles: {
      noProject: "The project is not open in the program.",
      noSession: "This session is no longer in the project. Choose another one for the seat.",
      noTable: "The file of the table is not there. It may have been moved or deleted.",
      notATable: "This is no longer a table: the question, the rules or the seats are missing from the file.",
      notUtf8: "The file of the table is not in UTF-8 and cannot be read.",
      tooLarge: "The file of the table is over 2 MB and cannot be opened here.",
      noQuestion: "Write the question.",
      noName: "It cannot call you that. Choose another name, with at least one letter.",
      empty: "There is nothing to write.",
      fewSeats: "Choose at least two sessions.",
      manySeats: "Choose at most eight sessions.",
      noOpinions: "This question is no longer here.",
      awaited: "One answer has not come yet. Until it does, none of the others is shown.",
      seatEnded: "This answer is already finished.",
      makers: "The table has models of different providers, and that is not allowed in this project.",
      otherKind: "The session now has another program, account or provider. Only a session with the same ones can take this seat.",
      closed: "The table is closed.",
      underWay: "There is a turn that has not ended yet.",
      noTurn: "This turn has already ended.",
      unseen: "The file has a change that you have not seen yet. See it above.",
      changed: "The file has changed in the meantime. Look at it and try again.",
      nothingThere: "The session has not written anything yet.",
      written: "The session has already written something. The turn cannot be ended, but what is written can be taken.",
    },
    reserved: (line) => `The line “${line}” looks like a heading of the table. Change it, for example with “###” in front.`,
    fileTrouble: (why) => `The file could not be read or written (${why}).`,
    keptTrouble: (why) => `The program’s data about the tables could not be read or written (${why}).`,
  },
);

/** Why this session cannot get a turn now, or nothing. */
export const notNow = (stand: Stand | null | undefined): string => (stand === "waits" ? W.answerFirst : stand === "off" ? W.startFirst : "");

export const makersWords = (makers: string[]) => W.makers(list(makers));
export const list = (all: string[]) => (all.length < 2 ? (all[0] ?? "") : W.andLast(all.slice(0, -1).join(", "), all.at(-1)!));
/** Different makers of these; one that is not known counts as another. */
export const makersOf = (all: { maker: string | null }[]) => [...new Set(all.map((one) => one.maker ?? W.makerUnknown))];

export const sessionName = (one: Session) => one.name ?? W.noName;
export const seatWords = (one: Pick<Session, "program" | "account" | "maker">) => [one.program, one.account, one.maker ?? W.makerUnknown].filter(Boolean).join(" · ");
export const turnsWords = (n: number) => W.turns(n);
export const sizeWords = (size: number) => W.size(number(size), Math.max(1, Math.round(size / 1800)));
export const longWords = (size: number) => W.long(sizeWords(size));

export function since(time: number, now: number): string {
  const minutes = Math.floor((now - time) / 60_000);
  if (minutes < 1) return W.since.now;
  return minutes < 60 ? W.since.minutes(minutes) : W.since.hours(Math.floor(minutes / 60));
}

/** How the turn under way stands. */
export function turnWords(view: View): string {
  const { turn } = view;
  if (!turn) return "";
  const seat = view.seats[turn.seat];
  if (turn.ended) return W.turn.ended;
  if (turn.begun) return W.turn.begun;
  if (!turn.handed) return W.turn.notMarked;
  return seat && !seat.writes ? W.turn.putThere : W.turn.putHere;
}

export function strayedTitle(view: View): string {
  const seat = view.turn && view.seats[view.turn.seat];
  return seat ? W.strayed.inTurn(seat.name) : W.strayed.noTurn;
}
export function strayedWords({ line, section, heading, added, gone }: Strayed, view: View): string {
  const S = W.strayed;
  const place = section === null ? S.atTop : S.under(`${view.sections[section]?.heading}`);
  if (heading) return S.heading(line, place);
  if (added === gone) return S.changed(line, place, added);
  return S.lines(line, place, [added && S.added(added), gone && S.gone(gone)].filter(Boolean).join(", "));
}

export function troubleWords(why: unknown): string {
  const { kind, more } = (why ?? {}) as Partial<Trouble>;
  if (kind === "reserved") return W.reserved(`${more}`);
  if (kind === "file") return W.fileTrouble(`${more}`);
  if (kind === "kept") return W.keptTrouble(`${more}`);
  if (kind && Object.hasOwn(W.troubles, kind)) return W.troubles[kind as keyof typeof W.troubles];
  return why instanceof Error ? why.message : String(why);
}
