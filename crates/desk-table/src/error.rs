use desk_files::FileError;
use std::fmt;

/// Why something was not done. The file of the table is then as it was.
#[derive(Debug)]
pub enum TableError {
    NoProject,
    /// The session is not in this project, or not any more.
    NoSession,
    NoTable,
    /// The file is not a table, or its question, rules or seats are gone from it.
    NotATable,
    NotUtf8,
    /// Over the limit for a table.
    TooLarge,
    NoQuestion,
    /// Not a name under which lines can stand in a table.
    NoName,
    /// Nothing to write.
    Empty,
    /// A table needs two seats.
    FewSeats,
    /// More than can be asked at once.
    ManySeats,
    /// Seats of several makers, in a project where the user has not allowed it.
    Makers,
    /// The session has another program, account or maker than the seat that the file names.
    OtherKind,
    Closed,
    /// A turn is under way.
    UnderWay,
    NoTurn,
    /// There is no such question for independent opinions, or not any more.
    NoOpinions,
    /// Somebody who was asked has not ended yet.
    Awaited,
    /// This one has answered, or is not awaited any more.
    SeatEnded,
    /// The file holds a change that the user has not looked at.
    Unseen,
    /// The file is not the one that was shown.
    Changed,
    /// The seat has written nothing.
    NothingThere,
    /// The seat has written something, so its turn cannot be called off.
    Written,
    /// A line that the table keeps for its own headings.
    Reserved(String),
    File(FileError),
    /// What the program keeps about its tables could not be read or written.
    Kept(std::io::Error),
}

impl fmt::Display for TableError {
    /// Without a word of the table: this may stand in a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoProject => "the project is not known",
            Self::NoSession => "the session is not in this project",
            Self::NoTable => "there is no such table",
            Self::NotATable => "the file is not a table",
            Self::NotUtf8 => "the file is not UTF-8 text",
            Self::TooLarge => "the table is too large",
            Self::NoQuestion => "the question is missing",
            Self::NoName => "this cannot be the name of the owner",
            Self::Empty => "there is nothing to write",
            Self::FewSeats => "a table needs two seats",
            Self::ManySeats => "too many are asked at once",
            Self::Makers => "seats of several makers are not allowed in this project",
            Self::OtherKind => "the session is not of the kind that the seat names",
            Self::Closed => "the table is closed",
            Self::UnderWay => "a turn is under way",
            Self::NoTurn => "no turn is under way",
            Self::NoOpinions => "there is no such question",
            Self::Awaited => "an answer is still awaited",
            Self::SeatEnded => "nothing more is taken from this one",
            Self::Unseen => "the file holds a change that was not looked at",
            Self::Changed => "the file is not the one that was shown",
            Self::NothingThere => "the seat has written nothing",
            Self::Written => "the seat has written something",
            Self::Reserved(_) => "the text holds a heading of the table",
            Self::File(e) => return write!(f, "{e}"),
            Self::Kept(e) => return write!(f, "what is kept about the tables: {e}"),
        })
    }
}

impl std::error::Error for TableError {}

impl From<FileError> for TableError {
    fn from(e: FileError) -> Self {
        match e {
            FileError::Conflict { .. } => Self::Changed,
            FileError::NotFound | FileError::FolderGone => Self::NoTable,
            FileError::NotUtf8 => Self::NotUtf8,
            e => Self::File(e),
        }
    }
}
