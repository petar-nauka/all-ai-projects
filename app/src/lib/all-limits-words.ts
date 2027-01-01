// Every word of the page with the limits of all accounts, in both languages: AllLimits.svelte. The names
// of the limits, the hours and the ages are those of the field under the files, limits-words.ts.
import { inBoth } from "desk-words";

export const A = inBoth(
  {
    title: "Лимити",
    about: "Каквото програмите са казали последно, и кога.",
    all: "Всички акаунти",
    otherModel: "Друг модел",
    none: "Още няма акаунти.",
    failed: "Лимитите не можаха да се прочетат.",

    // The heads of the columns.
    account: "Акаунт",
    byModel: "По модел",
    toldHead: "Казано",

    // In one cell: what is left, and under it when it begins anew.
    left: (left: number) => `остават ${left}%`,
    reached: "стигнат е",
    little: "остава малко",
    noNumber: "няма процент",
    notReached: "лимитът не е стигнат",
    resets: (when: string) => `отначало ${when}`,
    wasReset: (when: string) => `започна отначало ${when}`,
    noNew: "оттогава няма ново число",
    old: "Старо е: оттогава може да е използвано още.",

    // Of an account of which nothing was heard.
    fromTalk: "Още не е казан. Идва, щом пуснеш разговор с този акаунт, и без да пишеш в него.",
    fromTerminal: "Може да дойде и от терминал, ако го включиш. По документацията на Claude Code това е само за Pro, Max и Ultra, не за Team.",
    fromTerminalOn: "Може да дойде и от терминал: включено е и важи от следващото пускане на всяка сесия. По документацията на Claude Code това е само за Pro, Max и Ultra, не за Team.",

    read: "Прочети",
    readOf: (account: string) => `Прочети лимита на „${account}“`,
    another: "Не е прочетен: влязъл е друг или няма вход. Пусни сесия с този акаунт и потвърди кой е.",
    noAnswer: "Codex не каза кой е влязъл. Опитай пак.",
    notRead: "Последното четене на лимита не успя.",

    // Beside an account that is chosen for a new session.
    shortOld: (short: string, age: string) => `${short}, казано ${age}`,
  },
  {
    title: "Limits",
    about: "What the programs last reported, and when.",
    all: "All accounts",
    otherModel: "Another model",
    none: "No accounts yet.",
    failed: "The limits could not be read.",

    account: "Account",
    byModel: "By model",
    toldHead: "Reported",

    left: (left: number) => `${left}% left`,
    reached: "reached",
    little: "little is left",
    noNumber: "no percentage",
    notReached: "the limit is not reached",
    resets: (when: string) => `resets ${when}`,
    wasReset: (when: string) => `was reset ${when}`,
    noNew: "no new number since then",
    old: "This is old: more may have been used since then.",

    fromTalk: "Not reported yet. It comes when you start a conversation with this account, even before you write in it.",
    fromTerminal: "It can come from a terminal too, if you turn that on. According to the Claude Code documentation this is only for Pro, Max and Ultra, not for Team.",
    fromTerminalOn: "It can come from a terminal too: this is on, and takes effect from the next start of each session. According to the Claude Code documentation this is only for Pro, Max and Ultra, not for Team.",

    read: "Read",
    readOf: (account: string) => `Read the limit of “${account}”`,
    another: "Not read: someone else is logged in, or nobody is. Start a session with this account and confirm who it is.",
    noAnswer: "Codex did not say who is logged in. Try again.",
    notRead: "The last reading of the limit failed.",

    shortOld: (short: string, age: string) => `${short}, reported ${age}`,
  },
);
