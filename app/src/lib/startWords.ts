// What a press on „Пусни“ says when no answer comes.
import { inBoth } from "../../../words/both.ts";

export const S = inBoth(
  {
    late: "Вече 15 секунди няма отговор и нищо не е пуснато. Може да почакаш или да опиташ пак. Сесията се пуска само веднъж, дори после да дойдат и двата отговора.",
    lateLook: "Вече 15 секунди няма отговор какво ще се пусне тук. Може да почакаш или да опиташ пак. Само по себе си нищо не се пуска.",
    again: "Опитай пак",
    notWritten: "Изборът още не е записан: дискът не отговаря. Нищо не е пуснато, опитай пак след малко.",
  },
  {
    late: "There has been no answer for 15 seconds, and nothing has started. You can wait or try again. The session starts only once, even if both answers come later.",
    lateLook: "There has been no answer for 15 seconds about what will start here. You can wait or try again. Nothing starts by itself.",
    again: "Try again",
    notWritten: "Your choice is not saved yet: the disk is not responding. Nothing has started. Try again in a moment.",
  },
);
