// The pages that stand under the first tab: what each is called on the way back to it, and by what the
// quick choice finds it.
import { W as D } from "../../../panels/day/src/words";
import { W as I } from "../../../panels/ideas/src/words";
import { H } from "../../../panels/secret-use/src/helperWords";
import { S } from "../../../panels/secret-use/src/serverWords";
import { W as U } from "../../../panels/secret-use/src/words";
import { inBoth } from "../../../words/both.ts";
import { A } from "./all-limits-words";
import { K } from "./copies/words";
import { C } from "./costs/words";
import { E } from "./ending/words";
import { F } from "./firstWords";
import { G } from "./helpWords";
import { M } from "./messages/words";
import { O } from "./modelPlacesWords";
import { P } from "./pageWords";
import { B } from "./start-day/words";
import { V } from "./versions/words";

export type PageName =
  | "projects" | "first-steps" | "accounts" | "limits" | "costs" | "models" | "secrets" | "secret-uses" | "servers" | "helpers" | "versions" | "copies"
  | "ideas" | "day" | "start-day" | "ending" | "settings" | "keys" | "messages" | "diagnostics" | "help";

const NAMES: Record<PageName, () => string> = {
  projects: () => P.overview,
  "first-steps": () => F.title,
  accounts: () => P.accounts,
  limits: () => A.title,
  costs: () => C.title,
  models: () => O.title,
  secrets: () => P.secrets,
  "secret-uses": () => U.page,
  servers: () => S.page,
  helpers: () => H.page,
  versions: () => V.page,
  copies: () => K.page,
  ideas: () => I.page,
  day: () => D.page,
  "start-day": () => B.page,
  ending: () => E.page,
  settings: () => P.settings,
  keys: () => P.keys,
  messages: () => M.page,
  diagnostics: () => P.diagnostics,
  help: () => G.title,
};
export const nameOfPage = (page: PageName) => NAMES[page]();

/** Those that the quick choice has. „Помощници“, „Версии“ and „Отделни копия“ are of one project and are found with it. */
export type FoundPage = Exclude<PageName, "helpers" | "versions" | "copies">;
export const FOUND_PAGES = Object.keys(NAMES).filter((page) => page !== "helpers" && page !== "versions" && page !== "copies") as FoundPage[];

/** What is on each page, in one sentence, and the other words with which one looks for it. */
export const Q = inBoth(
  {
    about: {
      projects: "всички проекти и какво чака теб",
      "first-steps": "програмите, първият проект и първата сесия",
      accounts: "влизания и абонаменти",
      limits: "колко е останало във всеки акаунт",
      costs: "часове, сесии, токени и пари по проекти",
      models: "модели на този компютър и от други места",
      secrets: "ключове и пароли",
      "secret-uses": "коя сесия кой ключ е ползвала",
      servers: "външни инструменти за сесиите",
      ideas: "записани за после",
      day: "какво се случи днес по проекти",
      "start-day": "пуска сесиите от последния работен ден",
      ending: "какво остава недовършено",
      settings: "облик, език, известия, текст на сесиите",
      keys: "клавишните комбинации",
      messages: "готови текстове за сесиите",
      diagnostics: "дали програмите и акаунтите са разделени",
      help: "как се прави всяко нещо",
    } satisfies Record<FoundPage, string>,
    also: {
      projects: "начало проекти решения",
      "first-steps": "старт помощ инсталиране",
      accounts: "профили вход логин абонамент",
      limits: "остатък квота проценти",
      costs: "цена разход токени часове време проект",
      models: "ollama openrouter hugging face api ключ",
      secrets: "ключ api парола",
      "secret-uses": "дневник команди",
      servers: "инструменти връзки",
      ideas: "бележки",
      day: "отчет днес",
      "start-day": "вчера сутрин продължи пусни",
      ending: "приключване затваряне",
      settings: "облик тема език известия шрифт",
      keys: "клавиш комбинация бързи",
      messages: "съобщение шаблони подкани",
      diagnostics: "проверка проблем грешка",
      help: "инструкции въпроси упътване прочети ме как",
    } satisfies Record<FoundPage, string>,
  },
  {
    about: {
      projects: "all projects and what is waiting for you",
      "first-steps": "the programs, the first project and the first session",
      accounts: "logins and subscriptions",
      limits: "what is left in each account",
      costs: "hours, sessions, tokens and money by project",
      models: "models on this computer and from other places",
      secrets: "keys and passwords",
      "secret-uses": "which session has used which key",
      servers: "outside tools for the sessions",
      ideas: "written down for later",
      day: "what happened today, by project",
      "start-day": "starts the sessions of the last working day",
      ending: "what is left unfinished",
      settings: "appearance, language, notices, text of the sessions",
      keys: "the keyboard shortcuts",
      messages: "ready texts for the sessions",
      diagnostics: "whether the programs and accounts are kept apart",
      help: "how each thing is done",
    },
    also: {
      projects: "home projects decisions",
      "first-steps": "start help install",
      accounts: "profiles login subscription",
      limits: "remaining quota percent usage",
      costs: "price spending tokens hours time project",
      models: "ollama openrouter hugging face api key",
      secrets: "key api password",
      "secret-uses": "log commands",
      servers: "tools connections",
      ideas: "notes",
      day: "report today",
      "start-day": "yesterday morning continue run",
      ending: "finish close",
      settings: "appearance look theme language notices font",
      keys: "keyboard shortcut hotkey",
      messages: "message templates prompts",
      diagnostics: "check problem error",
      help: "instructions questions guide read me how",
    },
  },
);
