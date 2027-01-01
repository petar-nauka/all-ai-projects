// A model of another maker inside Claude Code or OpenCode, paid with a key: src-tauri/src/other_models.rs and
// desk-core/src/other_model.rs. The key itself never comes here, only its number and its name.
import { invoke } from "@tauri-apps/api/core";
import type { Listed } from "./accounts";
import type { Client, OtherModel } from "./desk";
import { T as OfWindows } from "./windowsLoginWords.ts";
import { inBoth, language } from "../../../words/both.ts";

/** A price is in thousandths of a dollar for a million tokens. */
export interface Model {
  name: string;
  input: number;
  output: number;
  context: number;
}

export interface Service {
  id: string;
  name: string;
  client: Client;
  keysPage: string;
  moneyPage: string;
  /** The first is the one to begin with. */
  models: Model[];
  /** When the prices were read: 2026-12-30. */
  readOn: string;
}

/** Why it does not start. */
export type Held =
  | { why: "not-allowed-here" | "key-gone" | "key-shut" | "key-locked" | "key-changed" | "somebody-is-logged-in" | "login-not-known" | "nothing-in-windows" | "login-beside-address" | "not-pressed" }
  | { why: "new-version"; worked: string; now: string }
  /** Only on the page: the core refuses such a start with words of its own. `noKey`: see `hasNoKey`. */
  | { why: "off-the-list"; noKey: boolean };

/** An account that came with a project from another computer. Its key did not: `NO_KEY` in other_model.rs. */
export const hasNoKey = (other: OtherModel | null | undefined) => other?.key === 0;
export const chosenNoKey = () => W.noKeyHere;

export const W = inBoth(
  {
    offTheList: (account: string) => `„${account}“ е махнат от списъка с акаунти.`,
    putBack: "Докато го няма там, сесията не се пуска и нищо не се изпраща. Върни го от „Акаунти“, за да продължиш.",
    noKey: (service: string) =>
      `Докато го няма там, сесията не се пуска и нищо не се изпраща. Тя е от друг компютър, където отговаря модел през ${service} и се плаща с ключ. Ключът не идва с проекта. Върни акаунта от „Акаунти“ и му избери свой ключ. Не влизай в него с акаунта си в Claude.`,
    keyLocked: (account: string) => `„Тайни“ е заключена, затова ключът на „${account}“ не може да се вземе.`,
    unlockFirst: "Сесията не е пусната и нищо не е изпратено. Отключи „Тайни“ и я пусни пак.",
    noKeyHere: "още не е избран на този компютър",
    ended: "Програмата в терминала е спряла. За да я пуснеш пак, отметни акаунта в „Настройки“ на проекта.",
    priceUnknown: "цената не е известна тук",
    answers: (model: string, service: string) => `Отговаря: ${model}, през ${service}`,
    /** The same words as in the line of a conversation. */
    chosen: (model: string) => `избран: ${model}`,
    byAnswer: "Името стои в самия отговор.",
    /** In a terminal: the end of a turn tells the model that was asked, and not the one that the answer names. */
    asks: (model: string, service: string) => `Модел: ${model}, през ${service}`,
    byProgram: "Към този модел Claude Code прати последния въпрос. Кой пише в самия отговор, от терминал не се вижда.",
    /** Where the text goes is known for each service apart. Read on 2026-12-30 in its own pages, by
     * work/2026-12-30-models-by-api/report.md. */
    textGoes: {
      ollama: "Сървърите са главно в САЩ, понякога в Европа. Ollama казва, че не пази текста и не учи модели с него.",
    },
    /** Of OpenCode, in place of the same names in `card`. */
    openCard: {
      goesOn: "Работи, докато свърши или докато натиснеш „Спри хода“: сам не спира след определен брой стъпки, и всяка стъпка се плаща. Колко е излязло дотук, пише под разговора.",
      whoIs: "Ти, за всяка промяна на файл, всяка команда, всеки помощник, търсене в текста на файловете и за всичко извън папката на проекта. Без да пита, чете файлове в проекта и вижда имената им. За файлове, които обикновено пазят ключове, пита, а .env не чете.",
      withoutIs: "Терминал, ключовете от „Тайни“, помощниците, задачите и общата таблица. По средата на хода не взема съобщение.",
    },
    card: {
      where: "Къде отива текстът",
      whereIs: (service: string) => `При ${service}, не при Anthropic и не при OpenAI: каквото напишеш и каквото сесията прочете от проекта.`,
      paid: "Как се плаща",
      paidIs: (service: string, input: string, output: string, day: string) =>
        `От кредита ти в ${service}, на количество текст: ${input} за милион токена изпратен текст и ${output} за милион в отговорите, по цените от ${day}. Всяка стъпка изпраща целия разговор отново. Абонаментът ти за Claude не се ползва.`,
      paidUnknown: (service: string, model: string, page: string) =>
        `От кредита ти в ${service}, на количество текст: цената на „${model}“ не е известна тук: виж я в ${page}, преди да пуснеш. Абонаментът ти за Claude не се ползва.`,
      who: "Кой разрешава",
      whoIs: "Ти, за всяка промяна на файл и за командите, които променят нещо. Файлове чете и команди само за четене пуска, без да пита. „Claude сам“ го няма.",
      without: "Какво няма",
      withoutIs: "PDF, търсенето на Claude в интернет и управлението от телефона.",
      others: "Другите ти сесии",
      othersIs: "Тази сесия не може да им пише и те не могат да пишат на нея.",
      model: "Модел",
      perMillion: "за милион токена: изпратени / в отговорите",
      before: "Преди първото съобщение",
      later: (service: string, model: string) => `${service}, ${model}: къде отива текстът и как се плаща`,
    },
    held: {
      nothing: "Сесията не е пусната и нищо не е изпратено.",
      notAllowed: (account: string) => `В този проект „${account}“ не е разрешен.`,
      notAllowedDo: "Отметни го в „Настройки“ на проекта.",
      keyGone: (account: string) => `Ключът на „${account}“ го няма в „Тайни“.`,
      keyGoneDo: "Добави го там и после го избери в „Акаунти“.",
      keyShut: (account: string) => `Ключът на „${account}“ не се отваря.`,
      keyShutDo: "В „Тайни“ пише защо.",
      keyChanged: (account: string) => `Ключът на „${account}“ е сменен, откакто го избра.`,
      keyChangedDo: "Ако смяната е твоя, избери го отново в „Акаунти“.",
      loggedIn: (account: string) => `В папката на „${account}“ някой е влязъл в Claude Code, а там не трябва да има вход.`,
      loggedInDo: (account: string) => `Иначе не е сигурно кой плаща. Махни „${account}“ от списъка в „Акаунти“ и го добави наново: така получава нова папка.`,
      notKnown: "Claude Code не каза дали някой е влязъл в папката на този акаунт.",
      notKnownDo: "Опитай пак след малко.",
      newVersion: (worked: string, now: string, service: string) => `Claude Code се е обновил от ${worked} на ${now}. С ${service} тази версия още не е пробвана тук.`,
      newVersionUnknown: (worked: string, service: string) => `Claude Code се е обновил от ${worked} и не казва коя версия е сега. С ${service} тази версия още не е пробвана тук.`,
      newVersionDo: "По-сигурно е първо да я пробваш в празна папка, с един въпрос.",
      notPressed: (service: string) => `Всяко пускане с ${service} чака твоето натискане, защото се плаща.`,
      stillRuns: "Това, което вече работи в сесията, не е спряно. Ако не трябва да продължава, спри го от „Спри процеса“ горе.",
      toSettings: "Настройки на проекта",
      toSecrets: "Тайни",
      toAccounts: "Акаунти",
    },
    goesOn: {
      terminal: "Програмата в терминала продължава, докато ти не я спреш, и всяко съобщение в нея се плаща. Спри я от „Спри процеса“ горе или отметни акаунта пак.",
      conversation: "Ход, който вече тече, ще свърши. Нищо друго не се изпраща и нищо не се плаща, докато не отметнеш акаунта пак.",
      line: "Можеш да пишеш. Изпраща се чак когато акаунтът пак е разрешен в проекта.",
    },
    /** On the button. */
    pay: {
      anyway: "Пусни въпреки това, плаща се",
      goOn: (service: string) => `Продължи с ${service}, плаща се`,
      begin: (service: string) => `Пусни с ${service}, плаща се`,
      fresh: (service: string) => `Нов разговор с ${service}, плаща се`,
    },
  },
  {
    offTheList: (account) => `“${account}” is off the list of accounts.`,
    putBack: "While it is not there, the session does not start and nothing is sent. Put it back from “Accounts” to go on.",
    noKey: (service) =>
      `While it is not there, the session does not start and nothing is sent. It comes from another computer, where a model from ${service} answered, paid for with a key. The key does not come with the project. Put the account back from “Accounts” and choose a key of your own for it. Do not log in to it with your Claude account.`,
    keyLocked: (account) => `“Secrets” is locked, so the key for “${account}” cannot be used.`,
    unlockFirst: "The session was not started and nothing was sent. Unlock “Secrets” and start it again.",
    noKeyHere: "not chosen on this computer yet",
    ended: "The program in the terminal has ended. To start it again, tick the account in the project “Settings”.",
    priceUnknown: "the price is not known here",
    answers: (model, service) => `Answered by: ${model}, through ${service}`,
    chosen: (model) => `chosen: ${model}`,
    byAnswer: "The name stands in the answer itself.",
    asks: (model, service) => `Model: ${model}, through ${service}`,
    byProgram: "Claude Code sent the last question to this model. From a terminal the app cannot see which one the answer itself names.",
    textGoes: {
      ollama: "The servers are mainly in the USA, sometimes in Europe. Ollama says that it does not keep the text and does not train models on it.",
    },
    openCard: {
      goesOn: "It works until it is done or until you press “Stop the turn”: it does not stop by itself after some number of steps, and every step is paid for. What it has cost so far stands under the conversation.",
      whoIs: "You do, for every change to a file, every command, every helper, searching in the text of files, and everything outside the project folder. It reads files in the project and sees their names without asking. For files that usually hold keys it asks, and it does not read .env.",
      withoutIs: "A terminal, the keys in “Secrets”, the helpers, the tasks and the shared table. It takes no message in the middle of a turn.",
    },
    card: {
      where: "Where the text goes",
      whereIs: (service) => `To ${service}, not to Anthropic and not to OpenAI: whatever you write and whatever the session reads from the project.`,
      paid: "How it is paid for",
      paidIs: (service, input, output, day) =>
        `From your credit with ${service}, by the amount of text: ${input} per million tokens of text sent and ${output} per million in the answers, at the prices of ${day}. Every step sends the whole conversation again. Your Claude subscription is not used.`,
      paidUnknown: (service, model, page) =>
        `From your credit with ${service}, by the amount of text. The price of “${model}” is not known here: look it up at ${page} before you start. Your Claude subscription is not used.`,
      who: "Who gives permission",
      whoIs: "You, for every change to a file and for the commands that change something. It reads files and runs read-only commands without asking. “Claude on its own” is not available.",
      without: "What is missing",
      withoutIs: "PDF, Claude’s web search and control from the phone.",
      others: "Your other sessions",
      othersIs: "It cannot write to them, and they cannot write to it.",
      model: "Model",
      perMillion: "per million tokens: sent / in the answers",
      before: "Before the first message",
      later: (service, model) => `${service}, ${model}: where the text goes and how it is paid for`,
    },
    held: {
      nothing: "The session was not started and nothing was sent.",
      notAllowed: (account) => `“${account}” is not allowed in this project.`,
      notAllowedDo: "Tick it in the project “Settings”.",
      keyGone: (account) => `The key for “${account}” is no longer in “Secrets”.`,
      keyGoneDo: "Add it there, then choose it in “Accounts”.",
      keyShut: (account) => `The key for “${account}” cannot be opened.`,
      keyShutDo: "“Secrets” says why.",
      keyChanged: (account) => `The key for “${account}” has been changed since you chose it.`,
      keyChangedDo: "If you made the change, choose it again in “Accounts”.",
      loggedIn: (account) => `Someone has logged in to Claude Code in the folder of “${account}”, where there must be no login.`,
      loggedInDo: (account) => `Otherwise it is not certain who pays. Remove “${account}” from the list in “Accounts” and add it again: it then gets a new folder.`,
      notKnown: "Claude Code did not say whether there is a login in the folder of this account.",
      notKnownDo: "Try again in a moment.",
      newVersion: (worked, now, service) => `Claude Code has updated itself from ${worked} to ${now}. This version has not been tried here with ${service} yet.`,
      newVersionUnknown: (worked, service) => `Claude Code has updated itself from ${worked} and does not say which version it is now. This version has not been tried here with ${service} yet.`,
      newVersionDo: "It is safer to try it first in an empty folder, with one question.",
      notPressed: (service) => `Every start with ${service} waits for you to press the button, because it costs money.`,
      stillRuns: "What is already running in the session has not been stopped. If it should not go on, stop it with “Stop the process” above.",
      toSettings: "Project settings",
      toSecrets: "Secrets",
      toAccounts: "Accounts",
    },
    goesOn: {
      terminal: "The program in the terminal goes on until you stop it, and every message in it is paid for. Stop it with “Stop the process” above, or tick the account again.",
      conversation: "A turn that is already going will finish. Nothing else is sent and nothing is paid for until you tick the account again.",
      line: "You can write. It is sent only when the account is allowed in the project again.",
    },
    pay: {
      anyway: "Start anyway (paid)",
      goOn: (service) => `Continue with ${service} (paid)`,
      begin: (service) => `Start with ${service} (paid)`,
      fresh: (service) => `New conversation with ${service} (paid)`,
    },
  },
);

/** What the page needs of a key of „Тайни“. */
export interface KeyName {
  number: number;
  name: string;
}

export const services = () => invoke<Service[]>("services");
/** With the model that this session would start with. */
/** The model that Claude Code asked last in the terminal of this session. Asked again at `desk-answers`. */
export const whoAnswers = (id: number) => invoke<string | null>("who_answers", { id });
export const otherModelOf = (id: number) => invoke<OtherModel | null>("other_model_of", { id });
export const payForStart = (id: number, versionIsFine: boolean) => invoke<void>("pay_for_start", { id, versionIsFine });
export const chooseOtherModel = (id: number, model: string) => invoke<void>("choose_other_model", { id, model });
export const addOtherAccount = (service: string, name: string, model: string, key: number) =>
  invoke<Listed>("add_other_account", { service, name, model, key });
export const changeOtherAccount = (account: string, model: string, key: number) =>
  invoke<Listed>("change_other_account", { account, model, key });
export const keyNames = () => invoke<{ secrets: KeyName[] }>("plugin:desk-secrets|list").then(({ secrets }) => secrets);

/** „0,15 $“, in English “$0.15”, and never rounded. */
export function money(thousandths: number): string {
  const text = (thousandths / 1000).toFixed(3).replace(/0$/, "");
  const short = text.replace(/\.00$/, "");
  return language() === "bg" ? `${short.replace(".", ",")} $` : `$${short}`;
}

export const priceOf = (service: Service | undefined, model: string) => {
  const known = service?.models.find((one) => one.name === model);
  return known ? `${money(known.input)} / ${money(known.output)}` : W.priceUnknown;
};

/** „30.12.2026“, in English “30/12/2026” */
const dayOf = (read: string) => read.split("-").reverse().join(language() === "bg" ? "." : "/");
const site = (address: string) => new URL(address).host;

/** What the user reads before the first message. */
export function card(service: Service, model: string): [string, string][] {
  const known = service.models.find((one) => one.name === model);
  // The servers are the same, whichever program asks them.
  const from = service.id.replace(/^opencode-/, "");
  const goes = Object.hasOwn(W.textGoes, from) ? W.textGoes[from as keyof typeof W.textGoes] : "";
  const own = service.client === "opencode" ? W.openCard : W.card;
  const price = known ? W.card.paidIs(service.name, money(known.input), money(known.output), dayOf(service.readOn)) : W.card.paidUnknown(service.name, model, site(service.moneyPage));
  return [
    [W.card.where, `${W.card.whereIs(service.name)} ${goes}`.trim()],
    [W.card.paid, service.client === "opencode" ? `${price} ${W.openCard.goesOn}` : price],
    [W.card.who, own.whoIs],
    [W.card.without, own.withoutIs],
    [W.card.others, W.card.othersIs],
  ];
}

export interface Reason {
  what: string;
  todo: string;
  /** Where that is done. */
  to: "settings" | "secrets" | "accounts" | null;
}

export function reason(held: Held, service: string, account: string): Reason {
  const { nothing } = W.held;
  switch (held.why) {
    case "not-allowed-here":
      return { what: W.held.notAllowed(account), todo: `${nothing} ${W.held.notAllowedDo}`, to: "settings" };
    case "key-gone":
      return { what: W.held.keyGone(account), todo: `${nothing} ${W.held.keyGoneDo}`, to: "secrets" };
    case "key-shut":
      return { what: W.held.keyShut(account), todo: `${nothing} ${W.held.keyShutDo}`, to: "secrets" };
    case "key-locked":
      return { what: W.keyLocked(account), todo: W.unlockFirst, to: "secrets" };
    case "key-changed":
      return { what: W.held.keyChanged(account), todo: `${nothing} ${W.held.keyChangedDo}`, to: "accounts" };
    case "somebody-is-logged-in":
      return { what: W.held.loggedIn(account), todo: `${nothing} ${W.held.loggedInDo(account)}`, to: "accounts" };
    case "login-not-known":
      return { what: W.held.notKnown, todo: `${nothing} ${W.held.notKnownDo}`, to: null };
    case "nothing-in-windows":
      return { what: OfWindows.nothing, todo: OfWindows.nothingTodo, to: "accounts" };
    case "login-beside-address":
      return { what: OfWindows.beside, todo: OfWindows.besideTodo, to: "accounts" };
    case "new-version":
      return {
        what: held.now === "0.0.0" ? W.held.newVersionUnknown(held.worked, service) : W.held.newVersion(held.worked, held.now, service),
        todo: `${nothing} ${W.held.newVersionDo}`,
        to: null,
      };
    case "off-the-list":
      return { what: W.offTheList(account), todo: held.noKey ? W.noKey(service) : W.putBack, to: "accounts" };
    case "not-pressed":
      return { what: W.held.notPressed(service), todo: nothing, to: null };
  }
}

/** Of a program that works while its account is no longer allowed in the project. */
export const goesOn = {
  get terminal() {
    return W.goesOn.terminal;
  },
  /** One that has ended, and cannot be started again. */
  get ended() {
    return W.ended;
  },
  get conversation() {
    return W.goesOn.conversation;
  },
  /** In the line for writing. */
  get line() {
    return W.goesOn.line;
  },
};

/**
 * Who is paid for what a session does now, beside a subscription. A program that works goes on as it was
 * started, whatever has become of its account; before a start it goes by the account. `with` is whether
 * its last start was with the login of Windows.
 */
export function paidTo(now: { service: boolean; tick: boolean; works: boolean; with: boolean }): "service" | "windows" | null {
  if (now.service) return "service";
  return (now.works ? now.with : now.tick) ? "windows" : null;
}

/** On the button. */
export function payWords(service: string, held: Held | null, again: boolean): string {
  if (held?.why === "new-version") return W.pay.anyway;
  return again ? W.pay.goOn(service) : W.pay.begin(service);
}

export const freshWords = (service: string) => W.pay.fresh(service);
