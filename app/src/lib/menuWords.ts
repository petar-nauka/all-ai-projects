// The words of the one menu of the window. The name of a page stands with that page.
import { inBoth } from "../../../words/both.ts";

/** By the `id` of its button on the page. */
export type Place = "overview" | "ideas" | "day" | "messages" | "accounts" | "models" | "secrets" | "servers" | "settings" | "help";

export const N = inBoth(
  {
    menu: "Меню",
    more: "Още",
    accounts: "Акаунти и лимити",
    about: {
      overview: "Всички проекти и кой те чака.",
      ideas: "Запиши мисъл, без да прекъсваш сесия.",
      day: "Какво е работено и докъде е стигнала всяка сесия.",
      messages: "Готови текстове, и един текст до няколко сесии.",
      accounts: "С кой акаунт работиш и колко ти остава.",
      models: "Модели на този компютър и от други места, и какво струват.",
      secrets: "Ключове и пароли, които сесиите ползват, без да ги виждат.",
      servers: "Връзки към n8n и други инструменти.",
      settings: "Облик, език, клавиши, известия.",
      help: "Въпроси и отговори, с търсене по дума.",
    } satisfies Record<Place, string>,
  },
  {
    menu: "Menu",
    more: "More",
    accounts: "Accounts and limits",
    about: {
      overview: "All projects and who is waiting for you.",
      ideas: "Write down a thought without interrupting a session.",
      day: "What was worked on and where each session got to.",
      messages: "Ready texts, and one text to several sessions.",
      accounts: "Which account you work with and how much you have left.",
      models: "Models on this computer and from other places, and what they cost.",
      secrets: "Keys and passwords that the sessions use without seeing them.",
      servers: "Connections to n8n and other tools.",
      settings: "Appearance, language, keys, notices.",
      help: "Questions and answers, with a search by word.",
    },
  },
);
