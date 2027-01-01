use std::fmt;

/// No text here holds a part of a conversation, a path or anything of the account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The program is not given by a full path such as `C:\folder\name.exe`.
    ProgramNotAFullPath,
    ProgramMissing,
    /// Only `.exe` is started. Windows runs `.cmd` and `.bat` through `cmd.exe`, which reads the
    /// arguments again as a command text.
    NotAnExe,
    FolderNotAFullPath,
    FolderMissing,
    /// The number of a conversation has the form `550e8400-e29b-41d4-a716-446655440000`.
    NotANumber,
    /// The name of a model or of an effort is empty, too long, begins with `-` or holds a blank.
    NotAName,
    /// Windows refused to start the program or to put it into its group: its own code, if it
    /// gave one.
    Windows(Option<i32>),
    /// There is nothing but blanks in the text.
    NoWords,
    /// The picture is none of PNG, JPEG, GIF and WebP, or not of the kind that was said.
    PictureKind,
    /// The picture is not whole, or its size cannot be read.
    PictureBroken,
    /// A side of the picture has more than 8000 pixels.
    PictureTooLong,
    /// The message is larger than a whole request may be.
    TooLarge,
    /// What a tool is to do is an object with names, and this is something else.
    NotAnInput,
    /// Nothing waits under this number: it was answered, or Claude Code withdrew it.
    NotWaiting,
    /// The program has ended, or its input was closed.
    Ended,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ProgramNotAFullPath => "the program is not given by a full path",
            Self::ProgramMissing => "there is no such program",
            Self::NotAnExe => "only an .exe can be started",
            Self::FolderNotAFullPath => "the folder is not given by a full path",
            Self::FolderMissing => "there is no such folder",
            Self::NotANumber => "the number of the conversation has another form",
            Self::NotAName => "the name of the model or of the effort has another form",
            Self::Windows(Some(code)) => return write!(f, "Windows refused, code {code}"),
            Self::Windows(None) => "Windows refused",
            Self::NoWords => "the text is empty",
            Self::PictureKind => "this is no picture of a kind that can be sent",
            Self::PictureBroken => "the picture cannot be read",
            Self::PictureTooLong => "a side of the picture is too long",
            Self::TooLarge => "the message is too large",
            Self::NotAnInput => "this is no input of a tool",
            Self::NotWaiting => "no such request waits",
            Self::Ended => "the program has ended",
        })
    }
}

impl std::error::Error for Error {}
