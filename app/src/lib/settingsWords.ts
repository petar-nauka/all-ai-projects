// The words of the page „Настройки“, in both languages. What is chosen there has the words of its own place.
import { inBoth } from "../../../words/both.ts";

export const G = inBoth(
  {
    look: "Облик и език",
    keys: "Клавиши",
    keysNow: (quick: string, overview: string) => `${quick} отваря „Бърз избор“, ${overview} води до „Общ преглед“.`,
    allKeys: "Виж и смени всички…",
    notices: "Известия",
    noticesSay: "Когато сесия те чака или е готова, а прозорецът не е пред теб.",
    texts: "Текст на сесиите",
    program: "За програмата",
  },
  {
    look: "Appearance and language",
    keys: "Keys",
    keysNow: (quick, overview) => `${quick} opens the quick choice, ${overview} leads to the overview.`,
    allKeys: "See and change all…",
    notices: "Notices",
    noticesSay: "When a session needs you or is done and the window is not in front of you.",
    texts: "Text of the sessions",
    program: "About the app",
  },
);
