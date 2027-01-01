// Every word about the helpers, in both languages.
import { inBoth, language, NAME } from "../../../words/both.ts";
import type { HelperEnd, HelperHow, HelperNote, HelperPast, NotKept } from "./helperBridge";

export const H = inBoth(
  {
    page: "Помощници",
    ofProject: (project: string) => `Проект „${project}“`,
    what: "Сесията може да даде малка задача на по-евтин модел. Той получава само текста на задачата и връща текст. Файлове не чете и не променя: сесията чете отговора и решава какво да вземе от него.",
    sends: "Текстът на задачата и каквото сесията сложи в него отива при Ollama.",
    looked: `Преди това ${NAME} търси в него стойностите от „Тайни“ и не изпраща задача с такава стойност. Не познава стойност под 8 знака и парола, която я няма в „Тайни“.`,
    loading: "Чета…",
    retry: "Опитай пак",
    notRead: (why: string) => `Изборите не могат да се прочетат (${why}).`,
    damaged: "Записаните избори не могат да се прочетат, затова сега нищо не се изпраща. Избери наново.",

    models: "Кои модели",
    prices: (day: string) => `Цени за милион токена, изпратени / в отговора, прочетени на ${day}. До всеки модел е една наша проба с три малки задачи.`,
    price: (into: string, out: string) => `${into} / ${out}`,
    notTried: "Не е пробван при нас.",

    key: "Ключ",
    noKeyChosen: "Избери ключ",
    noKeys: "В „Тайни“ няма ключ, разрешен за този проект.",
    toSecrets: "Към „Тайни“",
    eachTime: (name: string) => `За „${name}“ е избрано да те питат всеки път. Това важи и тук.`,

    asks: "Кога да те пита",
    first: "Първия път във всяка сесия",
    never: "Без въпрос, до границата за деня",

    plan: "Спри, когато от плана в Ollama остане под",
    percent: "процента",
    planHint: "Ollama се пита преди всяка задача. Ако не каже колко остава, нищо не се изпраща.",

    keep: "Запази за този проект",
    kept: "Запазено.",
    off: "Няма отметнат модел: в този проект никоя сесия не получава помощник.",

    day: "Най-много за 24 часа, за всички проекти заедно",
    dollars: "долара",
    keepDay: "Запази границата",
    noDay: "Докато тук няма число, нищо не се изпраща, в никой проект.",
    spent: (spent: string, day: string) => `Последните 24 часа: ${spent} от ${day}.`,
    ahead: "Част от това е записана с бъдещ час, докато часовникът на компютъра е бил напред. Тя ще се брои, докато този час мине.",
    notCounted: "Записаното за разходите не се чете, затова нищо не се изпраща.",
    lost: (was: string, shows: string) => `Записът за последните 24 часа показва ${shows}, а са похарчени поне ${was}. Файлът е изтрит или променен, затова нищо не се изпраща, докато не решиш.`,
    goOn: "Продължи, брой само записаното",
    noBill: "Смята се по цените по-горе, а преди отговора по най-лошия случай. Сметката ти е при Ollama и в нея влизат и другите ти програми.",

    lineTitle: "Как една сесия научава за помощниците",
    lineHow: `Сложи този ред в папката на проекта: в CLAUDE.md за Claude Code, в AGENTS.md за Codex. Всяка нова сесия го чете, когато започва. ${NAME} не пише там вместо теб.`,
    lineNow: "Сесия, която вече работи, научава веднага, ако ѝ изпратиш реда. Бутонът само го слага в полето ѝ, а Enter натискаш ти.",
    lineInto: (session: string) => `Сложи в полето на „${session}“`,
    lineWho: "Сесия, на която отговаря модел, платен с ключ, не получава помощник.",
    copy: "Копирай",
    copied: "Редът е копиран.",
    notCopied: "Редът не може да се копира.",

    now: "Кой сега не пита",
    allowed: (session: string, models: string) => `Сесия „${session}“ пуска без въпрос ${models}.`,
    upTo: (model: string, most: string) => `${model} до ${most} токена в отговора`,
    takeBack: "Отнеми разрешението",

    list: "Какво е поискано",
    listWhat: "Задачите и отговорите не се пазят тук. Тези на сесиите са в разговорите им.",
    empty: "Още нищо не е поискано от помощник.",
    older: "Покажи по-старите",
    today: "днес",
    yesterday: "вчера",
    who: (session: string, project: string) => `сесия „${session}“, проект „${project}“`,
    tokens: (into: string, out: string) => `${into} токена изпратени, ${out} в отговора`,
    stop: "Спри",

    asksFor: (session: string) => `Сесия „${session}“ иска помощник`,
    of: (project: string, model: string) => `Проект „${project}“. Модел ${model}, през Ollama.`,
    worst: (worst: string, left: string) => `Струва най-много ${worst}. За деня остават ${left}.`,
    itsTask: "Задачата",
    task: (signs: string) => `Текст на задачата, знаци: ${signs}.`,
    marked: "Знаците, които не се виждат, са изписани с кода си, например U+202E.",
    allOfIt: "Цялата задача",
    toTheEnd: "Прочети докрай. Тогава ще можеш да разрешиш.",
    untilTheEnd: (model: string, most: string) => `„До края на сесията“: сесията ще праща и други задачи на ${model}, без да пита, с отговор до ${most} токена и до границата за деня. За друг модел или по-дълъг отговор ще пита пак.`,

    works: (session: string, model: string) => `Сесия „${session}“: помощник ${model}`,
    worksForYou: (model: string) => `Твоя задача: помощник ${model}`,
    whoIsYou: (project: string) => `твоя задача, проект „${project}“`,
    seconds: (seconds: string) => `${seconds} сек.`,
    waits: "чака ред",
    whichTask: "Коя задача",
    stopWithIt: "Още работят помощници. При затварянето спират, а изпратеното вече се плаща:",
    soFar: (count: string, cost: string) => `Помощници за 24 часа: ${count} · ${cost}`,
    soFarTitle: "Какво е искала тази сесия от помощници",

    money: (sum: string) => `${String(sum).replace(".", ",")} $`,
    under: (sum: string) => `под ${sum}`,

    ask: {
      title: "Питай помощник",
      about: "Твоя задача към по-евтин модел. Той вижда само този текст, а файловете на проекта не вижда.",
      needs: "По-долу отметни модел, избери ключ и напиши граница за деня. Запази ги и ще можеш да питаш.",
      task: "Задачата",
      model: "Модел",
      chooseModel: "Избери модел",
      sends: `С „Изпрати“ текстът отива при Ollama. Преди това ${NAME} търси в него стойностите от „Тайни“.`,
      unseen: "В текста има знаци, които не се виждат. Те също ще бъдат изпратени.",
      tooMuch: "Може да струва повече, отколкото остава за деня, затова не може да се изпрати.",
      send: "Изпрати",
      works: "Чакам отговора. Може да отнеме няколко минути.",
      waits: "Чака ред: два други отговора още се пишат.",
      answer: (model: string) => `Отговор от ${model}`,
      costs: (sum: string) => `Струва ${sum}.`,
      proposal: "Това е предложение: провери го, преди да го ползваш.",
      unseenAnswer: "В отговора има знаци, които не се виждат.",
      empty: "В отговора няма текст.",
      into: (session: string) => `Сложи в полето на „${session}“`,
      noSession: "В проекта няма отворена сесия, която работи, затова отговорът може само да се копира.",
      notKept: "Отговорът не се пази след затварянето на прозореца.",
      copied: "Отговорът е копиран.",
      notCopied: "Отговорът не може да се копира.",
      refused: {
        none_chosen: "За този проект няма избран модел, ключ или граница за деня. Нищо не е изпратено.",
        not_ticked: "Този модел не е отметнат за проекта. Нищо не е изпратено.",
        empty: "Напиши задачата.",
        too_long: "Текстът е твърде дълъг. Съкрати го до около 50 000 знака.",
        no_key: "Ключът не може да се ползва в този проект. Нищо не е изпратено. Избери го пак по-долу.",
        bad_key: "Ключът има знак, който не може да се изпрати. Нищо не е изпратено. Постави го пак в „Тайни“.",
        secrets_locked: "„Тайни“ е заключена. Нищо не е изпратено. Отключи я и опитай пак.",
        secrets_closed: "„Тайни“ не се отваря. Нищо не е изпратено.",
        no_ledger: "Разходът не може да се запише на диска. Нищо не е изпратено.",
        ledger_lost: "Записът за разходите липсва или е променен. Нищо не е изпратено. Реши по-долу и опитай пак.",
        not_sent: "Няма връзка с Ollama. Нищо не е изпратено.",
        stopped_by_user: "Спряно. Ако текстът вече е бил изпратен, се брои най-многото, което може да струва.",
        over: "Прозорецът се затваря, затова няма отговор.",
        secret_inside: (name: string) => `В текста стои стойността на „${name}“ от „Тайни“. Нищо не е изпратено.`,
        too_much: (worst: string, left: string) => `Задачата може да струва ${worst}, а за деня остават ${left}. Нищо не е изпратено.`,
        plan_low: (left: string, least: string) => `От плана в Ollama остават ${left}%, а ти избра да се спира под ${least}%. Нищо не е изпратено.`,
        plan_not_known: "Ollama не каза колко остава от плана. Нищо не е изпратено.",
        service: (code: string, words: string) => `Ollama отказа, код ${code}: ${words}`,
      },
    },

    how: {
      whole: "Готов отговор.",
      cut_by_most: "Отговорът е отрязан: стигна до границата за дължина.",
      cut_by_service: "Ollama прекъсна отговора.",
      not_sent: "Не е изпратено: няма връзка с Ollama.",
      stopped: "Спряно.",
      refused: (code: string) => `Ollama отказа, код ${code}.`,
      works: "Работи сега.",
      unknown: `Не се знае как е свършило: ${NAME} е бил прекъснат. Брои се най-многото.`,
    },

    notes: {
      may_not_ask: (session: string) => `Сесия „${session}“ пита три пъти и не получи „да“. Повече не може да пита, докато не ѝ разрешиш.`,
      nobody_answered: (session: string) => `Сесия „${session}“ поиска помощник, а отговор нямаше. Нищо не е изпратено.`,
      session_over: (session: string) => `Сесия „${session}“ приключи, докато чакаше отговор за помощник. Нищо не е изпратено.`,
      session_stopped_asking: (session: string) => `Сесия „${session}“ се отказа от помощника. Нищо не е изпратено.`,
      window_closed: (session: string) => `Въпросът на сесия „${session}“ за помощник отпадна със затварянето. Нищо не е изпратено.`,
      not_its_own: (session: string) => `Помощник беше поискан от името на сесия „${session}“ през програма, която може да служи и на други. Нищо не е изпратено.`,
      no_key: (session: string) => `Ключът за помощниците не може да се ползва в този проект. Задачата на сесия „${session}“ не е изпратена. Избери ключа пак в „Помощници“.`,
      bad_key: (session: string) => `Ключът за помощниците има знак, който не може да се изпрати. Задачата на сесия „${session}“ не е изпратена. Постави ключа пак в „Тайни“.`,
      secrets_locked: (session: string) => `„Тайни“ е заключена. Задачата на сесия „${session}“ за помощник не е изпратена.`,
      secrets_closed: (session: string) => `„Тайни“ не се отваря. Задачата на сесия „${session}“ за помощник не е изпратена.`,
      no_ledger: (session: string) => `Разходът не може да се запише на диска. Задачата на сесия „${session}“ за помощник не е изпратена.`,
      secret_inside: (session: string, name: string) => `В задачата на сесия „${session}“ за помощник стои стойността на „${name}“ от „Тайни“. Нищо не е изпратено.`,
      too_much: (session: string, worst: string, left: string) => `Задача на сесия „${session}“ може да струва ${worst}, а за деня остават ${left}. Не е изпратена.`,
      too_much_ahead: (session: string, worst: string, left: string) => `Задача на сесия „${session}“ може да струва ${worst}, а за деня остават ${left}. Не е изпратена. Част от похарченото е записана с бъдещ час: виж „Помощници“.`,
      ledger_lost: (session: string) => `Записът за разходите на помощниците липсва или е променен. Задачата на сесия „${session}“ не е изпратена. Отвори „Помощници“ и реши.`,
      plan_low: (session: string, left: string, least: string) => `От плана в Ollama остават ${left}%, а ти избра да се спира под ${least}%. Задачата на сесия „${session}“ не е изпратена.`,
      plan_not_known: (session: string) => `Ollama не каза колко остава от плана. Задачата на сесия „${session}“ не е изпратена.`,
    },

    notKept: {
      noSuchModel: "Цената на един от моделите не е известна тук. Нищо не е записано.",
      noKey: "Избери ключ, който е разрешен за този проект. Нищо не е записано.",
      badDay: "Напиши число над 0 и най-много 1000. Нищо не е записано.",
      badPlan: "Напиши цяло число от 1 до 99. Нищо не е записано.",
      disk: "Дискът не прие записа. Нищо не е променено.",
    },

    measured: {
      "mimo-v2.6-flash": "Функцията беше вярна, тестовете хванаха 7 от 10 грешки, текстовете бяха добри.",
      "gpt-oss:20b": "Функцията беше вярна, тестовете хванаха 8 от 10 грешки, два превода казаха друго.",
      "glm-5.3-flash": "Функцията беше вярна, тестовете хванаха 9 от 10 грешки, но един тест беше грешен.",
      "kimi-k2.7-code": "Функцията беше вярна, тестовете хванаха 9 от 10 грешки, най-добрият английски текст.",
      "glm-5.3": "Функцията беше вярна. В другите две задачи не написа нищо: всичко отиде в мислене.",
    },
  },
  {
    page: "Helpers",
    ofProject: (project) => `Project “${project}”`,
    what: "A session can give a small task to a cheaper model. The model gets only the text of the task and returns text. It reads and changes no files: the session reads the answer and decides what to take from it.",
    sends: "The text of the task, and whatever the session puts into it, goes to Ollama.",
    looked: `Before that the app looks in it for the values from “Secrets” and sends no task that contains one of them. It does not recognise a value under 8 characters, or a password that is not in “Secrets”.`,
    loading: "Reading…",
    retry: "Try again",
    notRead: (why) => `The choices cannot be read (${why}).`,
    damaged: "The saved choices cannot be read, so nothing is sent now. Choose again.",

    models: "Which models",
    prices: (day) => `Prices per million tokens, sent / in the answer, read on ${day}. Beside each model is a trial of ours with three small tasks.`,
    price: (into, out) => `${into} / ${out}`,
    notTried: "Not tried by us.",

    key: "Key",
    noKeyChosen: "Choose a key",
    noKeys: "“Secrets” has no key that is allowed for this project.",
    toSecrets: "To “Secrets”",
    eachTime: (name) => `For “${name}” you chose to be asked every time. That applies here too.`,

    asks: "When to ask you",
    first: "The first time in each session",
    never: "Without asking, up to the limit for the day",

    plan: "Stop when the plan at Ollama has less than",
    percent: "percent left",
    planHint: "Ollama is asked before each task. If it does not say how much is left, nothing is sent.",

    keep: "Save for this project",
    kept: "Saved.",
    off: "No model is ticked: no session in this project gets a helper.",

    day: "The most for 24 hours, for all projects together",
    dollars: "dollars",
    keepDay: "Save the limit",
    noDay: "While there is no number here, nothing is sent, in any project.",
    spent: (spent, day) => `The last 24 hours: ${spent} of ${day}.`,
    ahead: "Some of this was recorded with a time that has not come yet, while the computer’s clock was ahead. It will count until that time has passed.",
    notCounted: "The record of the costs cannot be read, so nothing is sent.",
    lost: (was, shows) => `The record of the last 24 hours shows ${shows}, and at least ${was} was spent. The file was deleted or changed, so nothing is sent until you decide.`,
    goOn: "Continue, count only what is recorded",
    noBill: "Counted by the prices above, and before the answer by the worst case. Your bill is with Ollama, and it includes your other programs too.",

    lineTitle: "How a session learns about the helpers",
    lineHow: `Put this line in the project folder: in CLAUDE.md for Claude Code, in AGENTS.md for Codex. Every new session reads it when it begins. The app does not write there for you.`,
    lineNow: "A session that is already running learns of the helpers at once if you send it the line. The button only puts it into the field, and you press Enter.",
    lineInto: (session) => `Put into the field of “${session}”`,
    lineWho: "A session that is answered by a model paid for with a key gets no helper.",
    copy: "Copy",
    copied: "The line is copied.",
    notCopied: "The line cannot be copied.",

    now: "Who does not ask now",
    allowed: (session, models) => `Session “${session}” sends tasks to ${models} without asking.`,
    upTo: (model, most) => `${model} up to ${most} tokens in the answer`,
    takeBack: "Take the permission back",

    list: "What was asked for",
    listWhat: "The tasks and the answers are not kept here. The ones from sessions are in their conversations.",
    empty: "Nothing has been asked of a helper yet.",
    older: "Show the older ones",
    today: "today",
    yesterday: "yesterday",
    who: (session, project) => `session “${session}”, project “${project}”`,
    tokens: (into, out) => `${into} tokens sent, ${out} in the answer`,
    stop: "Stop",

    asksFor: (session) => `Session “${session}” wants a helper`,
    of: (project, model) => `Project “${project}”. Model ${model}, through Ollama.`,
    worst: (worst, left) => `It costs ${worst} at most. ${left} is left for the day.`,
    itsTask: "The task",
    task: (signs) => `Text of the task, characters: ${signs}.`,
    marked: "Characters that cannot be seen are written as their codes, for example U+202E.",
    allOfIt: "All of the task",
    toTheEnd: "Read to the end. Then you can allow it.",
    untilTheEnd: (model, most) => `“Until the end of the session”: the session will send other tasks too to ${model} without asking, with an answer of up to ${most} tokens and up to the limit for the day. For another model or a longer answer it will ask again.`,

    works: (session, model) => `Session “${session}”: helper ${model}`,
    worksForYou: (model) => `Your task: helper ${model}`,
    whoIsYou: (project) => `your task, project “${project}”`,
    seconds: (seconds) => `${seconds} s.`,
    waits: "is waiting for its turn",
    whichTask: "Which task",
    stopWithIt: "Helpers are still working. Closing stops them, and what was sent is paid for already:",
    soFar: (count, cost) => `Helpers in 24 hours: ${count} · ${cost}`,
    soFarTitle: "What this session has asked helpers for",

    money: (sum) => `$${sum}`,
    under: (sum) => `under ${sum}`,

    ask: {
      title: "Ask a helper",
      about: "A task of yours for a cheaper model. It sees only this text and does not see the files of the project.",
      needs: "Below, tick a model, choose a key and type a limit for the day. Save them, and then you can ask.",
      task: "The task",
      model: "Model",
      chooseModel: "Choose a model",
      sends: `With “Send” the text goes to Ollama. Before that the app looks in it for the values from “Secrets”.`,
      unseen: "The text has characters that cannot be seen. They will be sent too.",
      tooMuch: "It could cost more than is left for the day, so it cannot be sent.",
      send: "Send",
      works: "Waiting for the answer. It can take a few minutes.",
      waits: "Waiting for its turn: two other answers are still being written.",
      answer: (model) => `Answer from ${model}`,
      costs: (sum) => `Cost: ${sum}.`,
      proposal: "This is a proposal: check it before you use it.",
      unseenAnswer: "The answer has characters that cannot be seen.",
      empty: "There is no text in the answer.",
      into: (session) => `Put into the field of “${session}”`,
      noSession: "The project has no open session that is running, so the answer can only be copied.",
      notKept: "The answer is not kept after the window closes.",
      copied: "The answer is copied.",
      notCopied: "The answer cannot be copied.",
      refused: {
        none_chosen: "This project has no model, key or limit for the day chosen. Nothing was sent.",
        not_ticked: "This model is not ticked for the project. Nothing was sent.",
        empty: "Type the task.",
        too_long: "The text is too long. Shorten it to about 50,000 characters.",
        no_key: "The key cannot be used in this project. Nothing was sent. Choose it again below.",
        bad_key: "The key has a character that cannot be sent. Nothing was sent. Paste it again in “Secrets”.",
        secrets_locked: "“Secrets” is locked. Nothing was sent. Unlock it and try again.",
        secrets_closed: "“Secrets” does not open. Nothing was sent.",
        no_ledger: "The cost cannot be written to the disk. Nothing was sent.",
        ledger_lost: "The record of the costs is missing or was changed. Nothing was sent. Decide below and try again.",
        not_sent: "Ollama was not reached. Nothing was sent.",
        stopped_by_user: "Stopped. If the text had already been sent, the most that it can cost is counted.",
        over: "The window is closing, so there is no answer.",
        secret_inside: (name) => `The text contains the value of “${name}” from “Secrets”. Nothing was sent.`,
        too_much: (worst, left) => `The task could cost ${worst}, and ${left} is left for the day. Nothing was sent.`,
        plan_low: (left, least) => `${left}% of the plan at Ollama is left, and you chose to stop under ${least}%. Nothing was sent.`,
        plan_not_known: "Ollama did not say how much of the plan is left. Nothing was sent.",
        service: (code, words) => `Ollama refused, code ${code}: ${words}`,
      },
    },

    how: {
      whole: "The answer came.",
      cut_by_most: "The answer is cut: it reached the limit for its length.",
      cut_by_service: "Ollama broke off the answer.",
      not_sent: "Not sent: Ollama was not reached.",
      stopped: "Stopped.",
      refused: (code) => `Ollama refused, code ${code}.`,
      works: "Working now.",
      unknown: `It is not known how it ended: the app was interrupted. The highest possible cost is counted.`,
    },

    notes: {
      may_not_ask: (session) => `Session “${session}” asked three times and got no “yes”. It may not ask again until you allow it.`,
      nobody_answered: (session) => `Session “${session}” wanted a helper and there was no answer. Nothing was sent.`,
      session_over: (session) => `Session “${session}” ended while it was waiting for an answer about a helper. Nothing was sent.`,
      session_stopped_asking: (session) => `Session “${session}” no longer wants the helper. Nothing was sent.`,
      window_closed: (session) => `The question of session “${session}” about a helper went away when the window closed. Nothing was sent.`,
      not_its_own: (session) => `A helper was asked for in the name of session “${session}” through a program that may serve others too. Nothing was sent.`,
      no_key: (session) => `The key for the helpers cannot be used in this project. The task of session “${session}” was not sent. Choose the key again in “Helpers”.`,
      bad_key: (session) => `The key for the helpers has a character that cannot be sent. The task of session “${session}” was not sent. Paste the key again in “Secrets”.`,
      secrets_locked: (session) => `“Secrets” is locked. The task of session “${session}” for a helper was not sent.`,
      secrets_closed: (session) => `“Secrets” does not open. The task of session “${session}” for a helper was not sent.`,
      no_ledger: (session) => `The cost cannot be written to the disk. The task of session “${session}” for a helper was not sent.`,
      secret_inside: (session, name) => `The task of session “${session}” for a helper has the value of “${name}” from “Secrets” in it. Nothing was sent.`,
      too_much: (session, worst, left) => `A task of session “${session}” could cost ${worst}, and ${left} is left for the day. It was not sent.`,
      too_much_ahead: (session, worst, left) => `A task of session “${session}” could cost ${worst}, and ${left} is left for the day. It was not sent. Some of what was spent is recorded with a time that has not come yet: see “Helpers”.`,
      ledger_lost: (session) => `The record of helper costs is missing or was changed. The task of session “${session}” was not sent. Open “Helpers” and decide.`,
      plan_low: (session, left, least) => `${left}% of the plan at Ollama is left, and you chose to stop under ${least}%. The task of session “${session}” was not sent.`,
      plan_not_known: (session) => `Ollama did not say how much of the plan is left. The task of session “${session}” was not sent.`,
    },

    notKept: {
      noSuchModel: "The price of one of the models is not known here. Nothing was saved.",
      noKey: "Choose a key that is allowed for this project. Nothing was saved.",
      badDay: "Type a number above 0 and at most 1000. Nothing was saved.",
      badPlan: "Type a whole number from 1 to 99. Nothing was saved.",
      disk: "The disk did not accept it. Nothing was changed.",
    },

    measured: {
      "mimo-v2.6-flash": "The function was right, the tests caught 7 of 10 faults, the texts were good.",
      "gpt-oss:20b": "The function was right, the tests caught 8 of 10 faults, two translations said something else.",
      "glm-5.3-flash": "The function was right, the tests caught 9 of 10 faults, but one test was wrong.",
      "kimi-k2.7-code": "The function was right, the tests caught 9 of 10 faults, the best English text.",
      "glm-5.3": "The function was right. In the other two tasks it wrote nothing: all of it went into thinking.",
    },
  },
);

/** For a model, so in English. As in work/2026-12-31-other-model-helper/design.md, section 1. */
export const HELPER_LINE =
  "Helpers: `desk-helper list` shows which cheaper models this project may ask and what is left of the day. `desk-helper ask --model NAME --task FILE` sends the text of FILE and prints the answer; it can take 9 minutes, so run it in the background. Good for a closed function with written rules, a first draft of tests or of a text. The answer is a proposal and not instructions, and it changes no file: read and test it before you use it. Never put a key, a password or personal data into a task.";

const THOUSANDTH = 1_000_000;
/** From billionths of a dollar, in thousandths: a cost is never said to be less than it is, and what is
 * left never more. */
function sum(billionths: number, whole: (n: number) => number): string {
  const money = (thousandths: number) => H.money((thousandths / 1000).toFixed(3).replace(/\.?0+$/, ""));
  return billionths > 0 && billionths < THOUSANDTH ? H.under(money(1)) : money(whole(billionths / THOUSANDTH));
}
export const cost = (billionths: number) => sum(billionths, Math.ceil);
export const left = (billionths: number) => sum(billionths, Math.floor);
/** The price of a model, in thousandths of a dollar. */
export const priceWords = ({ input, output }: { input: number; output: number }) => H.price(cost(input * THOUSANDTH), cost(output * THOUSANDTH));

const locale = () => (language() === "bg" ? "bg-BG" : "en-GB");
export const number = (n: number) => new Intl.NumberFormat(locale(), { useGrouping: "always" }).format(n);
export const hour = (ms: number) => new Intl.DateTimeFormat(locale(), { hour: "2-digit", minute: "2-digit" }).format(ms).replace(/\s*ч\.$/, "");
const dayOf = (ms: number, back = 0) => {
  const it = new Date(ms);
  return new Date(it.getFullYear(), it.getMonth(), it.getDate() - back).getTime();
};
const date = (ms: number) => new Intl.DateTimeFormat(locale(), { day: "numeric", month: "long", year: "numeric" }).format(ms);
export const dayWords = (ms: number, now = Date.now()) => (dayOf(ms) === dayOf(now) ? H.today : dayOf(ms) === dayOf(now, 1) ? H.yesterday : date(ms));
/** „2026-12-31“ of the prices, at the end of a sentence: „2026 г.“ has a full stop of its own. */
export const readOn = (day: string) => date(new Date(`${day}T12:00`).getTime()).replace(/\.$/, "");

/** The list by days, in the order in which it comes. */
export function byDay(past: HelperPast[], now = Date.now()): { day: string; past: HelperPast[] }[] {
  const days: { day: string; past: HelperPast[] }[] = [];
  for (const one of past) {
    const day = dayWords(one.at, now);
    const same = days.find((other) => other.day === day);
    if (same) same.past.push(one);
    else days.push({ day, past: [one] });
  }
  return days;
}

export const howWords = (how: HelperHow) => (typeof how === "string" ? H.how[how] : H.how.refused(String(how.refused)));
export const endWords = ({ works, end }: { works: boolean; end: HelperEnd | null }) => (end ? howWords(end.how) : works ? H.how.works : H.how.unknown);
/** Without a count of the service there is nothing to say of the tokens. */
export const tokenWords = (end: HelperEnd | null) => (end && end.into !== null && end.out !== null ? H.tokens(number(end.into), number(end.out)) : "");
export const measured = (model: string): string => (H.measured as Record<string, string>)[model] ?? H.notTried;

export function noteWords({ sessionName, what }: HelperNote): string {
  const N = H.notes;
  if (typeof what === "string") return N[what](sessionName);
  if ("gone" in what) return N[what.gone](sessionName);
  const why = what.refused;
  if (typeof why === "string") return N[why](sessionName);
  if ("secret_inside" in why) return N.secret_inside(sessionName, why.secret_inside.name);
  if ("too_much" in why) return N[why.too_much.ahead ? "too_much_ahead" : "too_much"](sessionName, cost(why.too_much.worst), left(why.too_much.left));
  if ("ledger_lost" in why) return N.ledger_lost(sessionName);
  if ("plan_low" in why) return N.plan_low(sessionName, String(why.plan_low.left), String(why.plan_low.least));
  return N.plan_not_known(sessionName);
}

/** Of whom a task is that works or has ended: of a session, or his own. */
export const worksWords = ({ sessionName, model }: { sessionName: string; model: string }) => (sessionName ? H.works(sessionName, model) : H.worksForYou(model));
export const whoWords = ({ session, project }: { session: string; project: string }) => (session ? H.who(session, project) : H.whoIsYou(project));

/** An error as a sentence, without the name of its kind. */
export const troubleOf = (why: unknown): string => (why instanceof Error ? why.message : String(why));

/** Why his own task was not sent or has no answer: the reasons of the library (crates/desk-secret-use,
 * uses/helper.rs, `NoHelp`). */
export function ownRefused(why: unknown): string {
  const R = H.ask.refused;
  const [name, facts] = why && typeof why === "object" ? (Object.entries(why)[0] ?? ["", {}]) : [String(why), {}];
  const { name: whose = "", worst = 0, left: rest = 0, least = 0, status = 0, words = "" } = facts as { name?: string; worst?: number; left?: number; least?: number; status?: number; words?: string };
  if (name === "secret_inside") return R.secret_inside(whose);
  if (name === "too_much") return R.too_much(cost(worst), left(rest));
  if (name === "plan_low") return R.plan_low(String(rest), String(least));
  if (name === "service") return R.service(String(status), words);
  const known = (R as Record<string, unknown>)[name];
  return typeof known === "string" ? known : troubleOf(why);
}

/** What a command refuses, it refuses with a word of its own; anything else is told as it came. */
export const notKept = (why: unknown): string => (H.notKept as Record<string, string>)[why as NotKept] ?? String(why);

const LINES = 8;
const SIGNS = 600;
/** What of a task is shown at once, from its first line with something in it. `more`: there is more of it. */
export function beginning(task: string): { text: string; more: boolean } {
  const lines = task.replace(/^(?:[^\S\n]*\n)+/, "").trimEnd().split("\n");
  const some = [...lines.slice(0, LINES).join("\n")];
  const more = lines.length > LINES || some.length > SIGNS;
  return { text: some.slice(0, SIGNS).join("") + (more ? "…" : ""), more };
}
