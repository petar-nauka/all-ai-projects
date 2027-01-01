// Every word of the panel, in both languages. The states of the sessions, the names of the groups and the
// numbers of a project come from the library in Rust, in its words.
import { inBoth } from "desk-words";

export const W = inBoth(
  {
    overview: "Общ преглед",
    list: "Решения и работа по проекти",
    none: "Сега нищо не чака решение от теб.",
    notices: "Известия на Windows",
    sources: "Какво казва всеки източник",
    noProject: "проект без име",
    noSession: "сесия без име",
    noAccount: "акаунт без име",
    // The left edge.
    sessions: "Сесии, които те чакат или работят",
    waits: "Чакат те",
    noneWaits: "Никоя сесия не те чака.",
    works: "Работят",
    worksMany: (n: number) => `Работят: ${n}`,
    closed: "Затворена",
    worksAgain: "Сега пак работи",
    /** An hour, a day or both. */
    since: (when: string) => `от ${when}`,
    // For several projects together; the library has the words of each one.
    inWork: (n: number) => `работят: ${n}`,
    waiting: (n: number) => `чакат те: ${n}`,
  },
  {
    overview: "Overview",
    list: "Decisions and work by project",
    none: "Nothing is waiting for a decision from you now.",
    notices: "Windows notifications",
    sources: "What each source says",
    noProject: "project without a name",
    noSession: "session without a name",
    noAccount: "account without a name",
    sessions: "Sessions that need you or are working",
    waits: "Need you",
    noneWaits: "No session needs you.",
    works: "Working",
    worksMany: (n) => `Working: ${n}`,
    closed: "Closed",
    worksAgain: "Now working again",
    since: (when) => `since ${when}`,
    inWork: (n) => `working: ${n}`,
    waiting: (n) => `need you: ${n}`,
  },
);
