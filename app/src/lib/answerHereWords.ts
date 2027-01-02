// The texts of a permission answered from „Общ преглед“.
import { inBoth } from "../../../words/both.ts";

export const A = inBoth(
  {
    once: "Веднъж",
    onceHint: "Разрешава само тази команда и само този път",
    deny: "Откажи",
    changes: "Виж промените",
    open: "Отвори сесията",
    long: "Командата не се побира цяла тук. Прочети я в сесията.",
    warns: "Това искане трябва да се прочете в сесията.",
    more: "В искането има още нещо, което не се показва тук. Прочети го в сесията.",
    helper: (who: string) => `Пита помощник на ${who}.`,
    others: (n: number) => `и още ${n}`,
    behind: (n: number) => (n === 1 ? "След това чака още 1 искане." : `След това чакат още ${n} искания.`),
    ends: (who: string) => `„Откажи“ спира хода на ${who}.`,
    endsAll: (who: string, n: number) => (n === 1 ? `„Откажи“ спира хода на ${who} и отказва и още 1 искане, което не си прочел.` : `„Откажи“ спира хода на ${who} и отказва и още ${n} искания, които не си прочел.`),
  },
  {
    once: "Allow once",
    onceHint: "Allows only this command, and only this time",
    deny: "Deny",
    changes: "See the changes",
    open: "Open the session",
    long: "The command does not fit here in full. Read it in the session.",
    warns: "This request has to be read in the session.",
    more: "The request contains something more that is not shown here. Read it in the session.",
    helper: (who) => `A helper of ${who} is asking.`,
    others: (n) => `and ${n} more`,
    behind: (n) => (n === 1 ? "1 more request is waiting after this one." : `${n} more requests are waiting after this one.`),
    ends: (who) => `“Deny” stops the turn of ${who}.`,
    endsAll: (who, n) => (n === 1 ? `“Deny” stops the turn of ${who} and also denies 1 more request that you have not read.` : `“Deny” stops the turn of ${who} and also denies ${n} more requests that you have not read.`),
  },
);
