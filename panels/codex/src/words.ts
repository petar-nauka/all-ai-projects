// Every word of the panel, in both languages, and the names of Codex in words for the person.
import { inBoth, language, NAME } from "desk-words";
import { hourOf } from "desk-talk/words";
import type { Decided, Limit, Limits, Problem, Reviewed, Top } from "./bridge";

export const W = inBoth(
  {
    // The line above the conversation, and what is behind „Подробности“.
    codex: "Codex",
    more: "Още",
    moreHas: "Още: картина, умение, преглед на промените, съкращаване",
    moreOpens: "Още ▾",
    past: "По-ранни разговори",
    pastShort: "По-ранни",
    pastRest: " разговори",
    pastWhat: (keys: string) => `Разговорите, които Codex пази за този проект и този акаунт${keys}`,
    details: "Подробности",
    endWhat: "Спира Codex за този разговор",
    end: "Спри процеса",
    startAgain: "Пусни отново",
    lastModel: "Моделът на последния ход",
    state: {
      notFound: "Codex не е намерен",
      notStarted: "Не е пуснат",
      listed: "По-ранен разговор",
      brought: "От друг компютър",
      beforeClosing: "Отпреди затварянето",
      before: "Отпреди",
      stoppedHere: "Спрян оттук",
      stoppedItself: "Codex спря сам",
      starting: "Пуска се…",
      needsYou: "Чака теб",
      stopping: "Спира се…",
      reviewing: "Преглежда",
      working: "Работи",
      waitsForAccount: "Чака акаунта",
      held: "Задържан",
      sent: "Изпратено, още не е започнало",
      opening: "Отваря се…",
      withError: "С грешка",
      ready: "Готов",
    },
    process: {
      label: "Процес:",
      rests: "още не е пуснат",
      starting: "пуска се…",
      alive: "пуснат",
      failed: "не е пуснат",
      endedHere: "спрян оттук",
      endedSomehow: "спря, не се знае как",
      ended: (code: number) => `спря сам, с код ${code}`,
    },
    conversation: {
      label: "Разговор:",
      none: "не е отворен",
      notLoaded: "не е зареден",
      idle: "отворен",
      works: "в работа",
      waitsForApproval: "чака разрешение",
      waitsForAnswer: "чака отговор",
      error: "с грешка",
    },
    turn: {
      label: "Ход:",
      none: "няма",
      stops: "спира се…",
      waits: "чака теб",
      works: "Работи",
      sent: "изпратен, още не е започнал",
    },
    account: {
      label: "Акаунт",
      email: "Имейл",
      plan: "План",
      workspace: "Работно пространство",
      nobody: "никой не е влязъл",
      apiKey: "ключ за API: плаща се отделно от абонамента",
      noEmail: "Codex не даде имейла",
      notGiven: "Codex не го даде",
      notConfirmed: "акаунтът не е потвърден",
      unknown: "неизвестен",
    },
    version: (version: string) => `Codex ${version}`,
    versionRests: "Codex не е пуснат",
    versionSilent: "Codex не каза версията си",
    withModel: (about: string, model: string) => `${about}, модел ${model}`,
    fill: (much: string) => `Заета памет на модела: ${much}`,
    folder: "Папка:",
    whenAsks: "Кога пита, по думите на Codex:",
    protection: (is: string) => `Защита, по думите на Codex: ${is}. Дали действа, не може да се провери оттук.`,
    number: "Номер на разговора:",
    strange: `Съобщения, които ${NAME} не познава:`,

    // What stands over the line for writing.
    reviews: (what: string) => `Codex преглежда ${what}…`,
    decides: "Вторият агент на Codex решава дали да разреши последното искане. Дотогава то не се изпълнява. Може да отнеме няколко минути.",
    noMessagesNow: "Codex не приема съобщения, докато преглежда.",
    afterCompact: "Codex съкращава разговора. Това ще го изпратиш след края.",
    afterReview: "Codex преглежда промените. Това ще го изпратиш след края.",
    waitsForAccount: "Разговорът чака акаунта.",
    otherVersion: (found: string, checked: string) =>
      `Намерен е Codex ${found}. Този прозорец е проверен само с ${checked}. Докато не бъде проверен и с тази версия, работи с Codex в терминал.`,
    versionUnknown: "с неизвестна версия",
    newerDiffers: (found: string) =>
      `Codex ${found} е по-нов и ${NAME} не разпознава всичките му съобщения, затова разговор тук не започва. В терминал работи. Виж дали има нова версия на ${NAME}.`,
    untried: {
      title: "Разговор с неизпробвана версия на Codex?",
      said: (found: string) =>
        `Codex ${found} още не е изпробван тук. ${NAME} разбира съобщенията му и следи дали пита теб. Ако той прави нещо, без да каже, няма как да го види.`,
      yes: "Разговор с тази версия",
      terminal: "В терминал",
      until: "Помни се, докато Codex не се обнови.",
      line: (version: string) => `Codex ${version}, неизпробвана версия`,
    },
    noLogin: "Никой не е влязъл с този акаунт. Влез през сесия на Codex в терминал и после натисни „Пусни отново“.",
    otherReviewer:
      "Codex не се съгласи ти да решаваш за всяко разрешение: друг щеше да ги дава вместо теб. Затова разговорът не е започнат. Възможна причина е правило на организацията.",
    cannotGoOn: "Този разговор не може да бъде продължен: Codex вече не го отваря. Запазеното остава тук само за четене.",
    itsWords: (words: string) => `Думите на Codex: ${words}`,
    notReturned: (why: string) => `Codex не можа да отвори предишния разговор: ${why}`,
    startNew: "Започни нов разговор",
    endedItself: "Codex спря сам. Нищо не се изпраща повторно. „Пусни отново“ го пуска и се връща към разговора.",
    lastWords: (words: string) => `Последните му думи: ${words}`,
    loginChanged: "Входът в Codex се е променил. Проверява се кой е влязъл.",
    nobodyNow: "Вече никой не е влязъл. Влез през сесия на Codex в терминал.",
    checkAgain: "Провери пак",
    accountChanged: (now: string) => `Акаунтът е сменен. Сега е ${now}: следващият ход ще се брои към него.`,
    goOnWithIt: "Видях, продължи с него",
    accountNotSaid: "Codex не каза кой е влязъл.",
    notYours: "Codex казва, че в този разговор вече е позволено повече, отколкото е избрано тук. Ходът е спрян и следващ няма да започне.",
    effortGone: (effort: string, model: string, now: string) =>
      `Степента „${effort}“ на модела „${model}“, с който се работеше тук, вече не се предлага за този акаунт. Продължава се с ${now}.`,
    modelGone: (model: string, now: string) => `Моделът „${model}“, с който се работеше тук, вече не се предлага за този акаунт. Продължава се с ${now}.`,
    noPictures: (model: string) => `Моделът ${model} не приема картини. Избери друг или ги махни.`,
    getsPath: "Codex получава този път, а не съдържанието. Ако му потрябва, сам отваря файла.",
    getsPaths: "Codex получава тези пътища, а не съдържанието. Ако му потрябва, сам отваря файла.",

    // Who approves, and what protects the files.
    rules: (asked: string) =>
      `Кой разрешава и каква е защитата на файловете, по думите на Codex. ${asked} ${NAME} не може да провери дали защитата действа.`,
    approves: "Разрешава:",
    files: "Файлове:",
    who: {
      title: "Кой разрешава",
      names: { person: "ти", codex: "Codex сам", all: "никой, всичко е позволено", other: "не е известно" },
      about: {
        person: "Codex те пита преди всяка команда и промяна, която не е само четене.",
        codex: "Вместо теб решава втори агент на Codex. Каквото откаже, не се изпълнява. Каквото разреши, върви с твоите права. Може и да сгреши. Проектът не е граница: ако поискаш да изтрие нещо извън него, може да го разреши.",
        all: "Codex не пита никого.",
        other: "Codex каза име, което тази версия не познава.",
        inFolder: "Codex чете, променя файлове и пуска команди в папката на проекта, без да пита. За друго те пита.",
        inFolderAndOut: "Codex чете, променя файлове и пуска команди в папката на проекта, без да пита, и има достъп до интернет. За друго те пита.",
        readsAndOut: "Codex чете и има достъп до интернет, без да пита. Преди всяка друга команда и промяна те пита.",
      },
      how: "Codex се пуска отново в същия разговор и дотогава нищо не се изпраща. Изборът важи само тук. След затваряне на програмата пак разрешаваш ти.",
      next: (who: string) => `→ ${who}…`,
      later: "→ ти след хода",
      stops: "Ходът спира веднага, заедно с всичко, което Codex е пуснал. Каквото вече е направено, остава.",
      after: "Важи след края на този ход, преди следващото съобщение. За веднага натисни „Спри хода“.",
      waits: "Чака края на хода. Преди следващото съобщение започваш да разрешаваш ти.",
      back: "Избери го, за да остане както е сега.",
      notInTurn: "Докато Codex работи, може да се избере само „ти“.",
      only: "Само когато разрешаваш ти.",
      backTo: "Върни на „ти“",
    },
    all: {
      title: "Всичко да е позволено?",
      about:
        "Codex ще може, без да пита: да пуска всяка команда, да променя и трие файлове навсякъде, където можеш и ти, и да праща през интернет. Проектът не е граница.",
      until: "Важи за този разговор, докато върнеш на „ти“ или затвориш програмата.",
      yes: "Позволи всичко",
      no: "Откажи",
      line: "Всичко е позволено: Codex не пита.",
    },
    trust: {
      title: "Да ползва ли Codex настройките на проекта?",
      again: "Настройките са се променили, откакто отговори.",
      what: "Проектът има настройки за Codex в папка .codex/.",
      withYes: "С „Да“ програмите, записани там, тръгват сами, още преди първото ти съобщение, а позволеното там става без въпрос към теб.",
      only: "Кажи „Да“ само ако познаваш това, което е записано.",
      folders: "Намерено е в:",
      servers: "Външни програми и услуги (MCP)",
      commands: "Команди при събитие (hooks). Codex пуска само тези, които вече са приети в него",
      allowed: "Разрешения и правила",
      variables: "Променливи, само имената",
      settings: "Други настройки, само имената",
      files: "Други файлове там",
      unread: "Не може да се прочете или да се покаже цяло",
      cannot: "Не всичко там може да се прочете или да се покаже цяло и не се знае какво пуска. Затова може да се избере само „Не“.",
      more: (n: number) => `и още ${n}`,
      no: "Не",
      yes: "Да, ползвай ги",
      without: "С „Не“ Codex тръгва без тях и без файла AGENTS.md на проекта, но уменията (skills) на проекта остават. Само чете: за промените пита, освен ако си избрал „всичко е позволено“.",
      remembered: "Отговорът се помни за тази папка, докато записаното в .codex/ не се промени. Сменя се от „Подробности“.",
      elsewhere: "Файл извън .codex/, който е посочен там, може да се промени и без нов въпрос.",
      until: "Докато не отговориш, нищо не е пуснато.",
      used: "Codex ползва настройките на проекта от .codex/.",
      notUsed: "Codex е пуснат без настройките на проекта от .codex/ и без AGENTS.md на проекта.",
      change: "Реши пак",
      againWhat: "Codex се пуска отново в същия разговор и преди това пак те пита.",
    },
    notTaken: {
      said: (who: string) => `Codex не прие избора „${who}“. Нищо не е изпратено. Възможна причина е правило на организацията.`,
      got: (rules: string) => `Вместо това отговори: ${rules}.`,
      rules: (who: string, asks: string, files: string) => `разрешава ${who}; кога пита: ${asks}; файлове: ${files}`,
      goOn: "Продължи с „ти“",
    },
    decided: {
      approved: (what: string) => `Codex сам разреши ${what}:`,
      denied: (what: string) => `Codex сам отказа ${what}, и не е изпълнено:`,
      timedOut: (what: string) => `Codex не успя да реши навреме за ${what}, и не е изпълнено:`,
      aborted: (what: string) => `Проверката на Codex за ${what} беше прекъсната, и не е изпълнено:`,
      what: {
        command: "команда",
        input: "въвеждане в пусната команда",
        files: "промяна на файлове",
        network: "връзка с мрежата",
        tool: "инструмент",
        permissions: "повече права",
      },
      why: (words: string) => `Защо: ${words}`,
    },
    askedWas: (what: string) => `Поискано беше: ${what}.`,
    sandbox: {
      readOnly: "само четене",
      workspaceWrite: "запис в папката на проекта",
      externalSandbox: "оставена на друга програма",
      dangerFullAccess: "без ограничения",
      notSaid: "не каза",
    },

    // The model and how long it thinks.
    model: "Модел",
    modelLater: "Модел. Важи от следващото съобщение.",
    modelTitle: "Модел за следващите съобщения",
    askingModels: "Codex се пита за моделите…",
    noList: (why: string) => `Codex не даде списъка. ${why}`,
    goesOnWith: (model: string) => `Разговорът продължава с модела, който има Codex: ${model}.`,
    tryAgain: "Опитай пак",
    isDefault: "по подразбиране",
    withoutPictures: "без картини",
    noModels: "Codex не предлага модели за този акаунт.",
    thinks: "Мислене",
    thinksFor: "Колко дълго мисли моделът",
    thinking: (effort: string) => `Мислене: ${effort} ▾`,
    chooseThinking: "Мислене: избери ▾",
    askingEfforts: "Codex се пита за степените…",
    noEfforts: (model: string) => `Codex не описва степени за модела ${model}. Избери модел от списъка.`,

    // The menu „Още“, a skill and a shorter conversation.
    picture: "Прикачи картина…",
    pictureHow: "От файл. Снимка на екрана се поставя и направо в полето с Ctrl+V.",
    skill: "Използвай умение…",
    skillWhat: "Готови указания, които Codex има за този проект и акаунт.",
    review: "Прегледай промените…",
    reviewLater: "Когато този ход свърши.",
    reviewWhat: "Codex чете какво е променено в проекта и казва какво не е наред. Отделен ход.",
    compact: "Съкрати разговора…",
    fillWhole: (much: string) => `Заета памет на модела: ${much}.`,
    fillUnknown: "Codex още не е казал колко памет заема.",
    skillTitle: "Умение за това съобщение",
    askingSkills: "Codex се пита за уменията…",
    noSkills: "Codex няма умения за този проект.",
    findSkill: "Търси умение",
    find: "Търси",
    fromProject: "от проекта",
    noSuchSkill: "Няма такова умение.",
    compactTitle: "Съкращаване на разговора",
    compactWhat:
      "Codex ще направи резюме и ще продължи от него. Подробности от началото може да се изгубят за модела; тук разговорът остава цял. Това е отделен ход и се брои към абонамента.",
    compactNow: "Съкрати",
    notNow: "Не сега",

    // A review of the changes.
    reviewTitle: "Преглед на промените",
    askingGit: "Git се пита какво е променено…",
    noRepository: "Папката на проекта не е в хранилище на Git. Без него не се знае какво е променено и няма какво да се прегледа.",
    noGit: "На този компютър не е намерена програмата Git. Без нея не се знае какво е променено.",
    gitUnclear: (why: string) => `Git не каза какво е променено: ${why}`,
    nothingToReview: "В хранилището няма нищо за преглед: няма променени файлове, commit или друг клон с разлика.",
    repositoryAbove: (folder: string) => `Хранилището е в горната папка ${folder} и прегледът е за цялото.`,
    allCommitted: "Няма промени без commit.",
    whatToReview: "Какво да се прегледа",
    withoutCommit: "Без commit",
    oneCommit: "Един commit",
    againstBranch: "Разлика с клон",
    changesIn: (branch: string, changed: number, fresh: number) => `Всичко, което още няма commit в клона „${branch}“: променени файлове ${changed}, нови ${fresh}.`,
    changes: (changed: number, fresh: number) => `Всичко, което още няма commit: променени файлове ${changed}, нови ${fresh}.`,
    chooseCommit: (n: number) => `Избери един от последните ${n}:`,
    commit: "Commit",
    noTitle: "(без име)",
    chooseBranch: "Избери с кой клон. Влизат и промените без commit, но не и новите файлове.",
    findBranch: "Търси клон",
    branch: "Клон",
    noDifference: "няма разлика",
    notInIt: (n: number) => `Commit, които ги няма в него: ${n}`,
    onlyUncommitted: "само промените без commit",
    noSuchBranch: "Няма такъв клон.",
    moreBranches: "Това са последно променените клонове. Има и други.",
    workOf: (model: string) => `Това е работа на модела ${model}.`,
    work: "Това е работа на модела.",
    paidApart: "Плаща се отделно, през ключа за API.",
    countsFor: (account: string) => `Брои се към абонамента на ${account}, както един ход.`,
    whileReviews: "Докато трае, Codex не пита за разрешения и не приема съобщения.",
    cannotRead:
      "Защитата на Codex за Windows (sandbox) тук не е настроена. Без нея Codex може сам да откаже командите, с които чете промените. Ако натиснеш, ходът се брои, а прегледът може да е празен.",
    maybeCannotRead: "Codex не каза дали защитата му за Windows е настроена. Ако не е, може да не прочете промените, а ходът пак се брои.",
    reviewNow: "Прегледай",
    reviewed: {
      asked: (what: string) => `Прегледай ${what}`,
      changes: "промените без commit",
      commit: (short: string) => `commit ${short}`,
      commitNamed: (short: string, title: string) => `commit ${short} „${title}“`,
      branch: (name: string) => `разликата с клона „${name}“`,
    },

    // What a review found.
    found: {
      one: "Codex намери 1 забележка",
      many: (n: number) => `Codex намери ${n} забележки`,
      oneAndOther: "Codex намери 1 забележка и още нещо в друга форма",
      manyAndOther: (n: number) => `Codex намери ${n} забележки и още нещо в друга форма`,
      nothing: "Codex не намери нищо за отбелязване.",
      unread: "Codex не изброи забележки, но и никоя негова команда не успя. Не се знае дали е прочел промените.",
      earlier: "Codex не изброи забележки. Прегледът е от по-рано и дали командите му са успели, вече не се знае.",
      words: "Codex не даде списък, който този прозорец познава. Ето думите му:",
      silent: "Codex приключи прегледа, без да каже какво е намерил.",
      open: (file: string, line: number) => `Отвори ${file} на ред ${line}`,
      outside: "извън проекта, не се отваря оттук",
      missing: "в проекта няма такъв файл",
      otherForm: "Забележка в друга форма, както я написа Codex:",
      noGrave: "без степен",
      line: (n: number) => `ред ${n}`,
      lines: (from: number, to: number) => `редове ${from}–${to}`,
    },
    /** How grave Codex calls a finding, by the words of its own guidelines for a review
     * (`prompts/templates/review/rubric.md` in 0.180.0). */
    grave: { P0: "P0, най-тежка", P1: "P1, спешна", P2: "P2, обикновена", P3: "P3, дребна" },
    reviewedItself: "Codex сам прегледа едно свое искане, вместо да пита теб.",

    // The earlier conversations.
    pasts: {
      ofWhat: "от този проект и този акаунт",
      close: "Затвори списъка",
      closeKey: "Затвори списъка (Esc)",
      closeShort: "Затвори",
      find: "Търси в по-ранните разговори",
      findWord: "Търси дума",
      where: "Къде да се търси",
      byName: "По име",
      bySaid: "В казаното",
      howSaid: "Търси се в думите ти и в отговорите на Codex. Разговор, който само Codex пази, не се претърсва.",
      howName: "Търси се в това, което пише в редовете: името или първите думи, деня и модела. В целия текст на разговорите не се търси.",
      stillWorks: "Codex още работи тук.",
      breaksOff: "Ако отвориш другия разговор, този ход се прекъсва и не се изпраща повторно.",
      stillWaits: "Codex чака теб тук.",
      unanswered: (n: number) => `Без отговор остават искания: ${n}.`,
      partBrought: "Част от сегашния е от друг компютър.",
      partGoes: "Тя не е в Codex и няма да се вижда повече тук; останалото е в този списък.",
      stays: "Сегашният разговор остава в Codex и в този списък.",
      other: (words: string) => `Другият: „${words}“`,
      stay: "Остани тук",
      breakAndOpen: "Прекъсни и отвори другия",
      openOther: "Отвори другия",
      toThis: "Към разговора",
      opening: "Отваря се…",
      openHere: "Отвори го тук",
      all: "Разговори, най-новите първи",
      here: "● стои тук сега",
      opens: "отваря се…",
      searchesOlder: "Търси се и в по-старите…",
      givesMore: "Codex дава още…",
      asking: "Codex се пита за списъка…",
      startsForList: "Codex се пуска само за да даде списъка. Разговор не започва и към модела не се изпраща нищо…",
      none: "Codex няма по-ранни разговори за този проект и този акаунт.",
      noRow: "Няма ред с тези думи.",
      noRowAmong: (n: number) => `Няма ред с тези думи сред последните ${n}.`,
      found: (n: number, all: number) => `Намерени: ${n} от ${all}.`,
      foundMore: (n: number, all: number) => `Намерени: ${n} от ${all}, а има и по-стари.`,
      showOlder: "Покажи по-стари",
      oneStray: "Codex даде и 1 разговор от друга папка. Не е показан.",
      strays: (n: number) => `Codex даде и ${n} разговора от друга папка. Не са показани.`,
      oneUnread: "1 разговор не можа да се прочете.",
      unread: (n: number) => `${n} разговора не можаха да се прочетат.`,
      onlyForList: "Codex е пуснат само за списъка и спира, когато го затвориш.",
      today: (hour: string) => `днес, ${hour}`,
      yesterday: (hour: string) => `вчера, ${hour}`,
      noWords: "(без думи)",
      terminal: "от терминал",
      exec: "от команда",
      codex: "направен от самия Codex",
      copy: "копие на друг разговор",
      elsewhere: "отворен в друга сесия",
    },

    // Why the last turn failed.
    failed: "Грешка",
    failedFor: (cause: string) => `Грешка: ${cause}`,
    cause: {
      rate_limit: "лимитът е достигнат",
      authentication_failed: "влизането е отказано",
      no_connection: "няма връзка с услугата",
      server_error: "грешка в услугата",
      invalid_request: "заявката е отказана",
      model_not_found: "моделът не е намерен",
      too_long: "разговорът стана твърде дълъг",
      no_answer: "Codex не отговори",
      server_ended: "Codex спря неочаквано",
    },

    // The limits.
    limits: {
      none: "За този акаунт Codex не дава лимит.",
      noneWhole: "Лимит на абонамента: Codex не дава лимит за този акаунт.",
      reading: "Колко от лимита е използвано: чете се…",
      notSaid: "Codex не каза колко от лимита е използвано.",
      used: (much: string) => `Използвано от лимита: ${much}`,
      usedOf: (name: string, much: string) => `Използвано от лимита „${name}“: ${much}`,
      little: (rest: string) => `Остава малко. ${rest}`,
      reached: (rest: string) => `Лимитът е стигнат. ${rest}`,
      notReadNow: "последното четене не успя",
      notRead: (why: string) => `Последното четене на лимита не успя. ${why}`,
      whence: "Числата са от Codex. Четат се при отваряне и след всеки ход; четенето пита акаунта, а не модела.",
      window: (percent: number, span: string, again: string) => `${percent}% за ${span} (${again})`,
      own: (used: string, limit: string, unit: string, left: number, again: string) => `лично ${used} от ${limit} ${unit}, остават ${left}% (${again})`,
      again: (moment: string) => `отначало ${moment}`,
      againNotSaid: "Codex не каза кога започва отначало",
      readAt: (moment: string) => `прочетено ${moment}`,
      spanNotSaid: "срок, който Codex не каза",
      week: "седмица",
      day: "1 ден",
      days: (n: number) => `${n} дни`,
      hour: "1 час",
      hours: (n: number) => `${n} часа`,
      minute: "1 минута",
      minutes: (n: number) => `${n} минути`,
      credit: "кредита",
      usd: "щатски долара",
      credits: (much: string) => `кредити: ${much}`,
      unlimited: "без ограничение",
      creditsNotSaid: "има, Codex не каза колко",
      noCredits: "няма",
    },
  },
  {
    codex: "Codex",
    more: "More",
    moreHas: "More: a picture, a skill, a review of the changes, shortening the conversation",
    moreOpens: "More ▾",
    past: "Earlier conversations",
    pastShort: "Earlier",
    pastRest: " conversations",
    pastWhat: (keys) => `The conversations that Codex keeps for this project and this account${keys}`,
    details: "Details",
    endWhat: "Stops Codex for this conversation",
    end: "Stop the process",
    startAgain: "Start again",
    lastModel: "The model of the last turn",
    state: {
      notFound: "Codex was not found",
      notStarted: "Not started",
      listed: "Earlier conversation",
      brought: "From another computer",
      beforeClosing: "From before the app was closed",
      before: "From earlier",
      stoppedHere: "Stopped from here",
      stoppedItself: "Codex stopped by itself",
      starting: "Starting…",
      needsYou: "Needs you",
      stopping: "Stopping…",
      reviewing: "Reviewing",
      working: "Working",
      waitsForAccount: "Waiting for the account",
      held: "On hold",
      sent: "Sent, not begun yet",
      opening: "Opening…",
      withError: "With an error",
      ready: "Ready",
    },
    process: {
      label: "Process:",
      rests: "not started yet",
      starting: "starting…",
      alive: "running",
      failed: "not started",
      endedHere: "stopped from here",
      endedSomehow: "stopped, cause unknown",
      ended: (code) => `stopped by itself, with code ${code}`,
    },
    conversation: {
      label: "Conversation:",
      none: "not open",
      notLoaded: "not loaded",
      idle: "open",
      works: "at work",
      waitsForApproval: "waiting for permission",
      waitsForAnswer: "waiting for an answer",
      error: "with an error",
    },
    turn: {
      label: "Turn:",
      none: "none",
      stops: "stopping…",
      waits: "needs you",
      works: "Working",
      sent: "sent, not begun yet",
    },
    account: {
      label: "Account",
      email: "Email",
      plan: "Plan",
      workspace: "Workspace",
      nobody: "nobody is logged in",
      apiKey: "API key: paid separately from the subscription",
      noEmail: "Codex did not give the email",
      notGiven: "Codex did not give it",
      notConfirmed: "the account is not confirmed",
      unknown: "unknown",
    },
    version: (version) => `Codex ${version}`,
    versionRests: "Codex is not started",
    versionSilent: "Codex did not say its version",
    withModel: (about, model) => `${about}, model ${model}`,
    fill: (much) => `The model's memory in use: ${much}`,
    folder: "Folder:",
    whenAsks: "When it asks, in the words of Codex:",
    protection: (is) => `Protection, in the words of Codex: ${is}. Whether it works cannot be checked from here.`,
    number: "Conversation number:",
    strange: `Messages that the app does not recognise:`,

    reviews: (what) => `Codex is reviewing ${what}…`,
    decides: "The second agent of Codex is deciding whether to allow the last request. Until then it is not carried out. It can take a few minutes.",
    noMessagesNow: "Codex does not accept messages while it reviews.",
    afterCompact: "Codex is shortening the conversation. You can send this when that is done.",
    afterReview: "Codex is reviewing the changes. You can send this when it is over.",
    waitsForAccount: "The conversation is waiting for the account.",
    otherVersion: (found, checked) =>
      `Codex ${found} was found. This window has been checked only with ${checked}. Until it is checked with this version too, work with Codex in a terminal.`,
    versionUnknown: "of an unknown version",
    newerDiffers: (found) =>
      `Codex ${found} is newer, and the app does not recognise all of its messages, so no conversation begins here. It works in a terminal. See whether there is a new version of the app.`,
    untried: {
      title: "A conversation with an untried version of Codex?",
      said: (found) =>
        `Codex ${found} has not been tried here yet. The app understands its messages and watches whether it asks you. If Codex does something without saying so, the app cannot see it.`,
      yes: "Converse with this version",
      terminal: "In a terminal",
      until: "This is remembered until Codex is updated.",
      line: (version) => `Codex ${version}, an untried version`,
    },
    noLogin: "Nobody is logged in with this account. Log in through a Codex session in a terminal, then press “Start again”.",
    otherReviewer:
      "Codex did not agree to let you decide on every permission: someone else would have given them in your place. So the conversation was not begun. A rule of the organisation may be the reason.",
    cannotGoOn: "This conversation cannot be continued: Codex no longer opens it. What was saved stays here, for reading only.",
    itsWords: (words) => `The words of Codex: ${words}`,
    notReturned: (why) => `Codex could not open the previous conversation: ${why}`,
    startNew: "Start a new conversation",
    endedItself: "Codex stopped by itself. Nothing is sent a second time. “Start again” starts it and returns to the conversation.",
    lastWords: (words) => `Its last words: ${words}`,
    loginChanged: "The Codex login has changed. Who is logged in is being checked.",
    nobodyNow: "Nobody is logged in any more. Log in through a Codex session in a terminal.",
    checkAgain: "Check again",
    accountChanged: (now) => `The account has changed. It is now ${now}: the next turn will count towards it.`,
    goOnWithIt: "I have seen it, continue with this one",
    accountNotSaid: "Codex did not say who is logged in.",
    notYours: "Codex says that this conversation now allows more than what is chosen here. The turn was stopped, and no new turn will begin.",
    effortGone: (effort, model, now) => `The effort “${effort}” of the model “${model}”, which was used here, is no longer offered for this account. The conversation goes on with ${now}.`,
    modelGone: (model, now) => `The model “${model}”, which was used here, is no longer offered for this account. The conversation goes on with ${now}.`,
    noPictures: (model) => `The model ${model} does not accept pictures. Choose another one or remove them.`,
    getsPath: "Codex gets this path, not the contents. If it needs the file, it opens it by itself.",
    getsPaths: "Codex gets these paths, not the contents. If it needs a file, it opens it by itself.",

    rules: (asked) => `Who gives permission and how the files are protected, in the words of Codex. ${asked} The app cannot check whether the protection works.`,
    approves: "Permission from:",
    files: "Files:",
    who: {
      title: "Who gives permission",
      names: { person: "you", codex: "Codex on its own", all: "nobody, everything is allowed", other: "not known" },
      about: {
        person: "Codex asks you before every command that does more than read, and before every change.",
        codex: "A second agent of Codex decides in your place. What it denies is not done. What it allows is done with your rights. It can be wrong. It is not limited to the project: if you ask it to delete something outside the project, it may allow that.",
        all: "Codex asks nobody.",
        other: "Codex named somebody that this version does not know.",
        inFolder: "Codex reads, changes files and runs commands in the folder of the project without asking. For anything else it asks you.",
        inFolderAndOut: "Codex reads, changes files and runs commands in the folder of the project without asking, and has access to the internet. For anything else it asks you.",
        readsAndOut: "Codex reads and has access to the internet without asking. Before every other command and change it asks you.",
      },
      how: "Codex is started again in the same conversation, and nothing is sent until then. The choice applies only here. After the app is closed, you give permission again.",
      next: (who) => `→ ${who}…`,
      later: "→ you after the turn",
      stops: "The turn stops at once, with everything that Codex has started. What is already done stays done.",
      after: "It takes effect when the turn has ended, before the next message. For it to take effect at once, press “Stop the turn”.",
      waits: "It waits for the end of the turn. From the next message on you give permission.",
      back: "Choose this to leave it as it is now.",
      notInTurn: "While Codex is working, only “you” can be chosen.",
      only: "Only when you give permission.",
      backTo: "Back to “you”",
    },
    all: {
      title: "Allow everything?",
      about:
        "Without asking, Codex will be able to run any command, to change and delete files anywhere you can, and to send things over the internet. It is not limited to the project.",
      until: "This applies to this conversation until you go back to “you” or close the app.",
      yes: "Allow everything",
      no: "Cancel",
      line: "Everything is allowed: Codex does not ask.",
    },
    trust: {
      title: "Let Codex use the project's settings?",
      again: "The settings have changed since you answered.",
      what: "The project has settings for Codex in a .codex/ folder.",
      withYes: "With “Yes”, the programs named there start by themselves, even before your first message, and what is allowed there is done without asking you.",
      only: "Say “Yes” only if you recognise what is written there.",
      folders: "Found in:",
      servers: "External programs and services (MCP)",
      commands: "Commands that run on an event (hooks). Codex runs only those already accepted in it",
      allowed: "Permissions and rules",
      variables: "Variables, names only",
      settings: "Other settings, names only",
      files: "Other files there",
      unread: "Cannot be read or shown in full",
      cannot: "Not everything there can be read or shown in full, and what it starts is not known. So only “No” can be chosen.",
      more: (n) => `and ${n} more`,
      no: "No",
      yes: "Yes, use them",
      without: "With “No”, Codex starts without them and without the project's AGENTS.md file, but the project's skills stay. It only reads and asks before changes, unless you have chosen “everything is allowed”.",
      remembered: "Your answer is remembered for this folder until what is written in .codex/ changes. You can change it under “Details”.",
      elsewhere: "A file outside .codex/ that is named there can change without a new question.",
      until: "Until you answer, nothing is started.",
      used: "Codex uses the project's settings from .codex/.",
      notUsed: "Codex was started without the project's settings from .codex/ and without the project's AGENTS.md.",
      change: "Decide again",
      againWhat: "Codex is started again in the same conversation and asks you before that.",
    },
    notTaken: {
      said: (who) => `Codex did not accept the choice “${who}”. Nothing was sent. A rule of the organisation may be the reason.`,
      got: (rules) => `It answered instead: ${rules}.`,
      rules: (who, asks, files) => `permission from ${who}; when it asks: ${asks}; files: ${files}`,
      goOn: "Continue with permission from you",
    },
    decided: {
      approved: (what) => `Codex itself allowed ${what}:`,
      denied: (what) => `Codex itself denied ${what}, and it was not done:`,
      timedOut: (what) => `Codex did not decide in time about ${what}, and it was not done:`,
      aborted: (what) => `Codex’s check of ${what} was interrupted, and it was not done:`,
      what: {
        command: "a command",
        input: "input to a running command",
        files: "a change of files",
        network: "a network connection",
        tool: "a tool",
        permissions: "more rights",
      },
      why: (words) => `Why: ${words}`,
    },
    askedWas: (what) => `What was asked for: ${what}.`,
    sandbox: {
      readOnly: "read-only",
      workspaceWrite: "writing in the project folder",
      externalSandbox: "left to another program",
      dangerFullAccess: "without limits",
      notSaid: "not said",
    },

    model: "Model",
    modelLater: "Model. Takes effect from the next message.",
    modelTitle: "Model for the next messages",
    askingModels: "Asking Codex for the models…",
    noList: (why) => `Codex did not give the list. ${why}`,
    goesOnWith: (model) => `The conversation goes on with the model that Codex has: ${model}.`,
    tryAgain: "Try again",
    isDefault: "default",
    withoutPictures: "no pictures",
    noModels: "Codex offers no models for this account.",
    thinks: "Thinking",
    thinksFor: "How long the model thinks",
    thinking: (effort) => `Thinking: ${effort} ▾`,
    chooseThinking: "Thinking: choose ▾",
    askingEfforts: "Asking Codex for the levels of effort…",
    noEfforts: (model) => `Codex describes no levels of effort for the model ${model}. Choose a model from the list.`,

    picture: "Attach a picture…",
    pictureHow: "From a file. A screenshot can also be pasted straight into the field with Ctrl+V.",
    skill: "Use a skill…",
    skillWhat: "Ready instructions that Codex has for this project and account.",
    review: "Review the changes…",
    reviewLater: "When this turn is over.",
    reviewWhat: "Codex reads what has changed in the project and says what is wrong. A separate turn.",
    compact: "Shorten the conversation…",
    fillWhole: (much) => `The model's memory in use: ${much}.`,
    fillUnknown: "Codex has not said yet how much memory is in use.",
    skillTitle: "A skill for this message",
    askingSkills: "Asking Codex for the skills…",
    noSkills: "Codex has no skills for this project.",
    findSkill: "Find a skill",
    find: "Find",
    fromProject: "from the project",
    noSuchSkill: "There is no such skill.",
    compactTitle: "Shortening the conversation",
    compactWhat:
      "Codex will make a summary and go on from it. The model may lose details from the beginning; here the conversation stays whole. This is a separate turn and counts towards the subscription.",
    compactNow: "Shorten",
    notNow: "Not now",

    reviewTitle: "Review of the changes",
    askingGit: "Asking Git what has changed…",
    noRepository: "The project folder is not in a Git repository. Without one it is not known what has changed, and there is nothing to review.",
    noGit: "The program Git was not found on this computer. Without it, it is not known what has changed.",
    gitUnclear: (why) => `Git did not say what has changed: ${why}`,
    nothingToReview: "There is nothing to review in the repository: no changed files, no commit and no other branch with a difference.",
    repositoryAbove: (folder) => `The repository is in the folder above, ${folder}, and the review covers all of it.`,
    allCommitted: "There are no uncommitted changes.",
    whatToReview: "What to review",
    withoutCommit: "Not committed",
    oneCommit: "One commit",
    againstBranch: "Against a branch",
    changesIn: (branch, changed, fresh) => `Everything not yet committed in the branch “${branch}”: changed files ${changed}, new ${fresh}.`,
    changes: (changed, fresh) => `Everything not yet committed: changed files ${changed}, new ${fresh}.`,
    chooseCommit: (n) => `Choose one of the last ${n}:`,
    commit: "Commit",
    noTitle: "(no name)",
    chooseBranch: "Choose the branch to compare with. Uncommitted changes are included, but new files are not.",
    findBranch: "Find a branch",
    branch: "Branch",
    noDifference: "no difference",
    notInIt: (n) => `Commits that it does not have: ${n}`,
    onlyUncommitted: "only the uncommitted changes",
    noSuchBranch: "There is no such branch.",
    moreBranches: "These are the branches changed last. There are others too.",
    workOf: (model) => `The model ${model} does this.`,
    work: "The model does this.",
    paidApart: "It is paid separately, through the API key.",
    countsFor: (account) => `It counts towards the subscription of ${account}, as one turn does.`,
    whileReviews: "While it lasts, Codex does not ask for permission and does not accept messages.",
    cannotRead:
      "Codex’s protection for Windows (sandbox) is not set up here. Without it, Codex may itself refuse the commands with which it reads the changes. If you go on, the turn counts, and the review may be empty.",
    maybeCannotRead: "Codex did not say whether its protection for Windows is set up. If it is not, it may fail to read the changes, and the turn still counts.",
    reviewNow: "Review",
    reviewed: {
      asked: (what) => `Review ${what}`,
      changes: "the uncommitted changes",
      commit: (short) => `commit ${short}`,
      commitNamed: (short, title) => `commit ${short} “${title}”`,
      branch: (name) => `the difference from the branch “${name}”`,
    },

    found: {
      one: "Codex has 1 finding",
      many: (n) => `Codex has ${n} findings`,
      oneAndOther: "Codex has 1 finding and something more in another form",
      manyAndOther: (n) => `Codex has ${n} findings and something more in another form`,
      nothing: "Codex found nothing to point out.",
      unread: "Codex listed no findings, but none of its commands succeeded either. It is not known whether it read the changes.",
      earlier: "Codex listed no findings. The review is from earlier, and it is no longer known whether its commands succeeded.",
      words: "Codex gave no list that this window knows. Here are its words:",
      silent: "Codex ended the review without saying what it found.",
      open: (file, line) => `Open ${file} at line ${line}`,
      outside: "outside the project, not opened from here",
      missing: "there is no such file in the project",
      otherForm: "A finding in another form, as Codex wrote it:",
      noGrave: "no severity given",
      line: (n) => `line ${n}`,
      lines: (from, to) => `lines ${from}–${to}`,
    },
    grave: { P0: "P0, most serious", P1: "P1, urgent", P2: "P2, normal", P3: "P3, minor" },
    reviewedItself: "Codex decided on one of its own requests by itself, instead of asking you.",

    pasts: {
      ofWhat: "of this project and this account",
      close: "Close the list",
      closeKey: "Close the list (Esc)",
      closeShort: "Close",
      find: "Search the earlier conversations",
      findWord: "Find a word",
      where: "Where to search",
      byName: "By name",
      bySaid: "In what was said",
      howSaid: "This searches your words and Codex’s answers. A conversation that only Codex keeps is not searched.",
      howName: "This searches what is written in the rows: the name or the first words, the day and the model. The whole text of the conversations is not searched.",
      stillWorks: "Codex is still working here.",
      breaksOff: "If you open the other conversation, this turn is interrupted and is not sent again.",
      stillWaits: "Codex needs you here.",
      unanswered: (n) => `Requests left without an answer: ${n}.`,
      partBrought: "Part of the current one is from another computer.",
      partGoes: "It is not in Codex and will no longer be seen here; the rest is in this list.",
      stays: "The current conversation stays in Codex and in this list.",
      other: (words) => `The other one: “${words}”`,
      stay: "Stay here",
      breakAndOpen: "Interrupt and open the other one",
      openOther: "Open the other one",
      toThis: "Go to the conversation",
      opening: "Opening…",
      openHere: "Open it here",
      all: "Conversations, newest first",
      here: "● here now",
      opens: "opening…",
      searchesOlder: "Searching the older ones too…",
      givesMore: "Codex is giving more…",
      asking: "Asking Codex for the list…",
      startsForList: "Codex is being started only to give the list. No conversation begins and nothing is sent to the model…",
      none: "Codex has no earlier conversations for this project and this account.",
      noRow: "No row has these words.",
      noRowAmong: (n) => `None of the last ${n} rows has these words.`,
      found: (n, all) => `Found: ${n} of ${all}.`,
      foundMore: (n, all) => `Found: ${n} of ${all}, and there are older ones.`,
      showOlder: "Show older ones",
      oneStray: "Codex also gave 1 conversation from another folder. It is not shown.",
      strays: (n) => `Codex also gave ${n} conversations from another folder. They are not shown.`,
      oneUnread: "1 conversation could not be read.",
      unread: (n) => `${n} conversations could not be read.`,
      onlyForList: "Codex is running only for the list and stops when you close it.",
      today: (hour) => `today, ${hour}`,
      yesterday: (hour) => `yesterday, ${hour}`,
      noWords: "(no words)",
      terminal: "from a terminal",
      exec: "from a command",
      codex: "made by Codex itself",
      copy: "a copy of another conversation",
      elsewhere: "open in another session",
    },

    failed: "Error",
    failedFor: (cause) => `Error: ${cause}`,
    cause: {
      rate_limit: "the limit has been reached",
      authentication_failed: "the login was refused",
      no_connection: "no connection to the service",
      server_error: "an error in the service",
      invalid_request: "the request was refused",
      model_not_found: "the model was not found",
      too_long: "the conversation became too long",
      no_answer: "Codex did not answer",
      server_ended: "Codex stopped unexpectedly",
    },

    limits: {
      none: "Codex gives no limit for this account.",
      noneWhole: "Subscription limit: Codex gives none for this account.",
      reading: "How much of the limit is used: reading…",
      notSaid: "Codex did not say how much of the limit is used.",
      used: (much) => `Used of the limit: ${much}`,
      usedOf: (name, much) => `Used of the limit “${name}”: ${much}`,
      little: (rest) => `Little is left. ${rest}`,
      reached: (rest) => `The limit has been reached. ${rest}`,
      notReadNow: "the last reading failed",
      notRead: (why) => `The last reading of the limit failed. ${why}`,
      whence: "The numbers are from Codex. They are read on opening and after each turn; the reading asks the account, not the model.",
      window: (percent, span, again) => `${percent}% in ${span} (${again})`,
      own: (used, limit, unit, left, again) => `your own: ${used} of ${limit} ${unit}, ${left}% left (${again})`,
      again: (moment) => `resets on ${moment}`,
      againNotSaid: "Codex did not say when it resets",
      readAt: (moment) => `read on ${moment}`,
      spanNotSaid: "a period that Codex did not give",
      week: "a week",
      day: "1 day",
      days: (n) => `${n} days`,
      hour: "1 hour",
      hours: (n) => `${n} hours`,
      minute: "1 minute",
      minutes: (n) => `${n} minutes`,
      credit: "credits",
      usd: "US dollars",
      credits: (much) => `credits: ${much}`,
      unlimited: "without a limit",
      creditsNotSaid: "there are some, Codex did not say how many",
      noCredits: "none",
    },
  },
);

type Names<T> = Extract<keyof T, string>;
/** A word for a name that Codex gave, or nothing when it is not known here. */
const known = <T extends object>(words: T, name: string) => (Object.hasOwn(words, name) ? (words[name as Names<T>] as string) : undefined);

/** How much each protection of the files lets through, the least first. */
const SANDBOX = ["readOnly", "workspaceWrite", "externalSandbox", "dangerFullAccess"];
const sandbox = (type: string) => (SANDBOX.includes(type) ? known(W.sandbox, type)! : type || W.sandbox.notSaid);

/** Who approves and what protects the files. Less than was asked harms nothing: a request comes
 * for the rest. `wide` is more than was asked, no limit at all, or a word that is not known here:
 * that is for the person to see. */
export function rulesOf(now: Pick<NonNullable<Top["conversation"]>, "reviewer" | "sandbox" | "sandboxAsked">) {
  const said = now.sandbox.type ?? "";
  const asked = now.sandboxAsked;
  const is = SANDBOX.indexOf(said);
  return {
    who: now.reviewer === "person" || now.reviewer === "codex" ? now.reviewer : ("other" as const),
    files: sandbox(said),
    wide: is < 0 || said === "dangerFullAccess" || (!!asked && is > SANDBOX.indexOf(asked)),
    asked: asked && asked !== said ? W.askedWas(sandbox(asked)) : "",
  };
}

/** What a choice means. For „ти“ it follows the sandbox that Codex says it has now: inside it Codex does not ask. Under
 * „всичко“ there is none, and the way back names one that only reads. */
export function aboutWho(who: keyof typeof W.who.names, top: Pick<Top, "conversation" | "approves"> | null | undefined) {
  const is = top?.conversation?.sandbox;
  if (who !== "person" || !is || top?.approves === "all") return W.who.about[who];
  const out = !!is.networkAccess && is.networkAccess !== "restricted";
  if (is.type === "workspaceWrite") return out ? W.who.about.inFolderAndOut : W.who.about.inFolder;
  return out && is.type === "readOnly" ? W.who.about.readsAndOut : W.who.about.person;
}

/** The rules that Codex answered with in the place of those that were asked for. */
export const gotOf = ({ reviewer, approvals, sandbox: files }: NonNullable<Extract<Problem, { kind: "notTaken" }>["got"]>) =>
  W.notTaken.rules(W.who.names[reviewer], typeof approvals === "string" ? approvals : JSON.stringify(approvals), sandbox(files));

/** What Codex decided by itself, before the thing itself. Whatever it did not allow was not done. */
export function decidedOf({ what, how }: Decided) {
  const D = W.decided;
  const named = known(D.what, what) ?? what;
  const say = how === "approved" ? D.approved : how === "timedOut" ? D.timedOut : how === "aborted" ? D.aborted : D.denied;
  return { head: say(named), allowed: how === "approved" };
}

/** What Codex gets of the files that are named in a message. */
export const getsOf = (files: number) => (files === 1 ? W.getsPath : W.getsPaths);

/** That the last turn failed, with the cause when Codex gave one that is known here. */
export function failedOf(why: string | null) {
  const cause = why && known(W.cause, why);
  return cause ? W.failedFor(cause) : W.failed;
}

/** What is reviewed, inside a sentence. */
export function reviewedOf(one: Reviewed): string {
  if (one.what === "changes") return W.reviewed.changes;
  if (one.what === "commit") return one.title ? W.reviewed.commitNamed(one.short, one.title) : W.reviewed.commit(one.short);
  return one.what === "branch" ? W.reviewed.branch(one.name) : one.words;
}

export const graveOf = (grave: number | null) => (grave === null ? W.found.noGrave : (known(W.grave, `P${grave}`) ?? `P${grave}`));

export const linesOf = ({ from, to }: { from: number; to: number }) => (from === to ? W.found.line(from) : W.found.lines(from, to));

/** What a review found, in one line above the list. */
export const foundOf = (n: number, other: boolean) =>
  n === 1 ? (other ? W.found.oneAndOther : W.found.one) : other ? W.found.manyAndOther(n) : W.found.many(n);

const FORMS = {
  bg: { place: "bg", between: "." },
  en: { place: "en-GB", between: "/" },
} as const;
const made = (place: string) => ({
  date: new Intl.DateTimeFormat(place, { day: "2-digit", month: "2-digit", year: "numeric", hour: "2-digit", minute: "2-digit" }),
  day: new Intl.DateTimeFormat(place, { weekday: "short", day: "2-digit", month: "2-digit" }),
  hour: new Intl.DateTimeFormat(place, { hour: "2-digit", minute: "2-digit" }),
});
const forms = { bg: made(FORMS.bg.place), en: made(FORMS.en.place) };
const partOf = (form: Intl.DateTimeFormat, at: Date) => {
  const parts = form.formatToParts(at);
  return (type: string) => parts.find((p) => p.type === type)?.value ?? "";
};
/** The hour as the conversation writes it, which has it only in Bulgarian. */
export const clockOf = (at: Date) => (language() === "bg" ? hourOf(at) : forms.en.hour.format(at));

/** The day and the hour of a commit. */
export const dateOf = (seconds: number) => {
  const part = partOf(forms[language()].date, new Date(seconds * 1000));
  return `${[part("day"), part("month"), part("year")].join(FORMS[language()].between)}, ${part("hour")}:${part("minute")}`;
};

/** A moment that Codex gave in seconds, by the clock of this computer: always with its day. */
export function momentOf(seconds: number) {
  const at = new Date(seconds * 1000);
  const part = partOf(forms[language()].day, at);
  return `${part("weekday")} ${part("day")}${FORMS[language()].between}${part("month")}, ${clockOf(at).replace(/ ?ч\.?$/, "")}`;
}

/** For how long a limit is counted. */
function spanOf(minutes: number | null) {
  const L = W.limits;
  if (minutes === null) return L.spanNotSaid;
  if (minutes === 7 * 24 * 60) return L.week;
  const [days, hours] = [minutes / (24 * 60), minutes / 60];
  if (Number.isInteger(days)) return days === 1 ? L.day : L.days(days);
  if (Number.isInteger(hours)) return hours === 1 ? L.hour : L.hours(hours);
  return minutes === 1 ? L.minute : L.minutes(minutes);
}

/** From this much on the line is marked and shown whole. Codex itself begins to look more often
 * at 75% used (`rate_limit_refresh_interval` in 0.180.0). */
const LITTLE = 75;
const windowsOf = (one: Limit) => [one.primary, one.secondary].filter((w) => w !== null);
const spends = (one: Limit) => (one.own && one.own.limit !== "unlimited" ? one.own : null);
const isReached = (one: Limit) =>
  !!one.reached || !!one.spendingReached || windowsOf(one).some((w) => w.usedPercent >= 100) || (spends(one)?.remainingPercent ?? 1) <= 0;
const isLittle = (one: Limit) =>
  isReached(one) || windowsOf(one).some((w) => w.usedPercent >= LITTLE) || (spends(one)?.remainingPercent ?? 100) <= 100 - LITTLE;

const again = (at: number | null) => (at === null ? W.limits.againNotSaid : W.limits.again(momentOf(at)));
const unitOf = (unit: string) => (unit === "credit" ? W.limits.credit : unit === "usd" ? W.limits.usd : unit);

/** The parts of one limit, each as Codex gave it. */
export function limitOf(one: Limit): string {
  const parts = windowsOf(one).map((w) => W.limits.window(w.usedPercent, spanOf(w.minutes), again(w.resetsAt)));
  const own = spends(one);
  if (own) parts.push(W.limits.own(own.used, own.limit, unitOf(own.unit), own.remainingPercent, again(own.resetsAt)));
  return parts.join(" · ");
}

/** When the oldest of these numbers was read. */
export function readAt(all: Limit[]): string {
  const times = all.flatMap((one) => [...windowsOf(one), ...(one.own ? [one.own] : [])]).map((part) => part.at);
  return times.length ? W.limits.readAt(momentOf(Math.min(...times))) : "";
}

export const creditsOf = ({ has, unlimited, balance }: NonNullable<Limit["credits"]>) =>
  unlimited ? W.limits.unlimited : balance !== null ? balance : has ? W.limits.creditsNotSaid : W.limits.noCredits;

/** The limits in one line, and whether it asks for attention. The usual limit is always in it,
 * another one only when little of it is left. */
export function limitsLine({ all, none, why }: Limits): { text: string; mark: "" | "little" | "reached" } {
  if (none) return { text: W.limits.none, mark: "" };
  const [usual, ...others] = all;
  const shown = [...(usual ? [usual] : []), ...others.filter(isLittle)];
  const said = shown.map((one) => (one === usual ? "" : `${one.name ?? one.id}: `) + limitOf(one)).filter((text) => text && !text.endsWith(": "));
  const mark = shown.some(isReached) ? "reached" : shown.some(isLittle) ? "little" : "";
  if (!said.length && !mark) return { text: W.limits.notSaid, mark };
  const parts = [...(said.length ? [W.limits.used(said.join(" · "))] : []), readAt(shown)].filter(Boolean);
  const text = parts.join(" · ") + (why ? ` · ${W.limits.notReadNow}` : "");
  return { text: mark ? W.limits[mark](text) : text, mark };
}
