// What the question says while „Тайни“ is locked with a password, in both languages.
import { inBoth } from "../../../words/both.ts";

export const L = inBoth(
  {
    type: "Напиши паролата на „Тайни“, за да получи командата ключа.",
    password: "Парола на „Тайни“",
    give: "Дай ключа",
    hello: "С Windows Hello",
    back: "Назад към въпроса",
    gone: "Сесията вече не чака. Нищо не е дадено.",
    close: "Затвори",
    wrongPassword: "Паролата не е тази.",
    wait: (seconds: string) => `Пробвай пак след ${seconds} сек.`,
    noHello: "Windows Hello не отвори ключовете. Напиши паролата.",
    notOpened: "„Тайни“ не се отваря. На нейната страница пише защо.",
  },
  {
    type: "Type the password for “Secrets” to give the key to the command.",
    password: "Password for “Secrets”",
    give: "Give the key",
    hello: "With Windows Hello",
    back: "Back to the question",
    gone: "The session is no longer waiting. Nothing was given.",
    close: "Close",
    wrongPassword: "That is not the password.",
    wait: (seconds) => `Try again in ${seconds} s.`,
    noHello: "Windows Hello did not open the keys. Type the password.",
    notOpened: "“Secrets” does not open. Its page says why.",
  },
);

/** Why it did not open with what he typed. `null`: it is about something else. */
export function notOpened(why: unknown): string | null {
  const { kind, more } = (why && typeof why === "object" ? why : {}) as { kind?: string; more?: string };
  if (kind === "wait") return L.wait(more ?? "");
  return kind === "wrongPassword" || kind === "noHello" || kind === "notOpened" ? L[kind] : null;
}
