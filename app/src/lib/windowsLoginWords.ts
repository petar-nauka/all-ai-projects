// An account of Claude Code that works with the login that is set in Windows: a key, a token or a cloud.
import { inBoth } from "../../../words/both.ts";

export const T = inBoth(
  {
    /** After „Пусни с“ and before „, плаща се“. */
    payer: "входа от Windows",
    name: "Вход от Windows",
    tick: "Ползвай входа, зададен в Windows",
    set: (names: string) => `Зададени в Windows: ${names}`,
    about: "Това е ключ, код за достъп или облачна услуга в променливите на Windows. С ключ и с облачна услуга се плаща според ползването, не от абонамента. С код от claude setup-token се ползва абонаментът, от който е той. Затова всяко пускане чака да натиснеш „плаща се“. Влезлият в самата програма акаунт не се ползва, докато отметката я има.",
    runs: "Което вече работи в терминал, продължава с входа, с който е пуснато. Разговор с този вход не изпраща нищо повече, щом махнеш отметката.",
    saved: "Записано е. Важи от следващото пускане.",
    pays: "плаща се",
    paysHow: "по входа, зададен в Windows",
    trial: "Това е проба: Claude Code като разговор още не е изпитван с истинския. Всяко съобщение се плаща по входа, зададен в Windows, а не от влезлия тук акаунт.",
    refused: "Claude Code не прие входа, зададен в Windows, и това съобщение остана без отговор. Провери ключа в променливите на Windows, отвори програмата отново и пак пусни сесията.",
    nothing: "В Windows няма зададен вход за Claude Code: ключ, код за достъп или включена облачна услуга. Само адрес или модел не стига.",
    nothingTodo: "Сесията не е пусната и нищо не е изпратено. Махни отметката „Ползвай входа, зададен в Windows“ в „Акаунти“ или задай входа в Windows и отвори програмата отново.",
    checks: "Проверява се входът от Windows…",
    beside: "В Windows е зададен и адрес, а в папката на този акаунт някой е влязъл в Claude Code.",
    besideTodo: "Сесията не е пусната и нищо не е изпратено. Иначе този вход може да отиде на адреса. Добави нов акаунт в „Акаунти“, сложи отметката на него и не влизай в него.",
    /** Over a terminal that was started with it, once the tick is gone. */
    goesOn: "Отметката я няма, но този терминал продължава да се плаща, докато не спреш програмата в него.",
    noLimits: "С вход от Windows тук не се виждат лимити. Разходът се вижда там, откъдето е този вход.",
  },
  {
    payer: "the login from Windows",
    name: "Login from Windows",
    tick: "Use the login set in Windows",
    set: (names) => `Set in Windows: ${names}`,
    about: "This is a key, an access token or a cloud service in the Windows environment variables. A key and a cloud service are billed by usage, not from your subscription. A token from claude setup-token uses the subscription it was made with. So every start waits until you press “paid”. While this is ticked, the account logged in inside the program is not used.",
    runs: "Whatever already runs in a terminal goes on with the login it was started with. A conversation with this login sends nothing more once you remove the tick.",
    saved: "Saved. It applies from the next start.",
    pays: "paid",
    paysHow: "through the login set in Windows",
    trial: "This is a trial: conversations with the real Claude Code have not been tried yet. Every message is paid for through the login set in Windows, not by the account logged in here.",
    refused: "Claude Code did not accept the login set in Windows, and this message got no answer. Check the key in the Windows environment variables, open the program again and start the session once more.",
    nothing: "No login for Claude Code is set in Windows: a key, an access token or a cloud service that is turned on. An address or a model alone is not enough.",
    nothingTodo: "The session was not started and nothing was sent. Untick “Use the login set in Windows” in “Accounts”, or set the login in Windows and open the program again.",
    checks: "Checking the login from Windows…",
    beside: "An address is set in Windows too, and somebody is logged in to Claude Code in the folder of this account.",
    besideTodo: "The session was not started and nothing was sent. Otherwise that login could go to the address. Add a new account in “Accounts”, tick “Use the login set in Windows” for it, and do not log in with it.",
    goesOn: "The tick is gone, but this terminal goes on being paid for until you stop the program in it.",
    noLimits: "With a login from Windows no limits are shown here. You see the cost where that login comes from.",
  },
);
