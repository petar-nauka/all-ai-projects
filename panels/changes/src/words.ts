// Every word that the panel shows, in both languages.
import { count, inBoth, language, number } from "../../../words/both.ts";
import type { Ends, Kind, Side, Unseen } from "./bridge";

const megabytes = (size: number) => (size / 1024 / 1024).toLocaleString(language() === "bg" ? "bg" : "en-GB", { maximumFractionDigits: 1 });

export const W = inBoth(
  {
    panel: "Промени в проекта",
    list: "Променени файлове",
    refresh: "Обнови",
    stop: "Спри",
    asking: "Git отговаря…",
    open: "Отвори",
    openTitle: "Отвори файла в редактора",
    close: "Затвори сравнението (Esc)",
    reading: "Чете се…",
    noBranch: "без клон",
    noCommit: "още няма commit",
    above: "Проектът е папка от по-голямо хранилище. Показани са само неговите файлове.",
    secret: "текстът не се показва",
    folder: "отделно хранилище",
    taken: { part: "част е взета за commit", whole: "взет за commit" },
    old: "В последния commit",
    now: "На диска сега",
    choose: "Избери файл от списъка, за да видиш какво е променено в него.",
    filtered:
      "Git е настроен да прекарва този файл през друга програма. Тук тя не беше пусната, затова файлът може да е в списъка и без истинска промяна.",
    keys: (refresh: string) => `Стрелките местят, Enter показва, Esc затваря${refresh && `, ${refresh} обновява`}.`,
    differ: (n: number) => (n === 1 ? "1 файл е различен" : `${number(n)} файла са различни`),
    from: (commit: string) => `от последния commit (${commit})`,
    was: (name: string) => `беше ${name}`,
    more: (shown: number, rest: number) =>
      `Показани са първите ${number(shown)}. Още ${number(rest)} не са в списъка. Когато са толкова много, обикновено във файла .gitignore липсва папка с изтеглени или сглобени файлове.`,
    /** In place of lines that are the same; the package puts the number for `$`. */
    moreLines: "Още $ реда",
    nowhere: "Файлът го няма нито в последния commit, нито на диска. Взет е за следващия и после е изтрит.",
    failed: "Програмата не можа да попита Git.",
    kinds: {
      conflict: "В конфликт",
      changed: "Променени",
      renamed: "Преименувани",
      added: "Добавени",
      deleted: "Изтрити",
      new: "Нови, още извън Git",
    },
    /** Of the one that is chosen. */
    one: {
      conflict: "В конфликт: Git не можа сам да събере две промени. Местата са между <<<<<<< и >>>>>>>.",
      changed: "Променен",
      renamed: "Преименуван",
      added: "Добавен след последния commit",
      deleted: "Изтрит",
      new: "Нов, още извън Git",
    },
    /** What stands in place of the list: a heading and what it means. */
    instead: {
      clean: "Няма промени",
      cleanMeans: "Всички файлове са като в последния commit.",
      noGit: "На този компютър няма Git",
      noGitMeans: "Списъкът на промените идва от него. Останалото в програмата работи и без него.",
      noRepository: "Тази папка не е под Git",
      noRepositoryMeans: "Git не пази версии на файловете в нея, затова няма с какво да се сравнят.",
      stopped: "Спряно",
      stoppedMeans: "Git не е довършил отговора си. „Обнови“ пита отново.",
      refused: "Git не даде отговор",
    },
    ends: { none: "без край на ред", lf: "LF, както в Linux", crLf: "CRLF, както в Windows", cr: "CR, както в стар Mac", mixed: "смесени" },
    same: {
      name: "Сменено е само името. Текстът е същият.",
      taken: "На диска текстът е същият като в последния commit. Различно е само това, което е взето за следващия.",
      other: "Текстът е същият. Различно е нещо друго, например правото за изпълнение.",
      bomAdded: "Текстът е същият. Добавен е само скритият знак BOM в началото на файла.",
      bomRemoved: "Текстът е същият. Махнат е само скритият знак BOM в началото на файла.",
      ends: (old: string, now: string) => `Редовете са същите. Различават се само краищата им: в commit са ${old}; на диска са ${now}.`,
      endsToo: (old: string, now: string) => `Различават се и краищата на редовете: в commit са ${old}; на диска са ${now}.`,
    },
    /** Why a file has no text to show. */
    why: {
      none: "Няма го.",
      notText: "Не е текст, например картина. Не се сравнява.",
      encoding: "Не е в UTF-8. Не се сравнява, за да не се покажат грешни букви.",
      tooLarge: (megabytes: string) => `Голям е ${megabytes} MB. Сравняват се файлове до 5 MB.`,
      link: "Връзка към друго място. Не се отваря оттук.",
      folder: "Папка с отделно хранилище на Git. Промените в нея се гледат, като се отвори като проект.",
      missing: "Това копие на хранилището е непълно и текстът не е в него. Нищо не се сваля само.",
      outside: "Води извън папката на проекта и не се чете.",
      secret: "Файл с ключове и пароли. Текстът му не се чете и не се показва.",
      closed: "Windows не дава файлът да се прочете. Може да е отворен от друга програма.",
    },
  },
  {
    panel: "Changes in the project",
    list: "Changed files",
    refresh: "Refresh",
    stop: "Stop",
    asking: "Git is answering…",
    open: "Open",
    openTitle: "Open the file in the editor",
    close: "Close the comparison (Esc)",
    reading: "Reading…",
    noBranch: "no branch",
    noCommit: "no commit yet",
    above: "The project is a folder in a larger repository. Only its own files are shown.",
    secret: "the text is not shown",
    folder: "a separate repository",
    taken: { part: "partly staged", whole: "staged" },
    old: "In the last commit",
    now: "On the disk now",
    choose: "Choose a file from the list to see what has changed in it.",
    filtered:
      "Git is set to pass this file through another program. That program was not started here, so the file may be in the list without a real change.",
    keys: (refresh) => `The arrows move, Enter shows, Esc closes${refresh && `, ${refresh} refreshes`}.`,
    differ: (n) => count(n, "file differs", "files differ"),
    from: (commit) => `from the last commit (${commit})`,
    was: (name) => `was ${name}`,
    more: (shown, rest) =>
      `The first ${number(shown)} are shown. Another ${number(rest)} are not in the list. When there are so many, a folder with downloaded or built files is usually missing from .gitignore.`,
    moreLines: "$ more lines",
    nowhere: "The file is neither in the last commit nor on the disk. It was staged for the next one and then deleted.",
    failed: "The program could not ask Git.",
    kinds: {
      conflict: "In conflict",
      changed: "Changed",
      renamed: "Renamed",
      added: "Added",
      deleted: "Deleted",
      new: "New, not in Git yet",
    },
    one: {
      conflict: "In conflict: Git could not join two changes by itself. The places are between <<<<<<< and >>>>>>>.",
      changed: "Changed",
      renamed: "Renamed",
      added: "Added since the last commit",
      deleted: "Deleted",
      new: "New, not in Git yet",
    },
    instead: {
      clean: "No changes",
      cleanMeans: "All files are as in the last commit.",
      noGit: "There is no Git on this computer",
      noGitMeans: "The list of changes comes from it. The rest of the program works without it.",
      noRepository: "This folder is not under Git",
      noRepositoryMeans: "Git keeps no versions of the files in it, so there is nothing to compare them with.",
      stopped: "Stopped",
      stoppedMeans: "Git did not finish its answer. “Refresh” asks again.",
      refused: "Git gave no answer",
    },
    ends: { none: "without a line ending", lf: "LF, as in Linux", crLf: "CRLF, as in Windows", cr: "CR, as in an old Mac", mixed: "mixed" },
    same: {
      name: "Only the name has changed. The text is the same.",
      taken: "On the disk the text is the same as in the last commit. Only what is staged for the next one differs.",
      other: "The text is the same. Something else differs, for example the permission to run it.",
      bomAdded: "The text is the same. Only the hidden BOM character at the beginning of the file was added.",
      bomRemoved: "The text is the same. Only the hidden BOM character at the beginning of the file was removed.",
      ends: (old, now) => `The lines are the same. Only their endings differ: in the commit they are ${old}; on the disk they are ${now}.`,
      endsToo: (old, now) => `The line endings differ too: in the commit they are ${old}; on the disk they are ${now}.`,
    },
    why: {
      none: "It is not there.",
      notText: "It is not text; it may be a picture, for example. It is not compared.",
      encoding: "It is not in UTF-8. It is not compared, so that no wrong letters are shown.",
      tooLarge: (megabytes) => `It is ${megabytes} MB. Files of up to 5 MB are compared.`,
      link: "A link to another place. It does not open from here.",
      folder: "A folder with a Git repository of its own. To see the changes in it, open it as a project.",
      missing: "This copy of the repository is not complete and the text is not in it. Nothing is downloaded automatically.",
      outside: "It leads out of the project folder and is not read.",
      secret: "A file with keys and passwords. Its text is not read and not shown.",
      closed: "Windows does not let the file be read. Another program may have it open.",
    },
  },
);

/** In the order in which they are shown. */
export const KINDS = ["conflict", "changed", "renamed", "added", "deleted", "new"] as const satisfies Kind[];

export const ends = (old: Ends, now: Ends) => W.same.ends(W.ends[old], W.ends[now]);
export const endsToo = (old: Ends, now: Ends) => W.same.endsToo(W.ends[old], W.ends[now]);

/** What stands in place of the list: a heading and what it means. */
export function instead(why: Unseen | "clean"): [string, string] {
  if (why === "clean") return [W.instead.clean, W.instead.cleanMeans];
  if (why.state === "refused") return [W.instead.refused, why.why];
  return [W.instead[why.state], W.instead[`${why.state}Means`]];
}

/** Why a file has no text to show. */
export const why = (side: Exclude<Side, { is: "text" }>): string => (side.is === "tooLarge" ? W.why.tooLarge(megabytes(side.size)) : W.why[side.is]);
