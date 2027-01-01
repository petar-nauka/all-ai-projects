; The words of the installer. The first part is what the script of Tauri asks for; the rest is
; asked for by the changes in installer.mjs. The buttons and the other pages speak with the words
; of NSIS. The folder of the data is written out: it keeps the first name of the program.
;
; On the page for a version that is there already, `uninstallApp` does not end with the removal:
; the script of Tauri then goes on and installs. So the choice says both.

LangString addOrReinstall ${LANG_BULGARIAN} "Сложи я наново върху сегашната"
LangString alreadyInstalled ${LANG_BULGARIAN} "${PRODUCTNAME} вече е инсталиран"
LangString alreadyInstalledLong ${LANG_BULGARIAN} "Тук вече е същата версия. Остави първия избор и продължи с „Напред“, ако искаш да я сложиш наново. Данните ти остават и в двата случая."
LangString appRunning ${LANG_BULGARIAN} "{{product_name}} е отворен. Спри го от иконата до часовника с „Спри всичко и затвори“ и опитай пак."
LangString noPermissionToCloseApp ${LANG_BULGARIAN} "Инсталаторът няма право да затвори {{product_name}}. Затвори го и опитай пак."
LangString appRunningOkKill ${LANG_BULGARIAN} "{{product_name}} е отворен.$\n$\nС „ОК“ той спира веднага, заедно със сесиите в него. По-добре избери „Отказ“, спри го от иконата до часовника с „Спри всичко и затвори“ и опитай пак."
LangString chooseMaintenanceOption ${LANG_BULGARIAN} "Избери какво да се направи."
LangString chooseHowToInstall ${LANG_BULGARIAN} "Избери как да се инсталира ${PRODUCTNAME}."
LangString createDesktop ${LANG_BULGARIAN} "Пряк път на работния плот"
LangString dontUninstall ${LANG_BULGARIAN} "Сложи тази версия върху сегашната"
LangString dontUninstallDowngrade ${LANG_BULGARIAN} "Сложи тази версия върху сегашната (не може: тя е по-нова)"
LangString failedToKillApp ${LANG_BULGARIAN} "{{product_name}} не можа да бъде спрян. Спри го от иконата до часовника с „Спри всичко и затвори“ и опитай пак."
LangString installingWebview2 ${LANG_BULGARIAN} "Инсталира се WebView2..."
LangString newerVersionInstalled ${LANG_BULGARIAN} "Тук има по-нова версия на ${PRODUCTNAME}. По-стара може да не отвори данните ти. По-добре затвори инсталатора."
LangString older ${LANG_BULGARIAN} "по-стара"
LangString olderOrUnknownVersionInstalled ${LANG_BULGARIAN} "Тук има $ExistingVersionKind версия на ${PRODUCTNAME}. По-лесен е вторият избор: сменя се само програмата. Данните ти остават и в двата случая."
LangString silentDowngrades ${LANG_BULGARIAN} "Тук има по-нова версия на ${PRODUCTNAME}. Нищо не е променено."
LangString unableToUninstall ${LANG_BULGARIAN} "Сегашната версия не можа да се премахне."
LangString uninstallApp ${LANG_BULGARIAN} "Първо премахни сегашната, после сложи тази"
LangString uninstallBeforeInstalling ${LANG_BULGARIAN} "Първо премахни сегашната версия, после сложи тази"
LangString unknown ${LANG_BULGARIAN} "неизвестна"
LangString webview2AbortError ${LANG_BULGARIAN} "WebView2 не се инсталира, а без него ${PRODUCTNAME} не може да покаже прозореца си. Провери интернет връзката и пусни инсталатора пак."
LangString webview2DownloadError ${LANG_BULGARIAN} "WebView2 не можа да се изтегли: $Webview2DownloadResult"
LangString webview2DownloadSuccess ${LANG_BULGARIAN} "WebView2 е изтеглен"
LangString webview2Downloading ${LANG_BULGARIAN} "Изтегля се WebView2 от Microsoft..."
LangString webview2InstallError ${LANG_BULGARIAN} "WebView2 не се инсталира, код $Webview2InstallExitCode"
LangString webview2InstallSuccess ${LANG_BULGARIAN} "WebView2 е инсталиран"

LangString welcomeText ${LANG_BULGARIAN} "${PRODUCTNAME} се инсталира само за твоя потребител на Windows, без администратор, в папката:$\r$\n$\r$\n$INSTDIR$\r$\n$\r$\nАко ${PRODUCTNAME} е отворен, първо го спри от иконата до часовника с „Спри всичко и затвори“. Данните ти и входовете в акаунтите са в друга папка и не се пипат."
LangString notAmongTheData ${LANG_BULGARIAN} "${PRODUCTNAME} не може да се инсталира в$\n$INSTDIR$\n$\nТам са данните му и входовете в акаунтите. Нищо не е променено."
LangString confirmRemoval ${LANG_BULGARIAN} "Ще се премахнат програмата, файловете до нея и прекият ѝ път. Данните ти и входовете в акаунтите остават в $LOCALAPPDATA\Project Desk."
LangString dataStays ${LANG_BULGARIAN} "${PRODUCTNAME} е премахнат. Данните му останаха в папката:$\n$\n$LOCALAPPDATA\Project Desk$\n$\nВ нея са списъкът с проекти, текстът на сесиите, черновите и входовете в акаунтите. Ако инсталираш ${PRODUCTNAME} пак, той ще ги намери.$\n$\nКойто има тази папка, може да влезе с твоите акаунти. Ако повече няма да ползваш ${PRODUCTNAME} тук, изтрий я на ръка.$\n$\nПапките на проектите ти не са пипани."
LangString notAllRemoved ${LANG_BULGARIAN} "${PRODUCTNAME} не можа да се премахне докрай. Остана папката:$\n$\n$INSTDIR$\n$\nЗатвори ${PRODUCTNAME} и опитай пак."
