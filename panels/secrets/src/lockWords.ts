// Every word about the lock of the keys by a password, in both languages.
import { count, inBoth, NAME, number } from "../../../words/both.ts";

export const L = inBoth(
  {
    locked: "Заключено. Имената се виждат, ключовете не.",
    open: `Отключено, докато затвориш ${NAME}.`,
    unlock: "Отключи",
    lockNow: "Заключи сега",
    stays: (n: number) => `${count(n, "ключ се ползва", "ключа се ползват")} от сесии и след заключването.`,
    guards: `Докато е заключено, никой не вижда ключовете без паролата, дори програма, която работи от твое име. Докато е отключено, такава програма може да ги вземе. Ако паролата на Windows бъде нулирана, а не сменена, ключовете може да се загубят.`,

    setUp: "Заключване с парола",
    onTitle: "Искай парола за ключовете",
    what: "Заключват се самите ключове: без паролата никой не може да ги види, копира или даде на сесия, а имената им остават видими. Така програма, която работи от твое име, не може да ги вземе тайно, докато е заключено.",
    notStopped:
      "Не спира програма, която подмени файла с ключовете: с файл без парола (тогава тук пише, че заключването е изключено) или с по-стар файл със същата парола.",
    when: `Заключва се, когато затвориш ${NAME}, когато заключиш Windows и когато компютърът заспи.`,
    whenClosed: `Заключва се, когато затвориш ${NAME}.`,
    notHeard: `Windows отказа да съобщава на ${NAME} кога се заключва и кога компютърът заспива, затова ключовете може да останат отключени: преди да станеш, натисни „Заключи сега“.`,
    password: "Парола",
    old: "Сегашна парола",
    new: "Нова парола",
    again: "Повтори паролата",
    hint: (n: number) => `Поне ${number(n)} знака. Няколко думи се помнят по-лесно.`,
    forgotten: `Ако забравиш паролата, ключовете тук са изгубени. Никой не може да ги върне, и ${NAME} също.`,
    understood: "Разбирам, че забравената парола не се възстановява",
    turnOn: "Включи",
    isOn: "Готово. Ключовете вече се отварят с паролата. Ако се съмняваш, че някой ги е виждал преди, смени ги там, откъдето са взети.",
    off: "Заключването е изключено.",

    change: "Смени паролата",
    isChanged: "Готово. Паролата е сменена и е заключено.",
    remove: "Махни паролата",
    removeText: "Ключовете остават, но всяка програма, която работи от твое име, пак ще може да ги чете.",
    isOff: "Паролата е махната.",

    hello: "С Windows Hello",
    helloOn: "Отваряй и с Windows Hello",
    helloOff: "Без Windows Hello",
    helloWho: "Всеки, чието лице, пръст или ПИН е в този акаунт на Windows, ще може да ги отвори.",
    helloAsks: "Windows ще попита три пъти: веднъж за нов ключ и два пъти за проверка. Паролата остава и винаги отваря.",
    helloIsOn: "Готово. Ключовете се отварят и с Windows Hello.",
    helloIsOff: "Ключовете вече се отварят само с паролата.",
    helloInstead: "Не я помня, потвърждавам с Windows Hello",
    helloAgain: "След смяната включи Windows Hello отново.",
    helloFirst: "Ако Windows Hello още ги отваря, не започвай наново: избери „Смени паролата“ и потвърди с него.",

    forgot: "Забравих паролата",
    asideTitle: "Да започна ли нов файл без тези ключове?",
    asideText:
      "Ключовете под забравената парола не могат да се отворят. Старият файл остава в папката с данните под друго име, а тук започваш наново: вземи ключовете оттам, откъдето са дошли.",

    notChanged: "Заключването не е променено. Ключовете са както преди.",
    trouble: {
      locked: "Заключено е. Отключи и опитай пак.",
      wrongPassword: "Паролата не е тази.",
      wait: (seconds: string) => `Пробвай пак след ${seconds} сек.`,
      shortPassword: "Паролата е твърде къса.",
      passwordsDiffer: "Двете пароли са различни.",
      hasLock: "Вече има парола.",
      noLock: "Вече няма парола.",
      helloUnfit: "Windows Hello на този компютър не става за това. Остава паролата.",
      helloCancelled: "Windows Hello не отвори ключовете. Напиши паролата.",
      helloRefused: "Windows Hello не отвори ключовете. Напиши паролата.",
      altered: (name: string) => `„${name}“ е променен извън ${NAME} и не е даден. Провери за кои проекти е и напиши ключа отново.`,
      alteredOne: `Един от ключовете е променен извън ${NAME} и не е даден. Провери за кои проекти е и напиши ключа отново.`,
    },
  },
  {
    locked: "Locked. The names are shown, the keys are not.",
    open: `Unlocked until you close the app.`,
    unlock: "Unlock",
    lockNow: "Lock now",
    stays: (n) => `${count(n, "key stays", "keys stay")} in use by sessions after locking.`,
    guards: `While locked, nobody sees the keys without the password, not even a program that runs as you. While unlocked, such a program can take them. If the Windows password is reset, not changed, the keys may be lost.`,

    setUp: "Lock with a password",
    onTitle: "Ask for a password for the keys",
    what: "The keys themselves are locked: without the password nobody can see them, copy them or give them to a session, while their names stay visible. So a program that runs as you cannot take them in secret while they are locked.",
    notStopped:
      "It does not stop a program that replaces the file with the keys: with one that has no password (it then says here that the lock is off), or with an older one with the same password.",
    when: `It locks when you close the app, when you lock Windows and when the computer sleeps.`,
    whenClosed: `It locks when you close the app.`,
    notHeard: `Windows refused to tell the app when it is locked and when the computer sleeps, so the keys may stay unlocked: press “Lock now” before you leave.`,
    password: "Password",
    old: "Current password",
    new: "New password",
    again: "Repeat the password",
    hint: (n) => `At least ${number(n)} characters. Several words are easier to remember.`,
    forgotten: `If you forget the password, the keys here are lost. Nobody can bring them back, the app included.`,
    understood: "I understand that a forgotten password cannot be recovered",
    turnOn: "Turn on",
    isOn: "Done. The keys now open with the password. If you suspect that somebody saw them before, replace them where you got them.",
    off: "The lock is off.",

    change: "Change the password",
    isChanged: "Done. The password is changed and the keys are locked.",
    remove: "Remove the password",
    removeText: "The keys stay, but any program that runs as you will be able to read them again.",
    isOff: "The password is removed.",

    hello: "With Windows Hello",
    helloOn: "Open with Windows Hello too",
    helloOff: "Without Windows Hello",
    helloWho: "Anyone whose face, finger or PIN is in this Windows account can open them.",
    helloAsks: "Windows will ask three times: once for a new key and twice to test it. The password stays and always opens them.",
    helloIsOn: "Done. The keys open with Windows Hello too.",
    helloIsOff: "The keys now open with the password only.",
    helloInstead: "I do not remember it, I confirm with Windows Hello",
    helloAgain: "After the change turn Windows Hello on again.",
    helloFirst: "If Windows Hello still opens them, do not start again: choose “Change the password” and confirm with it.",

    forgot: "I forgot the password",
    asideTitle: "Start a new file without these keys?",
    asideText:
      "The keys under the forgotten password cannot be opened. The old file stays in the data folder under another name, and you begin again here: get the keys again from where they came from.",

    notChanged: "The lock was not changed. The keys are as before.",
    trouble: {
      locked: "It is locked. Unlock and try again.",
      wrongPassword: "That is not the password.",
      wait: (seconds) => `Try again in ${seconds} s.`,
      shortPassword: "The password is too short.",
      passwordsDiffer: "The two passwords differ.",
      hasLock: "There is a password already.",
      noLock: "There is no password any more.",
      helloUnfit: "Windows Hello on this computer cannot be used for this. The password stays.",
      helloCancelled: "Windows Hello did not open the keys. Type the password.",
      helloRefused: "Windows Hello did not open the keys. Type the password.",
      altered: (name) => `“${name}” was changed outside the app and was not given. Check which projects it is for and type the key again.`,
      alteredOne: `One of the keys was changed outside the app and was not given. Check which projects it is for and type the key again.`,
    },
  },
);

/** `null`: it is not about the lock. `name`: how the key with this number is called. */
export function lockTrouble(kind: string, more: string, name: (number: number) => string | undefined = () => undefined): string | null {
  const T = L.trouble;
  if (kind === "wait") return T.wait(more);
  // The number of Windows is all that tells why.
  if (kind === "helloRefused" && more) return `${T.helloRefused} (${more})`;
  if (kind === "altered") {
    const known = name(Number(more));
    return known ? T.altered(known) : T.alteredOne;
  }
  const words = Object.hasOwn(T, kind) ? T[kind as keyof typeof T] : null;
  return typeof words === "string" ? words : null;
}
