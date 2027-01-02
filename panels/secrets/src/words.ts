import { inBoth, language, NAME } from "../../../words/both.ts";
import type { Project, Secret, Tick, Trouble } from "./bridge";
import { lockTrouble } from "./lockWords.ts";

// Every word of the page, in both languages.
export const W = inBoth(
  {
    page: "Тайни",
    add: "Добави тайна",
    uses: "Ползване на тайните",
    servers: "MCP сървъри",
    guards:
      "Пази от друг потребител и друг компютър, но не и от програма, която работи от твое име; ако паролата на Windows бъде нулирана, а не сменена, тайните може да се загубят.",
    empty: "Още няма тайни. Добави ключ или парола, за да ги копираш оттук, когато ти потрябват.",
    loading: "Чета файла…",
    copy: "Копирай",
    show: "Покажи, докато държа",
    change: "Промени",
    remove: "Премахни",
    cancel: "Откажи",
    asks: "пита всеки път",
    forNone: "за никой проект",
    forAll: "за всички проекти, и за новите",
    told: "Нова сесия научава при старта си имената, адресите и бележките на тайните за своя проект. За тайна, добавена след това, кажи на сесията да пусне „desk-secret list“.",
    toTold: "Виж какво ѝ се казва",
    clear: "Изчисти сега",
    cleared: "Тайната вече не е в копираното.",
    late: "Друга програма държи копираното и то още не е изчистено. Опитвам всяка секунда.",
    again: "Опитай пак",
    aside: "Започни нов файл",
    asideTitle: "Да започна ли нов файл с тайни?",
    asideText: "Старият файл остава в папката с данните под друго име и нищо от него не се трие. Тайните в него няма да се виждат тук.",

    newTitle: "Нова тайна",
    changeTitle: "Промяна на тайна",
    name: "Име",
    nameHint: "Например „Ключ за магазина“",
    value: "Стойност",
    newValue: "Нова стойност",
    valueHint: "Постави или напиши ключа или паролата",
    sameHint: "Остави празно, ако стойността е същата",
    edges: "В началото или в края на стойността има празен знак или нов ред.",
    trim: "Махни го",
    address: "Адрес на сървъра",
    addressHint: "Например https://n8n.example.com",
    note: "За какво е",
    noteHint: "Например: чете изпълненията, заглавка X-N8N-API-KEY",
    noteWho: "Името, адресът и бележката не са тайна: вижда ги всяка сесия в избраните проекти, а ако тя работи с модел на друга фирма, и тази фирма. Стойността не им се показва. Адресът само подсказва на сесията къде е сървърът и не спира команда към друго място.",
    projects: "За кои проекти е",
    chosen: "За избрани проекти",
    all: "За всички проекти, и за новите",
    allHint: "Може да я поиска сесия във всеки проект, и в тези, които добавиш после. Програмата пак пита теб и казва от кой проект е сесията.",
    noProjects: "Още няма проекти.",
    gone: "вече го няма в списъка",
    ask: "Питай ме всеки път, когато сесия иска да я ползва",
    askHint: "С отметка програмата пита за всяка команда. Без нея също пита, но въпросът има и „До края на сесията“: избереш ли го, тази сесия повече не пита за тайната, освен когато командата е написан код.",
    save: "Запази",
    stays: "Запазено. Копието, от което постави стойността, още е в Windows: копирай нещо друго върху него, а ако ползваш Win+V, изтрий го и оттам.",

    removeText: "Тайната се изтрива от файла и не може да се върне. Ако ключът още важи, спри го и там, откъдето е взет.",

    paysFor: (accounts: string) => `С тази тайна се плаща за ${accounts}.`,
    account: (name: string) => `„${name}“`,
    paysChanged: "Сложиш ли друга стойност, избери ключа отново в „Акаунти“: дотогава нови сесии с него няма да тръгват.",
    paysRemoved: "Без нея нови сесии с него няма да тръгват.",
    removeTitle: (name: string) => `Да премахна ли „${name}“?`,
    copied: (name: string) => `Копирано: „${name}“.`,
    copiedOne: "Тайната е копирана.",
    left: (seconds: string) => `Ще се изчисти след ${seconds} сек.`,
    asideDone: (file: string) => `Започнат е нов файл. Старият е в папката с данните под името ${file}.`,
    for: (names: string) => `за ${names}`,
    changed: (when: string) => `променена на ${when}`,
    valueFrom: (when: string) => `, стойността е от ${when}`,
    didNotWork: "Не стана.",
    trouble: {
      noName: "Напиши име.",
      longName: "Името е твърде дълго.",
      longNote: "Адресът или бележката е твърде дълга: най-много 200 знака.",
      badNote: "В адреса или в бележката има нов ред или друг знак, който не се вижда.",
      valueInNote: "Самата стойност стои в името, в адреса или в бележката. Махни я оттам: сесиите ги виждат.",
      looksLikeKey: "Това прилича на ключ или парола, а сесиите виждат името, адреса и бележката. Ако е така, премести го в „Стойност“. Ако не е, натисни „Запази“ още веднъж.",
      nameTaken: "Вече има тайна с това име.",
      noValue: "Постави или напиши стойността.",
      longValue: "Стойността е твърде дълга: най-много 64 KB.",
      badValue: "В стойността има знак, който не може да се запази.",
      noSecret: "Тази тайна вече я няма.",
      noProject: "Един от избраните проекти вече го няма.",
      notOpened: "Windows не отваря файла с тайните. Направен е от друг потребител или на друг компютър, или паролата на Windows е била нулирана. Файлът не е променен.",
      damaged: "Файлът с тайните е повреден и не се отваря. Не е променен.",
      newer: `Файлът с тайните е записан от по-нова версия на ${NAME}. Отвори го с нея. Файлът не е променен.`,
      opens: "Файлът с тайните вече се отваря.",
      busy: "Друга програма държи файла с тайните. Опитай пак след малко.",
      disk: "Файлът с тайните не може да се прочете или запише.",
      windows: "Windows отказа да отвори или да запише тайните.",
      clipboardBusy: "Друга програма държи копираното. Опитай пак след малко.",
      clipboard: "Windows отказа да копира.",
    },
  },
  {
    page: "Secrets",
    add: "Add a secret",
    uses: "Use of the secrets",
    servers: "MCP servers",
    guards:
      "It protects against another user and another computer, but not against a program that runs as you; if the Windows password is reset, not changed, the secrets may be lost.",
    empty: "No secrets yet. Add a key or a password, to copy it from here when you need it.",
    loading: "Reading the file…",
    copy: "Copy",
    show: "Show while I hold it",
    change: "Change",
    remove: "Remove",
    cancel: "Cancel",
    asks: "asks every time",
    forNone: "for no project",
    forAll: "for all projects, new ones too",
    told: "A new session learns at its start the names, addresses and notes of the secrets for its project. For a secret that you add later, tell the session to run “desk-secret list”.",
    toTold: "See what it is told",
    clear: "Clear now",
    cleared: "The secret is no longer on the clipboard.",
    late: "Another program is using the clipboard, and it has not been cleared yet. Trying every second.",
    again: "Try again",
    aside: "Start a new file",
    asideTitle: "Start a new file with secrets?",
    asideText: "The old file stays in the data folder under another name, and nothing in it is deleted. The secrets in it will not be shown here.",

    newTitle: "New secret",
    changeTitle: "Change a secret",
    name: "Name",
    nameHint: "For example “Key for the shop”",
    value: "Value",
    newValue: "New value",
    valueHint: "Paste or type the key or the password",
    sameHint: "Leave empty if the value is the same",
    edges: "At the beginning or at the end of the value there is a space or a new line.",
    trim: "Remove it",
    address: "Address of the server",
    addressHint: "For example https://n8n.example.com",
    note: "What it is for",
    noteHint: "For example: reads the executions, header X-N8N-API-KEY",
    noteWho: "The name, the address and the note are not secret: every session in the chosen projects sees them, and if it works with another company’s model, that company does too. The value is not shown to them. The address only tells the session where the server is, and does not stop a command to another place.",
    projects: "Which projects it is for",
    chosen: "For chosen projects",
    all: "For all projects, new ones too",
    allHint: "A session in any project may ask for it, also in those that you add later. The app still asks you and says which project the session is from.",
    noProjects: "No projects yet.",
    gone: "no longer in the list",
    ask: "Ask me every time a session wants to use it",
    askHint: "If this is ticked, the app asks about every command. If it is not, the app asks too, but the question also has “Until the end of the session”: if you choose that, this session no longer asks about the secret, except when the command is written code.",
    save: "Save",
    stays: "Saved. The copy from which you pasted the value is still in Windows: copy something else over it, and if you use Win+V, delete it from there too.",

    removeText: "The secret is deleted from the file and cannot be restored. If the key is still valid, also stop it where you got it from.",

    paysFor: (accounts) => `This secret pays for ${accounts}.`,
    account: (name) => `“${name}”`,
    paysChanged: "If you enter another value, choose the key again in “Accounts”: until then no new sessions with it will start.",
    paysRemoved: "Without it no new sessions with it will start.",
    removeTitle: (name) => `Remove “${name}”?`,
    copied: (name) => `Copied: “${name}”.`,
    copiedOne: "The secret is copied.",
    left: (seconds) => `It will be cleared in ${seconds} s.`,
    asideDone: (file) => `A new file has been started. The old one is in the data folder under the name ${file}.`,
    for: (names) => `for ${names}`,
    changed: (when) => `changed on ${when}`,
    valueFrom: (when) => `, the value is from ${when}`,
    didNotWork: "It did not work.",
    trouble: {
      noName: "Type a name.",
      longName: "The name is too long.",
      longNote: "The address or the note is too long: at most 200 characters.",
      badNote: "The address or the note holds a new line or another sign that cannot be seen.",
      valueInNote: "The value itself stands in the name, the address or the note. Take it out: the sessions see them.",
      looksLikeKey: "This looks like a key or a password, and the sessions see the name, the address and the note. If it is one, move it to “Value”. If it is not, press “Save” once more.",
      nameTaken: "There is a secret with this name already.",
      noValue: "Paste or type the value.",
      longValue: "The value is too long: at most 64 KB.",
      badValue: "The value has a character that cannot be saved.",
      noSecret: "This secret is no longer there.",
      noProject: "One of the chosen projects is no longer there.",
      notOpened: "Windows does not open the file with the secrets. It was made by another user or on another computer, or the Windows password was reset. The file has not been changed.",
      damaged: "The file with the secrets is damaged and does not open. It has not been changed.",
      newer: `The file with the secrets was written by a newer version of the app. Open it with that one. The file has not been changed.`,
      opens: "The file with the secrets opens now.",
      busy: "Another program is holding the file with the secrets. Try again in a moment.",
      disk: "The file with the secrets cannot be read or written.",
      windows: "Windows refused to open or to save the secrets.",
      clipboardBusy: "Another program is using the clipboard. Try again in a moment.",
      clipboard: "Windows refused to copy.",
    },
  },
);

/** The two that a new file can follow. */
export const canBePutAside = ({ kind }: Trouble) => kind === "notOpened" || kind === "damaged";

/** What a command refused, or anything else that went wrong on the way to it. */
export const asTrouble = (why: unknown): Trouble =>
  why && typeof why === "object" && "kind" in why ? (why as Trouble) : { kind: "", more: why instanceof Error ? why.message : String(why) };
export const troubleWords = (why: unknown, nameOf?: (number: number) => string | undefined) => {
  const { kind, more } = asTrouble(why);
  const T = W.trouble;
  const words = Object.hasOwn(T, kind) ? T[kind as keyof typeof T] : W.didNotWork;
  return lockTrouble(kind, more, nameOf) ?? [words, more && `(${more})`].filter(Boolean).join(" ");
};

/** So do the keys of the services that he is likely to have begin. */
const BEGINS = /^(sk-|pk-|hf_|gh[pousr]_|github_pat_|glpat-|xox[a-z]-|AKIA|AIza|eyJ|nvapi-|gsk_)/;
/** Whether something in this text looks like a key that was pasted into the wrong field. It can be wrong both ways, so
 * he is asked and not refused. A long name of a server has dots, and a header has no digit next to so many letters. */
export const looksLikeKey = (text: string) =>
  /:\/\/[^/\s@]*:[^/\s@]+@/.test(text) ||
  text.split(/[\s/?#&="'„“”,;]+/).some((word) => (BEGINS.test(word) && word.length >= 16) || (word.length >= 24 && !word.includes(".") && /\p{L}/u.test(word) && /\d/.test(word)));

/** The accounts that are paid with it stop, and that is said before the removal and before another value. */
export const paysWords = ({ accounts }: Secret, change: boolean) =>
  accounts.length ? `${W.paysFor(accounts.map((name) => W.account(name)).join(", "))} ${change ? W.paysChanged : W.paysRemoved}` : "";

export const removeTitle = (name: string) => W.removeTitle(name);
export const copiedWords = (name: string | undefined) => (name ? W.copied(name) : W.copiedOne);
export const leftWords = (ms: number) => W.left(`${Math.ceil(ms / 1000)}`);
export const asideWords = (file: string) => W.asideDone(file);

/** The last part of a folder, for a project that has no name here any more. */
const lastPart = (folder: string) => folder.split(/[\\/]/).filter(Boolean).at(-1) ?? folder;
export const same = (a: Tick, b: Tick) => a.number === b.number && a.folder === b.folder;
export const projectWords = (tick: Tick, projects: Project[]) => projects.find((p) => same(p, tick))?.name ?? `${lastPart(tick.folder)} (${W.gone})`;
export const forWords = (secret: Secret, projects: Project[]) =>
  secret.all ? W.forAll : (secret.projects.length ? W.for(secret.projects.map((tick) => projectWords(tick, projects)).join(", ")) : W.forNone);

/** The English is that of Britain. */
const formsIn = (place: string) => ({
  day: new Intl.DateTimeFormat(place, { day: "numeric", month: "long", year: "numeric" }),
  hour: new Intl.DateTimeFormat(place, { hour: "2-digit", minute: "2-digit" }),
});
const FORMS = { bg: formsIn("bg-BG"), en: formsIn("en-GB") };
const when = (ms: number) => `${FORMS[language()].day.format(ms).replace(/\s*г\.$/, "")}, ${FORMS[language()].hour.format(ms).replace(/\s*ч\.$/, "")}`;
/** The value may be older than the last change of a name or of a tick, and that is what matters. */
export const changedWords = ({ changed, valueSince }: Secret) =>
  W.changed(when(changed)) + (when(changed) === when(valueSince) ? "" : W.valueFrom(when(valueSince)));
