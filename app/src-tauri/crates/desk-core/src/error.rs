use desk_words::{NAME, name, say, text};
use std::fmt;

/// Why something was refused or failed. The text is shown to the user, in the language of
/// the program.
/// It never holds the value of a variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeskError {
    UnknownProfile,
    /// Of another maker, and it does not say which, or which key.
    OtherModelNotChosen,
    /// The session came in the file of a project, and nobody has said here which model answers in it.
    OtherModelOfFile,
    /// It would send the login elsewhere.
    OtherModelWithLogin,
    UnknownService,
    /// The settings that a start has already cannot be read, so nothing can be added to them.
    BadSettings,
    BadModelName,
    /// Since the button was drawn.
    OtherModelChanged,
    /// By the word of its place.
    ModelWithoutTools,
    ModelTooShort,
    /// OpenCode has only the conversation in the window.
    OnlyAConversation,
    BadFolderName,
    FolderMissing,
    FolderOutsideRoot,
    ProgramMissing,
    TooSlow,
    BadAnswer,
    /// The name of a program is always one of ours, never text from outside.
    NotInstalled(&'static str),
    ProgramGone(&'static str),
    CommandFileNotUnderstood(&'static str),
    VersionNotUnderstood(&'static str),
    ProgramOfAnotherProfile,
    BadConversation,
    NotAFolder,
    FolderOfTheProgram,
    UnreadableFolderName,
    AlreadyAProject(String),
    UnknownProject,
    BadProjectName,
    UnknownGroup,
    GroupTaken,
    DefaultNotAllowed,
    AccountNotAllowed,
    BadAccountName,
    AccountNameTaken {
        program: &'static str,
        name: String,
    },
    /// Another account that is off the list has this name still.
    AccountNameOffTheList {
        program: &'static str,
        name: String,
    },
    /// The session waits until the user puts its account back. Holds the label of the account.
    AccountOffTheList(String),
    /// It cannot be taken off the list now: something of it runs.
    AccountWorks {
        account: String,
        session: String,
        project: String,
    },
    /// The same, while its program is open for a login.
    AccountLogsIn(String),
    UnknownSession,
    ClosedSession,
    AlreadyStarted,
    CopyGone,
    NotInACopy,
    BadSessionName,
    BadTabs,
    BadPanels,
    BadOpenFiles,
    /// What stands in the file of a project and is not taken. The word is ours, never of the file.
    BadParcel(&'static str),
    AlreadyOpen,
    /// The user answered a question about the account that is no longer asked.
    NotAskedNow,
    NewerDatabase,
    /// The copy before a change of the form was made, and is not one to go back to.
    BadCopy,
    /// It could not be made at all, for this reason.
    NoCopy(String),
    Database(String),
    Io(String),
}

impl fmt::Display for DeskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let said = match self {
            Self::UnknownProfile => text("Няма такъв профил.", "There is no such profile."),
            Self::OtherModelNotChosen => text(
                "Отказано: акаунтът е за друг модел, но не е избрано кой е и с кой ключ.",
                "Refused: the account is for another model, but it is not chosen which one and with which key.",
            ),
            Self::OtherModelOfFile => text(
                "Тази сесия дойде от файл. Избери от списъка кой модел да отговаря в нея, и тогава я пусни.",
                "This session came from a file. Choose from the list which model answers in it, and then start it.",
            ),
            Self::OtherModelWithLogin => text(
                "Отказано: акаунт с официален вход не може да работи с друг модел, защото входът би отишъл там.",
                "Refused: an account with an official login cannot work with another model, because the login would be sent there.",
            ),
            Self::UnknownService => text(
                concat!("Отказано: ", name!(), " не познава тази услуга за модели."),
                "Refused: the app does not recognise this service for models.",
            ),
            Self::BadSettings => text(
                concat!(
                    "Настройките на ",
                    name!(),
                    " за това пускане не се четат и нищо не беше пуснато."
                ),
                "The settings of the app for this start cannot be read, and nothing was started.",
            ),
            Self::BadModelName => text(
                "Името на модела е от 1 до 80 знака: латински букви, цифри и . : _ / -",
                "The name of a model has 1 to 80 characters: Latin letters, digits and . : _ / -",
            ),
            Self::OtherModelChanged => text(
                "Моделът на сесията е сменен, докато гледаше бутона. Нищо не е пуснато. Виж какво пише до него и натисни пак.",
                "The model of the session was changed while you were looking at the button. Nothing was started. Read what stands beside it and press again.",
            ),
            Self::ModelWithoutTools => text(
                "Този модел не става за сесия: не чете файлове и не пуска команди. Избери друг от списъка.",
                "This model cannot do a session: it does not read files or run commands. Choose another one from the list.",
            ),
            Self::ModelTooShort => text(
                "Този модел не става за сесия: побира твърде кратък разговор. Избери друг от списъка.",
                "This model cannot do a session: it takes too short a conversation. Choose another one from the list.",
            ),
            Self::OnlyAConversation => text(
                "OpenCode работи тук само като разговор. Терминал за него още няма.",
                "OpenCode works here only as a conversation. There is no terminal for it yet.",
            ),
            Self::BadFolderName => text(
                "Отказано: това не е име на тестова папка.",
                "Refused: this is not the name of a test folder.",
            ),
            Self::FolderMissing => text("Папката не съществува.", "The folder does not exist."),
            Self::FolderOutsideRoot => text(
                "Отказано: папката води извън разрешеното място.",
                "Refused: the folder leads outside the allowed place.",
            ),
            Self::ProgramMissing => text(
                "Тестовият клиент липсва до програмата.",
                "The test client is missing beside the app.",
            ),
            Self::TooSlow => text(
                "Програмата не отговори навреме и беше спряна.",
                "The program did not answer in time and was stopped.",
            ),
            Self::BadAnswer => text(
                "Отговорът на тестовия клиент не се чете.",
                "The answer of the test client cannot be read.",
            ),
            Self::NotInstalled(name) => {
                return f.write_str(&say!(
                    "{name} не е намерен на този компютър.",
                    "{name} was not found on this computer."
                ));
            }
            Self::ProgramGone(name) => {
                return f.write_str(&say!("Командата на {name} е тук, но самата програма липсва. Инсталирай {name} отново.", "The command of {name} is here, but the program itself is missing. Install {name} again."));
            }
            Self::CommandFileNotUnderstood(name) => {
                return f.write_str(&say!("{name} е инсталиран по начин, който {NAME} не познава, и не се стартира.", "{name} is installed in a way that the app does not recognise, and is not started."));
            }
            Self::VersionNotUnderstood(name) => {
                return f.write_str(&say!(
                    "{name} не каза коя версия е.",
                    "{name} did not say which version it is."
                ));
            }
            Self::ProgramOfAnotherProfile => text(
                "Отказано: профилът е за друга програма.",
                "Refused: the profile is for another program.",
            ),
            Self::BadConversation => text(
                "Отказано: това не е номер на разговор.",
                "Refused: this is not the number of a conversation.",
            ),
            Self::NotAFolder => text(
                "Отказано: това не е папка.",
                "Refused: this is not a folder.",
            ),
            Self::FolderOfTheProgram => text(
                concat!(
                    "Отказано: в тази папка ",
                    name!(),
                    " пази собствените си данни."
                ),
                "Refused: the app keeps its own data in this folder.",
            ),
            Self::UnreadableFolderName => text(
                "Отказано: името на папката съдържа нечетими знаци.",
                "Refused: the name of the folder has characters that cannot be read.",
            ),
            Self::AlreadyAProject(name) => {
                return f.write_str(&say!(
                    "Тази папка вече е добавена като проект „{name}“.",
                    "This folder has already been added as the project “{name}”."
                ));
            }
            Self::UnknownProject => text("Няма такъв проект.", "There is no such project."),
            Self::BadProjectName => text(
                "Името не може да е празно, а името и групата са най-много по 80 знака на един ред.",
                "The name cannot be empty, and the name and the group each have at most 80 characters on one line.",
            ),
            Self::UnknownGroup => text("Няма такава група.", "There is no such group."),
            Self::GroupTaken => text(
                "Вече има група с това име.",
                "There is already a group with this name.",
            ),
            Self::DefaultNotAllowed => text(
                "Акаунтът по подразбиране трябва да е сред разрешените за проекта.",
                "The default account must be one of those allowed for the project.",
            ),
            Self::AccountNotAllowed => text(
                "Отказано: проектът не разрешава този акаунт.",
                "Refused: the project does not allow this account.",
            ),
            Self::BadAccountName => text(
                "Името на акаунта е от 1 до 40 знака на един ред.",
                "The name of an account has 1 to 40 characters on one line.",
            ),
            Self::AccountNameTaken { program, name } => {
                return f.write_str(&say!("Вече има акаунт на {program} с име „{name}“. Избери друго.", "There is already a {program} account with the name “{name}”. Choose another one."));
            }
            Self::AccountNameOffTheList { program, name } => {
                return f.write_str(&say!("Вече има акаунт на {program} с име „{name}“, но е махнат от списъка. Върни го или избери друго име.", "There is already a {program} account with the name “{name}”, but it has been removed from the list. Put it back or choose another name."));
            }
            Self::AccountOffTheList(account) => {
                return f.write_str(&say!("Акаунтът „{account}“ е махнат от списъка. Върни го от „Акаунти“, за да продължиш.", "The account “{account}” has been removed from the list. Put it back from “Accounts” to continue."));
            }
            Self::AccountWorks {
                account,
                session,
                project,
            } => {
                return f.write_str(&say!("„{account}“ работи в сесията „{session}“ на проекта „{project}“. Спри я и опитай пак.", "“{account}” is working in the session “{session}” of the project “{project}”. Stop the session and try again."));
            }
            Self::AccountLogsIn(account) => {
                return f.write_str(&say!(
                    "„{account}“ е отворен за вход. Затвори го и опитай пак.",
                    "“{account}” is open for login. Close it and try again."
                ));
            }
            Self::UnknownSession => text("Няма такава сесия.", "There is no such session."),
            Self::ClosedSession => text(
                "Сесията е затворена. Отвори я отново от списъка „Затворени“.",
                "The session is closed. Open it again from the list “Closed”.",
            ),
            Self::CopyGone => text(
                "Отделното копие на тази сесия го няма и тя не може да работи. В папката на проекта не се пуска сама: за нея направи нова сесия.",
                "The separate copy of this session is gone, so it cannot work. It does not start in the folder of the project by itself: for that, make a new session.",
            ),
            Self::NotInACopy => text(
                "Сесия в отделно копие не може да води задачите на проекта.",
                "A session in a separate copy cannot lead the tasks of the project.",
            ),
            Self::AlreadyStarted => text(
                "Сесията вече е пускана и остава с акаунта, с който е започнала. За друг акаунт направи нова сесия.",
                "The session has already been started and stays with the account with which it began. For another account, make a new session.",
            ),
            Self::BadSessionName => text(
                "Името на сесията не може да е празно и е най-много 80 знака на един ред.",
                "The name of a session cannot be empty and has at most 80 characters on one line.",
            ),
            Self::BadTabs => text(
                "Подредбата на табовете не е запазена, защото не е вярна.",
                "The order of the tabs was not saved, because it is not valid.",
            ),
            Self::BadPanels => text(
                "Размерите на панелите не са запазени, защото не са верни.",
                "The sizes of the panels were not saved, because they are not valid.",
            ),
            Self::BadOpenFiles => text(
                "Отворените файлове не са запомнени за следващия път, защото списъкът им не е верен.",
                "The open files were not remembered for next time, because the list of them is not valid.",
            ),
            Self::BadParcel(what) => {
                return f.write_str(&say!(
                    "Отказано: във файла на проекта има нещо, което {NAME} не приема ({what}).",
                    "Refused: the project file has something that the app does not accept ({what})."
                ));
            }
            Self::AlreadyOpen => text(
                concat!(
                    name!(),
                    " вече е отворен в друг прозорец. Затвори единия и опитай пак."
                ),
                "The app is already open in another window. Close one of them and try again.",
            ),
            Self::NotAskedNow => text(
                "Междувременно акаунтът беше проверен отново. Виж какво пише сега и отговори пак.",
                "Meanwhile the account was checked again. See what it says now and answer again.",
            ),
            Self::NewerDatabase => text(
                concat!(
                    "Данните са записани от по-нова версия на ",
                    name!(),
                    ". Нищо в тях не е променено."
                ),
                "The data was written by a newer version of the app. Nothing in it has been changed.",
            ),
            Self::BadCopy => text(
                concat!(
                    "Преди да допълни данните ти, ",
                    name!(),
                    " прави тяхно копие. Копието не излезе добро и нищо в данните не е променено. Пусни програмата още веднъж."
                ),
                "Before it adds to your data, the app makes a copy of it. The copy did not turn out well, and nothing in the data has been changed. Start the app once more.",
            ),
            Self::NoCopy(why) => {
                return f.write_str(&say!("Преди да допълни данните ти, {NAME} прави тяхно копие в папката „database-copies“ до тях. Копието не можа да се направи и нищо в данните не е променено. Виж има ли място на диска и не държи ли друга програма тази папка, после пусни пак. {why}", "Before it adds to your data, the app makes a copy of it in the folder “database-copies” beside it. The copy could not be made, and nothing in the data has been changed. See whether there is room on the disk and whether another program is using this folder, then start again. {why}"));
            }
            Self::Database(what) => {
                return f.write_str(&say!(
                    "Грешка в базата с проектите: {what}",
                    "Error in the project database: {what}"
                ));
            }
            Self::Io(what) => {
                return f.write_str(&say!(
                    "Грешка от Windows: {what}",
                    "Error from Windows: {what}"
                ));
            }
        };
        f.write_str(said)
    }
}

impl std::error::Error for DeskError {}

impl From<std::io::Error> for DeskError {
    fn from(e: std::io::Error) -> Self {
        // The kind and the number only: the full text can hold a path.
        Self::Io(match e.raw_os_error() {
            Some(code) => format!("{:?} ({code})", e.kind()),
            None => format!("{:?}", e.kind()),
        })
    }
}
