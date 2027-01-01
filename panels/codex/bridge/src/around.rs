//! What the host does around a start. What it is for is not known here.

use std::ffi::OsString;
use std::os::windows::io::BorrowedHandle;
use std::sync::Arc;
use std::time::Duration;

/// Whether a process belongs to what was started: the program itself, or anything that it started.
/// It keeps nothing running, and once the session is gone from here the answer is no.
pub type Holds = Box<dyn Fn(BorrowedHandle<'_>) -> bool + Send + Sync>;
/// The numbers of the processes that belong to it now, and the processor time of all that ever did.
/// Nothing once the session is gone from here, or when Windows gives no answer.
pub type Load = Box<dyn Fn() -> Option<(Vec<u32>, Duration)> + Send + Sync>;
/// It is dropped when the program has ended, in whatever way.
pub type Guard = Box<dyn Send>;
/// Called just after a start, with the number of the process. Dropped when nothing started.
pub type After = Box<dyn FnOnce(u32, Holds, Load) -> Guard + Send>;
/// Called just before a start, with the name of the place, the arguments of this start and its variables,
/// which it may change.
pub(crate) type Around =
    Arc<dyn Fn(&str, &[OsString], &mut Vec<(OsString, OsString)>) -> After + Send + Sync>;
