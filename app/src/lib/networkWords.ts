// What is set in Windows for a network with a proxy or with certificates of its own.
import { inBoth } from "../../../words/both.ts";

export const T = inBoth(
  {
    name: "Мрежа с прокси или собствени сертификати",
    none: "В Windows няма зададени такива настройки.",
    set: (names: string) => `Зададени в Windows: ${names}`,
    lets: "Подавай ги на сесиите и терминалите",
    about: "Показват се само имената: в стойността може да има парола. Промяната важи за следващото пускане. Сесия с друг модел не ги получава.",
    later: "Каквото зададеш в Windows сега, се вижда след ново отваряне на прозореца.",
    notKept: (why: string) => `Изборът не можа да се запише и остава какъвто беше (${why}).`,
  },
  {
    name: "Network with a proxy or its own certificates",
    none: "No such settings are set in Windows.",
    set: (names) => `Set in Windows: ${names}`,
    lets: "Pass them on to sessions and terminals",
    about: "Only the names are shown: a value may contain a password. A change applies from the next start. A session with another model does not get them.",
    later: "Whatever you set in Windows now is seen after the window is opened again.",
    notKept: (why) => `The choice could not be saved and stays as it was (${why}).`,
  },
);
