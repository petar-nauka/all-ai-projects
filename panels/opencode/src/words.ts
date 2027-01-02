// What the panel says of OpenCode, in words for the person, in both languages.
import type { Folds } from "desk-talk/turns";
import type { Request, Wanted } from "desk-talk/view";
import { visible } from "desk-talk/visible";
import { known, stepOf } from "desk-talk/words";
import { count, inBoth, language, NAME, number } from "desk-words";
import type { Allowed, Model, Own, Spent, Top } from "./bridge";

export const W = inBoth(
  {
    /** Why the last turn failed, for the line above the conversation: see `Told::why`. */
    failed: {
      authentication_failed: "Ключът не е приет",
      billing_error: "Проблем с плащането",
      model_not_found: "Няма такъв модел",
      rate_limit: "Стигнат лимит",
      too_long: "Твърде дълъг отговор",
      server_ended: "Спря по средата",
    },
    failedSomehow: "Последният ход не успя",
    state: {
      notFound: "OpenCode не е намерен",
      needsYou: "Чака теб",
      starting: "Пуска се…",
      wakes: "Пуска се пак…",
      notStarted: "Не е пуснат",
      beforeClosing: "Отпреди затварянето",
      before: "Отпреди",
      stoppedHere: "Спрян оттук",
      stoppedItself: "OpenCode спря сам",
      stopping: "Спира се…",
      working: "Работи",
      thinks: "Мисли",
      goesOn: "Още работи",
      sleeps: "Спрян, готов за съобщение",
      ready: "Готов",
    },
    /** Every start leads to something that is paid. */
    paid: {
      begin: "Пусни, плаща се",
      goOn: "Продължи, плаща се",
      fresh: "Нов разговор, плаща се",
    },
    head: {
      answers: (model: string, service: string) => `Отговаря: ${model}, през ${service}`,
      details: "Подробности",
      end: "Спри процеса",
      endHint: "Спира OpenCode за този разговор",
      goOnHint: "Пуска OpenCode с този разговор. Нищо от него не се изпраща пак.",
      freshHint: "Започва празен разговор на мястото на този",
      price: (input: string, output: string, service: string, day: string) => `Цена на ${service} от ${day}: ${input} $ за милион токена към модела и ${output} $ за милион от него.`,
      priceNow: (input: string, output: string, service: string) => `Цена по думите на ${service}: ${input} $ за милион токена към модела и ${output} $ за милион от него.`,
      free: (service: string) => `Безплатно, по думите на ${service}.`,
      here: "Безплатно: моделът работи на този компютър.",
      noPrice: (service: string) => `Не е известно колко струва. Виж цената в ${service}.`,
      tokens: (into: string, out: string) => `Дотук: ${into} токена към модела и ${out} от него.`,
      key: "Командите не могат да ползват ключа. Помощник, който си разрешил, може да работи и да харчи и след края на отговора.",
      reads: "Файловете на проекта се четат без въпрос и прочетеното отива при услугата. За файлове, които обикновено пазят ключове, като .npmrc, .pem и credentials.json, OpenCode пита, а .env не чете. Ключ във файл с друго име не се разпознава. Папка в проекта, която е връзка към друго място, също се брои за проекта. Ако промениш AGENTS.md по време на разговора, OpenCode ще го види чак когато бъде пуснат отново, например след „Спри процеса“.",
      readsHere: "Файловете на проекта се четат без въпрос. За файлове, които обикновено пазят ключове, като .npmrc, .pem и credentials.json, OpenCode пита, а .env не чете. Ключ във файл с друго име не се разпознава. Папка в проекта, която е връзка към друго място, също се брои за проекта. Ако промениш AGENTS.md по време на разговора, OpenCode ще го види чак когато бъде пуснат отново, например след „Спри процеса“.",
      search: "Търсенето в текста на файловете на проекта не пита. То прескача .env и файловете, които обикновено пазят ключове.",
      noSearch: "OpenCode не може да търси в текста на файловете: програмата, която прескача .env и файловете с ключове, липсва или не можа да бъде пусната. Тя идва с приложението, в папката „tools“. Ако я няма там, копирай приложението отново с всичките му папки.",
      number: (id: string) => `Номер на разговора: ${id}`,
      unknown: (n: string) => `Съобщения, които ${NAME} не познава: ${n}`,
    },
    cost: {
      nothing: "Още нищо не е похарчено в този разговор.",
      about: (dollars: string, day: string) => `Дотук около ${dollars} $, по цени от ${day}`,
      aboutNow: (dollars: string) => `Дотук около ${dollars} $`,
      atLeastNow: (dollars: string) => `Дотук поне ${dollars} $`,
      tokens: (n: string) => `Дотук ${n} токена`,
      noPrice: "не е известно колко струва",
      free: "безплатно",
      /** When the cost of something is not known. */
      atLeast: (dollars: string, day: string) => `Дотук поне ${dollars} $, по цени от ${day}`,
      unknownToo: (n: string, dollars: string) => `За ${n} не е известно: най-много още ${dollars} $`,
      unknown: (n: string, dollars: string) => `Цената не е известна за ${n}: най-много ${dollars} $`,
      question: "въпрос",
      questions: "въпроса",
      partly: "Без по-ранната част на разговора",
      whence: "Сметката е на програмата, по броя на токените, който казва услугата. Не е фактура.",
    },
    works: {
      goesOn: (what: string) => `Отговорът свърши, но още работи: ${what}. Това може да се плаща.`,
      helper: "помощник",
      helpers: "помощници",
      command: "команда",
      commands: "команди",
      ask: "въпрос към модела",
      asks: "въпроса към модела",
      stop: "Спри всичко",
      stopHint: "Спира веднага помощниците, командите и въпросите към модела",
      wakes: "OpenCode се пуска отново. На натоварен компютър отнема до 20 секунди. Съобщението ти е запазено и тръгва само, щом е готов.",
      sleeps: "Всичко е спряно. Следващото ти съобщение пуска OpenCode пак, в същия разговор.",
      thinks: "Моделът мисли…",
    },
    card: {
      version: (found: string, checked: string) => `На компютъра е OpenCode ${found}. Защитите са изпитани само с ${checked}, затова нищо не е пуснато.`,
      toOwn: (checked: string) => `Вземи ${checked} от „Други модели“`,
      noVersion: "без версия",
      strayed: "OpenCode сам започна друг разговор, който тук не се вижда, затова беше спрян. Моделът не е отговорил на този друг разговор. „Продължи“ пуска OpenCode отново.",
      managed: (place: string) => `На този компютър има настройки на организация за OpenCode, в ${place}. Те стоят над настройките на ${NAME} и могат да махнат въпросите за разрешение. Затова OpenCode не работи тук, докато са там. Ако не си ги слагал ти, може да ги е сложила команда.`,
      key: (service: string) => `Няма ключ за ${service}, който може да се ползва сега, затова нищо не е пуснато. Възможно е ключът да липсва или да е сменен, „Тайни“ да е заключена, отметката за този проект да е махната или да са минали повече от 5 минути, откакто натисна. Натисни пак, а ако не помогне, виж „Акаунти“.`,
      gone: "OpenCode не върна този разговор. Написаното тук остава за четене, и нищо от него не е изпратено пак.",
      itsWords: (words: string) => `Думите му: ${words}`,
      freshHint: "Започва празен разговор. След първото съобщение в него този вече не се показва тук.",
      ended: "OpenCode спря сам. Нищо не се изпраща повторно. „Продължи“ го пуска и той се връща към този разговор.",
      endedFresh: "OpenCode спря сам. Нищо не се изпраща повторно. Бутонът горе го пуска отначало.",
      lastWords: (words: string) => `Последните му думи: ${words}`,
      noKey: (service: string) => `${service} не прие ключа. Провери го и пусни разговора пак.`,
      noCredit: (service: string) => `${service} отказа заради плащането: най-често кредитът е свършил.`,
      limit: (service: string) => `${service} отказа: стигнат е лимит. Опитай по-късно.`,
      noModel: (model: string, service: string) => `${service} не дава модела ${model}.`,
      nobody: (model: string) => `OpenRouter не намери фирма, която дава ${model} на показаната цена, без да пази текста ти за обучение. Избери друг модел.`,
    },
    /** What it wants, by the name of the tool: over the card, and in the middle of a sentence after the answer. */
    wants: {
      read: { title: "OpenCode иска да прочете файл", line: "четене на файл" },
      grep: { title: "OpenCode иска да търси в текста на файловете", line: "търсене в текста на файловете" },
      glob: { title: "OpenCode иска да търси файлове по име", line: "търсене на файлове по име" },
      webfetch: { title: "OpenCode иска да отвори адрес в мрежата", line: "отваряне на адрес в мрежата" },
      websearch: { title: "OpenCode иска да търси в мрежата", line: "търсене в мрежата" },
      subagent: { title: "OpenCode иска да пусне помощник", line: "пускане на помощник" },
      execute: { title: "OpenCode иска да направи стъпка от скрипт", line: "стъпка от скрипт" },
      external_directory: { title: "OpenCode иска достъп до папка извън проекта", line: "достъп до папка извън проекта" },
    },
    searches: (words: string) => `OpenCode иска да търси „${words}“ в текста на файловете`,
    searchesNames: (words: string) => `OpenCode иска да търси файлове с име „${words}“`,
    /** What was allowed until the end of the session. */
    untilEnd: {
      hint: {
        command: "Разрешава и занапред точно тези думи в същата папка, докато сесията свърши. Ако се смени файл, който стои в командата, или package.json и .npmrc за npm, пак пита.",
        searches: "Разрешава на помощниците да търсят във файловете на проекта, докато сесията свърши. Търсене извън проекта пита.",
      },
      sameWords: "„До края на сесията“ е за точно тези думи. Какво прави самият скрипт зад тях, не се проверява.",
      count: (n: number) => `Разрешено до края на сесията: ${number(n)}`,
      searches: "Търсене на помощниците в проекта",
      takeBack: "Питай пак",
      takeBackHint: "Отсега нататък OpenCode пак ще пита за това.",
    },
    asks: {
      reads: (service: string) => `OpenCode пита за файлове, които обикновено държат ключове или са извън папката на проекта. Ако разрешиш, съдържанието на този отива при ${service}.`,
      readsHere: "OpenCode пита за файлове, които обикновено държат ключове или са извън папката на проекта. Моделът работи на този компютър.",
      leavesOut: "Търсенето прескача .env и файловете, които обикновено пазят ключове: редовете им не стигат до модела.",
      helper: (name: string) => `Иска го помощникът „${name}“.`,
      outside: "Това е извън папката на проекта. OpenCode може да попита два пъти: за мястото и за самото действие.",
      inScript: "Това е стъпка от скрипта горе. OpenCode не казва коя, а тя може и да изтрие цяла папка. Затова прочети целия скрипт. „Откажи“ спира само тази стъпка.",
      background: "Командата остава да работи и след отговора, докато свърши или я спреш.",
      endsTurn: "След „Откажи“ OpenCode спира целия ход.",
      denyTurn: "Отказва, и OpenCode спира хода",
      denyStep: "Отказва само тази стъпка на скрипта",
    },
    own: {
      stoppedRest: "Спря останалото след отговора.",
      held: {
        network: "Програмата спря това, преди да се изпълни: моделът посочи място в мрежата. Windows щеше да се свърже с него, преди да си попитан. Ако не си искал такова нещо, виж какво пише във файловете, които моделът прочете.",
        unclear: "Програмата спря това, преди да се изпълни: пътят не е написан просто и не може да се провери дали не е място в мрежата. Казано е на модела да го напише просто. Написаното беше:",
        notUnderstood: "Програмата спря остатъка от отговора: дойде във вид, който не може да се провери. Нищо от него не е изпълнено.",
      },
      helper: (name: string) => `Помощник „${name}“`,
      steps: (n: string) => `Какво направи: ${n}`,
      step: "стъпка",
      steps_: "стъпки",
      said: "Какво каза",
      state: { works: "работи", done: "свърши", stopped: "спрян", failed: "не успя", endUnknown: "краят му не се знае" },
    },
    /** What it did with a tool, by the names of 2.6.7. */
    did: {
      read: "Прочете файл",
      grep: "Търси в текста на файловете",
      glob: "Търси файлове по име",
      webfetch: "Отвори адрес",
      websearch: "Търси в мрежата",
      subagent: "Пусна помощник",
      execute: "Изпълни скрипт",
      todowrite: "Подреди какво остава",
    },
    didOther: (name: string) => `Ползва ${name}`,
    envNotRead: "Не е прочетен: тук .env не се чете от модел.",
    notSearched: "Не е претърсен: в .env и във файлове, които обикновено пазят ключове, не се търси.",
    deaf: "OpenCode не приема съобщение, докато върви ход. Може да пишеш: ще го изпратиш, щом свърши.",
    noPictures: "OpenCode още не приема картини тук. Махни картината, за да изпратиш.",
  },
  {
    failed: {
      authentication_failed: "The key was not accepted",
      billing_error: "A problem with the payment",
      model_not_found: "No such model",
      rate_limit: "Limit reached",
      too_long: "The answer was too long",
      server_ended: "Stopped halfway",
    },
    failedSomehow: "The last turn failed",
    state: {
      notFound: "OpenCode was not found",
      needsYou: "Waiting for you",
      starting: "Starting…",
      wakes: "Starting again…",
      notStarted: "Not started",
      beforeClosing: "From before the closing",
      before: "From before",
      stoppedHere: "Stopped from here",
      stoppedItself: "OpenCode stopped by itself",
      stopping: "Stopping…",
      working: "Working",
      thinks: "Thinking",
      goesOn: "Still working",
      sleeps: "Stopped, ready for a message",
      ready: "Ready",
    },
    paid: {
      begin: "Start, paid",
      goOn: "Continue, paid",
      fresh: "New conversation, paid",
    },
    head: {
      answers: (model, service) => `Answered by: ${model}, through ${service}`,
      details: "Details",
      end: "Stop the process",
      endHint: "Stops OpenCode for this conversation",
      goOnHint: "Starts OpenCode with this conversation. Nothing of it is sent again.",
      freshHint: "Begins an empty conversation in place of this one",
      price: (input, output, service, day) => `Price of ${service} on ${day}: $${input} for a million tokens to the model and $${output} for a million from it.`,
      priceNow: (input, output, service) => `Price by the word of ${service}: $${input} for a million tokens to the model and $${output} for a million from it.`,
      free: (service) => `Free, by the word of ${service}.`,
      here: "Free: the model runs on this computer.",
      noPrice: (service) => `It is not known what it costs. See the price at ${service}.`,
      tokens: (into, out) => `So far: ${into} tokens to the model and ${out} from it.`,
      key: "Commands cannot use the key. A helper that you allowed can keep working and spending after the answer has ended.",
      reads: "Files of the project are read without a question, and what is read goes to the service. For files that usually hold keys, such as .npmrc, .pem and credentials.json, OpenCode asks, and it does not read .env. A key in a file with another name is not recognised. A folder in the project that is a link to another place counts as part of it too. If you change AGENTS.md during the conversation, OpenCode sees it only when it is started again, for example after “Stop the process”.",
      readsHere: "Files of the project are read without a question. For files that usually hold keys, such as .npmrc, .pem and credentials.json, OpenCode asks, and it does not read .env. A key in a file with another name is not recognised. A folder in the project that is a link to another place counts as part of it too. If you change AGENTS.md during the conversation, OpenCode sees it only when it is started again, for example after “Stop the process”.",
      search: "A search in the text of the project files is done without a question. It skips .env and files that usually hold keys.",
      noSearch: "OpenCode cannot search in the text of files: the program that skips .env and files with keys is missing or could not be started. It comes with the app, in the folder “tools”. If it is not there, copy the app again with all its folders.",
      number: (id) => `Number of the conversation: ${id}`,
      unknown: (n) => `Messages that the app does not know: ${n}`,
    },
    cost: {
      nothing: "Nothing has been spent in this conversation yet.",
      about: (dollars, day) => `About $${dollars} so far, at prices of ${day}`,
      atLeast: (dollars, day) => `At least $${dollars} so far, at prices of ${day}`,
      aboutNow: (dollars) => `About $${dollars} so far`,
      atLeastNow: (dollars) => `At least $${dollars} so far`,
      tokens: (n) => `${n} tokens so far`,
      noPrice: "it is not known what it costs",
      free: "free",
      unknownToo: (n, dollars) => `Not known for ${n}: at most another $${dollars}`,
      unknown: (n, dollars) => `The cost is not known for ${n}: at most $${dollars}`,
      question: "question",
      questions: "questions",
      partly: "Without the earlier part of the conversation",
      whence: "The app works this out from the number of tokens that the service gives. It is not a bill.",
    },
    works: {
      goesOn: (what) => `The answer has ended, but this is still running: ${what}. It may cost money.`,
      helper: "helper",
      helpers: "helpers",
      command: "command",
      commands: "commands",
      ask: "question to the model",
      asks: "questions to the model",
      stop: "Stop everything",
      stopHint: "Stops the helpers, the commands and the questions to the model at once",
      wakes: "OpenCode is starting again. On a busy computer this takes up to 20 seconds. Your message is kept and leaves by itself as soon as it is ready.",
      sleeps: "Everything is stopped. Your next message starts OpenCode again, in the same conversation.",
      thinks: "The model is thinking…",
    },
    card: {
      version: (found, checked) => `OpenCode ${found} is on this computer. The protections were tested only with ${checked}, so nothing was started.`,
      toOwn: (checked) => `Get ${checked} from “Other models”`,
      noVersion: "without a version",
      strayed: "OpenCode began another conversation by itself, which is not shown here, so it was stopped. The model did not answer that other conversation. “Continue” starts OpenCode again.",
      managed: (place) => `An organisation’s settings for OpenCode are on this computer, in ${place}. They take precedence over the settings of the app and can remove the questions for permission. So OpenCode does not run here while they are there. If you did not put them there, a command may have.`,
      key: (service) => `There is no key for ${service} that can be used now, so nothing was started. The key may be missing or changed, “Secrets” may be locked, the tick for this project may have been taken away, or more than 5 minutes may have passed since you pressed. Press again, and if that does not help, look in “Accounts”.`,
      gone: "OpenCode did not give this conversation back. What is written here stays to be read, and nothing of it was sent again.",
      itsWords: (words) => `Its words: ${words}`,
      freshHint: "Begins an empty conversation. After the first message in it, this one is no longer shown here.",
      ended: "OpenCode stopped by itself. Nothing is sent again. “Continue” starts it, and it returns to this conversation.",
      endedFresh: "OpenCode stopped by itself. Nothing is sent again. The button above starts it from the beginning.",
      lastWords: (words) => `Its last words: ${words}`,
      noKey: (service) => `${service} did not accept the key. Check it and start the conversation again.`,
      noCredit: (service) => `${service} refused because of the payment: most often the credit is used up.`,
      limit: (service) => `${service} refused: a limit was reached. Try again later.`,
      noModel: (model, service) => `${service} does not offer the model ${model}.`,
      nobody: (model) => `OpenRouter found no company that offers ${model} at the price shown without keeping your text for training. Choose another model.`,
    },
    wants: {
      read: { title: "OpenCode wants to read a file", line: "reading a file" },
      grep: { title: "OpenCode wants to search in the text of the files", line: "a search in the text of the files" },
      glob: { title: "OpenCode wants to search for files by name", line: "a search for files by name" },
      webfetch: { title: "OpenCode wants to open an address on the network", line: "opening an address on the network" },
      websearch: { title: "OpenCode wants to search the web", line: "a search on the web" },
      subagent: { title: "OpenCode wants to start a helper", line: "starting a helper" },
      execute: { title: "OpenCode wants to take a step of a script", line: "a step of a script" },
      external_directory: { title: "OpenCode wants access to a folder outside the project", line: "access to a folder outside the project" },
    },
    searches: (words) => `OpenCode wants to search for “${words}” in the text of the files`,
    searchesNames: (words) => `OpenCode wants to search for files named “${words}”`,
    untilEnd: {
      hint: {
        command: "Allows exactly these words in the same folder again, until the session ends. If a file that stands in the command changes, or package.json and .npmrc for npm, it asks again.",
        searches: "Allows helpers to search in the files of the project until the session ends. A search outside the project asks.",
      },
      sameWords: "“Until the session ends” is for exactly these words. What the script behind them does is not checked.",
      count: (n) => `Allowed until the session ends: ${number(n)}`,
      searches: "Searches of the helpers in the project",
      takeBack: "Ask again",
      takeBackHint: "From now on OpenCode asks for this again.",
    },
    asks: {
      reads: (service) => `OpenCode asks about files that usually hold keys or are outside the folder of the project. If you allow it, what is in this one goes to ${service}.`,
      readsHere: "OpenCode asks about files that usually hold keys or are outside the folder of the project. The model runs on this computer.",
      leavesOut: "The search skips .env and files that usually hold keys: their lines do not reach the model.",
      helper: (name) => `The helper “${name}” asks for it.`,
      outside: "This is outside the folder of the project. OpenCode may ask twice: for the place and for the action itself.",
      inScript: "This is a step of the script above. OpenCode does not say which one, and it may even delete a whole folder, so read the whole script. “Deny” stops only this step.",
      background: "The command keeps running after the answer, until it ends or you stop it.",
      endsTurn: "After “Deny”, OpenCode ends the whole turn.",
      denyTurn: "Denies it, and OpenCode ends the turn",
      denyStep: "Denies only this step of the script",
    },
    own: {
      stoppedRest: "You stopped what was left after the answer.",
      held: {
        network: "The app held this back before it ran: the model named a place on the network. Windows would have connected to it before you were asked. If you did not ask for such a thing, look at what the files that the model read say.",
        unclear: "The app held this back before it ran: the path is not written plainly, so it cannot be checked whether it is a place on the network. The model was told to write it plainly. It wrote:",
        notUnderstood: "The app held back the rest of the answer: it came in a form that cannot be checked. Nothing of it was run.",
      },
      helper: (name) => `Helper “${name}”`,
      steps: (n) => `What it did: ${n}`,
      step: "step",
      steps_: "steps",
      said: "What it said",
      state: { works: "working", done: "finished", stopped: "stopped", failed: "failed", endUnknown: "it is not known how it ended" },
    },
    did: {
      read: "Read a file",
      grep: "Searched in the text of the files",
      glob: "Searched for files by name",
      webfetch: "Opened an address",
      websearch: "Searched the web",
      subagent: "Started a helper",
      execute: "Ran a script",
      todowrite: "Put what is left in order",
    },
    didOther: (name) => `Used ${name}`,
    envNotRead: "Not read: a model does not read .env here.",
    notSearched: "Not searched: .env and files that usually hold keys are left out of a search.",
    deaf: "OpenCode takes no message during a turn. You can write it now and send it as soon as the turn ends.",
    noPictures: "OpenCode does not take pictures here yet. Remove the picture to send.",
  },
);

export const failedOf = (why: string | null) => known(W.failed, why ?? "") ?? W.failedSomehow;
export const didOf = (tool: string) => known(W.did, tool) ?? W.didOther(tool);
export const helperIs = (state: string) => known(W.own.state, state) ?? state;
export { stepOf };

/** Longer words of a search are read apart, under the title. */
const IN_TITLE = 60;
/** What a request wants whose kind the common card does not know. Nothing for a tool that has no words here. */
export function wantedOf({ what, command }: Request): Wanted | undefined {
  const words = known(W.wants, what);
  // Up to 0.6.1 the words themselves were kept in place of the name.
  if (!words) return what.includes(" ") ? { title: what, line: [what, command ?? ""] } : undefined;
  const line: [string, string] = [words.line, command ?? ""];
  const title = what === "grep" ? W.searches : what === "glob" ? W.searchesNames : null;
  const whole = !!title && !!command && command.length <= IN_TITLE && !command.includes("\n");
  return whole ? { title: title(visible(command)), line, whole } : { title: words.title, line };
}

/** What „До края на сесията“ would mean here, for the hint of its button. */
export const untilEndOf = (one: Allowed | null | undefined) => (one ? W.untilEnd.hint[one.kind] : undefined);

/** Whether a path is one that OpenCode is told never to read: `secret` in `desk-opencode`. Also what lies in a folder with such a name. */
export const isEnv = (path: string) => /\.env([.\\/].*)?$/i.test(path) && !/\.env\.example$/i.test(path);

/** A price in thousandths of a dollar. */
export const priceOf = (thousandths: number) => dollars(thousandths / 1000, 2);

/** Billionths of a dollar as they are read: a sum below a cent keeps its first two digits that count. */
export function costOf(billionths: number) {
  const sum = billionths / 1e9;
  if (sum > 0 && sum < 0.0001) return dollars(0.0001, 4);
  return dollars(sum, sum < 0.01 && sum > 0 ? 4 : 2);
}
/** The most that something can cost is never made smaller. */
export const atMostOf = (billionths: number) => costOf(Math.ceil(billionths / 1e5) * 1e5);

const dollars = (sum: number, digits: number) =>
  new Intl.NumberFormat(language() === "bg" ? "bg" : "en-GB", { minimumFractionDigits: Math.min(digits, 2), maximumFractionDigits: digits }).format(sum);

/** The day of the prices comes as 2026-12-31. */
export const dayOf = (priced: string) => priced.split("-").reverse().join(language() === "bg" ? "." : "/");

/** What the model costs, in one sentence. A zero is only the word of the place, but for this computer. */
export function priceLine({ here, price, service, priced }: Model): string {
  if (here) return W.head.here;
  if (!price) return W.head.noPrice(service);
  if (!price[0] && !price[1]) return W.head.free(service);
  const [input, output] = [priceOf(price[0]), priceOf(price[1])];
  return priced ? W.head.price(input, output, service, dayOf(priced)) : W.head.priceNow(input, output, service);
}

/** The line of the cost, in its sentences. */
export function costLine(spent: Spent, { here, price, priced: day }: Model, partly: boolean): string[] {
  const { cost, unknown, unknownAtMost, into, out } = spent;
  // What was paid before, with another model, is not lost.
  if (!cost && !unknownAtMost && (here || !price || (!price[0] && !price[1]))) {
    const said = into + out || unknown ? [W.cost.tokens(number(into + out)), here || price ? W.cost.free : W.cost.noPrice] : [W.cost.nothing];
    return partly ? [...said, W.cost.partly] : said;
  }
  const questions = count(unknown, W.cost.question, W.cost.questions);
  const said: string[] = [];
  if (cost) said.push(day ? (unknown ? W.cost.atLeast : W.cost.about)(costOf(cost), dayOf(day)) : (unknown || !price ? W.cost.atLeastNow : W.cost.aboutNow)(costOf(cost)));
  if (unknown) said.push((cost ? W.cost.unknownToo : W.cost.unknown)(questions, atMostOf(unknownAtMost)));
  if (!said.length) said.push(W.cost.nothing);
  if (partly) said.push(W.cost.partly);
  return said;
}

/** What works after the turn, in a row of words. */
export function restOf({ asks, commands, helpers }: Top["works"]) {
  const all = [
    helpers && count(helpers, W.works.helper, W.works.helpers),
    commands && count(commands, W.works.command, W.works.commands),
    // One of a helper is its own, and is not counted twice before the person.
    !helpers && asks && count(asks, W.works.ask, W.works.asks),
  ];
  return all.filter(Boolean).join(", ");
}

export const tokensOf = ({ into, out }: Spent) => W.head.tokens(number(into), number(out));

/** What went well is a step in the line of the work. All else stays in sight. */
export const folds: Folds<Own> = (entry) => {
  if (entry.kind === "step") return entry.status === "completed" ? "step" : "apart";
  if (entry.kind === "helper" || entry.kind === "stoppedRest" || entry.kind === "heldBack") return "apart";
};
