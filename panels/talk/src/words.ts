// What the program of a conversation says, in words for the person. `who` is the program.
import { count, inBoth, language, NAME, number as numberOf } from "desk-words";
import type { By, Fill, Person, Request, Waits } from "./view";

export const W = inBoth(
  {
    copied: "Копирано",
    notCopied: "Не стана",
    /** The text of another computer, for the program that does not remember it. */
    above: {
      give: (who: string) => `Дай на ${who} и текста отгоре`,
      whole: "Ще го прочете с първото ти съобщение. Влиза в лимита.",
      last: (of: number) => `Влиза само последното от ${numberOf(of)} съобщения. Прочита се с първото ти съобщение и влиза в лимита.`,
      part: (goes: number, of: number) => `Влизат последните ${numberOf(goes)} от ${numberOf(of)} съобщения. Прочитат се с първото ти съобщение и влизат в лимита.`,
      service: (service: string) => `Тук отговаря модел от ${service}: текстът отива при тях.`,
      command: "С команда текстът не може да отиде. Изпрати първо обикновено съобщение.",
    },
    copy: "Копирай",
    waitsForYou: "чака теб",
    /** Heard before the words of each, and on some looks seen at the left. */
    you: "Ти",
    youSaid: "Ти каза:",
    itSaid: (who: string) => `${who} каза:`,
    quotes: (name: string) => `„${name}“`,
    answer: {
      long: "Отговорът е много дълъг и се показва само както е написан.",
      copy: "Копирай отговора",
      copyHint: (who: string) => `Копирай целия отговор, както го написа ${who}`,
      formatted: "Покажи оформено",
      formattedHint: "Със заглавия, таблици и списъци",
      exact: "Покажи знаците на Markdown",
      exactHint: (who: string) => `Точно както го написа ${who}, със знаците # * |`,
      picture: (words: string) => (words ? `Картина: ${words}` : "Картина"),
      hiddenSign: "Знак, който не се вижда или обръща посоката на буквите",
      notLoaded: (picture: string) => `Не се зарежда: ${picture}`,
      code: "код",
    },
    sent: {
      sending: "изпраща се…",
      refused: (who: string, why: string) => `${who} не го прие: ${why}`,
      unsure: (who: string) => `Не е ясно дали ${who} го получи. Не се изпраща повторно само.`,
      added: (who: string) => `добавено, докато ${who} работеше`,
      late: (who: string) => `изпратено, докато ${who} работеше. Текстът е само тук, не е върнат в полето`,
      back: "Съобщение по средата на хода не беше добавено. Текстът му е върнат в полето.",
      file: (path: string) => `Файл: ${path}`,
      picture: (name: string) => (name ? `Картина: ${name}` : "Картина"),
      skills: (names: string) => `Умение: ${names}`,
    },
    change: { add: "нов", update: "променен", delete: "изтрит", whole: "целият файл" },
    earlier: {
      missing: (who: string) => `${who} не е намерен на този компютър. Докато го няма, нищо не може да се изпрати.`,
      listed: "По-ранен разговор,",
      listedAt: (when: string) => `последно писано в него на ${when}`,
      restsListed: "Сега тук нищо не работи. Този, който стоеше тук, е в „По-ранни разговори“.",
      brought: "Разговор от друг компютър,",
      closed: "Разговор отпреди затварянето,",
      before: "Разговор отпреди,",
      keptAt: (when: string) => `запазен на ${when}`,
      rests: "Сега тук нищо не работи.",
      ownPart: (who: string) => `${who} продължава със своя.`,
      whole: (who: string) => `${who} продължава същия разговор: записът му дойде с файла.`,
      startsNew: "Следващото съобщение започва нов под него.",
      cut: "Най-старата част липсва: разговорът беше твърде дълъг.",
      otherAccount: (who: string, was: string, now: string) =>
        `Воден е с акаунта ${was}, а сега сесията е с ${now}. ${who} пази разговорите на всеки акаунт отделно и може да не намери този.`,
      notKept: (who: string) => `${who} не е пуснат. Тук няма запазен текст: „Продължи“ взема разговора от ${who}.`,
      notStarted: (who: string) => `${who} още не е пуснат тук.`,
      goOn: "Продължи",
      begin: "Пусни",
      fresh: "Нов разговор",
      freshHint: "Започва празен разговор. След първото съобщение в него този вече не се показва тук.",
    },
    entry: {
      status: {
        inProgress: "започна",
        completed: "изпълнена",
        failed: "неуспешна",
        declined: "отказана",
        // Project Desk was closed meanwhile.
        endUnknown: "започна, краят ѝ не се знае",
      },
      command: (status: string, code: number | null) => `Команда, ${status}${code === null ? "" : `, код ${code}`}:`,
      files: (status: string) => `Промяна на файлове, ${status}:`,
      did: {
        webSearch: "Търсене в мрежата",
        mcpToolCall: "Външен инструмент",
        plan: "План",
      },
      /** Beside a tool that did not end well. */
      step: { inProgress: "започна", failed: "неуспешно", declined: "отказано", endUnknown: "започна, краят не се знае" },
      shortened: (who: string) => `${who} съкрати паметта си за разговора`,
      didOther: (who: string, what: string) => `Друго действие на ${who}: ${what}`,
      state: {
        waiting: "чака теб",
        accepted: "ти разреши",
        declined: "ти отказа",
        cancelled: "ти спря хода",
        answered: "ти отговори",
        gone: "вече не е в сила, остана без отговор",
      },
      request: (state: string, asked: string) => `Искане за разрешение, ${state}: ${asked}`,
      question: (who: string, state: string) => `Въпрос на ${who}, ${state}:`,
      answerNotKept: "(отговорът не се пази)",
      cannot: (state: string) => `Въпрос, на който този прозорец не може да отговори, ${state}:`,
      interrupted: "Ходът е прекъснат.",
      failed: "Ходът завърши с грешка.",
      lost: (who: string) => `${who} спря по средата на хода. Нищо не се изпраща повторно само.`,
      triesAgain: (who: string) => `${who} опитва пак.`,
      returned: (who: string, turns: number) => `${who} е пуснат отново и върна разговора. Той помни ${turns === 1 ? "1 ход" : `${turns} хода`} от него.`,
      broughtKnows: (who: string) => `Тук разговорът мина на друг компютър. ${who} помни само своята част от написаното над този ред.`,
      broughtWhole: (who: string) => `Тук разговорът мина на друг компютър. ${who} помни и написаното над този ред: записът му дойде с файла.`,
      brought: (who: string) => `Тук разговорът мина на друг компютър. ${who} не помни написаното над този ред.`,
      broughtGiven: (who: string) => `Тук разговорът мина на друг компютър. ${who} получи текста над този ред, но не и файловете и резултатите, които е чел там.`,
    },
    link: {
      title: "Връзка от отговора",
      ask: (who: string, host: string) => `Да се отвори ли в браузъра страница от ${host}? Връзката е от отговора на ${who}. Целият адрес:`,
      no: "Не я отваряй",
      yes: "Отвори в браузъра",
      refused: "Тази връзка не се отваря оттук. Отварят се само страници с http и https. Написано е:",
      empty: "(празно)",
      ok: "Добре",
    },
    picture: {
      alt: "Картината, която ще се изпрати",
      close: "Затвори",
      remove: "Махни от съобщението",
      pastedAt: (hour: string) => `поставена в ${hour}`,
      kind: (name: string) => `${name}: не е добавен. Стават само картини PNG, JPEG, GIF и WebP.`,
      size: (name: string) => `${name}: не е добавена. Картината е по-голяма от 8 MB.`,
      unread: (name: string) => `${name}: не е добавен. Файлът не можа да бъде прочетен.`,
      broken: (name: string) => `${name}: не е добавена. Файлът е повреден и не се отваря като картина.`,
      tooMany: (most: number, left: number) =>
        `Най-много ${most} картини с едно съобщение. ${left === 1 ? "Една картина не е добавена" : `${left} картини не са добавени`}.`,
    },
    asks: {
      form: (who: string) => `Въпрос на ${who}`,
      title: (who: string) => `${who} пита`,
      notBlocking: (who: string) => `${who} продължава и без отговора ти.`,
      other: "Друго",
      secret: "Отговорът не се показва и не се пази тук.",
      send: "Изпрати отговора",
    },
    queue: {
      unsure: `Не е ясно дали е изпратено: ${NAME} беше затворен точно тогава. Виж в разговора и реши.`,
      refused: (why: string) => `Не е изпратено. ${why}`,
      stopped: "Не е изпратено: ходът беше спрян. Чака теб.",
      failed: "Не е изпратено: ходът завърши с грешка. Чака теб.",
      lost: (who: string) => `Не е изпратено: ${who} спря по средата на хода. Чака теб.`,
      asks: "Не е изпратено: ходът свърши, а нещо в него още чака теб. Чака теб.",
      closed: `Не е изпратено: ${NAME} беше затворен преди края на хода. Чака теб.`,
      left: "Не е изпратено: тук вече е друг разговор. Чака теб.",
      goes: "Изпраща се…",
      waits: "Тръгва само, когато ходът свърши добре.",
      one: (stands: string) => `На опашка: 1 съобщение. ${stands}`,
      picturesLost: "Картините му не са запазени.",
      pictures: (names: string) => `Картини: ${names}`,
      withPictures: (n: number) => `с картини: ${n}`,
      list: "Съобщения на опашката",
      now: "Изпрати сега",
      nowAdds: (who: string) => `Добавя го към това, което ${who} прави сега`,
      nowBegins: "Започва с него нов ход",
      change: "Промени",
      changeHint: "Връща го в полето, пред написаното там",
      drop: "Махни",
      dropHint: "Маха го от опашката. Не се изпраща.",
    },
    quote: "Цитирай",
    quoteHint: (key: string) => `Слага избраното в полето като цитат${key}. Нищо не се изпраща.`,
    request: {
      command: (who: string) => `${who} иска да изпълни команда`,
      input: (who: string) => `${who} иска да напише нещо в команда, която вече работи`,
      files: (who: string) => `${who} иска да промени файлове`,
      permissions: (who: string) => `${who} иска повече права до края на този ход`,
      network: (who: string) => `${who} иска достъп до мрежата`,
      tool: (who: string) => `${who} иска да използва инструмент на MCP сървър`,
      serverAsks: (who: string) => `MCP сървър, който ${who} използва, пита нещо`,
      server: "Сървър:",
      foreignServer: (who: string) => `Не е от списъка ти с MCP сървъри. ${who} го има от други настройки, например от файл на проекта.`,
      toolName: "Инструмент:",
      toolDoes: (words: string) => `Какво прави, по думите на сървъра: ${words}`,
      serverSays: (words: string) => `Въпросът, по думите на сървъра: ${words}`,
      given: "Какво му дава:",
      givenNothing: "Не му дава нищо допълнително.",
      page: "Иска да отвориш страницата:",
      noPage: "Страницата не се отваря оттук. Можеш да откажеш или да спреш хода.",
      noWords: "Сървърът иска отговор с думи, а той не може да се напише тук. Можеш да откажеш или да спреш хода.",
      unknown: (who: string, what: string) => `${who} иска разрешение от вид, който този прозорец не познава: ${what}`,
      elsewhere: (who: string) => `Искането идва от друг, помощен разговор на същия ${who}.`,
      reason: (who: string, reason: string) => `Причина, по думите на ${who}: ${reason}`,
      host: "Мрежа:",
      noCommand: (who: string) => `${who} не каза коя е командата.`,
      folder: "Папка:",
      root: "Иска и отсега нататък да пише в:",
      noChanges: (who: string) => `${who} не показа какви са промените.`,
      raw: (who: string) => `Цялото искане, както го изпрати ${who}`,
      allow: "Разреши",
      untilEnd: "До края на сесията",
      allowHint: "Само този път",
      deny: "Откажи",
      denyHint: (who: string) => `${who} продължава без това`,
      stop: "Спри хода",
      stopHint: "Отказва и прекъсва целия ход",
      afterDeny: (who: string) => `След „Откажи“ ${who} продължава без това.`,
    },
    rights: {
      network: "Достъп до мрежата",
      write: (where: string) => `Запис в: ${where}`,
      read: (where: string) => `Четене от: ${where}`,
      // The same inside a sentence.
      networkIn: "достъп до мрежата",
      writeIn: (where: string) => `запис в: ${where}`,
      readIn: (where: string) => `четене от: ${where}`,
      otherIn: "друго, което няма име тук",
    },
    asked: {
      network: "достъп до мрежата",
      command: "команда",
      notSaid: (who: string) => `${who} не каза коя`,
      input: "писане в команда, която работи",
      files: "промяна на файлове",
      permissions: "повече права до края на хода",
      tool: "инструмент на MCP сървър",
      serverAsks: "въпрос на MCP сървър",
      unknown: "нещо, което този прозорец не познава",
    },
    said: {
      noWords: "(без думи)",
      busy: "Търси се…",
      off: (found: number) => `Търсенето е спряно. Намерени дотогава: ${found}.`,
      full: (shown: number) => `Показани са ${shown} места от най-новите разговори, а има и още. Добави дума, за да останат по-малко.`,
      found: (places: number, talks: number, searched: number) => `Намерени места: ${places}, разговори с тях: ${talks} от ${searched}.`,
      nowhere: (searched: number) => `Никъде няма тези думи. Претърсени разговори: ${searched}.`,
      nothingKept: "Още няма запазен разговор, в който да се търси.",
      type: (least: number) => `Напиши дума, която помниш, поне ${least} букви.`,
      stop: "Спри търсенето",
      stopHint: "Спри търсенето (Esc)",
      again: "Търси пак",
      unreadOne: (name: string) => `Един запазен разговор не се чете: ${name}. Файлът му е оставен, както е.`,
      unread: (n: number, names: string) => `${n} запазени разговора не се четат: ${names}. Файловете им са оставени, както са.`,
      list: "Намерени места, най-новите разговори първи",
      here: "● стои тук сега",
      byYou: "ти писа",
      byIt: (who: string) => `${who} отговори`,
      backHint: "Към намерените места (Esc)",
      back: "← Намерените места",
      copyOf: (when: string) => `Запазено копие от ${when}, само за четене. Нищо не е пуснато и нищо не е изпратено.`,
      moved: "Разговорът е записан наново, откакто беше намерен, и думите не са на същото място. Потърси пак.",
      older: "Покажи по-ранното",
      cut: "Най-старата част на този разговор не е запазена: беше твърде дълъг.",
      placeByYou: "Намереното място: ти писа",
      placeByIt: (who: string) => `Намереното място: ${who} отговори`,
      newer: "Покажи по-късното",
    },
    work: {
      hide: "Скрий стъпките",
      show: "Покажи стъпките",
      line: (steps: string) => `Работа: ${steps}`,
      timed: (span: string, steps: string) => `Работа: ${span}, ${steps}`,
      steps: (n: number) => (n === 1 ? "1 стъпка" : `${n} стъпки`),
      hours: (n: number) => `${n} ч`,
      minutes: (n: number) => `${n} мин`,
      seconds: (n: number) => `${n} с`,
      underOne: "под 1 с",
    },
    end: {
      title: "Спиране на процеса",
      about: (who: string) => `Спира ${who} за този разговор и всичко, което той е пуснал. Другите разговори продължават. Написаното остава тук.`,
      yes: "Спри процеса",
      no: "Остави го",
      turn: "Текущият ход се прекъсва и не се изпраща повторно.",
      waiting: (n: number) => `Без отговор остават искания: ${n}.`,
    },
    cannot: {
      title: (who: string) => `${who} пита нещо, на което този прозорец не може да отговори`,
      about: "Нищо не му е отговорено.",
      canStop: "Можеш да прекъснеш хода със „Спри хода“.",
      what: "Какво пита:",
    },
    files: {
      list: "Файлове от проекта",
      type: "Файл от проекта: напиши няколко букви от името му.",
      noSearch: (why: string) => `Файловете не могат да бъдат потърсени. ${why}`,
      busy: "Търси се…",
      none: "Няма файл с тези букви. Ключовете във файлове .env и папката .git не се предлагат.",
      more: "Това са първите. Напиши още букви за останалите.",
    },
    write: {
      pictures: "Прикачени картини",
      enlarge: (name: string) => `Покажи голяма ${name}`,
      enlargeHint: "Покажи голяма",
      detach: (name: string) => `Махни ${name}`,
      detachHint: "Махни",
      drop: "Пусни картината тук, за да я добавиш към съобщението.",
      to: (who: string) => `Съобщение до ${who}`,
      reads: "Можеш да пишеш. Изпраща се чак когато сесията може да се пусне.",
      afterGoOn: "Можеш да пишеш. Изпраща се чак след „Продължи“.",
      afterBegin: "Можеш да пишеш. Изпраща се чак след „Пусни“.",
      addOrQueue: "Добави сега или прати на опашка",
      addToWork: "Добави към работата",
      works: (who: string) => `${who} работи. Enter добавя към текущата работа.`,
      narrow: (who: string) => `Напиши на ${who}. Enter изпраща, Shift+Enter е нов ред.`,
      wide: (who: string) => `Напиши на ${who}. Enter изпраща, Shift+Enter е нов ред, @ посочва файл.`,
      busy: (who: string) => `Сега ${who} не може да приеме съобщение.`,
      adds: (who: string) => `Съобщението се добавя към това, което ${who} прави сега. Нов ход не започва.`,
      addNow: "Добави сега",
      add: "Добави",
      queue: "На опашка",
      queueHint: (key: string) => `Чака тук и тръгва само, когато този ход свърши добре${key}`,
      stop: "Спри хода",
      stopHint: (who: string) => `Иска от ${who} да прекъсне този ход`,
      send: "Изпрати",
    },
    effort: {
      none: "без мислене",
      minimal: "минимално",
      low: "ниско",
      medium: "средно",
      high: "високо",
      xhigh: "много високо",
      max: "най-високо",
    },
    thinking: (model: string, effort: string) => `${model} · мислене: ${effort}`,
    when: (day: string, hour: string) => `${day} г. в ${hour} ч.`,
    fill: (part: number, used: string, whole: string) => `${part}% (${used} от ${whole} токена)`,
    fillUsed: (used: string) => `${used} токена`,
  },
  {
    copied: "Copied",
    notCopied: "Not copied",
    above: {
      give: (who) => `Give ${who} the text above too`,
      whole: "It is read with your first message and counts toward the limit.",
      last: (of) => `Only the last of ${numberOf(of)} messages goes. It is read with your first message and counts toward the limit.`,
      part: (goes, of) => `The last ${numberOf(goes)} of ${numberOf(of)} messages go. They are read with your first message and count toward the limit.`,
      service: (service) => `A model from ${service} answers here: the text goes to them.`,
      command: "The text cannot go with a command. Send an ordinary message first.",
    },
    copy: "Copy",
    waitsForYou: "needs you",
    you: "You",
    youSaid: "You said:",
    itSaid: (who) => `${who} said:`,
    quotes: (name) => `“${name}”`,
    answer: {
      long: "The answer is very long, so it is only shown exactly as it was written.",
      copy: "Copy the answer",
      copyHint: (who) => `Copy the whole answer as ${who} wrote it`,
      formatted: "Show formatted",
      formattedHint: "With headings, tables and lists",
      exact: "Show the Markdown characters",
      exactHint: (who) => `Exactly as ${who} wrote it, with the characters # * |`,
      picture: (words) => (words ? `Picture: ${words}` : "Picture"),
      hiddenSign: "A character that is invisible or reverses the direction of the text",
      notLoaded: (picture) => `Not loaded: ${picture}`,
      code: "code",
    },
    sent: {
      sending: "sending…",
      refused: (who, why) => `${who} did not accept it: ${why}`,
      unsure: (who) => `It is not clear whether ${who} received it. It is not sent again automatically.`,
      added: (who) => `added while ${who} was working`,
      late: (who) => `sent while ${who} was working. The text is only here and was not put back in the field`,
      back: "A message sent during the turn was not added. Its text is back in the field.",
      file: (path) => `File: ${path}`,
      picture: (name) => (name ? `Picture: ${name}` : "Picture"),
      skills: (names) => `Skill: ${names}`,
    },
    change: { add: "new", update: "changed", delete: "deleted", whole: "the whole file" },
    earlier: {
      missing: (who) => `${who} was not found on this computer. Until it is installed, nothing can be sent.`,
      listed: "An earlier conversation,",
      listedAt: (when) => `last active on ${when}`,
      restsListed: "Nothing is running here now. The conversation that was here is in “Earlier conversations”.",
      brought: "A conversation from another computer,",
      closed: "A conversation from before the app was closed,",
      before: "A conversation from earlier,",
      keptAt: (when) => `saved on ${when}`,
      rests: "Nothing is running here now.",
      ownPart: (who) => `${who} goes on with its own part.`,
      whole: (who) => `${who} continues the same conversation: the record came with the file.`,
      startsNew: "The next message starts a new one below it.",
      cut: "The oldest part is missing: the conversation was too long.",
      otherAccount: (who, was, now) =>
        `It used the account ${was}, and the session now uses ${now}. ${who} keeps the conversations of each account separately and may not find this one.`,
      notKept: (who) => `${who} is not running. No text is saved here: “Continue” gets the conversation from ${who}.`,
      notStarted: (who) => `${who} has not been started here yet.`,
      goOn: "Continue",
      begin: "Start",
      fresh: "New conversation",
      freshHint: "Starts an empty conversation. After the first message in it, this one is no longer shown here.",
    },
    entry: {
      status: {
        inProgress: "started",
        completed: "done",
        failed: "failed",
        declined: "denied",
        endUnknown: "started, outcome unknown",
      },
      command: (status, code) => `Command, ${status}${code === null ? "" : `, exit code ${code}`}:`,
      files: (status) => `Change to files, ${status}:`,
      did: {
        webSearch: "Web search",
        mcpToolCall: "External tool",
        plan: "Plan",
      },
      step: { inProgress: "started", failed: "failed", declined: "denied", endUnknown: "started, outcome unknown" },
      shortened: (who) => `${who} shortened its memory of the conversation`,
      didOther: (who, what) => `Another action by ${who}: ${what}`,
      state: {
        waiting: "needs you",
        accepted: "you allowed it",
        declined: "you denied it",
        cancelled: "you stopped the turn",
        answered: "you answered",
        gone: "no longer valid, left without an answer",
      },
      request: (state, asked) => `Permission request, ${state}: ${asked}`,
      question: (who, state) => `Question from ${who}, ${state}:`,
      answerNotKept: "(the answer is not saved)",
      cannot: (state) => `A question that this window cannot answer, ${state}:`,
      interrupted: "The turn was interrupted.",
      failed: "The turn ended with an error.",
      lost: (who) => `${who} stopped in the middle of the turn. Nothing is sent again automatically.`,
      triesAgain: (who) => `${who} is trying again.`,
      returned: (who, turns) => `${who} was started again and restored the conversation. It remembers ${count(turns, "turn", "turns")} of it.`,
      broughtKnows: (who) => `The conversation moved to another computer here. ${who} remembers only its own part of what is above this line.`,
      broughtWhole: (who) => `At this point the conversation moved to another computer. ${who} remembers what is above this line too: the record came with the file.`,
      brought: (who) => `At this point the conversation moved to another computer. ${who} does not remember what is above this line.`,
      broughtGiven: (who) => `The conversation moved to another computer here. ${who} was given what is above this line, but not the files and results it had read there.`,
    },
    link: {
      title: "Link from the answer",
      ask: (who, host) => `Open a page from ${host} in the browser? The link comes from ${who}’s answer. The full address:`,
      no: "Don’t open it",
      yes: "Open in the browser",
      refused: "This link cannot be opened from here. Only http and https pages can. It says:",
      empty: "(empty)",
      ok: "OK",
    },
    picture: {
      alt: "The picture to be sent",
      close: "Close",
      remove: "Remove from the message",
      pastedAt: (hour) => `pasted at ${hour}`,
      kind: (name) => `${name}: not added. Only PNG, JPEG, GIF and WebP pictures can be used.`,
      size: (name) => `${name}: not added. The picture is larger than 8 MB.`,
      unread: (name) => `${name}: not added. The file could not be read.`,
      broken: (name) => `${name}: not added. The file is damaged and does not open as a picture.`,
      tooMany: (most, left) => `At most ${most} pictures in one message. ${left === 1 ? "One picture was not added" : `${left} pictures were not added`}.`,
    },
    asks: {
      form: (who) => `Question from ${who}`,
      title: (who) => `${who} is asking`,
      notBlocking: (who) => `${who} goes on without your answer.`,
      other: "Other",
      secret: "The answer is not shown or saved here.",
      send: "Send the answer",
    },
    queue: {
      unsure: `It is not clear whether it was sent: the app was closed at that very moment. Look in the conversation and decide.`,
      refused: (why) => `Not sent. ${why}`,
      stopped: "Not sent: the turn was stopped. It needs you.",
      failed: "Not sent: the turn ended with an error. It needs you.",
      lost: (who) => `Not sent: ${who} stopped in the middle of the turn. It needs you.`,
      asks: "Not sent: the turn ended, but something in it still needs you.",
      closed: `Not sent: the app was closed before the end of the turn. It needs you.`,
      left: "Not sent: there is another conversation here now. It needs you.",
      goes: "Sending…",
      waits: "It is sent automatically when the turn ends without an error.",
      one: (stands) => `In the queue: 1 message. ${stands}`,
      picturesLost: "Its pictures were not saved.",
      pictures: (names) => `Pictures: ${names}`,
      withPictures: (n) => `with pictures: ${n}`,
      list: "Messages in the queue",
      now: "Send now",
      nowAdds: (who) => `Adds it to what ${who} is doing now`,
      nowBegins: "Starts a new turn with it",
      change: "Edit",
      changeHint: "Puts it back in the field, before what is written there",
      drop: "Remove",
      dropHint: "Removes it from the queue. It is not sent.",
    },
    quote: "Quote",
    quoteHint: (key) => `Puts the selected text in the field as a quotation${key}. Nothing is sent.`,
    request: {
      command: (who) => `${who} wants to run a command`,
      input: (who) => `${who} wants to type something into a command that is already running`,
      files: (who) => `${who} wants to change files`,
      permissions: (who) => `${who} wants more permissions until the end of this turn`,
      network: (who) => `${who} wants to access the network`,
      tool: (who) => `${who} wants to use a tool of an MCP server`,
      serverAsks: (who) => `An MCP server that ${who} uses is asking something`,
      server: "Server:",
      foreignServer: (who) => `This server is not on your list of MCP servers. ${who} has it from other settings, for example from a file in the project.`,
      toolName: "Tool:",
      toolDoes: (words) => `What it does, in the words of the server: ${words}`,
      serverSays: (words) => `The question, in the words of the server: ${words}`,
      given: "What it is given:",
      givenNothing: "It gets nothing more.",
      page: "It wants you to open the page:",
      noPage: "The page does not open from here. You can deny the request or stop the turn.",
      noWords: "The server wants an answer in words, which cannot be written here. You can deny the request or stop the turn.",
      unknown: (who, what) => `${who} wants a kind of permission that this window does not recognise: ${what}`,
      elsewhere: (who) => `The request comes from a helper conversation of the same ${who}.`,
      reason: (who, reason) => `The reason, in the words of ${who}: ${reason}`,
      host: "Network:",
      noCommand: (who) => `${who} did not say what the command is.`,
      folder: "Folder:",
      root: "It also wants to write from now on in:",
      noChanges: (who) => `${who} did not show what the changes are.`,
      raw: (who) => `The whole request, as ${who} sent it`,
      allow: "Allow",
      untilEnd: "Until the session ends",
      allowHint: "Only this time",
      deny: "Deny",
      denyHint: (who) => `${who} goes on without this`,
      stop: "Stop the turn",
      stopHint: "Denies the request and interrupts the whole turn",
      afterDeny: (who) => `After “Deny”, ${who} goes on without this.`,
    },
    rights: {
      network: "Access to the network",
      write: (where) => `Write access to: ${where}`,
      read: (where) => `Read access to: ${where}`,
      networkIn: "access to the network",
      writeIn: (where) => `write access to: ${where}`,
      readIn: (where) => `read access to: ${where}`,
      otherIn: "something else that has no name here",
    },
    asked: {
      network: "access to the network",
      command: "command",
      notSaid: (who) => `${who} did not say which`,
      input: "typing into a running command",
      files: "changing files",
      permissions: "more permissions until the end of the turn",
      tool: "tool of an MCP server",
      serverAsks: "question from an MCP server",
      unknown: "something that this window does not recognise",
    },
    said: {
      noWords: "(no words)",
      busy: "Searching…",
      off: (found) => `The search was stopped. Found so far: ${found}.`,
      full: (shown) => `Showing ${count(shown, "place", "places")} from the newest conversations, and there are more. Add a word to narrow them down.`,
      found: (places, talks, searched) => `Places found: ${places}, in ${talks} of ${count(searched, "conversation", "conversations")}.`,
      nowhere: (searched) => `These words were not found. Conversations searched: ${searched}.`,
      nothingKept: "There is no saved conversation to search in yet.",
      type: (least) => `Type a word you remember, at least ${least} letters.`,
      stop: "Stop the search",
      stopHint: "Stop the search (Esc)",
      again: "Search again",
      unreadOne: (name) => `One saved conversation cannot be read: ${name}. Its file was left as it is.`,
      unread: (n, names) => `${n} saved conversations cannot be read: ${names}. Their files were left as they are.`,
      list: "Places found, the newest conversations first",
      here: "● it is here now",
      byYou: "you wrote",
      byIt: (who) => `${who} answered`,
      backHint: "To the places found (Esc)",
      back: "← Places found",
      copyOf: (when) => `A saved copy from ${when}, for reading only. Nothing was started and nothing was sent.`,
      moved: "The conversation was saved again after it was found, and the words are no longer in the same place. Search again.",
      older: "Show what came before",
      cut: "The oldest part of this conversation was not saved: it was too long.",
      placeByYou: "The place found: you wrote",
      placeByIt: (who) => `The place found: ${who} answered`,
      newer: "Show what came after",
    },
    work: {
      hide: "Hide the steps",
      show: "Show the steps",
      line: (steps) => `Work: ${steps}`,
      timed: (span, steps) => `Work: ${span}, ${steps}`,
      steps: (n) => (n === 1 ? "1 step" : `${n} steps`),
      hours: (n) => `${n} h`,
      minutes: (n) => `${n} min`,
      seconds: (n) => `${n} s`,
      underOne: "under 1 s",
    },
    end: {
      title: "Stopping the process",
      about: (who) => `This stops ${who} for this conversation and everything it has started. The other conversations go on. What is written stays here.`,
      yes: "Stop the process",
      no: "Leave it running",
      turn: "The current turn is interrupted and is not sent again.",
      waiting: (n) => `Requests left without an answer: ${n}.`,
    },
    cannot: {
      title: (who) => `${who} is asking something that this window cannot answer`,
      about: "It was given no answer.",
      canStop: "You can interrupt the turn with “Stop the turn”.",
      what: "What it asks:",
    },
    files: {
      list: "Files from the project",
      type: "A file from the project: type a few letters of its name.",
      noSearch: (why) => `The files cannot be searched. ${why}`,
      busy: "Searching…",
      none: "No file has these letters. The secrets in .env files and the .git folder are not offered.",
      more: "These are the first ones. Type more letters to find the rest.",
    },
    write: {
      pictures: "Attached pictures",
      enlarge: (name) => `Show ${name} larger`,
      enlargeHint: "Show larger",
      detach: (name) => `Remove ${name}`,
      detachHint: "Remove",
      drop: "Drop the picture here to add it to the message.",
      to: (who) => `Message to ${who}`,
      reads: "You can write. It is sent only when the session can be started.",
      afterGoOn: "You can write. It is sent only after “Continue”.",
      afterBegin: "You can write. It is sent only after “Start”.",
      addOrQueue: "Add now, or put in the queue",
      addToWork: "Add to the work",
      works: (who) => `${who} is working. Enter adds to the current work.`,
      narrow: (who) => `Write to ${who}. Enter sends, Shift+Enter starts a new line.`,
      wide: (who) => `Write to ${who}. Enter sends, Shift+Enter starts a new line, @ names a file.`,
      busy: (who) => `${who} cannot take a message now.`,
      adds: (who) => `The message is added to what ${who} is doing now. No new turn starts.`,
      addNow: "Add now",
      add: "Add",
      queue: "Queue",
      queueHint: (key) => `It waits here and is sent automatically when this turn ends without an error${key}`,
      stop: "Stop the turn",
      stopHint: (who) => `Asks ${who} to interrupt this turn`,
      send: "Send",
    },
    effort: {
      none: "no thinking",
      minimal: "minimal",
      low: "low",
      medium: "medium",
      high: "high",
      xhigh: "very high",
      max: "highest",
    },
    thinking: (model, effort) => `${model} · thinking: ${effort}`,
    when: (day, hour) => `${day} at ${hour}`,
    fill: (part, used, whole) => `${part}% (${used} of ${whole} tokens)`,
    fillUsed: (used) => `${used} tokens`,
  },
);

/** A word for a name that the program gave, or nothing when it is not known here. */
export const known = <T extends object>(words: T, name: string): T[keyof T] | undefined => (Object.hasOwn(words, name) ? words[name as keyof T] : undefined);

export const stateOf = (state: Waits) => W.entry.state[state];
export const stepOf = (end: string) => known(W.entry.step, end) ?? end;
/** How a tool ended, in the words that 0.4.0 looks for in the text. Not needed from 0.6 on. */
const BEFORE = / ?\((започна|неуспешно|отказано|започна, краят не се знае)\)$/;
/** What follows the name of a tool: about what it was, and how it ended when that was not well. */
export function toolSaid(text: string, end?: string) {
  const said = [end ? text.replace(BEFORE, "") : text, end ? `(${stepOf(end)})` : ""].filter(Boolean).join(" ");
  return said ? `: ${said}` : "";
}
export const statusOf = (status: string) => known(W.entry.status, status) ?? status;

type Rights = { network?: { enabled?: boolean | null } | null; fileSystem?: Record<string, unknown> | null };
/** The rights that are asked for in words, and whether something in them has no words here. `inside` is
 * for a sentence that goes on with them. */
export function rightsOf(asked: Record<string, unknown>, inside = false): { lines: string[]; unclear: boolean } {
  const { network, fileSystem, ...more } = asked as Rights;
  const { read, write, ...others } = fileSystem ?? {};
  const lines: string[] = [];
  const say = inside ? { network: W.rights.networkIn, write: W.rights.writeIn, read: W.rights.readIn } : W.rights;
  if (network?.enabled) lines.push(say.network);
  if (Array.isArray(write) && write.length) lines.push(say.write(write.join(", ")));
  if (Array.isArray(read) && read.length) lines.push(say.read(read.join(", ")));
  const rest = [...Object.values(more), ...Object.values(others)].some((v) => v !== null && v !== undefined);
  return { lines, unclear: rest || !lines.length };
}

/** What was asked, for the line that stays after the decision: a sentence, and what of it is to
 * be read letter by letter. `who` is the program. */
export function askedFor(r: Request, who: string): [string, string] {
  if (r.what === "command" && r.network) return [W.asked.network, r.network.host ?? ""];
  if (r.what === "command") return [W.asked.command, r.command ?? W.asked.notSaid(who)];
  if (r.what === "input") return [W.asked.input, r.command ?? ""];
  if (r.what === "files") return [W.asked.files, r.changes.map((c) => c.path).join(", ")];
  if (r.what === "tool" && r.server) return [W.asked.tool, `${r.server.name}: ${r.server.tool ?? ""}`];
  if (r.what === "serverAsks" && r.server) return [W.asked.serverAsks, `${r.server.name}: ${r.server.words ?? ""}`];
  if (r.what === "permissions") {
    const { lines, unclear } = rightsOf(r.permissions ?? {}, true);
    return [W.asked.permissions, [...lines, ...(unclear ? [W.rights.otherIn] : [])].join("; ")];
  }
  return [W.asked.unknown, r.what];
}

/** What is said of a message for the turn that goes on. With `back` its text is in the line for
 * writing again, and the conversation does not have it. */
export function middleOf(sent: Person["sent"], who: string): { words: string; back: boolean } {
  if (sent.how !== "refused") return { words: W.sent.added(who), back: false };
  if (sent.late) return { words: W.sent.late(who), back: false };
  return { words: W.sent.back, back: true };
}

/** An effort that has no words here stays as the program names it. */
export const effortOf = (name: string) => known(W.effort, name) ?? name;

export const answeredBy = ({ model, effort }: By) => (effort ? W.thinking(model, effortOf(effort)) : model);

const two = (n: number) => `${n}`.padStart(2, "0");
const HOUR = new Intl.DateTimeFormat("bg", { hour: "2-digit", minute: "2-digit" });
/** With 24 hours in both languages. */
export const hourOf = (at: Date) => HOUR.format(at);
/** The day and the hour of a keeping, in the words of the terminal panel. */
export function whenOf(at: number) {
  const day = new Date(at);
  const parts = [two(day.getDate()), two(day.getMonth() + 1), day.getFullYear()];
  return W.when(parts.join(language() === "bg" ? "." : "/"), `${two(day.getHours())}:${two(day.getMinutes())}`);
}

/** Whether the window was closed after this moment. The page lives as long as the window, also while the
 * window is hidden in the corner, so what is kept later than it came was kept in this run. */
export const closedSince = (at: number) => at < performance.timeOrigin;

/** How long a turn took, to the second, and from an hour on to the minute. */
export function spanOf(ms: number) {
  const seconds = Math.floor(ms / 1000);
  const [hours, minutes] = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60];
  const parts = hours ? [W.work.hours(hours), minutes && W.work.minutes(minutes)] : [minutes && W.work.minutes(minutes), seconds % 60 && W.work.seconds(seconds % 60)];
  return parts.filter(Boolean).join(" ") || W.work.underOne;
}
export const stepsOf = (n: number) => W.work.steps(n);

/** Also 1 234 with a gap: a number of tokens is read beside a larger one. */
const always = { useGrouping: "always" } as Intl.NumberFormatOptions;
const numbers = { bg: new Intl.NumberFormat("bg", always), en: new Intl.NumberFormat("en-GB", always) };
const tokens = (n: number) => numbers[language()].format(n);

/** How much of the model's memory the conversation takes. */
export const fillOf = ({ used, whole }: Fill) =>
  whole ? W.fill(Math.min(100, Math.round((used / whole) * 100)), tokens(used), tokens(whole)) : W.fillUsed(tokens(used));
