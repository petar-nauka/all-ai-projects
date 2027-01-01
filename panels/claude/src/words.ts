// What Claude Code says of itself, in words for the person, in both languages.
import type { Folds } from "desk-talk/turns";
import { known } from "desk-talk/words";
import { inBoth, language, NAME } from "desk-words";
import type { Command, Limit, Own, Who } from "./bridge";

export const W = inBoth(
  {
    waitsForYou: "чака теб",
    /** Heard before an answer. */
    claudeSaid: "Claude каза:",
    /** Why the last turn failed, in two or three words for the line above the conversation. The names
     * are those of `CAUSES` in bridge/src/view.rs. */
    failed: {
      authentication_failed: "Няма вход",
      billing_error: "Проблем с плащането",
      rate_limit: "Лимитът е стигнат",
      overloaded: "Услугата е претоварена",
      server_error: "Грешка в услугата",
      model_not_found: "Няма такъв модел",
      max_output_tokens: "Твърде дълъг отговор",
      server_ended: "Спря по средата",
    },
    /** With a model of another service: it is paid from a credit and knows a key, not a login. */
    failedOfService: {
      authentication_failed: "Ключът не е приет",
      rate_limit: "Стигнат лимит или кредит",
    },
    failedSomehow: "Последният ход не успя",
    state: {
      notFound: "Claude Code не е намерен",
      inTerminal: "В терминал",
      needsYou: "Чака теб",
      gone: "Claude Code вече го няма",
      otherMode: "Спрян: друг режим",
      chooseWho: "Избери кой разрешава",
      noAccount: "Акаунтът не е потвърден",
      starting: "Пуска се…",
      notStarted: "Не е пуснат",
      brought: "От друг компютър",
      beforeClosing: "Отпреди затварянето",
      before: "Отпреди",
      stoppedHere: "Спрян оттук",
      stoppedItself: "Claude Code спря сам",
      stopping: "Спира се…",
      changesWho: "Сменя кой разрешава…",
      working: "Работи",
      sent: "Изпратено, още не е започнало",
      ready: "Готов",
    },
    process: {
      label: (is: string) => `Процес: ${is}`,
      rests: "още не е пуснат",
      starting: "пуска се…",
      alive: "пуснат",
      failed: "не е пуснат",
      endedHere: "спрян оттук",
      endedSomehow: "спря, не се знае как",
      ended: (code: number) => `спря сам, с код ${code}`,
    },
    turn: {
      label: (is: string) => `Ход: ${is}`,
      none: "няма",
      stops: "спира се…",
      waits: "чака теб",
      works: "работи",
      sent: "изпратен, още не е започнал",
    },
    head: {
      model: "Моделът, по думите на Claude Code",
      asked: (model: string) => `избран: ${model}`,
      askedHint: "Избран е, но Claude Code още не е отговорил с него",
      details: "Подробности",
      end: "Спри процеса",
      endHint: "Спира Claude Code за този разговор",
      goOn: "Продължи",
      goOnHint: "Пуска Claude Code с този разговор. Нищо от него не се изпраща пак.",
      fresh: "Нов разговор",
      freshHint: "Започва празен разговор на мястото на този",
      about: (version: string | null, model: string | null) => `Claude Code ${version ?? "още не е казал версията си"}${model ? `, модел ${model}` : ""}`,
      modeNotSaid: "още не е казан",
      mode: (mode: string, who: string) => `Режим за разрешенията, по думите на Claude Code: ${mode}. Избрал си да разрешава: ${who}.`,
      commands: (n: string) => `Команди, които Claude Code предлага: ${n}. Виждат се, когато редът за писане започне с „/“.`,
      folder: (path: string) => `Папка: ${path}`,
      number: (id: string) => `Номер на разговора: ${id}`,
      unknown: (n: string) => `Редове, които ${NAME} не познава: ${n}`,
      notices: (n: string) => `Познати съобщения, които не се показват в разговора: ${n}`,
    },
    deaf: {
      handed: "Разговорът е в терминал. Можеш да пишеш, а се изпраща чак след връщането му.",
      gone: "Можеш да пишеш. Изпраща се чак в новия разговор.",
    },
    card: {
      inTerminal: "Този разговор е в терминал.",
      inTerminalWhy: "Докато е там, тук нищо не се пуска и нищо не се изпраща, за да не пишат двама в един разговор. Щом терминалът свърши, разговорът се връща тук.",
      noLongerItself: "Claude Code вече не работи в режима „Claude сам“, затова е спрян. Обикновено причината е избраният модел: не всеки има този режим.",
      otherMode: (mode: string) => `Claude Code каза, че работи в режим ${mode}. Ти не си го избирал. Затова е спрян. Възможна причина е настройка на акаунта или на организацията.`,
      otherModeFree: (mode: string) =>
        `Claude Code каза, че работи в режим ${mode}. Ти не си го избирал, а в него може да действа, без да те пита. Затова е спрян. Възможна причина е настройка на акаунта или на организацията.`,
      noName: "без име",
      notItself: (words: string) => `Claude Code не прие „Claude сам“ и е спрян, преди да му се изпрати нещо. Режимът го няма при някои модели, акаунти и настройки. Думите му: ${words}`,
      late: "Claude Code още не е потвърдил кой разрешава, затова нищо не се изпраща. Може само да се бави: щом отговори, това съобщение изчезва. С избор тук той се пуска отново в същия разговор.",
      lateBackground:
        "Claude Code още не е потвърдил кой разрешава, затова нищо не се изпраща. Може само да се бави: щом отговори, това съобщение изчезва. С избор тук той се пуска отново в същия разговор, а каквото работи във фонов режим, спира.",
      gone: "Claude Code вече не пази този разговор и не може да го продължи. Обикновено той маха разговорите след 30 дни.",
      goneWritten: "Написаното тук остава за четене, и нищо от него не е изпратено пак.",
      freshHint: "Започва празен разговор. След първото съобщение в него този вече не се показва тук.",
      service: (service: string) => `Сесията с ${service} не е пусната. Нищо не е изпратено.`,
      paid: "Сесията не е пусната. Нищо не е изпратено.",
      account: "Акаунтът на тази сесия не е потвърден, затова Claude Code не е пуснат. Нищо не е изпратено.",
      endedGoOn: "Claude Code спря сам. Нищо не се изпраща повторно. „Продължи“ го пуска и той се връща към този разговор.",
      endedFresh: "Claude Code спря сам. Нищо не се изпраща повторно. Бутонът горе го пуска отначало.",
      lastWords: (words: string) => `Последните му думи: ${words}`,
      noLogin: "Claude Code няма вход в акаунта. Влез през сесия на Claude Code в терминал и после изпрати съобщението пак.",
      goOnPerson: "Продължи с „ти“",
      goOnPersonPaid: "Продължи с „ти“, плаща се",
      goOnPersonHint: "Claude Code ще те пита преди промяна на файл или команда",
      goOnClaude: "Опитай пак с „Claude сам“",
    },
    reads: "Claude Code прочита тези файлове заедно със съобщението, и това се брои към лимита. Много голям файл може да не влезе цял.",
    /** The two answers to who approves. `more` stands under them where one is chosen. DOCUMENTED:
     * `permission-modes`, `auto-mode-config` and `sub-agents`, read on 2026-12-30. */
    approves: {
      person: {
        name: "ти",
        about: "Claude Code те пита преди промяна на файл и преди команда, освен ако тя само чете или правилата на проекта я разрешават.",
        more: "Помощник, описан в .claude/agents на проекта, може да има собствено правило и да не пита.",
      },
      claude: {
        name: "Claude сам",
        about: "Claude Code преценява сам и не спира на всяка стъпка. Рисковото се проверява от втори модел, а за част от него пак пита теб.",
        more: "Чете без въпрос и файлове извън проекта. Много широки разрешения в правилата, като Bash(*), при него не важат.",
      },
    },
    who: {
      title: "Кой разрешава",
      afterTurn: "Сменя се след края на хода.",
      button: (who: string) => `Разрешава: ${who}`,
      next: (who: string) => `→ ${who}…`,
      later: (who: string) => `→ ${who} след хода`,
      inTurn: "„ти“ се избира и сега, а важи след края на хода: преди следващото съобщение.",
      waits: "Чака края на хода. Преди следващото съобщение започваш да разрешаваш ти.",
      back: "Избери го, за да остане както е сега.",
      behindAfter: "Ако след хода нещо още работи във фонов режим, то спира: Claude Code се пуска отново в същия разговор.",
      plans: ", прави само план",
      behind: "Claude още работи по нещо във фонов режим. С „ти“ то спира: Claude Code се пуска отново в същия разговор.",
      onlyPerson: (service: string) => `„Claude сам“ го няма, когато отговаря модел от ${service}: ключът се крие от командите, а тогава Claude Code винаги пита.`,
      atOnce: "Сменя се веднага, в същия разговор.",
      kept: "Пази се за тази сесия. Каквото правилата на проекта забраняват или искат да се пита, важи и при двете.",
    },
    menu: {
      model: "Модел",
      modelButton: (name: string) => `Модел: ${name}`,
      effort: "Усилие",
      effortHint: "Колко усилие влага моделът",
      effortButton: (name: string) => `Усилие: ${name}`,
      usual: "по подразбиране",
      afterTurn: "Сменя се след края на хода",
      asMessage: "Смяната се изпраща като съобщение",
      fromNext: "Важи от следващото пускане",
      picture: "Картина…",
      pictureHint: "Картина от файл. Снимка на екрана се поставя и направо в полето с Ctrl+V.",
      sends: (command: string) => `Смяната се изпраща до Claude Code като съобщение „${command}“ и важи за този разговор.`,
      fromNextHere: "Важи от следващото пускане на Claude Code тук.",
      noChoice: "Без избор",
      itDecides: "Решава Claude Code.",
      itDecidesModel: "Решава Claude Code. Върнат разговор остава с модела си.",
      otherName: "Друго име",
      otherHint: "както го изписва Anthropic",
      otherYes: "Избери това име",
      effortWhat: "Повече усилие значи по-дълго мислене и по-бързо изразходване на лимита.",
    },
    /** By the names for `--model` and `/model` that the page gives. DOCUMENTED: `model-config`, "Model
     * aliases", read on 2026-12-29. Claude Code can give a list of its own once it runs. */
    models: {
      default: "Обичайният за твоя акаунт",
      best: "Същият като opus",
      opus: "Препоръчаният за повечето работа с код и за сложни задачи",
      sonnet: "За по-леки, ясно ограничени задачи",
      haiku: "Бърз, за прости задачи",
      fable: "За най-трудните и най-дългите задачи",
      opusplan: "opus, докато се прави план, и sonnet за изпълнението",
      "opus[1m]": "opus с памет от 1 милион токена",
      "sonnet[1m]": "sonnet с памет от 1 милион токена",
    },
    cost: {
      fable: "Според плана ти може да се плаща допълнително, извън абонамента, и тук Claude Code не пита преди това.",
      long: "При някои планове се плаща допълнително, извън абонамента.",
    },
    own: {
      helper: "Помощник, когото Claude пусна, каза:",
      words: (words: string) => `Ти каза на Claude при отказа: ${words}`,
      refused: (model: string, words: string) => `Claude Code не прие модела ${model}. Разговорът остава с досегашния. Думите му: ${words}`,
      stillAsks: (words: string) => `Claude Code не прие „Claude сам“. Разрешаваш ти, както досега. Думите му: ${words}`,
      blockedByCheck: (tool: string) => `Claude Code сам спря това, защото проверката му го сметна за рисково: ${tool}.`,
      blockedByRule: (tool: string) => `Claude Code сам спря това, по правило или настройка: ${tool}.`,
      itsWords: (words: string) => `Думите му: ${words}`,
      notRead: (words: string) => `Ходът беше спрян, преди Claude да прочете това: ${words}`,
      handedBack: "Разговорът се върна от терминала. Казаното там не се вижда тук, но Claude Code го пази в същия разговор.",
      handed: "Разговорът продължи в терминал.",
      cut: "Claude Code беше пуснат отново в същия разговор, за да важи избраното за всичко. Каквото работеше във фонов режим, е спряно.",
      unnamed: (who: string) => `Claude Code не каза в какъв режим работи. Поискано е „${who}“, но той не го потвърди.`,
      unseenOther: "Оттук нататък разговорът е друг, започнат в терминала. Claude не помни написаното над този ред, а казаното в терминала не се вижда тук.",
      unseen: "Разговорът продължава. Казаното в него досега не се вижда тук, но Claude Code го помни.",
      strange: (what: string) => `Claude Code изпрати ${what}. Затова тук може да липсва нещо.`,
      strangeKinds: (n: number) => (n === 1 ? `ред от вид, който ${NAME} не познава` : `${n} реда от видове, които ${NAME} не познава`),
      strangeBroken: (n: number) => (n === 1 ? "ред, който не може да се прочете" : `${n} реда, които не могат да се прочетат`),
      strangeBoth: (one: string, other: string) => `${one} и ${other}`,
      names: (names: string) => `По име: ${names}`,
    },
    refusal: {
      cannotWhat: "За това искане няма бутон „Разреши“. Можеш да кажеш на Claude Code, че тук няма отговор; тогава той решава как да продължи.",
      cannot: "Кажи му, че тук няма отговор",
      question: "Откажи въпроса",
      ifYou: "Ако откажеш:",
      whyQuestion: "Ако откажеш въпроса, можеш да кажеш защо. Claude чете думите ти:",
      whyRequest: "Ако откажеш искането, можеш да кажеш защо. Claude чете думите ти:",
      hint: "защо, по желание. Claude го чете",
    },
    trust: {
      title: "Да се пусне ли Claude Code в тази папка?",
      what: "С „Да“ Claude Code започва да работи в нея и може да чете файловете ѝ.",
      settings:
        "Ако в папката има настройки за Claude Code, командите и външните програми, записани в тях, тръгват сами, а каквото те вече позволяват, става без въпрос към теб.",
      only: "Затова кажи „Да“ само за папка, на чието съдържание имаш доверие.",
      claude: "За тази сесия е избрано „Claude сам“: и в тази папка той преценява сам, без да те пита на всяка стъпка.",
      person: "Когато Claude Code поиска разрешение за нещо, въпросът пак идва при теб.",
      remembered: "Това „Да“ се помни само за тази папка.",
      yes: "Да, пусни го тук",
      no: "Не сега",
      until: "Докато не кажеш „Да“, нищо не е пуснато.",
      has: "Записано е в папката:",
      commands: "Команди, които тръгват сами",
      servers: "Външни програми и услуги (MCP)",
      allowed: "Позволено без въпрос",
      variables: "Променливи за Claude Code, само имената",
      plugins: "Включени добавки, които също могат да пускат команди",
      more: (n: number) => `и още ${n}`,
      unread: (file: string) => `${file} е там, но не може да се прочете. Не се знае какво пуска.`,
      nothing: "В настройките на папката не е намерено нищо, което тръгва само или е позволено без въпрос.",
      notAll: "Прочетени са .claude/settings.json, .claude/settings.local.json и .mcp.json. Умения и агенти в папката също могат да имат свои команди.",
    },
    commands: {
      list: "Команди на Claude Code",
      forTerminal: "за терминал",
      none: "Claude Code не е дал команда с тези букви.",
      heard: (n: number, name: string, about: string) => `Команди: ${n}. Избрана е /${name}. ${about}`,
      heardTerminal: (n: number, name: string, about: string) => `Команди: ${n}. Избрана е /${name}, за терминал. ${about}`,
      barred: (name: string) => `„/${name}“ е команда за терминал. Тук Claude Code може да не я изпълни.`,
    },
    limit: {
      whence: "По думите на Claude Code при последния ход",
      kinds: {
        five_hour: "Лимит за 5 часа",
        seven_day: "Лимит за 7 дни",
        seven_day_opus: "Лимит за 7 дни за Opus",
        seven_day_sonnet: "Лимит за 7 дни за Sonnet",
        overage: "Допълнително платено",
      },
      plain: "Лимит",
      other: (name: string) => `Лимит „${name}“`,
      reached: "стигнат",
      notReached: "не е стигнат",
      used: (percent: number) => `използвани ${percent}%`,
      again: (hour: string) => `отначало в ${hour}`,
      againOn: (day: string, hour: string) => `отначало на ${day}. в ${hour}`,
      credits: "дотогава продължава само с допълнително платено",
      little: (rest: string) => `Остава малко. ${rest}`,
      over: (rest: string) => `Лимитът е стигнат. ${rest}`,
    },
  },
  {
    waitsForYou: "needs you",
    claudeSaid: "Claude said:",
    failed: {
      authentication_failed: "Not logged in",
      billing_error: "Payment problem",
      rate_limit: "Limit reached",
      overloaded: "The service is overloaded",
      server_error: "Error in the service",
      model_not_found: "No such model",
      max_output_tokens: "Answer too long",
      server_ended: "Stopped halfway",
    },
    failedOfService: {
      authentication_failed: "The key was not accepted",
      rate_limit: "Limit or credit reached",
    },
    failedSomehow: "The last turn failed",
    state: {
      notFound: "Claude Code was not found",
      inTerminal: "In a terminal",
      needsYou: "Needs you",
      gone: "Claude Code no longer has it",
      otherMode: "Stopped: another mode",
      chooseWho: "Choose who gives permission",
      noAccount: "The account is not confirmed",
      starting: "Starting…",
      notStarted: "Not started",
      brought: "From another computer",
      beforeClosing: "From before the app was closed",
      before: "From earlier",
      stoppedHere: "Stopped from here",
      stoppedItself: "Claude Code stopped by itself",
      stopping: "Stopping…",
      changesWho: "Changing who gives permission…",
      working: "Working",
      sent: "Sent, not begun yet",
      ready: "Ready",
    },
    process: {
      label: (is) => `Process: ${is}`,
      rests: "not started yet",
      starting: "starting…",
      alive: "running",
      failed: "not started",
      endedHere: "stopped from here",
      endedSomehow: "stopped, cause unknown",
      ended: (code) => `stopped by itself, with code ${code}`,
    },
    turn: {
      label: (is) => `Turn: ${is}`,
      none: "none",
      stops: "stopping…",
      waits: "needs you",
      works: "working",
      sent: "sent, not begun yet",
    },
    head: {
      model: "The model, in the words of Claude Code",
      asked: (model) => `chosen: ${model}`,
      askedHint: "It has been chosen, but Claude Code has not answered with it yet",
      details: "Details",
      end: "Stop the process",
      endHint: "Stops Claude Code for this conversation",
      goOn: "Continue",
      goOnHint: "Starts Claude Code with this conversation. Nothing in it is sent again.",
      fresh: "New conversation",
      freshHint: "Starts an empty conversation in place of this one",
      about: (version, model) => `Claude Code ${version ?? "has not said its version yet"}${model ? `, model ${model}` : ""}`,
      modeNotSaid: "not said yet",
      mode: (mode, who) => `Permission mode, in the words of Claude Code: ${mode}. You chose who gives permission: ${who}.`,
      commands: (n) => `Commands that Claude Code offers: ${n}. They appear when the message begins with “/”.`,
      folder: (path) => `Folder: ${path}`,
      number: (id) => `Number of the conversation: ${id}`,
      unknown: (n) => `Lines that the app does not recognise: ${n}`,
      notices: (n) => `Known messages that are not shown in the conversation: ${n}`,
    },
    deaf: {
      handed: "The conversation is in a terminal. You can write, but it is sent only after the conversation comes back.",
      gone: "You can write. It is sent only in the new conversation.",
    },
    card: {
      inTerminal: "This conversation is in a terminal.",
      inTerminalWhy: "While it is there, nothing is started and nothing is sent here, so that one conversation is never written in from two places. When the terminal has finished, the conversation comes back here.",
      noLongerItself: "Claude Code is no longer in the mode “Claude on its own”, so it was stopped. The usual reason is the chosen model: not every model has this mode.",
      otherMode: (mode) => `Claude Code said that it is in the mode ${mode}. You did not choose it, so it was stopped. A setting of the account or of the organisation may be the reason.`,
      otherModeFree: (mode) =>
        `Claude Code said that it is in the mode ${mode}. You did not choose it, and in it Claude Code can act without asking you, so it was stopped. A setting of the account or of the organisation may be the reason.`,
      noName: "without a name",
      notItself: (words) => `Claude Code did not accept “Claude on its own” and was stopped before anything was sent to it. Some models, accounts and settings do not have this mode. Its words: ${words}`,
      late: "Claude Code has not confirmed yet who gives permission, so nothing is sent. It may only be slow: when it answers, this message disappears. If you choose here, it is started again in the same conversation.",
      lateBackground:
        "Claude Code has not confirmed yet who gives permission, so nothing is sent. It may only be slow: when it answers, this message disappears. If you choose here, it is started again in the same conversation, and whatever is running in the background stops.",
      gone: "Claude Code no longer keeps this conversation and cannot continue it. It usually removes conversations after 30 days.",
      goneWritten: "What is written here can still be read, and nothing in it was sent again.",
      freshHint: "Starts an empty conversation. After the first message in it, this one is no longer shown here.",
      service: (service) => `The session with ${service} was not started. Nothing was sent.`,
      paid: "The session was not started. Nothing was sent.",
      account: "The account of this session is not confirmed, so Claude Code was not started. Nothing was sent.",
      endedGoOn: "Claude Code stopped by itself. Nothing is sent a second time. “Continue” starts it and returns to this conversation.",
      endedFresh: "Claude Code stopped by itself. Nothing is sent a second time. The button above starts it from the beginning.",
      lastWords: (words) => `Its last words: ${words}`,
      noLogin: "Claude Code is not logged in to the account. Log in through a Claude Code session in a terminal, then send the message again.",
      goOnPerson: "Continue with permission from you",
      goOnPersonPaid: "Continue with permission from you (paid)",
      goOnPersonHint: "Claude Code will ask you before it changes a file or runs a command",
      goOnClaude: "Try “Claude on its own” again",
    },
    reads: "Claude Code reads these files together with the message, and this counts towards the limit. A very large file may not fit whole.",
    approves: {
      person: {
        name: "you",
        about: "Claude Code asks you before it changes a file or runs a command, unless the command only reads or the project rules allow it.",
        more: "A helper described in .claude/agents of the project may have a rule of its own and not ask.",
      },
      claude: {
        name: "Claude on its own",
        about: "Claude Code decides on its own and does not stop at every step. What is risky is checked by a second model, and for some of it you are still asked.",
        more: "It also reads files outside the project without asking. Very broad permissions in the rules, such as Bash(*), do not apply in this mode.",
      },
    },
    who: {
      title: "Who gives permission",
      afterTurn: "It can be changed when the turn has ended.",
      button: (who) => `Permission from: ${who}`,
      next: (who) => `→ ${who}…`,
      later: (who) => `→ ${who} after the turn`,
      inTurn: "“You” can be chosen now too. It takes effect when the turn has ended, before the next message.",
      waits: "It waits for the end of the turn. From the next message on you give permission.",
      back: "Choose this to leave it as it is now.",
      behindAfter: "If something is still working in the background after the turn, it stops: Claude Code is started again in the same conversation.",
      plans: ", only makes a plan",
      behind: "Claude is still working on something in the background. With “you” that stops: Claude Code is started again in the same conversation.",
      onlyPerson: (service) => `“Claude on its own” is not available when a model from ${service} answers: the key is hidden from the commands, and in that case Claude Code always asks.`,
      atOnce: "It changes at once, in the same conversation.",
      kept: "It is remembered for this session. Whatever the project rules forbid or require asking about applies in both cases.",
    },
    menu: {
      model: "Model",
      modelButton: (name) => `Model: ${name}`,
      effort: "Effort",
      effortHint: "How much effort the model puts in",
      effortButton: (name) => `Effort: ${name}`,
      usual: "default",
      afterTurn: "It can be changed when the turn has ended",
      asMessage: "The change is sent as a message",
      fromNext: "Takes effect from the next start",
      picture: "Picture…",
      pictureHint: "A picture from a file. A screenshot can also be pasted straight into the field with Ctrl+V.",
      sends: (command) => `The change is sent to Claude Code as the message “${command}” and applies to this conversation.`,
      fromNextHere: "Takes effect from the next start of Claude Code here.",
      noChoice: "No choice",
      itDecides: "Claude Code decides.",
      itDecidesModel: "Claude Code decides. A conversation that is continued keeps its model.",
      otherName: "Another name",
      otherHint: "as Anthropic writes it",
      otherYes: "Choose this name",
      effortWhat: "More effort means longer thinking and uses up the limit faster.",
    },
    models: {
      default: "The usual one for your account",
      best: "The same as opus",
      opus: "Recommended for most work with code and for complex tasks",
      sonnet: "For lighter, clearly defined tasks",
      haiku: "Fast, for simple tasks",
      fable: "For the hardest and longest tasks",
      opusplan: "opus while a plan is being made, and sonnet to carry it out",
      "opus[1m]": "opus with a memory of 1 million tokens",
      "sonnet[1m]": "sonnet with a memory of 1 million tokens",
    },
    cost: {
      fable: "Depending on your plan, this may cost extra, outside the subscription, and Claude Code does not ask you first here.",
      long: "With some plans this costs extra, outside the subscription.",
    },
    own: {
      helper: "A helper that Claude started said:",
      words: (words) => `You told Claude when you denied it: ${words}`,
      refused: (model, words) => `Claude Code did not accept the model ${model}. The conversation keeps the previous model. Its words: ${words}`,
      stillAsks: (words) => `Claude Code did not accept “Claude on its own”. You give permission, as before. Its words: ${words}`,
      blockedByCheck: (tool) => `Claude Code stopped this by itself, because its check found it risky: ${tool}.`,
      blockedByRule: (tool) => `Claude Code stopped this by itself, because of a rule or a setting: ${tool}.`,
      itsWords: (words) => `Its words: ${words}`,
      notRead: (words) => `The turn was stopped before Claude had read this: ${words}`,
      handedBack: "The conversation came back from the terminal. What was said there is not shown here, but Claude Code keeps it in the same conversation.",
      handed: "The conversation went on in a terminal.",
      cut: "Claude Code was started again in the same conversation, so that your choice applies to everything. Whatever was running in the background was stopped.",
      unnamed: (who) => `Claude Code did not say which mode it is in. “${who}” was requested, but Claude Code did not confirm it.`,
      unseenOther: "From here on it is another conversation, begun in the terminal. Claude does not remember what is above this line, and what was said in the terminal is not shown here.",
      unseen: "The conversation goes on. What has been said in it so far is not shown here, but Claude Code remembers it.",
      strange: (what) => `Claude Code sent ${what}. Something may therefore be missing here.`,
      strangeKinds: (n) => (n === 1 ? `a line of a kind that the app does not recognise` : `${n} lines of kinds that the app does not recognise`),
      strangeBroken: (n) => (n === 1 ? "a line that cannot be read" : `${n} lines that cannot be read`),
      strangeBoth: (one, other) => `${one} and ${other}`,
      names: (names) => `By name: ${names}`,
    },
    refusal: {
      cannotWhat: "There is no “Allow” button for this request. You can tell Claude Code that there is no answer here; it then decides how to go on.",
      cannot: "Tell it that there is no answer here",
      question: "Decline the question",
      ifYou: "If you say no:",
      whyQuestion: "If you decline the question, you can say why. Claude reads your words:",
      whyRequest: "If you deny the request, you can say why. Claude reads your words:",
      hint: "why, if you like. Claude reads it",
    },
    trust: {
      title: "Start Claude Code in this folder?",
      what: "With “Yes”, Claude Code begins to work in it and can read its files.",
      settings:
        "If the folder has settings for Claude Code, the commands and external programs written in them start by themselves, and whatever they already allow is done without asking you.",
      only: "So say “Yes” only for a folder whose contents you trust.",
      claude: "“Claude on its own” is chosen for this session: in this folder too it decides on its own, without asking you at every step.",
      person: "When Claude Code wants permission for something, you are still asked.",
      remembered: "This “Yes” is remembered only for this folder.",
      yes: "Yes, start it here",
      no: "Not now",
      until: "Until you say “Yes”, nothing is started.",
      has: "The folder's settings contain:",
      commands: "Commands that start on their own",
      servers: "External programs and services (MCP)",
      allowed: "Allowed without asking",
      variables: "Variables for Claude Code, names only",
      plugins: "Enabled plugins, which can also run commands",
      more: (n) => `and ${n} more`,
      unread: (file) => `${file} is there but cannot be read. What it starts is not known.`,
      nothing: "Nothing that starts on its own or is allowed without asking was found in the folder's settings.",
      notAll: "This was read from .claude/settings.json, .claude/settings.local.json and .mcp.json. Skills and agents in the folder can also have commands of their own.",
    },
    commands: {
      list: "Claude Code commands",
      forTerminal: "for a terminal",
      none: "Claude Code has given no command with these letters.",
      heard: (n, name, about) => `Commands: ${n}. Selected: /${name}. ${about}`,
      heardTerminal: (n, name, about) => `Commands: ${n}. Selected: /${name}, for a terminal. ${about}`,
      barred: (name) => `“/${name}” is a command for a terminal. Claude Code may not run it here.`,
    },
    limit: {
      whence: "In the words of Claude Code at the last turn",
      kinds: {
        five_hour: "5-hour limit",
        seven_day: "7-day limit",
        seven_day_opus: "7-day limit for Opus",
        seven_day_sonnet: "7-day limit for Sonnet",
        overage: "Paid extra",
      },
      plain: "Limit",
      other: (name) => `Limit “${name}”`,
      reached: "reached",
      notReached: "not reached",
      used: (percent) => `${percent}% used`,
      again: (hour) => `resets at ${hour}`,
      againOn: (day, hour) => `resets on ${day} at ${hour}`,
      credits: "until then it goes on only with extra payment",
      little: (rest) => `Little is left. ${rest}`,
      over: (rest) => `The limit has been reached. ${rest}`,
    },
  },
);

export const failedOf = (why: string | null, service: string | null = null) => (service && known(W.failedOfService, why ?? "")) || known(W.failed, why ?? "") || W.failedSomehow;

/** The names for a model that the page gives, with what is said of each now. */
export const modelsNow = () => (Object.keys(W.models) as (keyof typeof W.models)[]).map((value) => ({ value: value as string, about: W.models[value] }));

/** What can cost more than the subscription. DOCUMENTED: `model-config`, "Fable and usage credits" and
 * "Extended context", read on 2026-12-29. */
export function costOf(model: string): string {
  if (/fable/i.test(model)) return W.cost.fable;
  return model.endsWith("[1m]") ? W.cost.long : "";
}

/** The levels that the page gives. DOCUMENTED: `model-config`, "Adjust effort level", read on
 * 2026-12-29. */
export const EFFORTS = ["low", "medium", "high", "xhigh", "max"] as const;

/** In a conversation kept by 0.4.0 or before, how a tool ended is in Bulgarian in its line. Now it is a
 * code beside it: `bridge/src/view.rs`. */
const ENDS = /\((неуспешно|отказано|започна, краят не се знае)\)$/;
const OWN: Record<Own["kind"], true> = { helper: true, words: true, strange: true, refused: true, stillAsks: true, blocked: true, notRead: true, handed: true, unseen: true, cut: true, unnamed: true };
/** What of a turn stays in sight beside its line: all that only this panel has, and a tool that did not
 * go well. The common part cannot know it: it does not fold a tool by its end. */
export const folds: Folds<Own> = (entry) =>
  Object.hasOwn(OWN, entry.kind) || (entry.kind === "did" && (entry.end ? entry.end !== "inProgress" : ENDS.test(entry.text))) ? "apart" : undefined;

const PRESSING: Record<string, number> = { rejected: 0, allowed_warning: 1 };
const isOver = (one: Limit) => one.status === "rejected";

/** The day only when it is another one. */
function againAt(seconds: number, now: number) {
  const at = new Date(seconds * 1000);
  const two = (n: number) => `${n}`.padStart(2, "0");
  const hour = `${two(at.getHours())}:${two(at.getMinutes())}`;
  return at.toDateString() === new Date(now).toDateString() ? W.limit.again(hour) : W.limit.againOn(`${two(at.getDate())}${language() === "bg" ? "." : "/"}${two(at.getMonth() + 1)}`, hour);
}

/** The limits in one line, the most pressing first, and whether it asks for attention. One that has
 * begun anew since then is no word about now. */
export function limitLine(all: readonly Limit[], now: number): { text: string; mark: "" | "little" | "reached" } | null {
  const place = (one: Limit) => PRESSING[one.status] ?? 2;
  const shown = all.filter((one) => one.resetsAt === null || one.resetsAt * 1000 > now).sort((a, b) => place(a) - place(b));
  if (!shown.length) return null;
  const said = shown.map((one) => {
    const name = one.kind === null ? W.limit.plain : (known(W.limit.kinds, one.kind) ?? W.limit.other(one.kind));
    const parts = [
      one.used === null ? (isOver(one) ? W.limit.reached : W.limit.notReached) : W.limit.used(Math.round(one.used * 100)),
      ...(one.resetsAt === null ? [] : [againAt(one.resetsAt, now)]),
      ...(one.needsCredits ? [W.limit.credits] : []),
    ];
    return `${name}: ${parts.join(", ")}`;
  });
  const mark = shown.some(isOver) ? "reached" : shown.some((one) => one.status === "allowed_warning") ? "little" : "";
  const line = said.join(" · ");
  return { text: mark === "reached" ? W.limit.over(line) : mark === "little" ? W.limit.little(line) : line, mark };
}

/** What the line for writing finds in the list of Claude Code while only a `/` with letters is in it. */
export function commandsFor(text: string, all: readonly Command[]): Command[] | null {
  const letters = /^\/(\S*)$/.exec(text)?.[1]?.toLowerCase();
  if (letters === undefined) return null;
  const begins = (one: Command) => (one.name.toLowerCase().startsWith(letters) ? 0 : 1);
  return all.filter((one) => one.name.toLowerCase().includes(letters)).sort((a, b) => begins(a) - begins(b));
}

/** Whether Enter sends the line as it stands and does not choose from the list: a name is written whole.
 * `moved` is the row to which the arrows went; it holds only while that row is in the list. */
export const wholeName = (text: string, found: readonly Command[], moved: string | null) =>
  !found.some((one) => one.name === moved) && found.some((one) => `/${one.name}` === text);

/** The command of this line, when it is made for a terminal. */
export function terminalOnly(text: string, all: readonly Command[]): string | null {
  const name = /^\/(\S+)/.exec(text)?.[1];
  return all.find((one) => one.terminal && one.name === name)?.name ?? null;
}

export function strangeOf({ names, broken }: Extract<Own, { kind: "strange" }>) {
  const kinds = Object.values(names).reduce((a, b) => a + b, 0);
  const parts = [kinds ? W.own.strangeKinds(kinds) : "", broken ? W.own.strangeBroken(broken) : ""].filter(Boolean);
  return parts.length === 2 ? W.own.strangeBoth(parts[0]!, parts[1]!) : (parts[0] ?? "");
}
