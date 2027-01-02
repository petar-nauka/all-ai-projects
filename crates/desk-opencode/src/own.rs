//! The copy of OpenCode that the host fetches when its user asks for it: exactly the version that was tried,
//! by its sums, which stand here. It lies in our data, so an update of the user's own OpenCode changes
//! nothing. A command that was allowed can change files there, so the copy is compared at each start.

use crate::error::Error;
use crate::session::CHECKED_VERSION;
use crate::win;
use desk_web::{End, Patience, Request, Server};
use flate2::read::GzDecoder;
use sha2::{Digest, Sha256, Sha512};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

/// A version by its sums. `packed` is the file of the registry, the rest is the program in it.
pub struct Tried {
    pub version: &'static str,
    pub path: &'static str,
    pub packed: u64,
    pub packed_sha_512: &'static str,
    pub length: u64,
    pub sha_256: &'static str,
}

/// The size and the first sum are those of the registry, read on 2027-01-01; the second sum was taken from the
/// program in that very file. They change with [`CHECKED_VERSION`] and with the place of ripgrep in
/// `search.rs`.
pub const TRIED: Tried = Tried {
    version: CHECKED_VERSION,
    path: "/@opencode/cli-windows-x64/-/cli-windows-x64-2.6.7.tgz",
    packed: 131_326_699,
    packed_sha_512: "19cc94ee3fb843c4965f7ba79beff5e5b864a767bcdb33020b3bdd1a61b9ccacdef0ea2a141e140ee12502d403c0b5443decd14ce775913b30e641b393242c16",
    length: 273_401_224,
    sha_256: "0cdf1fac4df2697fee155a193063796b4c5fa95ab52afa68599c948c88f3482e",
};

/// In the data of OpenCode. Whatever is started from there has to be the version that was tried.
const OWN: &str = "own";
const COMING: &str = "coming";
const PROGRAM: &str = "opencode.exe";
const INSIDE: &[u8] = b"package/bin/opencode.exe";
/// The others may read and start the file while it is open here, and not write, rename or remove it.
const SHARE_READ: u32 = 1;
const PATIENCE: Patience =
    Patience { step: Duration::from_secs(30), all: Duration::from_secs(60 * 60) };

/// Why there is no copy. What was there before is then still there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotFetched {
    Stopped,
    /// No connection, or the registry does not have it.
    NotReached,
    /// It is not the file that was tried. Nothing of it is kept.
    AnotherFile,
    /// The copy from before is at work.
    InUse,
    Disk,
}

impl From<io::Error> for NotFetched {
    fn from(_: io::Error) -> Self {
        Self::Disk
    }
}

/// The registry of npm.
pub fn registry() -> Server {
    Server::Web("registry.npmjs.org")
}

/// The folder for `PATH` in which the copy lies.
pub fn folder(data: &Path) -> PathBuf {
    data.join(OWN).join(TRIED.version)
}

/// By its length alone: at a start it is compared whole.
pub fn is_there(data: &Path) -> bool {
    fs::metadata(folder(data).join(PROGRAM)).is_ok_and(|m| m.is_file() && m.len() == TRIED.length)
}

/// What a fetch that was cut off has left. Not while one goes on.
pub fn clear(data: &Path) {
    let _ = fs::remove_dir_all(data.join(OWN).join(COMING));
}

pub fn remove(data: &Path) -> Result<(), NotFetched> {
    remove_folder(&folder(data))
}

fn remove_folder(folder: &Path) -> Result<(), NotFetched> {
    // The program first: while it runs it cannot be removed, and then nothing else is.
    let gone = |done: io::Result<()>| match done {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(NotFetched::InUse),
        _ => Ok(()),
    };
    gone(fs::remove_file(folder.join(PROGRAM)))?;
    gone(fs::remove_dir_all(folder))
}

/// Fetches it and puts it in its place. One at a time. `stop` is asked while it comes; `told` hears how many
/// bytes have come. Never call it on the thread of a window.
pub fn fetch(
    server: Server,
    data: &Path,
    stop: &dyn Fn() -> bool,
    told: &dyn Fn(u64),
) -> Result<(), NotFetched> {
    fetch_that(&TRIED, server, data, stop, told)
}

/// For the tests, which have a small one of their own.
#[doc(hidden)]
pub fn fetch_that(
    tried: &Tried,
    server: Server,
    data: &Path,
    stop: &dyn Fn() -> bool,
    told: &dyn Fn(u64),
) -> Result<(), NotFetched> {
    clear(data);
    let coming = data.join(OWN).join(COMING);
    fs::create_dir_all(&coming)?;
    let done = bring(tried, server, &coming, stop, told).and_then(|new| {
        let place = data.join(OWN).join(tried.version);
        remove_folder(&place)?;
        // A scanner can hold what has just been written.
        for _ in 0..40 {
            if fs::rename(&new, &place).is_ok() {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(250));
        }
        Err(NotFetched::Disk)
    });
    clear(data);
    done
}

/// The folder with the program alone, closed for others.
fn bring(
    tried: &Tried,
    server: Server,
    coming: &Path,
    stop: &dyn Fn() -> bool,
    told: &dyn Fn(u64),
) -> Result<PathBuf, NotFetched> {
    // Nobody else writes in it from here to the end, so what is compared is what is unpacked.
    let mut packed = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .share_mode(SHARE_READ)
        .open(coming.join("package.tgz"))?;
    let (mut got, mut sum, mut wrong) = (0, Sha512::new(), None);
    let request = Request {
        // It says nothing of the user.
        name: "desktop-client",
        path: tried.path,
        headers: &[],
        key: None,
        body: None,
    };
    let answer = desk_web::ask(server, &request, PATIENCE, stop, &mut |status, piece| {
        got += piece.len() as u64;
        wrong = if status != 200 {
            Some(NotFetched::NotReached)
        } else if got > tried.packed {
            Some(NotFetched::AnotherFile)
        } else {
            packed.write_all(piece).err().map(Into::into)
        };
        sum.update(piece);
        told(got);
        wrong.is_none()
    });
    if let Some(wrong) = wrong {
        return Err(wrong);
    }
    match answer.end {
        End::Stopped => return Err(NotFetched::Stopped),
        End::Whole if answer.status == Some(200) => {}
        _ => return Err(NotFetched::NotReached),
    }
    if got != tried.packed || hex(&sum.finalize()) != tried.packed_sha_512 {
        return Err(NotFetched::AnotherFile);
    }
    packed.seek(SeekFrom::Start(0))?;
    let new = coming.join("new");
    fs::create_dir(&new)?;
    unpack(tried, &packed, &new.join(PROGRAM))?;
    win::close_folder(&new)?;
    Ok(new)
}

fn hex(sum: &[u8]) -> String {
    sum.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A package of npm is a `tar`: before each file 512 bytes with its name and its length, and after it zeros up to
/// the next 512. Only the program is taken, under a name of ours.
fn unpack(tried: &Tried, packed: &File, to: &Path) -> Result<(), NotFetched> {
    const BLOCK: u64 = 512;
    let mut all = GzDecoder::new(BufReader::new(packed));
    loop {
        let mut head = [0_u8; BLOCK as usize];
        all.read_exact(&mut head).map_err(|_| NotFetched::AnotherFile)?;
        let text = |from: usize, to: usize| {
            head[from..to].split(|byte| matches!(byte, 0 | b' ')).next().unwrap_or_default()
        };
        let length = std::str::from_utf8(text(124, 136)).ok();
        let length = length.and_then(|digits| u64::from_str_radix(digits, 8).ok());
        // Two empty blocks end it, and they have no length.
        let length = length.ok_or(NotFetched::AnotherFile)?;
        if text(0, 100) != INSIDE {
            let over = length.next_multiple_of(BLOCK);
            io::copy(&mut all.by_ref().take(over), &mut io::sink())?;
            continue;
        }
        let mut file = OpenOptions::new().write(true).create_new(true).open(to)?;
        let (mut sum, mut left) = (Sha256::new(), length);
        let mut piece = vec![0; 256 * 1024];
        while left > 0 {
            let most = piece.len().min(usize::try_from(left).unwrap_or(usize::MAX));
            all.read_exact(&mut piece[..most]).map_err(|_| NotFetched::AnotherFile)?;
            sum.update(&piece[..most]);
            file.write_all(&piece[..most])?;
            left -= most as u64;
        }
        file.sync_all()?;
        let same = length == tried.length && hex(&sum.finalize()) == tried.sha_256;
        return if same { Ok(()) } else { Err(NotFetched::AnotherFile) };
    }
}

/// Before a start. Nothing for a program that lies elsewhere, such as the user's own. What lies in our folder
/// has to be the version that was tried, alone there; while the answer lives nobody can change it.
pub(crate) fn hold(program: &Path, data: &Path) -> Result<Option<File>, Error> {
    hold_that(&TRIED, program, data)
}

fn hold_that(tried: &Tried, program: &Path, data: &Path) -> Result<Option<File>, Error> {
    let (Ok(all), real) = (data.join(OWN).canonicalize(), program.canonicalize()?) else {
        return Ok(None);
    };
    if !real.starts_with(&all) {
        return Ok(None);
    }
    let place = all.join(tried.version);
    let mut file = OpenOptions::new().read(true).share_mode(SHARE_READ).open(&real)?;
    // Windows would load a library that lies beside it.
    let alone = real == place.join(PROGRAM) && fs::read_dir(&place)?.count() == 1;
    let (mut sum, mut piece) = (Sha256::new(), vec![0; 1024 * 1024]);
    if alone {
        loop {
            match file.read(&mut piece)? {
                0 => break,
                count => sum.update(&piece[..count]),
            }
        }
    }
    let same = alone && hex(&sum.finalize()) == tried.sha_256;
    if same { Ok(Some(file)) } else { Err(Error::Changed) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};
    use std::cell::Cell;
    use std::net::TcpListener;

    const WORDS: &[u8] = b"a program, made up";

    fn part(name: &str, what: &[u8]) -> Vec<u8> {
        let mut all = vec![0; 512];
        all[..name.len()].copy_from_slice(name.as_bytes());
        all[124..136].copy_from_slice(format!("{:011o}\0", what.len()).as_bytes());
        all.extend(what);
        all.resize(all.len().next_multiple_of(512), 0);
        all
    }

    fn package(program: &[u8]) -> Vec<u8> {
        let mut gz = GzEncoder::new(vec![], Compression::fast());
        let parts = [part("package/bin/", b""), part("package/package.json", b"{}")];
        gz.write_all(&parts.concat()).unwrap();
        gz.write_all(&part("package/bin/opencode.exe", program)).unwrap();
        gz.write_all(&[0; 1024]).unwrap();
        gz.finish().unwrap()
    }

    fn leak(text: String) -> &'static str {
        text.leak()
    }

    fn tried(packed: &[u8], program: &[u8]) -> Tried {
        Tried {
            version: "1.2.3",
            path: "/a/package.tgz",
            packed: packed.len() as u64,
            packed_sha_512: leak(hex(&Sha512::digest(packed))),
            length: program.len() as u64,
            sha_256: leak(hex(&Sha256::digest(program))),
        }
    }

    /// Answers once: so long it says that it is, and this much it gives.
    fn serves(status: &str, length: usize, body: &[u8]) -> Server {
        let here = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = here.local_addr().unwrap().port();
        let head = format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\n\r\n");
        let all = [head.as_bytes(), body].concat();
        thread::spawn(move || {
            let (mut one, _) = here.accept().unwrap();
            let mut asked = [0; 4096];
            let count = one.read(&mut asked).unwrap();
            assert!(asked[..count].starts_with(b"GET /a/package.tgz HTTP/1.1\r\n"));
            let _ = one.write_all(&all);
        });
        Server::Here(port)
    }

    fn names(folder: &Path) -> Vec<String> {
        let all = fs::read_dir(folder).unwrap();
        all.map(|one| one.unwrap().file_name().into_string().unwrap()).collect()
    }

    /// With the copy in its place.
    fn fetched() -> (tempfile::TempDir, Tried, PathBuf) {
        let (data, packed) = (tempfile::tempdir().unwrap(), package(WORDS));
        let (tried, last) = (tried(&packed, WORDS), Cell::new(0));
        let server = serves("200 OK", packed.len(), &packed);
        fetch_that(&tried, server, data.path(), &|| false, &|got| last.set(got)).unwrap();
        assert_eq!(last.get(), tried.packed);
        assert_eq!(names(&data.path().join(OWN)), ["1.2.3"]);
        let program = data.path().join(OWN).join("1.2.3").join(PROGRAM);
        (data, tried, program)
    }

    #[test]
    fn the_copy_lies_alone_and_is_held_while_it_runs() {
        let (data, tried, program) = fetched();
        let place = program.parent().unwrap();
        assert_eq!(
            (fs::read(&program).unwrap(), names(place)),
            (WORDS.into(), vec![PROGRAM.into()])
        );
        assert!(fs::write(place.join("version.dll"), "x").is_err(), "nothing is put beside it");
        let held = hold_that(&tried, &program, data.path()).unwrap();
        assert!(held.is_some() && remove_folder(place) == Err(NotFetched::InUse));
        assert!(program.is_file());
        drop(held);
        remove_folder(place).unwrap();
        assert!(!place.exists());
    }

    #[test]
    fn one_changed_byte_or_a_file_beside_it_does_not_start() {
        let (data, tried, program) = fetched();
        let place = program.parent().unwrap();
        // As a command could do it: the folder is made anew.
        let anew = |words: &[u8]| {
            fs::remove_dir_all(place).unwrap();
            fs::create_dir(place).unwrap();
            fs::write(&program, words).unwrap();
        };
        let is_changed = || matches!(hold_that(&tried, &program, data.path()), Err(Error::Changed));
        anew(WORDS);
        assert!(!is_changed());
        fs::write(place.join("version.dll"), "x").unwrap();
        assert!(is_changed());
        anew(b"a program, made uP");
        assert!(is_changed());
        // Also another name in our folder.
        anew(WORDS);
        let other = data.path().join(OWN).join("x.exe");
        fs::write(&other, WORDS).unwrap();
        assert!(matches!(hold_that(&tried, &other, data.path()), Err(Error::Changed)));
    }

    #[test]
    fn a_program_from_elsewhere_is_not_ours_to_compare() {
        let (data, tried, _) = fetched();
        let own = data.path().join("opencode.exe");
        fs::write(&own, "another version").unwrap();
        assert!(hold_that(&tried, &own, data.path()).unwrap().is_none());
    }

    #[test]
    fn what_is_cut_off_or_another_file_is_not_taken() {
        let data = tempfile::tempdir().unwrap();
        let (good, other) = (package(WORDS), package(b"a program, made uP"));
        let of_good = tried(&good, WORDS);
        let fails = |tried: &Tried, server| {
            let why = fetch_that(tried, server, data.path(), &|| false, &|_| ()).unwrap_err();
            assert!(names(&data.path().join(OWN)).is_empty(), "{why:?}");
            why
        };
        let cut = serves("200 OK", good.len(), &good[..good.len() - 7]);
        assert_eq!(fails(&of_good, cut), NotFetched::NotReached);
        let short = serves("200 OK", good.len() - 7, &good[..good.len() - 7]);
        assert_eq!(fails(&of_good, short), NotFetched::AnotherFile);
        let changed = serves("200 OK", other.len(), &other);
        assert_eq!(fails(&of_good, changed), NotFetched::AnotherFile);
        let longer = [&good[..], b"x"].concat();
        assert_eq!(
            fails(&of_good, serves("200 OK", longer.len(), &longer)),
            NotFetched::AnotherFile
        );
        assert_eq!(fails(&of_good, serves("404 Not Found", 2, b"no")), NotFetched::NotReached);
        // The package is the one that was named, and the program in it is not.
        let inside = Tried { sha_256: of_good.sha_256, ..tried(&other, WORDS) };
        assert_eq!(fails(&inside, serves("200 OK", other.len(), &other)), NotFetched::AnotherFile);
    }

    #[test]
    fn a_stop_leaves_nothing_and_keeps_the_copy_from_before() {
        let (data, tried, program) = fetched();
        let server = serves("200 OK", tried.packed as usize, b"x");
        let why = fetch_that(&tried, server, data.path(), &|| true, &|_| ());
        assert_eq!(why, Err(NotFetched::Stopped));
        assert!(program.is_file() && names(&data.path().join(OWN)) == ["1.2.3"]);
    }

    #[test]
    fn the_sums_are_of_the_checked_version() {
        assert!(TRIED.path.ends_with(&format!("-{CHECKED_VERSION}.tgz")));
        assert_eq!((TRIED.packed_sha_512.len(), TRIED.sha_256.len()), (128, 64));
    }
}
