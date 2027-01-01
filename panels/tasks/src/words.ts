// Every word of the panel, in both languages, and the texts that it prepares for the sessions. Where the
// overview (crates/desk-overview/src/words.rs) has a word for the same thing, it is the same;
// a test in Rust compares them.
import { inBoth, type Language, language } from "../../../words/both.ts";
import type { ChangedFile, Check, Detail, Fault, Field, Gap, GroupId, Limits, Problem, Ran, Row, Session, State, Trouble, Why } from "./bridge";
import type { Kind, Mark } from "./marks";

export const W = inBoth(
  {
    pane: "Задачи",
    queue: "Опашка",
    create: "От предложение",
    nothing: "Още няма задачи. Поискай предложение от водещата сесия и го постави в „От предложение“.",
    nothingNoLead:
      "Още няма задачи. Те идват от предложение на водеща сесия, а този проект няма такава. Направи една от сесиите водеща: десен бутон върху таба ѝ и „Направи водеща“.",
    chooseOne: "Избери задача, за да видиш целта, кой я прави и какво е върнал.",
    back: "Назад към списъка",
    cancel: "Откажи",
    noName: "сесия без име",
    gone: "затворена сесия",
    lead: "водеща",
    limits: "Най-много наведнъж:",
    limitTotal: "общо",
    limitProject: "в проекта",

    textOfLead: "Текст от водещата сесия",
    textHint: "Постави отговора ѝ, целия или само частта със задачите. Оттук нищо не се изпълнява и не се изпраща.",
    read: "Прочети",
    readAgain: "Прочети отначало",
    readLoses: "Промените ти в задачите долу ще се изгубят.",
    form: "Как трябва да изглежда предложението",
    mustCorrect: "Това трябва да се поправи",
    inText: "Това е в самия текст. Поправи го горе и натисни „Прочети отначало“: части от него не са разбрани.",
    preview: "Предложени задачи",
    previewHint: "Още нищо не е записано. Промени каквото искаш и избери сесия за всяка.",
    remove: "Махни",
    name: "Име",
    goal: "Цел",
    expected: "Какво връща",
    files: "Файлове, които може да променя (по един на ред; празно: само чете)",
    depends: "Зависи от (име или №, по едно на ред)",
    accept: "Приема се, когато (по едно условие на ред)",
    worker: "Кой я прави",
    chooseWorker: "Избери сесия",
    ownCopy: "Сесията работи в свое копие на проекта",

    handOver: "Предай…",
    handOverNow: "Предай",
    handTo: "Към сесия",
    handHint: "Текстът се поставя в сесията и не се изпраща. Ти натискаш Enter там.",
    marksHint: "Отбелязаното в текста може да не бъде прието просто като думи. Нищо не е променено: текстът отива точно така.",
    signTitle: "Знак, който не се вижда или обръща посоката на буквите",
    signsHint:
      "С ⟨U+…⟩ са показани знаци, които не се виждат или обръщат посоката на буквите. Част от тях може да не стигнат: някои се махат при поставянето или при Enter.",
    notArrived: "Не стигна: върни я в опашката",
    handedHint: "Текстът е поставен в сесията и чака да натиснеш Enter там.",
    openSession: "Отвори сесията",
    toLead: "Към водещата…",
    toLeadNow: "Предай на водещата",
    toLeadHint: "Водещата получава точно този текст. Той се поставя и не се изпраща: ти натискаш Enter там.",
    noLead: "Този проект няма водеща сесия.",
    ofLead: "Това е задача на самата водеща.",
    giveResult: "Върни резултат…",
    changeResult: "Промени резултата…",
    save: "Запази резултата",
    answer: "Каква част от отговора се връща",
    answerHint: "Остави само нужното. Другото не се записва и не отива никъде.",
    changed: "Променени файлове (по един на ред)",
    saidFor: "Какво казва сесията за",
    saidHint: "Как го е проверила тя. Твоята проверка се добавя в самата задача.",
    ownFor: "Твоя проверка за",
    ownHint: "Как го провери ти? Например: „Прочетох го“.",
    addProof: "Добави",
    confirm: "Потвърждавам го",
    unchecked: "Не е проверено.",
    pick: "Избери команда…",
    picked: "Това е проверката",
    pickHint: "Последните команди на сесията, които програмата е видяла да завършват. Избери само такава, която наистина проверява условието.",
    notSeen: "Командата още не е видяна да завърши. Вижда се само в разговор, не и в терминал.",
    seenElsewhere: "Командата е видяна да завърши, но може да е пусната в друга папка, затова не е проверка сама. Виж я в „Избери команда…“.",
    later: "Написани от сесията, след като резултатът беше записан, и не са в него:",
    laterHint: "Не се следят. Ако са на задачата, добави ги с „Промени резултата…“.",
    notLooked: "Задачата само чете, затова папките на проекта не са прегледани за сменени файлове.",
    fromSeen: "Във файловете са и тези, които програмата е видяла сесията да пише. Махни излишните.",
    old: "Остаряла.",
    fromBefore: "Записано преди 0.6.0, не се знае от кого и за коя версия на файловете.",
    onlySeen: "Видяно е само, че командата е завършила без грешка, не и какво е проверила.",
    since: "Сменени, откакто върнатото беше записано или откакто последно ги провери. Виж ги, преди да потвърдиш:",
    forgot: "Командите се помнят, докато програмата е отворена. Тези отпреди последното ѝ пускане вече не могат да се изберат.",
    undone: "после завърши с грешка",
    onlyAllowed: "Гледани са само папките, в които задачата може да пише. Каквото е сменено другаде, не е тук.",
    noFolder: "Папката на проекта не се намира, затова не се знае дали файловете са сменени.",
    checksGo: "Ако смениш върнатото, твоите проверки падат: те са за сегашния текст. Видените команди остават.",
    stale: "Проверката е направена преди последните промени. Необходима е нова проверка.",
    provedAgain: "Проверих ги, приемам ги така",
    seeChanges: "Виж промените",
    unfollow: "Не следи",
    unfollowHint: "Програмата няма да казва за промени в тези файлове, докато не направиш нова проверка.",
    unfollowed: "Файловете на тази задача не се следят: така избра. Нова проверка ги следи пак.",
    noFiles: "Не се знае кои файлове е променила, затова програмата не може да каже кога проверката остарява.",
    tooMany: "Файловете са повече от 500, затова не се следят: програмата няма да каже кога проверката остарява.",
    copyNotSeen: "Работила е в свое копие на проекта, затова файловете ѝ не се следят.",
    bySize: "следи се само по размер и час: не се отваря",
    notFollowed: "не се следи: папка или нещо, което не може да се прочете",
    written: "Променени, докато задачата вървеше. Не се знае от кого. Отбележи тези, които са на задачата:",
    writtenMore: "Има и още, които не са показани.",
    take: "Приеми",
    stop: "Спри задачата",
    stopSure: "Да, спри я",
    stopHint: "Сесията се прекъсва, а задачата остава при спрените.",
    again: "Дай я пак…",
    againNow: "Дай я пак",
    note: "Бележка за новия опит",
    unsavedGoes: "Написаният резултат, който не е запазен, ще се махне.",

    who: "Кой я прави",
    allowed: "Може да променя",
    onlyReads: "Нищо: само чете",
    changedFiles: "Променени файлове",
    noChanges: "Не са посочени",
    outside: "не е имала право",
    result: "Върнато",
    conditions: "Приема се, когато",
    noProof: "Липсва проверка",
    missing: "За „Приеми“ липсва:",
    stands: "Стъпва на",
    question: "Въпрос",
    asked: "Питаше те",
    whyNot: "Защо още чака",
  },
  {
    pane: "Tasks",
    queue: "Queue",
    create: "From a proposal",
    nothing: "No tasks yet. Ask the lead session for a proposal and paste it in “From a proposal”.",
    nothingNoLead: "No tasks yet. They come from a proposal of a lead session, and this project has none. Make one of the sessions the lead: right-click its tab and choose “Make lead”.",
    chooseOne: "Choose a task to see its goal, who does it and what came back.",
    back: "Back to the list",
    cancel: "Cancel",
    noName: "session without a name",
    gone: "closed session",
    lead: "lead",
    limits: "At most at once:",
    limitTotal: "in total",
    limitProject: "in the project",
    textOfLead: "Text from the lead session",
    textHint: "Paste its answer, all of it or only the part with the tasks. Nothing is run and nothing is sent from here.",
    read: "Read",
    readAgain: "Read again from the start",
    readLoses: "Your changes to the tasks below will be lost.",
    form: "What a proposal should look like",
    mustCorrect: "This needs to be corrected",
    inText: "This is in the text itself. Correct it above and press “Read again from the start”: parts of it were not understood.",
    preview: "Proposed tasks",
    previewHint: "Nothing is saved yet. Change whatever you like and choose a session for each one.",
    remove: "Remove",
    name: "Name",
    goal: "Goal",
    expected: "What it returns",
    files: "Files that it may change (one per line; empty: it only reads)",
    depends: "Depends on (name or #number, one per line)",
    accept: "Accepted when (one condition per line)",
    worker: "Who does it",
    chooseWorker: "Choose a session",
    ownCopy: "The session works in its own copy of the project",
    handOver: "Hand over…",
    handOverNow: "Hand over",
    handTo: "To session",
    handHint: "The text is put into the session and is not sent. You press Enter there.",
    marksHint: "What is marked in the text may be taken as more than plain words. Nothing has been changed: the text goes in exactly as it is.",
    signTitle: "A character that is invisible or reverses the direction of the text",
    signsHint: "⟨U+…⟩ shows characters that are invisible or reverse the direction of the text. Some of them may not arrive: they can be removed when the text is pasted or when you press Enter.",
    notArrived: "It did not arrive: put it back in the queue",
    handedHint: "The text is in the session and waits for you to press Enter there.",
    openSession: "Open the session",
    toLead: "To the lead session…",
    toLeadNow: "Hand over to the lead session",
    toLeadHint: "The lead session gets exactly this text. It is put into the session and is not sent: you press Enter there.",
    noLead: "This project has no lead session.",
    ofLead: "This is a task of the lead session itself.",
    giveResult: "Return a result…",
    changeResult: "Change the result…",
    save: "Save the result",
    answer: "Which part of the answer is returned",
    answerHint: "Leave only what is needed. The rest is not saved and goes nowhere.",
    changed: "Changed files (one per line)",
    saidFor: "What the session says about",
    saidHint: "How it was checked by the session. You add your own check in the task itself.",
    ownFor: "Your check of",
    ownHint: "How did you check it? For example: “I read it”.",
    addProof: "Add",
    confirm: "I confirm it",
    unchecked: "Not checked.",
    pick: "Choose a command…",
    picked: "This is the check",
    pickHint: "The last commands of the session that the app has seen end. Choose only one that really checks the condition.",
    notSeen: "The command has not been seen to end yet. It is seen only in a conversation, not in a terminal.",
    seenElsewhere: "The command was seen to end, but it may have run in another folder, so it is not a check by itself. See it under “Choose a command…”.",
    later: "Written by the session after the result was saved, and not named in it:",
    laterHint: "They are not followed. If they belong to the task, add them with “Change the result…”.",
    notLooked: "The task only reads, so the project folders were not searched for changed files.",
    fromSeen: "The files include those that the app has seen the session write. Remove any that do not belong.",
    old: "Out of date.",
    fromBefore: "Written before 0.6.0. It is not known by whom, or for which version of the files.",
    onlySeen: "It was only seen that the command ended without an error, not what it checked.",
    since: "Changed since the result was saved, or since you last checked them. Look at them before you confirm:",
    forgot: "Commands are remembered while the app is open. Those from before it was last started can no longer be chosen.",
    undone: "ended with an error later",
    onlyAllowed: "Only the folders where the task may write were searched. Anything changed elsewhere is not here.",
    noFolder: "The project folder cannot be found, so it is not known whether the files have changed.",
    checksGo: "If you change what was returned, your checks are removed: they are for the text as it is now. The commands that were seen stay.",
    stale: "The check was made before the latest changes. A new check is needed.",
    provedAgain: "I checked them, they are fine",
    seeChanges: "See the changes",
    unfollow: "Stop following",
    unfollowHint: "The app will not tell you about changes in these files until you make a new check.",
    unfollowed: "The files of this task are not followed: you chose that. A new check follows them again.",
    noFiles: "It is not known which files it changed, so the app cannot say when the check goes out of date.",
    tooMany: "There are more than 500 files, so they are not followed: the app will not say when the check goes out of date.",
    copyNotSeen: "It worked in its own copy of the project, so its files are not followed.",
    bySize: "followed only by size and time: it is not opened",
    notFollowed: "not followed: a folder, or something that cannot be read",
    written: "Changed while the task was under way. It is not known by whom. Tick the ones that belong to the task:",
    writtenMore: "There are more that are not shown.",
    take: "Accept",
    stop: "Stop the task",
    stopSure: "Yes, stop it",
    stopHint: "The session is interrupted, and the task stays among the stopped ones.",
    again: "Give it again…",
    againNow: "Give it again",
    note: "Note for the new attempt",
    unsavedGoes: "The result you have written but not saved will be removed.",
    who: "Who does it",
    allowed: "May change",
    onlyReads: "Nothing: it only reads",
    changedFiles: "Changed files",
    noChanges: "None listed",
    outside: "was not allowed to change it",
    result: "Returned",
    conditions: "Accepted when",
    noProof: "A check is missing",
    missing: "Missing for “Accept”:",
    stands: "Builds on",
    question: "Question",
    asked: "It asked you",
    whyNot: "Why it is still waiting",
  },
);

export const GROUPS: Record<GroupId, string> = inBoth(
  {
    waits: "Чакат те",
    failed: "Грешки",
    mayStart: "Могат да започнат",
    handed: "Подадени",
    works: "Работят",
    queued: "Чакат реда си",
    review: "Готови за преглед",
    done: "Готови",
  },
  {
    waits: "Need you",
    failed: "Errors",
    mayStart: "Can start",
    handed: "Handed over",
    works: "Working",
    queued: "Waiting their turn",
    review: "Ready for review",
    done: "Done",
  },
);

/** So that no state is told by a colour alone. U+FE0E: as a letter, not as a picture. */
export const SIGNS: Record<GroupId, string> = {
  waits: "?",
  failed: "✕",
  mayStart: "▷",
  handed: "→",
  works: "▶\uFE0E",
  queued: "·",
  review: "✓",
  done: "✓",
};

const FAILURES: Record<string, string> = inBoth(
  {
    rate_limit: "лимитът е достигнат",
    authentication_failed: "влизането е отказано",
    oauth_org_not_allowed: "организацията не е разрешена",
    account_on_hold: "акаунтът е спрян",
    cloud_credential_error: "облачният вход не работи",
    billing_error: "проблем с плащането",
    invalid_request: "заявката е отказана",
    model_not_found: "моделът не е намерен",
    server_error: "грешка в услугата",
    max_output_tokens: "отговорът стана твърде дълъг",
    server_ended: "Codex спря неочаквано",
  },
  {
    rate_limit: "the limit is reached",
    authentication_failed: "the login was refused",
    oauth_org_not_allowed: "the organisation is not allowed",
    account_on_hold: "the account is on hold",
    cloud_credential_error: "the cloud login does not work",
    billing_error: "a problem with the payment",
    invalid_request: "the request was refused",
    model_not_found: "the model was not found",
    server_error: "an error in the service",
    max_output_tokens: "the answer became too long",
    server_ended: "Codex stopped unexpectedly",
  },
);

/** How a task stands, in a row of its own and at its top. */
const S = inBoth(
  {
    handed: "Подадена, чака да започне",
    mayStart: "Може да започне",
    queued: "Чака реда си",
    aside: "Изчаква резултатите на другите",
    answered: "Отговори: избери какво да се върне",
    works: "Работи",
    waits: "Чака те: въпрос по задачата",
    review: "Резултат за преглед",
    done: "Готово",
    stopped: "Спряна от теб",
    cut: "Задачата беше прекъсната при затварянето",
    cutAsking: "Задачата беше прекъсната при затварянето, докато чакаше твоя отговор",
    failed: "Грешка",
    failedWith: (why: string) => `Грешка: ${why}`,
  },
  {
    handed: "Handed over, waiting to begin",
    mayStart: "Can start",
    queued: "Waiting its turn",
    aside: "Waiting for the results of the others",
    answered: "It answered: choose what is returned",
    works: "Working",
    waits: "Needs you: a question about the task",
    review: "A result to review",
    done: "Done",
    stopped: "Stopped by you",
    cut: "The task was interrupted when the app was closed",
    cutAsking: "The task was interrupted when the app was closed, while it was waiting for your answer",
    failed: "Error",
    failedWith: (why) => `Error: ${why}`,
  },
);

export function stateOf(row: Row): string {
  switch (row.state) {
    case "Queued":
      return row.group === "handed" ? S.handed : row.group === "mayStart" ? S.mayStart : S.queued;
    case "Working":
      return row.aside ? S.aside : row.answered ? S.answered : S.works;
    case "Waiting":
      return S.waits;
    case "Review":
      return S.review;
    case "Done":
      return S.done;
    case "Interrupted":
      return row.cause !== "Restart" ? S.stopped : row.question === null ? S.cut : S.cutAsking;
    case "Failed": {
      const why = FAILURES[row.failure ?? ""];
      return why ? S.failedWith(why) : S.failed;
    }
  }
}

const STATES: Record<State | "handed", string> = inBoth(
  {
    Queued: "в опашката",
    Working: "работи",
    Waiting: "чака те",
    Review: "за преглед",
    Done: "готова",
    Interrupted: "спряна",
    Failed: "с грешка",
    handed: "подадена",
  },
  {
    Queued: "in the queue",
    Working: "working",
    Waiting: "needs you",
    Review: "to review",
    Done: "done",
    Interrupted: "stopped",
    Failed: "with an error",
    handed: "handed over",
  },
);
/** With its group, a task that is handed over and not begun is told from one in the queue. */
export const shortState = (state: State, group?: GroupId) => STATES[group === "handed" ? "handed" : state];

/** Sentences and names with something put in them. */
const P = inBoth(
  {
    number: (number: number) => `№${number}`,
    task: (number: number, name: string) => `№${number} „${name}“`,
    dependsOn: (task: string, state: string) => `Зависи от ${task}, която още не е готова (${state})`,
    sameFile: (task: string, file: string) => `${task} променя същия файл: ${file}`,
    busy: (task: string) => `Сесията ѝ е заета с ${task}`,
    noPlace: (limit: number) => `Няма място: общо най-много ${limit} наведнъж, а други са преди нея`,
    noPlaceHere: (limit: number) => `Няма място: в проекта най-много ${limit} наведнъж, а други са преди нея`,

    /** What is wrong, after the name of the field that has it. */
    inField: (field: string, fault: string) => `${field}: ${fault}`,
    nameWithSign: "име: не може да започва с #",
    notSure: (words: string) => `Не е сигурно: ${words}`,
    lines: (lines: string, many: boolean) => `${many ? "редове" : "ред"} ${lines}`,
    withMarks: (action: string, marks: number) => `${action} с ${marks === 1 ? "1 отбелязано място" : `${marks} отбелязани места`}`,
    withSigns: (action: string, signs: number) => `${action} с ${signs === 1 ? "1 скрит знак" : `${signs} скрити знака`}`,
    withBoth: (action: string, marks: number, signs: number) =>
      `${action} с ${marks === 1 ? "1 отбелязано място" : `${marks} отбелязани места`} и ${signs === 1 ? "1 скрит знак" : `${signs} скрити знака`}`,

    line: (line: number) => `Ред ${line}`,
    draft: (name: string) => `„${name}“`,
    approve: (count: number) => (count === 1 ? "Одобри задачата" : `Одобри ${count} задачи`),
    withoutWorker: (names: string) => `Избери сесия за: ${names}`,
    stillWrong: (count: number) => (count === 1 ? "Остава едно нещо за поправяне" : `Остават ${count} неща за поправяне`),
    places: (taken: number, total: number, here: number, limit: number) => `Заети места: ${taken} от ${total}, в този проект ${here} от ${limit}`,
    gapText: "какво е върнато",
    gapProof: (accept: string) => `проверка за „${accept}“`,
    said: (text: string) => `Сесията казва: „${text}“`,
    own: (text: string, time: string) => `Ти: ${text} (${time})`,
    ranGood: (command: string, time: string) => `Видяно: „${command}“ завърши без грешка (${time})`,
    ranBad: (command: string, code: number | null, time: string) =>
      `Видяно: „${command}“ завърши с грешка${code === null ? "" : `, код ${code}`} (${time})`,
    ranIn: (folder: string) => `в ${folder}`,
    maybeElsewhere: "може да е пусната в друга папка",
    decides: (files: string) => `Сесията сама е писала по това, което решава какво се проверява: ${files}.`,
    willRun: (commands: string) => `Сесията ще бъде помолена да пусне: ${commands}`,
    again: (time: string) => `Ти прегледа променените след това файлове (${time}).`,
    good: "без грешка",
    bad: "с грешка",
    lastBy: (who: string) => `последно е видяно да го пише ${who}`,
    lastByYou: "последно го записа ти, в редактора",
    lastByNobody: "не се знае от кого",
    changedAt: (time: string) => `променен на ${time}`,
    gone: "вече го няма",
    added: "добавен след проверката",
    staleRow: (count: number) => (count === 1 ? "1 файл е сменен след проверката" : `${count} файла са сменени след проверката`),
    sentBefore: (time: string) =>
      `Подадено на водещата на ${time}. Оттогава програмата е затваряна: виж в разговора ѝ дали текстът е стигнал.`,
    sent: (time: string) => `Подадено на водещата в ${time}. Там ти натискаш Enter.`,
    fromBefore: (time: string) =>
      `Това е отпреди затварянето на програмата, запазено на ${time}. Още нищо от него не е одобрено и не е изпратено на сесия.`,
    resultFromBefore: (time: string) => `Това е отпреди затварянето на програмата, написано на ${time}. Още не е запазено като резултат.`,
    unsaved: "Има написан резултат, който не е запазен.",
    unsavedBefore: (time: string) => `Има написан резултат, който не е запазен (от ${time}, преди затварянето на програмата).`,
    notKept: (why: string) => `Ако програмата се затвори, написаното тук ще се изгуби. ${why}`,
    dayAndHour: (day: string, hour: string) => `${day} в ${hour}`,
    sinceHour: (hour: string) => `от ${hour}`,
    sinceDay: (day: string, hour: string) => `от ${day}, ${hour}`,

    textRefused: (fault: string) => `Текстът не може да се приеме: ${fault}.`,
    changedTo: (state: string) => `Междувременно задачата се промени: ${state}.`,
    late: "Междувременно задачата се промени и това вече не важи за нея.",
    alreadyTaken: "Тази задача вече е подадена. Втори път не се подава.",
    couldNotHand: (why: string) => `Текстът не стигна до сесията: ${why} Задачата е върната в опашката.`,
    couldNotStop: (why: string) => `Сесията не беше спряна: ${why} Задачата остава каквато е.`,
    notRunning: "Тази сесия няма задача в работа.",
  },
  {
    number: (number) => `#${number}`,
    task: (number, name) => `#${number} “${name}”`,
    dependsOn: (task, state) => `Depends on ${task}, which is not done yet (${state})`,
    sameFile: (task, file) => `${task} changes the same file: ${file}`,
    busy: (task) => `Its session is busy with ${task}`,
    noPlace: (limit) => `No room: at most ${limit} at once in total, and other tasks are ahead of it`,
    noPlaceHere: (limit) => `No room: at most ${limit} at once in the project, and other tasks are ahead of it`,

    inField: (field, fault) => `${field}: ${fault}`,
    nameWithSign: "name: it cannot begin with #",
    notSure: (words) => `Not certain: ${words}`,
    lines: (lines, many) => `${many ? "lines" : "line"} ${lines}`,
    withMarks: (action, marks) => `${action} with ${marks === 1 ? "1 marked place" : `${marks} marked places`}`,
    withSigns: (action, signs) => `${action} with ${signs === 1 ? "1 hidden character" : `${signs} hidden characters`}`,
    withBoth: (action, marks, signs) =>
      `${action} with ${marks === 1 ? "1 marked place" : `${marks} marked places`} and ${signs === 1 ? "1 hidden character" : `${signs} hidden characters`}`,

    line: (line) => `Line ${line}`,
    draft: (name) => `“${name}”`,
    approve: (count) => (count === 1 ? "Approve the task" : `Approve ${count} tasks`),
    withoutWorker: (names) => `Choose a session for: ${names}`,
    stillWrong: (count) => (count === 1 ? "One thing is left to correct" : `${count} things are left to correct`),
    places: (taken, total, here, limit) => `Places taken: ${taken} of ${total}, in this project ${here} of ${limit}`,
    gapText: "what was returned",
    gapProof: (accept) => `a check of “${accept}”`,
    said: (text) => `The session says: “${text}”`,
    own: (text, time) => `You: ${text} (${time})`,
    ranGood: (command, time) => `Seen: “${command}” ended without an error (${time})`,
    ranBad: (command, code, time) => `Seen: “${command}” ended with an error${code === null ? "" : `, code ${code}`} (${time})`,
    ranIn: (folder) => `in ${folder}`,
    maybeElsewhere: "it may have run in another folder",
    decides: (files) => `The session itself changed files that decide what is checked: ${files}.`,
    willRun: (commands) => `The session will be asked to run: ${commands}`,
    again: (time) => `You looked at the files changed after it (${time}).`,
    good: "no error",
    bad: "error",
    lastBy: (who) => `last seen written by ${who}`,
    lastByYou: "last saved by you, in the editor",
    lastByNobody: "it is not known by whom",
    changedAt: (time) => `changed on ${time}`,
    gone: "no longer there",
    added: "added after the check",
    staleRow: (count) => (count === 1 ? "1 file changed after the check" : `${count} files changed after the check`),
    sentBefore: (time) => `Handed over to the lead session on ${time}. The program has been closed since then: check in its conversation whether the text arrived.`,
    sent: (time) => `Handed over to the lead session at ${time}. You press Enter there.`,
    fromBefore: (time) => `This is from before the app was closed, saved on ${time}. None of it has been approved or sent to a session yet.`,
    resultFromBefore: (time) => `This is from before the app was closed, written on ${time}. It is not saved as a result yet.`,
    unsaved: "There is a written result that is not saved.",
    unsavedBefore: (time) => `There is a written result that is not saved (from ${time}, before the app was closed).`,
    notKept: (why) => `If the program closes, what is written here will be lost. ${why}`,
    dayAndHour: (day, hour) => `${day} at ${hour}`,
    sinceHour: (hour) => `since ${hour}`,
    sinceDay: (day, hour) => `since ${day}, ${hour}`,

    textRefused: (fault) => `The text cannot be accepted: ${fault}.`,
    changedTo: (state) => `The task has changed in the meantime: ${state}.`,
    late: "The task has changed in the meantime, and this no longer applies to it.",
    alreadyTaken: "This task is already handed over. It is not handed over a second time.",
    couldNotHand: (why) => `The text did not reach the session: ${why} The task is back in the queue.`,
    couldNotStop: (why) => `The session was not stopped: ${why} The task stays as it is.`,
    notRunning: "This session has no task under way.",
  },
);

export const numberWords = (number: number) => P.number(number);
export const taskName = (number: number, name: string | undefined) => (name ? P.task(number, name) : P.number(number));

/** `rowOf` gives the row of a task by its number. */
export function whyNot(why: Why, rowOf: (task: number) => Row | undefined): string {
  const named = (task: number) => taskName(task, rowOf(task)?.name);
  if ("Depends" in why) {
    const { task, state } = why.Depends;
    return P.dependsOn(named(task), shortState(state, rowOf(task)?.group));
  }
  if ("File" in why) return P.sameFile(named(why.File.task), why.File.file);
  if ("Session" in why) return P.busy(named(why.Session.task));
  if ("Total" in why) return P.noPlace(why.Total.limit);
  return P.noPlaceHere(why.Project.limit);
}

const FAULTS = inBoth(
  {
    NoBegin: (begin: string) => `Няма ред „${begin}“, с който започва предложението`,
    NoEnd: (end: string) => `Няма ред „${end}“: отговорът може да е прекъснат и да липсват задачи`,
    Twice: "Предложението започва или свършва втори път",
    NoTasks: "Няма нито една задача",
    TooMany: "Твърде много са",
    TooLong: "Твърде дълго е",
    NotOfTheForm: "Този ред не е от предложението и не е разбран",
    OutsideATask: "Стои преди първата задача",
    Again: "Второ такова в същата задача",
    Missing: "Липсва",
    SameName: "Има друга задача със същото име",
    BadFile: "Не е име вътре в проекта",
    UnknownTask: "Няма такава задача",
    Circle: "Задачите се чакат една друга в кръг",
    HiddenSign: "Има скрит знак, който може да промени какво се вижда или да натисне клавиш",
  },
  {
    NoBegin: (begin) => `The line “${begin}”, which begins a proposal, is missing`,
    NoEnd: (end) => `There is no line “${end}”: the answer may have been cut off, and tasks may be missing`,
    Twice: "The proposal begins or ends a second time",
    NoTasks: "There is not a single task",
    TooMany: "There are too many",
    TooLong: "It is too long",
    NotOfTheForm: "This line does not belong to a proposal and was not understood",
    OutsideATask: "It comes before the first task",
    Again: "A second one in the same task",
    Missing: "Missing",
    SameName: "Another task has the same name",
    BadFile: "Not a path inside the project",
    UnknownTask: "There is no such task",
    Circle: "The tasks wait for each other in a circle",
    HiddenSign: "There is a hidden character that may change what is seen or press a key",
  },
);
const faultWords = (fault: Fault) => (fault === "NoBegin" ? FAULTS.NoBegin(formLines()[0]!) : fault === "NoEnd" ? FAULTS.NoEnd(formLines().at(-1)!) : FAULTS[fault]);
const FIELDS: Record<Field, string> = inBoth(
  {
    name: "име",
    goal: "цел",
    expected: "какво връща",
    files: "файл",
    depends: "зависи от",
    accept: "условие за приемане",
  },
  {
    name: "name",
    goal: "goal",
    expected: "what it returns",
    files: "file",
    depends: "depends on",
    accept: "condition for acceptance",
  },
);

export function problemWords({ field, fault }: Problem): string {
  if (field === "name" && fault === "NotOfTheForm") return P.nameWithSign;
  return field ? P.inField(FIELDS[field], faultWords(fault).replace(/^./, (c) => c.toLowerCase())) : faultWords(fault);
}

/** What a client may do with a part of the text. */
const MARKS = inBoth(
  {
    command: (program: string) => `в началото на текста ${program} го приема като своя команда, когато натиснеш Enter.`,
    shell: (program: string) =>
      `в началото на текста ${program} минава в режим за команди още при поставянето. При Enter го изпълнява на компютъра, без да го дава на модела.`,
    skill: (program: string) => `ако има умение с това име, ${program} може да го пусне: приема го като твое разрешение.`,
    lineSkill: (program: string) =>
      `ако има умение с това име, ${program} може да го пусне: приема го като твое разрешение. Преди версия 2.1.282 ред, който започва така, понякога е тръгвал и като команда.`,
    line: (program: string) =>
      `обикновен текст е, ако всичко пристигне наведнъж. Преди версия 2.1.282 на ${program} поставеното понякога се е изпращало ред по ред, а тогава този ред е команда.`,
    file: (program: string) => `при Enter ${program} може да прочете този файл или папка и да ги изпрати с текста. Така се вика и агент.`,
    inside: (program: string) => `не е описано дали ${program} търси файл и когато @ е по средата на дума.`,
    effort: "може да накара модела да мисли по-дълго, а това харчи повече.",
    agents: "написано на ръка, пуска много агенти наведнъж и харчи много. Дали и в поставен текст, не е описано.",
    cloud: (program: string) => `по-стара версия на ${program} е пращала такъв текст като задача в облака. Дали и сегашната, не е описано.`,
    picture: (program: string) => `${program} може да прикачи самата картинка, а не само името ѝ. Кога точно, не е описано.`,
    codexSkill: "ако има умение с това име, Codex добавя неговите указания към текста.",
    codexLink: "това е връзка към умение или приставка: Codex може да добави нейните указания към текста.",
    codexList: "в края на текста Codex отваря списък, ако намери такъв файл. Тогава Enter избира от списъка и не изпраща.",
    other: (program: string) => `не се знае какво прави ${program} с това.`,
    noProgram: "не се знае коя програма ще го получи.",
  },
  {
    command: (program) => `at the beginning of the text ${program} takes this as a command of its own when you press Enter.`,
    shell: (program) => `at the beginning of the text ${program} goes into command mode as soon as it is pasted. When you press Enter, it runs this on the computer, without giving it to the model.`,
    skill: (program) => `if there is a skill with this name, ${program} may start it: it takes this as your permission.`,
    lineSkill: (program) =>
      `if there is a skill with this name, ${program} may start it: it takes this as your permission. Before version 2.1.282 a line that begins like this sometimes also ran as a command.`,
    line: (program) =>
      `this is plain text if everything arrives at once. Before version 2.1.282 of ${program} pasted text was sometimes sent line by line, and in that case this line is a command.`,
    file: (program) => `when you press Enter, ${program} may read this file or folder and send it with the text. An agent is called in the same way.`,
    inside: (program) => `it is not documented whether ${program} also looks for a file when @ is in the middle of a word.`,
    effort: "it may make the model think longer, and that uses more.",
    agents: "when typed by hand, it starts many agents at once and costs a lot. Whether it does so in a pasted text is not documented.",
    cloud: (program) => `an older version of ${program} sent such a text as a task in the cloud. Whether the current one does is not documented.`,
    picture: (program) => `${program} may attach the picture itself, and not only its name. When exactly is not documented.`,
    codexSkill: "if there is a skill with this name, Codex adds its instructions to the text.",
    codexLink: "this is a link to a skill or a plugin: Codex may add its instructions to the text.",
    codexList: "at the end of the text Codex opens a list if it finds such a file. Then Enter chooses from the list and does not send.",
    other: (program) => `it is not known what ${program} does with this.`,
    noProgram: "it is not known which program will get this.",
  },
);
export function markWords({ kind, known }: Mark, program: string): string {
  const all: Record<Kind, string | ((program: string) => string)> = MARKS;
  const what = kind === "other" && !program ? MARKS.noProgram : all[kind];
  const words = typeof what === "string" ? what : what(program);
  return known ? words : P.notSure(words);
}
export const linesWords = (lines: number[]) => P.lines(lines.join(", "), lines.length !== 1);
/** The button of a hand-over tells how much there is to look at. */
export function withMarks(action: string, marks: number, signs: number): string {
  if (marks && signs) return P.withBoth(action, marks, signs);
  return marks ? P.withMarks(action, marks) : signs ? P.withSigns(action, signs) : action;
}

export const lineWords = (line: number) => P.line(line);
export const draftWords = (name: string) => P.draft(name);
export const approveWords = (count: number) => P.approve(count);
export const withoutWorker = (names: string[]) => P.withoutWorker(names.join(", "));
export const stillWrong = (count: number) => P.stillWrong(count);
/** `here`: the places that this project has taken. */
export const takenWords = ({ taken, total, inProject }: Limits, here: number) => P.places(taken, total, here, inProject);
export const gapWords = (gap: Gap, accept: string[]) => (gap === "Text" ? P.gapText : P.gapProof(accept[gap.Proof] ?? ""));
export const saidWords = (text: string) => P.said(text);
const whereWords = ({ folder, sure }: Ran) => (folder ? P.ranIn(folder) : sure ? "" : P.maybeElsewhere);
const ranWords = (ran: Ran) =>
  [ran.good ? P.ranGood(ran.command, dayAndHour(ran.at)) : P.ranBad(ran.command, ran.code, dayAndHour(ran.at)), whereWords(ran)].filter(Boolean).join(", ");
/** Who or what vouches for a condition: the user, or a command that was seen. */
export function checkWords({ text, at, ran, again }: Check): string {
  if (!ran) return at === null ? text : P.own(text, dayAndHour(at));
  return again === null ? `${ranWords(ran)}.` : `${ranWords(ran)}. ${P.again(dayAndHour(again))}`;
}
/** A command in the list from which he chooses. */
export const runWords = (ran: Ran) => [ran.good ? P.good : P.bad, dayAndHour(ran.at), whereWords(ran)].filter(Boolean).join(" · ");
export const decidesWords = (files: string[]) => P.decides(files.join(", "));
export const willRunWords = (commands: string[]) => P.willRun(commands.map((one) => `\`${one}\``).join(", "));
export const changedWords = ({ how, hour }: ChangedFile) => (how === "Gone" ? P.gone : how === "Added" || hour === null ? P.added : P.changedAt(dayAndHour(hour)));
/** By whom a file was changed, only if somebody was seen to write it. `undefined`: nobody was. */
export function writerWords(how: ChangedFile["how"], writer: { session: number | null } | undefined, sessions: Map<number, Session>): string {
  if (how === "Gone") return "";
  if (!writer) return how === "Changed" ? P.lastByNobody : "";
  return writer.session === null ? P.lastByYou : P.lastBy(sessionName(sessions.get(writer.session)));
}
/** The command that a condition names: the only thing in it between back quotes. As `command_of` of
 * crates/desk-tasks. */
export function commandOf(accept: string): string | null {
  const parts = accept.split("`");
  return parts.length === 3 ? parts[1]!.trim() || null : null;
}
/** All that a condition has between back quotes: the session is asked to run them, one by one. */
export function commandsIn(accept: string): string[] {
  const parts = accept.split("`");
  return parts.length % 2 ? parts.filter((_, n) => n % 2).map((one) => one.trim()).filter(Boolean) : [];
}
export const staleRow = (count: number) => P.staleRow(count);
/** A text that was put in and not sent goes with the program, so after a restart nobody knows. */
export const sentWords = (time: number, before: boolean) => (before ? P.sentBefore(dayAndHour(time)) : P.sent(clock(time)));
/** Over what an earlier run of the program has kept. */
export const fromBefore = (time: number) => P.fromBefore(dayAndHour(time));
export const resultFromBefore = (time: number) => P.resultFromBefore(dayAndHour(time));
export const unsavedWords = (time: number | null) => (time === null ? P.unsaved : P.unsavedBefore(dayAndHour(time)));
export const notKept = (why: string) => P.notKept(why);

const timesOf = (place: string) => ({
  hour: new Intl.DateTimeFormat(place, { hour: "2-digit", minute: "2-digit", hourCycle: "h23" }),
  day: new Intl.DateTimeFormat(place, { day: "numeric", month: "long" }),
});
const TIMES: Record<Language, ReturnType<typeof timesOf>> = { bg: timesOf("bg"), en: timesOf("en-GB") };
const clock = (time: number) => TIMES[language()].hour.format(time);
const day = (time: number) => TIMES[language()].day.format(time);
const dayAndHour = (time: number) => P.dayAndHour(day(time), clock(time));
export function sinceWhen(time: number): string {
  const today = new Date(time).toDateString() === new Date().toDateString();
  return today ? P.sinceHour(clock(time)) : P.sinceDay(day(time), clock(time));
}

export const sessionName = (session: Session | undefined) => (session ? (session.name ?? W.noName) : W.gone);
export const sessionWords = (session: Session | undefined) =>
  session ? `${sessionName(session)} · ${session.program} · ${session.accountName}` : W.gone;

const KINDS: Record<string, string> = inBoth(
  {
    InUse: "Задачите са отворени в друг прозорец.",
    Damaged: "Записът на задачите не може да се прочете. Нищо не е променено в него.",
    Newer: "Задачите са записани от по-нова версия на програмата.",
    InsideProject: "Папката на програмата е вътре в проекта. Задачите не могат да се пазят там.",
    NoTask: "Тази задача вече я няма.",
    NoProject: "Този проект не е познат.",
    NoSession: "Избраната сесия вече не е отворена в този проект.",
    NotLead: "Това може само водещата сесия.",
    OwnWork: "Сесия не може да приеме собствената си задача.",
    BadLimits: "Местата трябва да са между 1 и 100.",
    Folder: "Папката на програмата не може да се отвори.",
    Database: "Не успях да запиша промяната. Нищо не е променено.",
    Drafts: "Задачите имат грешки и нищо не е записано.",
    ChangedAgain: "Междувременно файловете пак се смениха. Виж кои са и натисни отново.",
    NoCommand: "Тази команда вече не се помни. Избери друга или напиши как го провери ти.",
    EndedBadly: "Същата команда после завърши с грешка, затова не може да е проверката.",
    Gaps: "Има условие без проверка, затова остава за преглед.",
    unknown: "Не стана. Опитай пак.",
  },
  {
    InUse: "The tasks are open in another window.",
    Damaged: "The record of the tasks cannot be read. Nothing in it was changed.",
    Newer: "The tasks were saved by a newer version of the program.",
    InsideProject: "The program folder is inside the project. The tasks cannot be kept there.",
    NoTask: "This task is no longer there.",
    NoProject: "This project is not known.",
    NoSession: "The chosen session is no longer open in this project.",
    NotLead: "Only the lead session can do this.",
    OwnWork: "A session cannot accept its own task.",
    BadLimits: "The limits must be between 1 and 100.",
    Folder: "The program folder cannot be opened.",
    Database: "The change could not be saved. Nothing was changed.",
    Drafts: "The tasks have errors, and nothing was saved.",
    ChangedAgain: "The files changed again in the meantime. See which ones and press again.",
    NoCommand: "This command is no longer remembered. Choose another one, or write how you checked it.",
    EndedBadly: "The same command ended with an error later, so it cannot be the check.",
    Gaps: "A condition has no check, so the task stays for review.",
    unknown: "That did not work. Try again.",
  },
);

/** What a command refused, or what the host said when it could not do something. */
export function troubleWords(why: unknown): string {
  const trouble = why as Partial<Trouble> | null;
  if (typeof why === "string") return why;
  if (why instanceof Error) return why.message;
  switch (trouble?.kind) {
    case "Text":
      return P.textRefused(faultWords((trouble as { of: Fault }).of).toLowerCase());
    case "Not":
      return P.changedTo(STATES[(trouble as { of: State }).of]);
    default:
      return KINDS[trouble?.kind ?? ""] ?? KINDS.unknown!;
  }
}
export const lateWords = () => P.late;
export const alreadyTaken = () => P.alreadyTaken;
export const couldNotHand = (why: string) => P.couldNotHand(why);
export const couldNotStop = (why: string) => P.couldNotStop(why);
export const notRunning = () => P.notRunning;

/** The form of a proposal, for the one who has to correct one and for the lead session. The program reads both,
 * whatever its own language (crates/desk-tasks/src/form.rs): none of these words is changed for a better one. */
export const FORMS = {
  bg: `=== ЗАДАЧИ ===
Задача: Класиране
Цел: Промени само логиката за класиране.
  Ред с два интервала отпред продължава горния.
Резултат: Разлики в кода и засегнати файлове
Файл: src/search
Зависи от: Каталог
Приемане: Точният номер е на първо място
=== КРАЙ ===`,
  en: `=== TASKS ===
Task: Ranking
Goal: Change only the logic of the ranking.
  A line with two spaces in front goes on from the one above.
Result: Differences in the code and the files changed
File: src/search
Depends on: Catalogue
Accepted when: The exact number comes first
=== END ===`,
};
export const form = () => FORMS[language()];
const formLines = () => form().split("\n");

/** What goes to the sessions: the user sees it whole before he hands it over, so it is in his language. */
const T = inBoth(
  {
    task: (number: number, name: string) => `Задача №${number} „${name}“`,
    goal: (goal: string) => `Цел:\n${goal}`,
    expected: (expected: string) => `Какво да върнеш:\n${expected}`,
    files: (files: string) => `Може да променяш само:\n${files}`,
    onlyReads: "Не променяй файлове: тази задача само чете.",
    stands: (tasks: string) => `Стъпва на:\n${tasks}`,
    accept: (accept: string) => `Приема се, когато:\n${accept}`,
    note: (note: string) => `Това е нов опит. Бележка:\n${note}`,
    alone: "Командите в обратни кавички пускай всяка сама, точно както е написана: така се вижда как е завършила.",
    end: "Накрая напиши какво връщаш, кои файлове си променил и как е проверено всяко условие.",

    result: (number: number, name: string, worker: string) => `Резултат от задача №${number} „${name}“ (${worker})`,
    wasExpected: (expected: string) => `Какво се очакваше:\n${expected}`,
    returned: (text: string) => `Какво върна:\n${text}`,
    changed: (files: string) => `Променени файлове:\n${files}`,
    noneNamed: "Не са посочени.",
    outside: (file: string) => `${file} (задачата не е имала право да го променя)`,
    checked: (proofs: string) => `Проверка по условията:\n${proofs}`,
    own: (texts: string) => `Проверено от мен: ${texts}`,
    said: (texts: string) => `Сесията казва, непроверено: ${texts}`,
    before: (texts: string) => `Записано преди 0.6.0, не се знае от кого: ${texts}`,
    failed: (words: string) => `Проверката не мина. ${words}`,
    noProof: "Няма проверка.",
    stale: (files: string) => `Сменени след проверката ми, нужна е нова:\n${files}`,
  },
  {
    task: (number, name) => `Task #${number} “${name}”`,
    goal: (goal) => `Goal:\n${goal}`,
    expected: (expected) => `What to return:\n${expected}`,
    files: (files) => `You may change only:\n${files}`,
    onlyReads: "Do not change any files: this task only reads.",
    stands: (tasks) => `Builds on:\n${tasks}`,
    accept: (accept) => `Accepted when:\n${accept}`,
    note: (note) => `This is a new attempt. Note:\n${note}`,
    alone: "Run each command in back quotes by itself, exactly as written: that way it is seen how it ended.",
    end: "At the end, write what you return, which files you changed and how each condition was checked.",

    result: (number, name, worker) => `Result of task #${number} “${name}” (${worker})`,
    wasExpected: (expected) => `What was expected:\n${expected}`,
    returned: (text) => `What it returned:\n${text}`,
    changed: (files) => `Changed files:\n${files}`,
    noneNamed: "None listed.",
    outside: (file) => `${file} (the task was not allowed to change it)`,
    checked: (proofs) => `Check against the conditions:\n${proofs}`,
    own: (texts) => `Checked by me: ${texts}`,
    said: (texts) => `The session says, not checked: ${texts}`,
    before: (texts) => `Written before 0.6.0, it is not known by whom: ${texts}`,
    failed: (words) => `The check did not pass. ${words}`,
    noProof: "Not checked.",
    stale: (files) => `Changed after my check, a new one is needed:\n${files}`,
  },
);

const list = (all: string[]) => all.map((one) => `- ${one}`).join("\n");
const numbered = (all: string[]) => all.map((one, n) => `${n + 1}. ${one}`).join("\n");

/** What a session gets for its task: all of it, and nothing that the user does not see here. */
export function assignment({ task, depends }: Detail): string {
  const parts = [T.task(task.number, task.name), T.goal(task.goal), T.expected(task.expected), task.files.length ? T.files(list(task.files)) : T.onlyReads];
  if (depends.length) parts.push(T.stands(list(depends.map((d) => `${taskName(d.number, d.name)} (${STATES[d.state]})`))));
  parts.push(T.accept(numbered(task.accept)));
  if (task.accept.some((one) => commandsIn(one).length)) parts.push(T.alone);
  if (task.note) parts.push(T.note(task.note));
  parts.push(T.end);
  return parts.join("\n\n");
}

/** What the lead session gets for a result. */
export function report({ task, outside, stale }: Detail, worker: string): string {
  const outcome = task.outcome ?? { text: "", files: [], proofs: [] };
  const files = outcome.files.map((file) => (outside.includes(file) ? T.outside(file) : file));
  const texts = (all: { accept: number; text: string }[], n: number) => all.filter((one) => one.accept === n).map((one) => one.text).join("; ");
  /** The last check decides, as in `gaps` of desk-tasks. */
  const vouches = (n: number) => {
    const last = task.checks.findLast((one) => one.accept === n);
    if (last?.ran) return last.ran.good ? `${checkWords(last)} ${W.onlySeen}` : T.failed(checkWords(last));
    if (last) {
      const words = last.kind === "Own" ? T.own : T.before;
      return words(texts(task.checks.filter((one) => one.kind === last.kind), n));
    }
    const said = texts(outcome.proofs, n);
    return said ? T.said(said) : T.noProof;
  };
  const proofs = task.accept.map((accept, n) => `${n + 1}. ${accept}\n   ${vouches(n)}`);
  const parts = [
    T.result(task.number, task.name, worker),
    T.wasExpected(task.expected),
    T.returned(outcome.text),
    T.changed(files.length ? list(files) : T.noneNamed),
    T.checked(proofs.join("\n")),
  ];
  if (stale.files.length) parts.push(T.stale(list(stale.files.map((one) => one.path))));
  return parts.join("\n\n");
}

/** Every pair of texts of this file, for the check of the two languages. */
export const ALL_TEXTS = { W, GROUPS, FAILURES, S, STATES, P, FAULTS, FIELDS, MARKS, KINDS, T };
