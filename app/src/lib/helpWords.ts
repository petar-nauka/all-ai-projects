// What stands on the page „Помощ“ beside the questions themselves, which are in portable/help-bg.txt and help-en.txt.
import { inBoth } from "desk-words";

export const G = inBoth(
  {
    title: "Помощ",
    search: "Напиши какво търсиш",
    clear: "Изчисти търсенето",
    questions: "Въпроси",
    found: (n: number) => (n === 1 ? "1 въпрос" : `${n} въпроса`),
    nothing: "Няма въпрос с тези думи. Опитай с една дума, например „ключ“ или „лимит“.",
    open: (page: string) => `Отвори „${page}“`,
    whole: (part: number) => `Всичко за това е в „Прочети ме“, точка ${part}. Файлът е в папката на програмата.`,
  },
  {
    title: "Help",
    search: "Type what you are looking for",
    clear: "Clear the search",
    questions: "Questions",
    found: (n) => (n === 1 ? "1 question" : `${n} questions`),
    nothing: "No question has these words. Try one word, for example “key” or “limit”.",
    open: (page) => `Open “${page}”`,
    whole: (part) => `All about this is in “Read me”, part ${part}. The file is in the folder of the app.`,
  },
);
