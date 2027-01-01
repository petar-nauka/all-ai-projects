// Every word of the field about the limits, in both languages, each sentence whole: LimitsField.svelte.
// What stands between <b> and </b> is drawn thicker; it comes after the name of the limit and only once.
import { count, inBoth, NAME } from "desk-words";

export const W = inBoth(
  {
    field: "Лимит на акаунта",
    fold: "Свий",
    unfold: "Покажи",

    // The names of the limits.
    limit: "Лимит",
    week: "Седмица",
    weekOf: (model: string) => `Седмица за ${model}`,
    minutes: (n: number) => count(n, "минута", "минути"),
    hours: (n: number) => count(n, "час", "часа"),
    days: (n: number) => count(n, "ден", "дни"),

    // When it begins anew: today, or on another day.
    at: (hour: string) => `в ${hour}`,
    onDay: (day: string, hour: string) => `на ${day} в ${hour}`,

    // With a number.
    left: (name: string, left: number, used: number) => `${name}: <b>остават ${left}%</b> (използвани ${used}%)`,
    leftUntil: (name: string, left: number, used: number, when: string) => `${name}: <b>остават ${left}%</b> (използвани ${used}%), отначало ${when}`,
    usedUp: (name: string, used: number) => `${name}: <b>стигнат е</b> (използвани ${used}%)`,
    usedUpUntil: (name: string, used: number, when: string) => `${name}: <b>стигнат е</b> (използвани ${used}%), отначало ${when}`,
    begunAnew: (name: string, when: string) => `${name}: <b>започна отначало</b> ${when}, оттогава няма ново число`,

    // Without one: Claude Code says only how near the limit is.
    far: (name: string) => `${name}: <b>няма процент</b>. Claude Code каза само, че лимитът не е стигнат.`,
    farUntil: (name: string, when: string) => `${name}: <b>няма процент</b>. Claude Code каза само, че лимитът не е стигнат. Започва отначало ${when}.`,
    little: (name: string) => `${name}: <b>остава малко</b>. Claude Code не каза колко точно.`,
    littleUntil: (name: string, when: string) => `${name}: <b>остава малко</b>. Claude Code не каза колко точно. Започва отначало ${when}.`,
    reached: (name: string) => `${name}: <b>лимитът е стигнат</b>.`,
    reachedUntil: (name: string, when: string) => `${name}: <b>лимитът е стигнат</b>. Започва отначало ${when}.`,
    noNumber: (name: string) => `${name}: <b>няма процент</b>.`,
    noNumberUntil: (name: string, when: string) => `${name}: <b>няма процент</b>. Започва отначало ${when}.`,
    notSaid: (name: string) => `${name}: Claude Code още не е казал нищо.`,

    // In the one row of the folded field.
    shortLeft: (name: string, left: number) => `${name}: още ${left}%`,
    shortReached: (name: string) => `${name}: стигнат`,
    shortLittle: (name: string) => `${name}: остава малко`,
    shortNone: (name: string) => `${name}: без процент`,

    // How old a number is.
    justNow: "току-що",
    minutesAgo: (n: number) => `преди ${count(n, "минута", "минути")}`,
    hoursAgo: (n: number) => `преди ${count(n, "час", "часа")}`,
    daysAgo: (n: number) => `преди ${count(n, "ден", "дни")}`,
    told: (age: string) => `Казано ${age}.`,
    toldToo: (age: string) => `, казано ${age}`,

    // What brings the numbers in a conversation with Claude Code.
    press: "Натисни „Прочети пак“, за да поискаш процентите.",
    gaveNone: "Този път Claude Code не даде проценти. Виж ги с /usage в сесия в терминал.",
    notStarted: "Процентите идват, след като пуснеш разговора.",
    works: "Claude Code работи. Процентите се искат, след като свърши.",
    nothingSaid: "Claude Code още не е казал нищо за лимита.",
    claudeHasNone: "Claude Code казва, че този акаунт няма такъв лимит.",

    // Why there is no number elsewhere.
    codexHasNone: "Codex казва, че този акаунт няма такъв лимит.",
    notReadYet: "Още не е прочетен.",
    noProgram: "Не може да се чуе: до програмата няма файл „tools\\desk-claude-limits.exe“.",
    terminalSilent: "Claude Code в терминал не казва лимита.",
    afterNextStart: "Ще се чуе, след като пуснеш тази сесия отново.",
    afterFirstAnswer: "Още не е казан. Claude Code го казва след първия си отговор, и само на акаунт с абонамент.",
    /** For a question to the program that failed: not the same as a limit that is not known yet. */
    failed: `Лимитът не можа да се прочете от ${NAME}.`,
    failedShort: "не можа да се прочете",

    // An account with a model of another service: it is paid from a credit there.
    credit: (service: string) => `Плаща се от кредита ти в ${service}. Колко остава, се вижда само там.`,
    spending: "Виж разхода ↗",

    read: "Прочети пак",
    reads: "Чета…",
    turnOn: "Включи",
    no: "Не",
    turnOff: "Изключи за терминала",
    turnOffWhen: "Важи от следващото пускане на всяка сесия",
    notInTerminal: "Терминалът не го казва.",
    price: (account: string) =>
      `Ако в Claude Code имаш свой ред за състоянието (status line), той няма да се вижда в сесиите, пуснати оттук с „${account}“. Важи от следващото пускане на всяка сесия.`,
  },
  {
    field: "Account limit",
    fold: "Collapse",
    unfold: "Show",

    limit: "Limit",
    week: "Week",
    weekOf: (model: string) => `Week for ${model}`,
    minutes: (n: number) => count(n, "minute", "minutes"),
    hours: (n: number) => count(n, "hour", "hours"),
    days: (n: number) => count(n, "day", "days"),

    at: (hour: string) => `at ${hour}`,
    onDay: (day: string, hour: string) => `on ${day} at ${hour}`,

    left: (name: string, left: number, used: number) => `${name}: <b>${left}% left</b> (${used}% used)`,
    leftUntil: (name: string, left: number, used: number, when: string) => `${name}: <b>${left}% left</b> (${used}% used), resets ${when}`,
    usedUp: (name: string, used: number) => `${name}: <b>reached</b> (${used}% used)`,
    usedUpUntil: (name: string, used: number, when: string) => `${name}: <b>reached</b> (${used}% used), resets ${when}`,
    begunAnew: (name: string, when: string) => `${name}: <b>was reset</b> ${when}, no new number since then`,

    far: (name: string) => `${name}: <b>no percentage</b>. Claude Code only said that the limit is not reached.`,
    farUntil: (name: string, when: string) => `${name}: <b>no percentage</b>. Claude Code only said that the limit is not reached. It resets ${when}.`,
    little: (name: string) => `${name}: <b>little is left</b>. Claude Code did not say how much.`,
    littleUntil: (name: string, when: string) => `${name}: <b>little is left</b>. Claude Code did not say how much. It resets ${when}.`,
    reached: (name: string) => `${name}: <b>the limit is reached</b>.`,
    reachedUntil: (name: string, when: string) => `${name}: <b>the limit is reached</b>. It resets ${when}.`,
    noNumber: (name: string) => `${name}: <b>no percentage</b>.`,
    noNumberUntil: (name: string, when: string) => `${name}: <b>no percentage</b>. It resets ${when}.`,
    notSaid: (name: string) => `${name}: Claude Code has not said anything yet.`,

    shortLeft: (name: string, left: number) => `${name}: ${left}% left`,
    shortReached: (name: string) => `${name}: reached`,
    shortLittle: (name: string) => `${name}: little is left`,
    shortNone: (name: string) => `${name}: no percentage`,

    justNow: "just now",
    minutesAgo: (n: number) => `${count(n, "minute", "minutes")} ago`,
    hoursAgo: (n: number) => `${count(n, "hour", "hours")} ago`,
    daysAgo: (n: number) => `${count(n, "day", "days")} ago`,
    told: (age: string) => `Reported ${age}.`,
    toldToo: (age: string) => `, reported ${age}`,

    press: "Press “Read again” to ask for the percentages.",
    gaveNone: "Claude Code gave no percentages this time. See them with /usage in a terminal session.",
    notStarted: "The percentages come after you start the conversation.",
    works: "Claude Code is working. The percentages are asked for when it has finished.",
    nothingSaid: "Claude Code has not said anything about the limit yet.",
    claudeHasNone: "Claude Code says that this account has no such limit.",

    codexHasNone: "Codex says that this account has no such limit.",
    notReadYet: "Not read yet.",
    noProgram: "It cannot be read: the file “tools\\desk-claude-limits.exe” is not beside the program.",
    terminalSilent: "Claude Code in a terminal does not say the limit.",
    afterNextStart: "It will be read after you start this session again.",
    afterFirstAnswer: "Not reported yet. Claude Code reports it after its first answer, and only for an account with a subscription.",
    failed: `The app could not read the limit.`,
    failedShort: "could not be read",

    credit: (service: string) => `It is paid from your credit at ${service}. You can see how much is left only there.`,
    spending: "See the spending ↗",

    read: "Read again",
    reads: "Reading…",
    turnOn: "Turn on",
    no: "No",
    turnOff: "Turn off for the terminal",
    turnOffWhen: "Takes effect from the next start of each session",
    notInTerminal: "The terminal does not say it.",
    price: (account: string) =>
      `If you have your own status line in Claude Code, it will not be seen in the sessions started from here with “${account}”. This takes effect from the next start of each session.`,
  },
);
