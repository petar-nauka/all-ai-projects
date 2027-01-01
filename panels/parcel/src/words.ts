import type { Checked, Counted, Drafted, Finished, InCommon, LeftOut, Line, Many, Take, Trouble, View, Why } from "./bridge";
import { count, inBoth, language, NAME, number } from "../../../words/both.ts";
import type { Did } from "./choices";

/** What the texts of the sessions hold, and what the programs know of them on another computer. */
export const TALKS = inBoth(
  {
    hold: "В тях е всичко, което си писал и което са ти отговорили. Ако някога си поставил там парола или ключ, и той е във файла.",
    anew: "Файлът е от друг компютър. Текстът на сесиите ще се вижда. Claude Code и Codex не помнят разговора тук, но с първото съобщение можеш да им дадеш текста.",
    anewOthers: "Файлът е от друг компютър. На сесия, която няма нито запис, нито свой разговор тук, ще се вижда текстът, а с първото съобщение можеш да го дадеш на програмата.",
    anewHere: "Файлът е от друг компютър. Сесия, която вече има свой разговор тук, продължава с него. При останалите ще се вижда текстът, а с първото съобщение можеш да го дадеш на програмата.",
  },
  {
    hold: "They hold everything you wrote and every answer. If you ever pasted a password or a key there, it is in the file too.",
    anew: "The file is from another computer. You will see the text of the sessions. Claude Code and Codex do not remember the conversation here, but you can give them the text with your first message.",
    anewOthers: "The file is from another computer. For a session with neither a record nor its own conversation here you will see the text, and you can give it to the program with your first message.",
    anewHere: "The file is from another computer. A session that already has its own conversation here goes on with it. For the others you will see the text, and you can give it to the program with your first message.",
  },
);

/** The records of Claude Code itself, with which the same conversations go on. */
export const RECORDS = inBoth(
  {
    tick: "И записите на Claude Code, за да продължат самите разговори",
    hold: "В тях е всичко, което сесиите са прочели: файлове, резултати от команди, също пароли и ключове, ако са ги виждали.",
    none: "не са намерени",
    noRecord: (names: string) => `Не е намерен запис на Claude Code за ${names}. На друг компютър ще се вижда само текстът.`,
    come: (n: number) => `Във файла ${n === 1 ? "е и записът" : "са и записите"} на Claude Code за ${count(n, "сесия", "сесии")}. Така разговорът продължава тук, в акаунта на сесията. Ако записът вече е в този акаунт или сесията има свой разговор тук, остава тукашното.`,
    trust: "Взимай записи само от човек, на когото вярваш. Тук разговорът започва в „Разговор“ и разрешаваш ти. В терминал може да продължи и с целта и задачите по график, които е имал там.",
    came: (n: number) => `Със ${n === 1 ? "записа" : "записите"} на Claude Code: ${count(n, "сесия", "сесии")}. ${n === 1 ? "Разговорът ѝ може" : "Разговорите им могат"} да ${n === 1 ? "продължи" : "продължат"} оттам, докъдето ${n === 1 ? "е стигнал" : "са стигнали"}.`,
    without: (names: string) => `Записът на Claude Code не е взет за ${names}: вече е в акаунта, сесията има свой разговор тук или акаунтът ѝ чака.`,
  },
  {
    tick: "Claude Code’s own records too, so that the conversations themselves can continue",
    hold: "They hold everything the sessions have read: files, results of commands, and passwords and keys if they saw any.",
    none: "none found",
    noRecord: (names) => `Claude Code’s own record was not found for ${names}. On another computer only the text will be seen.`,
    come: (n) => `The file also has Claude Code’s own ${n === 1 ? "record" : "records"} for ${count(n, "session", "sessions")}. This way the conversation continues here, in the account of the session. If the record is already in that account, or the session has its own conversation here, the one here stays.`,
    trust: "Import records only from someone you trust. Here the conversation opens in “Conversation”, and you give permission. In a terminal it may also continue with the goal and the scheduled tasks it had on the other computer.",
    came: (n) => `With Claude Code’s own ${n === 1 ? "record" : "records"}: ${count(n, "session", "sessions")}. ${n === 1 ? "Its conversation" : "Their conversations"} can continue from where ${n === 1 ? "it" : "they"} stopped.`,
    without: (names) => `Claude Code’s own record was not imported for ${names}: it is already in the account, the session has its own conversation here, or its account is waiting.`,
  },
);

// Every word of the pages, but what a refusal says: that comes from desk-parcel.
export const W = inBoth(
  {
    cancel: "Откажи",
    close: "Затвори",
    stop: "Спри",
    stopping: "Спирам…",
    again: "Опитай пак",
    show: "Покажи",
    more: "Покажи още",

    // „Запази проекта“
    saveIntro: "Един файл на диск, който ти избереш. Нищо не се качва в интернет.",
    counting: "Преглеждам папката на проекта…",
    noFolder: "Папката на проекта я няма. Може да се запазят само текстовете на сесиите.",
    files: "С файловете на проекта",
    git: "Историята на Git",
    kept: "Текстовете на сесиите",
    keptHint: "Влизат винаги",
    again_: "Остават настрана, защото програмите ги правят наново. Сложи отметка, ако някоя ти трябва.",
    keys: "Тези файлове приличат на ключове и пароли. Кои да влязат? Без отметка остават само тук.",
    heavy: "Най-големите папки и файлове",
    heavyHint: "Махни отметката на това, което не ти трябва.",
    lock: "Заключи файла с парола",
    open: "Файлът не е заключен: който го държи, може да го прочете.",
    never: "Входовете ти и ключовете от „Тайни“ никога не влизат. На другия компютър влизаш и ги добавяш наново.",
    locked: "Без паролата не се вижда кой проект е и какво има в него. Виждат се името на файла, кога е направен и колко е голям.",
    lost: `Забравена парола не може да се върне: без нея файлът не се отваря от никого, и от ${NAME} не.`,
    password: "Парола",
    passwordAgain: "Още веднъж",
    passwordHint: "Поне 12 знака: латински букви, цифри и знаци.",
    differ: "Двете пароли не са еднакви.",
    makeUp: "Измисли ми парола",
    madeUp: `Запиши я сега, на друго място, не до файла. ${NAME} не я помни.`,
    reveal: "Виж я",
    hide: "Скрий я",
    copy: "Копирай я",
    copied: "Копирана е. След 30 секунди се маха от копираното.",
    save: "Избери къде и запази…",
    saving: "Записвам и проверявам…",
    fold: "Продължи да работиш",
    foldHint: "Запазването продължава горе вдясно, а ти можеш да работиш.",
    withoutUnread: "Запази без непрочетеното",
    savedLocked: "Отваря се само с паролата.",
    showFile: "Покажи файла",

    // „Вземи проект“, „Провери копието“
    bringTitle: "Вземи проект",
    checkTitle: "Провери копието",
    bringIntro: `Избери файл, който ${NAME} е запазил. Първо го проверявам. Нищо тук не се променя, преди да избереш какво да се вземе.`,
    checkIntro: `Избери файл, който ${NAME} е запазил. Прочитам го целия и сравнявам всяка част с това, което е било записано. Нищо тук не се променя.`,
    chooseFile: "Избери файл…",
    otherFile: "Друг файл…",
    onlyCheck: "Провери копието…",
    checking: "Проверявам целия файл…",
    unlock: "Отвори",
    newer: "Във файла има и нещо от по-нова версия, което тази не познава. То няма да се вземе.",
    bringIt: "Вземи го тук…",
    differences: "Покажи разликите",
    same: "Същият е, покажи разликите",
    apart: "Отделен проект",
    where: "Къде да е папката на проекта?",
    whereHint: "Избери празна папка, или направи нова в прозореца за избор.",
    whereNoFiles: "Във файла няма файлове на проекта, само текстовете на сесиите. Посочи папката му тук.",
    chooseFolder: "Избери празна папка…",
    pointFolder: "Посочи папката…",
    otherFolder: "Избери друга папка…",
    comparing: "Сравнявам с това, което е тук…",
    lostFolder: "Ако дискът не е включен, включи го и опитай пак. Ако папката е изтрита, може да се направи наново от файла.",
    restore: "Върни папката от файла",
    noDifferences: "Няма разлики: проектът тук е същият като във файла.",
    forAll: "За всички:",
    replaced: "Това, което се заменя, първо се пази в отделен файл. Ще можеш да го отвориш.",
    noTexts: "Пазенето на текстове тук е изключено, затова текстовете на сесиите не се вземат.",
    wait: "Нека чакат",
    waitHint: "Сесиите, които чакат, се виждат, но не се пускат. Акаунтът им ще е в „Акаунти“, махнат от списъка: върни го и влез в него.",
    take: "Вземи избраното",
    takeNew: "Вземи проекта",
    bringing: "Вземам…",
    bringingHint: "Първо подготвям всичко отстрани. После сменям файловете: оттам нататък не се спира.",
    late: "Спирането дойде късно: проектът вече беше взет.",
    openProject: "Отвори проекта",
    wayBack: "Искаш файл обратно? Натисни „Покажи“ и отвори файла с двойно щракване: в „files“ всичко е подредено както в проекта. Копирай го оттам на мястото му. Чернова може само да се прочете там, не се връща в програмата.",
    textsHint: "Може само да се прочете там, не се връща в програмата.",
    before: "Заменено при предишно вземане",
    stayedHint: "Вземи същия файл още веднъж, за да ги видиш пак.",
    waiting: "Виж какво чака",
    back: "Назад",
    nothingChosen: "Затова нищо не е избрано. Ако не са един и същ проект, натисни „Назад“ и избери „Отделен проект“.",
    otherMark: "Проектът тук вече е запазван отделно. Ако вземеш нещо, той ще се води един и същ с този във файла.",
    changed: "Какво се промени тук",
    unwanted: "Ако нещо от новото не ти трябва, можеш да го изтриеш: преди вземането го нямаше.",

    // At the start of the program
    resuming: "Довършвам едно вземане, което беше прекъснато…",
    resumedTitle: "Прекъснато вземане",
    onward: "Продължи",
    away: "Ако е на външен диск, включи го и опитай пак. Можеш и да продължиш: при следващото пускане ще попитам пак.",
    giveUp: "Откажи вземането…",
    giveUpTitle: "Да се откажа ли от това вземане?",
    giveUpText: "Прави го само ако папката я няма завинаги. Проектът остава в списъка, но взетото от файла се губи. Самият файл не се пипа.",
    giveUpDo: "Откажи се",


    // With something put in them
    nothingChanged: "Нищо не е променено тук.",
    named: (name: string) => `„${name}“`,
    files_: (n: number) => count(n, "файл", "файла"),
    sessions: (n: number) => count(n, "сесия", "сесии"),
    /** What of his unsaved text goes into the file, before he saves. */
    unsaved: {
      always: (names: string) => `Незаписаното в ${names} влиза като чернова: в самия файл е това, което е на диска.`,
      withTick: (names: string) => `Незаписаното в ${names} влиза само ако горе сложиш отметка на файла: прилича на ключ.`,
      withTicks: (names: string) => `Незаписаното в ${names} влиза само ако горе сложиш отметка на файловете: приличат на ключове.`,
      never: (names: string) => `Незаписаното в ${names} не влиза: това е вход, а входовете не излизат от този компютър.`,
      lost: (names: string) => `Незаписаното в ${names} не влиза, защото не можа да стане чернова.`,
    },
    saveTitle: (name: string) => `Запази „${name}“`,
    most: (size: string) => `Файлът ще е най-много ${size}.`,
    saves: (name: string) => `Запазвам „${name}“…`,
    savedLine: (name: string) => `Запазен и проверен е „${name}“.`,
    saved: (size: string) => `Запазен и проверен: ${size}.`,
    why: {
      madeAgain: "Програмите ги правят наново",
      key: "Приличат на ключове и са без отметка",
      login: "Входове: те никога не влизат",
      notChosen: "Без отметка",
      unread: "Не се прочетоха",
      link: "Водят към друго място на диска",
      name: "Името им не може да се запише на всеки компютър",
      gitNotWhole: "История на Git, която не може да се пренесе цяла",
      gitProgram: "Настройки и програми на Git, които са само за този компютър",
      gitPart: "Части от хранилище, които важат само за тази папка",
      damaged: "Повредени запазени текстове",
    },
    leftOut: (n: string) => `Какво остана извън файла (${n})`,
    whole: (name: string, when: string, computer: string, sessions: string, files: string, size: string) => `Цял е: „${name}“, ${when}, от ${computer}. ${sessions}, ${files}, ${size}.`,
    withoutFiles: "без файловете на проекта",
    known: (name: string) => `Това е проектът „${name}“ от списъка.`,
    alike: (name: string) => `Тук вече има проект „${name}“. Същият ли е?`,
    common: {
      noneHere: "Тук няма файлове, затова не може да се види дали е същият проект.",
      noneThere: "Във файла няма файлове на проекта, затова не може да се види дали е същият проект.",
      strangers: "Двата проекта нямат нито един еднакъв файл. Вероятно са различни.",
      strangersOne: (there: string, here: string) => `Двата проекта имат само 1 еднакъв файл (във файла са ${there}, тук са ${here}). Вероятно са различни.`,
      strangersFew: (same: string, there: string, here: string) => `Двата проекта имат само ${same} еднакви файла (във файла са ${there}, тук са ${here}). Вероятно са различни.`,
      same: (same: string, there: string, here: string) => `Еднакви файлове: ${same} (във файла са ${there}, тук са ${here}).`,
      none: (there: string, here: string) => `Няма еднакви файлове (във файла са ${there}, тук са ${here}).`,
      history: "Историята на Git има общо начало.",
    },
    groups: {
      both: "Различно на двете места",
      there: "По-ново във файла",
      here: "По-ново тук",
      all: (there: string, here: string, both: string) => `По-ново във файла: ${there} · По-ново тук: ${here} · Различно на двете места: ${both}`,
    },
    what: { git: "история на Git", session: "сесия", draft: "незаписан текст" },
    /** What became of one in each of the two places. */
    places: {
      there: (when: string) => `във файла: ${when}`,
      here: (when: string) => `тук: ${when}`,
      goneThere: "изтрито във файла",
      goneHere: "изтрито тук",
      notThere: "го няма във файла",
      notHere: "го няма тук",
      noSessionThere: "я няма във файла",
      noSessionHere: "я няма тук",
    },
    takes: { both: "И двете", without: "Остави без него", here: "Тукашното", gone: "Махни и тук", new: "Вземи го", there: "От файла" },
    undecided: "Остава едно нещо, за което не е избрано.",
    undecidedMany: (n: string) => `Остават ${n} неща, за които не е избрано.`,
    new: (files: string, sessions: string) => `Ще се вземат ${files} и ${sessions} в:`,
    account: (program: string, name: string) => `Тук няма „${program} · ${name}“. С кой акаунт да са сесиите му?`,
    did: {
      fresh: (n: string) => `Ново тук (${n})`,
      replaced: (n: string) => `Заменено (${n})`,
      gone: (n: string) => `Махнато и тук (${n})`,
      both: (n: string) => `Взето до тукашното (${n})`,
    },
    gone: (n: string) => `Махни и тук изтритото (${n})`,
    brought: (what: string) => `Взето: ${what}.`,
    history: "историята на Git",
    histories: (n: string) => `${n} истории на Git`,
    drafts: (n: number) => count(n, "незаписан текст", "незаписани текста"),
    removed: (n: string) => `Махнато и тук: ${n}.`,
    nothingCame: "Всичко тук остана каквото беше.",
    keptIn: (file: string) => `Замененото е запазено в „${file}“.`,
    textsIn: (file: string) => `Предишният текст на сесиите е запазен в „${file}“.`,
    stayed: "Едно нещо се промени или беше заето, докато избираше. Остана тукашното:",
    stayedMany: (n: string) => `${n} неща се промениха или бяха заети, докато избираше. Останаха тукашните:`,
    undone: (name: string) => `Вземането на „${name}“ беше прекъснато и е върнато назад: проектът е какъвто беше. Вземи го пак от файла.`,
    finished: (name: string) => `Вземането на „${name}“ беше прекъснато и сега е довършено.`,
    folderAway: (name: string, folder: string) => `Вземането на „${name}“ беше прекъснато, а папката му сега я няма: ${folder}`,
    failed: (why: string) => `Не стана. (${why})`,
  },
  {
    cancel: "Cancel",
    close: "Close",
    stop: "Stop",
    stopping: "Stopping…",
    again: "Try again",
    show: "Show",
    more: "Show more",

    saveIntro: "One file on a disk that you choose. Nothing is uploaded to the internet.",
    counting: "Looking through the project folder…",
    noFolder: "The project folder is not there. Only the texts of the sessions can be saved.",
    files: "With the project’s files",
    git: "Git history",
    kept: "Texts of the sessions",
    keptHint: "Always included",
    again_: "These are left out, because the programs make them again. Tick any that you need.",
    keys: "These files look like keys and passwords. Which ones should go in? Without a tick they stay only here.",
    heavy: "The largest folders and files",
    heavyHint: "Untick whatever you do not need.",
    lock: "Lock the file with a password",
    open: "The file is not locked: whoever has it can read it.",
    never: "Your logins and the keys from “Secrets” never go in. On the other computer you log in and add them again.",
    locked: "Without the password nobody can see which project it is or what is in it. What can be seen is the file name, when it was made and how large it is.",
    lost: `A forgotten password cannot be recovered: without it nobody can open the file, not even the app.`,
    password: "Password",
    passwordAgain: "Once more",
    passwordHint: "At least 12 characters: Latin letters, digits and symbols.",
    differ: "The two passwords are not the same.",
    makeUp: "Make up a password for me",
    madeUp: `Write it down now, somewhere else, not next to the file. The app does not remember it.`,
    reveal: "Show it",
    hide: "Hide it",
    copy: "Copy it",
    copied: "Copied. After 30 seconds it is removed from the clipboard.",
    save: "Choose where and save…",
    saving: "Writing and checking…",
    fold: "Go on working",
    foldHint: "Saving goes on at the top right while you work.",
    withoutUnread: "Save without what was not read",
    savedLocked: "It opens only with the password.",
    showFile: "Show the file",

    bringTitle: "Import a project",
    checkTitle: "Check the copy",
    bringIntro: `Choose a file saved by the app. It is checked first. Nothing here is changed before you choose what to import.`,
    checkIntro: `Choose a file saved by the app. The whole of it is read, and each part is compared with what was written. Nothing here is changed.`,
    chooseFile: "Choose a file…",
    otherFile: "Another file…",
    onlyCheck: "Check the copy…",
    checking: "Checking the whole file…",
    unlock: "Open",
    newer: "The file also has something from a newer version that this one does not recognise. It will not be imported.",
    bringIt: "Import it here…",
    differences: "Show the differences",
    same: "It is the same, show the differences",
    apart: "A separate project",
    where: "Where should the project folder be?",
    whereHint: "Choose an empty folder, or make a new one in the window that opens.",
    whereNoFiles: "The file has no project files, only the texts of the sessions. Choose the project’s folder here.",
    chooseFolder: "Choose an empty folder…",
    pointFolder: "Choose the folder…",
    otherFolder: "Choose another folder…",
    comparing: "Comparing with what is here…",
    lostFolder: "If the disk is not connected, connect it and try again. If the folder has been deleted, it can be made again from the file.",
    restore: "Restore the folder from the file",
    noDifferences: "No differences: the project here is the same as in the file.",
    forAll: "For all:",
    replaced: "Whatever is replaced is first kept in a separate file. You will be able to open it.",
    noTexts: "Keeping texts is switched off here, so the texts of the sessions are not imported.",
    wait: "Let them wait",
    waitHint: "The sessions that are waiting can be seen but not started. Their account will be in “Accounts”, removed from the list: put it back and log in to it.",
    take: "Import what is chosen",
    takeNew: "Import the project",
    bringing: "Importing…",
    bringingHint: "First everything is prepared to one side. Then the files are changed: from that point on it cannot be stopped.",
    late: "The stop came too late: the project had already been imported.",
    openProject: "Open the project",
    wayBack: "Want a file back? Press “Show” and open the file with a double click: in “files” everything is arranged as in the project. Copy it from there to its place. A draft can only be read there; it does not go back into the program.",
    textsHint: "It can only be read there; it does not go back into the program.",
    before: "Replaced by an earlier import",
    stayedHint: "Import the same file once more to see them again.",
    waiting: "See what is waiting",
    back: "Back",
    nothingChosen: "That is why nothing is chosen. If they are not the same project, press “Back” and choose “A separate project”.",
    otherMark: "The project here has already been saved separately. If you import anything, it will count as the same one as in the file.",
    changed: "What changed here",
    unwanted: "If you do not need something that is new, you can delete it: it was not here before the import.",

    resuming: "Finishing an import that was interrupted…",
    resumedTitle: "Interrupted import",
    onward: "Continue",
    away: "If it is on an external disk, connect it and try again. You can also continue: at the next start you will be asked again.",
    giveUp: "Give up the import…",
    giveUpTitle: "Give up this import?",
    giveUpText: "Do this only if the folder is gone for good. The project stays in the list, but what was imported from the file is lost. The file itself is not touched.",
    giveUpDo: "Give up",

    nothingChanged: "Nothing here has been changed.",
    named: (name) => `“${name}”`,
    files_: (n) => count(n, "file", "files"),
    sessions: (n) => count(n, "session", "sessions"),
    unsaved: {
      always: (names) => `What is not saved in ${names} goes in as a draft: the file itself holds what is on the disk.`,
      withTick: (names) => `What is not saved in ${names} goes in only if you tick the file above: it looks like a key.`,
      withTicks: (names) => `What is not saved in ${names} goes in only if you tick the files above: they look like keys.`,
      never: (names) => `What is not saved in ${names} does not go in: it is a login, and logins never leave this computer.`,
      lost: (names) => `What is not saved in ${names} does not go in, because it could not be made into a draft.`,
    },
    saveTitle: (name) => `Save “${name}”`,
    most: (size) => `The file will be at most ${size}.`,
    saves: (name) => `Saving “${name}”…`,
    savedLine: (name) => `“${name}” is saved and checked.`,
    saved: (size) => `Saved and checked: ${size}.`,
    why: {
      madeAgain: "The programs make them again",
      key: "They look like keys and are not ticked",
      login: "Logins: they never go in",
      notChosen: "Not ticked",
      unread: "They could not be read",
      link: "They lead to another place on the disk",
      name: "Their names cannot be written on every computer",
      gitNotWhole: "Git history that cannot be carried over whole",
      gitProgram: "Git settings and programs that are only for this computer",
      gitPart: "Parts of a repository that apply only to this folder",
      damaged: "Damaged kept texts",
    },
    leftOut: (n) => `What was left out of the file (${n})`,
    whole: (name, when, computer, sessions, files, size) => `It is whole: “${name}”, ${when}, from ${computer}. ${sessions}, ${files}, ${size}.`,
    withoutFiles: "without the project’s files",
    known: (name) => `This is the project “${name}” from the list.`,
    alike: (name) => `There is already a project “${name}” here. Is it the same one?`,
    common: {
      noneHere: "There are no files here, so there is no way to tell whether it is the same project.",
      noneThere: "The file has no project files, so there is no way to tell whether it is the same project.",
      strangers: "The two projects do not have a single identical file. They are probably different.",
      strangersOne: (there, here) => `The two projects have only 1 identical file (${there} in the file, ${here} here). They are probably different.`,
      strangersFew: (same, there, here) => `The two projects have only ${same} identical files (${there} in the file, ${here} here). They are probably different.`,
      same: (same, there, here) => `Identical files: ${same} (${there} in the file, ${here} here).`,
      none: (there, here) => `No identical files (${there} in the file, ${here} here).`,
      history: "The Git history has a common beginning.",
    },
    groups: {
      both: "Different in the two places",
      there: "Newer in the file",
      here: "Newer here",
      all: (there, here, both) => `Newer in the file: ${there} · Newer here: ${here} · Different in the two places: ${both}`,
    },
    what: { git: "Git history", session: "session", draft: "unsaved text" },
    places: {
      there: (when) => `in the file: ${when}`,
      here: (when) => `here: ${when}`,
      goneThere: "deleted in the file",
      goneHere: "deleted here",
      notThere: "not in the file",
      notHere: "not here",
      noSessionThere: "not in the file",
      noSessionHere: "not here",
    },
    takes: { both: "Both", without: "Leave it out", here: "The one here", gone: "Remove it here too", new: "Import it", there: "From the file" },
    undecided: "There is one thing left to choose.",
    undecidedMany: (n) => `There are ${n} things left to choose.`,
    new: (files, sessions) => `${files} and ${sessions} will be imported into:`,
    account: (program, name) => `There is no “${program} · ${name}” here. Which account should its sessions use?`,
    did: {
      fresh: (n) => `New here (${n})`,
      replaced: (n) => `Replaced (${n})`,
      gone: (n) => `Removed here too (${n})`,
      both: (n) => `Put beside the one here (${n})`,
    },
    gone: (n) => `Also remove here what was deleted there (${n})`,
    brought: (what) => `Imported: ${what}.`,
    history: "the Git history",
    histories: (n) => `${n} Git histories`,
    drafts: (n) => count(n, "unsaved text", "unsaved texts"),
    removed: (n) => `Removed here too: ${n}.`,
    nothingCame: "Everything here stayed as it was.",
    keptIn: (file) => `What was replaced is kept in “${file}”.`,
    textsIn: (file) => `The previous text of the sessions is kept in “${file}”.`,
    stayed: "One thing changed or was in use while you were choosing. The one here was kept:",
    stayedMany: (n) => `${n} things changed or were in use while you were choosing. Those here were kept:`,
    undone: (name) => `The import of “${name}” was interrupted and has been undone: the project is as it was. Import it again from the file.`,
    finished: (name) => `The import of “${name}” was interrupted and has now been finished.`,
    folderAway: (name, folder) => `The import of “${name}” was interrupted, and its folder is not there now: ${folder}`,
    failed: (why) => `It did not work. (${why})`,
  },
);

/** Under an account of the file that is paid with a key. */
export const PAID = inBoth(
  {
    about: (name: string) =>
      `Там „${name}“ не е вход в Claude: отговаря друг модел и се плаща с ключ. Ключът не е във файла. Ако сесиите чакат, върни после „${name}“ от „Акаунти“ и му избери свой ключ. Не влизай в него с акаунта си в Claude.`,
  },
  {
    about: (name) =>
      `“${name}” is not a login to Claude there: another model answers and is paid for with a key. The key is not in the file. If the sessions are waiting, put “${name}” back from “Accounts” later and choose a key of your own for it. Do not log in to it with your Claude account.`,
  },
);

export { number };
export const filesWords = (n: number) => W.files_(n);

/** As `size` of desk-parcel says it. */
export function size(bytes: number) {
  if (bytes < 1024) return `${bytes} B`;
  const [n, unit] = bytes < 1024 ** 2 ? [bytes / 1024, "KB"] : bytes < 1024 ** 3 ? [bytes / 1024 ** 2, "MB"] : [bytes / 1024 ** 3, "GB"];
  const said = n.toFixed(1).replace(".0", "");
  return `${language() === "bg" ? said.replace(".", ",") : said} ${unit}`;
}
export const manyWords = ({ many, len }: Many) => `${filesWords(many)}, ${size(len)}`;

/** What of his unsaved text goes into the file, before he saves. `lost`: no draft keeps it. */
export const unsavedWords = (docs: { name: string; goes: Drafted["goes"] | "lost" }[]) =>
  (["always", "withTick", "never", "lost"] as const)
    .map((goes) => {
      const names = docs.filter((doc) => doc.goes === goes).map(({ name }) => W.named(name));
      if (!names.length) return "";
      return W.unsaved[goes === "withTick" && names.length > 1 ? "withTicks" : goes](names.join(", "));
    })
    .filter(Boolean)
    .join(" ");

const two = (n: number) => String(n).padStart(2, "0");
/** For the name of the file: `2026-12-30 02-10`. */
export const stamp = (at: Date) => `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())} ${two(at.getHours())}-${two(at.getMinutes())}`;
export const when = (ms: number) => {
  const at = new Date(ms);
  return `${[two(at.getDate()), two(at.getMonth() + 1), at.getFullYear()].join(language() === "bg" ? "." : "/")}, ${two(at.getHours())}:${two(at.getMinutes())}`;
};

export const saveTitle = (name: string) => W.saveTitle(name);
/** What is packed takes less, so this is the most that it can be. */
export const sizeWords = (most: number) => W.most(size(most));
/** The one line of a saving that is folded. */
export const savesWords = (name: string) => W.saves(name);
export const savedLineWords = (name: string) => W.savedLine(name);
export const savedWords = (len: number) => W.saved(size(len));
export const gitWords = ({ git }: Counted) => size(git.len);
export const farWords = ({ done, all }: { done: number; all: number }) => (all ? `${Math.min(100, Math.floor((done / all) * 100))}%` : "");

/** What he may act on stands first. */
export const leftOutGroups = (all: LeftOut[]) =>
  (["unread", "damaged", "key", "notChosen", "gitNotWhole", "madeAgain", "login", "link", "name", "gitProgram", "gitPart"] as Why[])
    .map((why) => ({ why, words: W.why[why], paths: all.filter((one) => one.why === why).map((one) => one.path) }))
    .filter(({ paths }) => paths.length);
export const leftOutWords = (n: number) => W.leftOut(number(n));

export const wholeWords = (c: Checked) => W.whole(c.name, when(c.at), c.computer, W.sessions(c.sessions), c.hasFiles ? filesWords(c.files) : W.withoutFiles, size(c.len));
export const knownWords = (name: string) => W.known(name);
export const alikeWords = (name: string) => W.alike(name);

/** For „Същият е“: what the two have in common, before he chooses. */
export const commonWords = ({ same, there, here, history }: InCommon, strangers: boolean) => {
  const places = [number(there), number(here)] as const;
  if (strangers && (!there || !here)) return there ? W.common.noneHere : W.common.noneThere;
  if (strangers) return !same ? W.common.strangers : same === 1 ? W.common.strangersOne(...places) : W.common.strangersFew(number(same), ...places);
  const files = same ? W.common.same(number(same), ...places) : W.common.none(...places);
  return history ? `${files} ${W.common.history}` : files;
};

/** Their titles are in `W.groups`. */
export const GROUPS = [
  { key: "both", since: ["both"] },
  { key: "there", since: ["newerThere", "goneThere"] },
  { key: "here", since: ["newerHere", "goneHere"] },
] as const;
export const groupsWords = (many: (key: (typeof GROUPS)[number]["key"]) => number) => W.groups.all(number(many("there")), number(many("here")), number(many("both")));

/** Nothing for a file: the name itself says that it is one. */
export const whatWords = ({ what }: Line) => (what === "file" ? "" : W.what[what]);
export const lineWords = (line: Line) => {
  const { what, since, there, here } = line;
  const { places } = W;
  const session = what === "session";
  const inFile = there === null ? (session ? places.noSessionThere : places.notThere) : there ? places.there(when(there)) : "";
  const inHere = here === null ? (session ? places.noSessionHere : places.notHere) : here ? places.here(when(here)) : "";
  // One that was never in the other place is new, and one that was is taken away.
  const said = [since === "goneThere" ? places.goneThere : inFile, since === "goneHere" ? places.goneHere : inHere];
  return [whatWords(line), ...said].filter(Boolean).join(" · ");
};
export const takeWords = ({ there, here }: Line, take: Take) =>
  take === "both" ? W.takes.both : take === "here" ? (here === null ? W.takes.without : W.takes.here) : there === null ? W.takes.gone : here === null ? W.takes.new : W.takes.there;
export const openWords = (n: number) => (n === 1 ? W.undecided : W.undecidedMany(number(n)));

export const newWords = ({ files, sessions }: View) => W.new(filesWords(files), W.sessions(sessions));
export const accountWords = (program: string, name: string) => W.account(program, name);
export const didWords = (key: Did["key"], n: number) => W.did[key](number(n));
/** For a whole group: what was removed on the other computer. */
export const goneWords = (n: number) => W.gone(number(n));
export const broughtWords = ({ files, sessions, histories, drafts, removed }: Finished) => {
  const came = [
    files && filesWords(files),
    sessions && W.sessions(sessions),
    histories && (histories === 1 ? W.history : W.histories(number(histories))),
    drafts && W.drafts(drafts),
  ].filter(Boolean);
  const said = [came.length && W.brought(came.join(", ")), removed && W.removed(number(removed))].filter(Boolean);
  return said.join(" ") || W.nothingCame;
};
/** Beside their tick: how many and how large. */
export const recordsWords = (all: Many) => (all.many ? manyWords(all) : RECORDS.none);
export const comeWords = (n: number) => RECORDS.come(n);
export const cameWords = (n: number) => RECORDS.came(n);
const allNamed = (names: string[]) => names.map((name) => W.named(name)).join(", ");
export const withoutWords = (names: string[]) => RECORDS.without(allNamed(names));
export const noRecordWords = (names: string[]) => RECORDS.noRecord(allNamed(names));
export const replacedWords = (file: string) => W.keptIn(file);
export const textsWords = (file: string) => W.textsIn(file);
export const stayedWords = (n: number) => (n === 1 ? W.stayed : W.stayedMany(number(n)));

export const undoneWords = (name: string) => W.undone(name);
export const finishedWords = (name: string) => W.finished(name);
export const awayWords = (name: string, folder: string) => W.folderAway(name, folder);

/** What a command refused, or anything else that went wrong on the way to it. */
export const asTrouble = (why: unknown): Trouble =>
  why && typeof why === "object" && "words" in why ? (why as Trouble) : { kind: "", words: W.failed(why instanceof Error ? why.message : String(why)), project: null };
