//! A project of Project Desk in one file: out, checked, and in again on another computer. See
//! README.md.

mod bring;
mod came;
mod carried;
mod check;
mod cipher;
mod common;
mod compare;
mod config;
/// Also for `desk-versions`.
#[doc(hidden)]
pub mod disk;
pub mod form;
mod git;
mod going;
mod kept;
mod lock;
mod look;
/// Also for `desk-versions`.
#[doc(hidden)]
pub mod names;
mod out;
mod place;
mod prepare;
mod records;
mod refused;
mod replaced;
mod texts;
mod wanted;
#[doc(hidden)]
pub mod zip;

pub use bring::{Brought, Change, Resumed, Rows, Write};
pub use came::{any_came, began_here, came, came_and_started};
pub use check::Parcel;
pub use cipher::Password;
pub use common::{Files, InCommon};
pub use compare::{Difference, Here, Since, Take, What};
pub use disk::{Disk, Room};
pub use look::{Choice, Count, Found};
pub use names::Goes;
pub use out::{Drafted, Save, Saved, Size, file_name, locked_file_name};
pub use records::Homes;
pub use refused::{Refused, size};
pub use replaced::remove_replaced_texts;
#[doc(hidden)]
pub use zip::SMALL;

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Begins the name of the folder in which new files wait in a project.
const STAGE: &str = ".desk-parcel-";

/// How far a work is, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub done: u64,
    pub all: u64,
}

/// Told now and then how far it is. `false` stops the work, and then nothing was changed.
pub type Go<'a> = &'a mut dyn FnMut(Step) -> bool;

/// The files of the projects of one computer.
pub struct Parcels {
    data: PathBuf,
    computer: String,
    program: String,
    disk: Box<dyn Disk>,
}

impl Parcels {
    /// `data` is the data folder of Project Desk, `computer` the name that Windows has for this
    /// computer, and `program` the version of Project Desk.
    pub fn new(data: &Path, computer: &str, program: &str) -> Self {
        let disk = Box::new(disk::Windows);
        Self { data: data.into(), computer: computer.into(), program: program.into(), disk }
    }

    /// The data folder.
    pub fn data(&self) -> &Path {
        &self.data
    }

    #[doc(hidden)]
    pub fn on(self, disk: Box<dyn Disk>) -> Self {
        Self { disk, ..self }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// In milliseconds since 1970.
fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_millis() as u64)
}
