//! Who listens on a port of this computer. A key for `http` here has no certificate that says to whom it goes: a
//! second program can take the same port on another of the four addresses and get what was meant for the first.
use crate::win::{self, Process};
use desk_web::Address;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};

/// The one program that listens there.
pub(crate) struct Owner {
    pub who: Who,
    /// Under which address it is reached.
    pub at: IpAddr,
}

pub(crate) enum Who {
    /// Held open, so that its number is not given to another one meanwhile.
    Program(Process, PathBuf),
    /// Its name. Of a service Windows shows neither the process nor the file to a usual user.
    Service(String),
}

impl Who {
    /// By what it is known the next time. No path of a file can be the same as a service.
    pub fn kept(&self) -> PathBuf {
        match self {
            Self::Program(_, file) => file.clone(),
            Self::Service(name) => format!("{SERVICE}{name}").into(),
        }
    }
}

const SERVICE: &str = "service:";

/// The name of the service, when that is what was kept.
pub(crate) fn service(kept: &Path) -> Option<&str> {
    kept.to_str()?.strip_prefix(SERVICE)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NoOwner {
    Nobody,
    /// The names of their files. Which one gets a request is decided by Windows and by who came later.
    Several(String),
    /// Windows does not say who it is.
    Unknown,
}

/// Whom a request to this address of this computer can reach. Docker Desktop listens with two programs, and the
/// second one only on `::1`: with `127.0.0.1` in the address it is not in the way. A second look after the process is
/// known: its number could have been that of one that has just ended.
pub(crate) fn owner(address: &Address) -> Result<Owner, NoOwner> {
    let port = address.port_here().ok_or(NoOwner::Unknown)?;
    let look = || -> Result<Vec<win::Listener>, NoOwner> {
        let all = win::listeners(port).map_err(|_| NoOwner::Unknown)?;
        Ok(all.into_iter().filter(|one| address.reaches(one.address)).collect())
    };
    let all = look()?;
    let mut processes: Vec<u32> = all.iter().map(|one| one.process).collect();
    processes.sort_unstable();
    processes.dedup();
    let [number] = processes[..] else {
        let names =
            processes.iter().map(|number| match Process::open(*number).and_then(|p| p.file()) {
                Ok(file) => file.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                Err(_) => number.to_string(),
            });
        let names = names.collect::<Vec<_>>().join(", ");
        return Err(if names.is_empty() { NoOwner::Nobody } else { NoOwner::Several(names) });
    };
    let who = match Process::open(number).and_then(|own| own.file().map(|file| (own, file))) {
        Ok((process, file)) => Who::Program(process, file),
        Err(_) => match win::service_of(number) {
            Ok(Some(name)) => Who::Service(name),
            _ => return Err(NoOwner::Unknown),
        },
    };
    let is_there = match &who {
        Who::Program(process, _) => process.is_running(),
        Who::Service(name) => win::service_of(number).ok().flatten().as_ref() == Some(name),
    };
    if !is_there || look()? != all {
        return Err(NoOwner::Unknown);
    }
    let at = if all.iter().any(|one| one.address.is_ipv4()) {
        Ipv4Addr::LOCALHOST.into()
    } else {
        Ipv6Addr::LOCALHOST.into()
    };
    Ok(Owner { who, at })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn at(host: &str, port: u16) -> Result<Owner, NoOwner> {
        owner(&Address::of(&format!("http://{host}:{port}/")).unwrap())
    }

    fn number(one: Owner) -> u32 {
        match one.who {
            Who::Program(process, _) => process.number(),
            Who::Service(name) => panic!("{name}"),
        }
    }

    /// Every Windows has this one on this port. Nothing is asked of it; only Windows is asked who it is.
    #[test]
    fn a_service_is_known_by_its_name() {
        let one = at("127.0.0.1", 135).unwrap_or_else(|why| panic!("{why:?}"));
        let kept = one.who.kept();
        assert!(service(&kept).unwrap().split(", ").any(|name| name == "RpcSs"), "{kept:?}");
        assert_eq!(service(&std::env::current_exe().unwrap()), None);
        // Windows itself, and me: neither is a service.
        for own in [0, 4, std::process::id()] {
            assert_eq!(win::service_of(own).unwrap(), None);
        }
    }

    #[test]
    fn only_who_can_get_the_request_counts() {
        let first = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = first.local_addr().unwrap().port();
        let _second = TcpListener::bind(("::1", port)).unwrap();
        let reached =
            |host: &str| at(host, port).map(|one| one.at).map_err(|why| format!("{why:?}"));
        assert_eq!(reached("127.0.0.1"), Ok(Ipv4Addr::LOCALHOST.into()));
        assert_eq!(reached("[::1]"), Ok(Ipv6Addr::LOCALHOST.into()));
        drop(first);
        assert_eq!(at("127.0.0.1", port).err(), Some(NoOwner::Nobody));
        assert_eq!(reached("localhost"), Ok(Ipv6Addr::LOCALHOST.into()));
    }

    #[test]
    fn one_process_on_several_addresses_is_one() {
        let first = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = first.local_addr().unwrap().port();
        let me = std::env::current_exe().unwrap();
        let one = at("localhost", port).unwrap_or_else(|why| panic!("{why:?}"));
        assert_eq!(one.at, Ipv4Addr::LOCALHOST);
        assert!(one.who.kept().to_string_lossy().eq_ignore_ascii_case(&me.to_string_lossy()));
        assert_eq!(number(one), std::process::id());
        let _second = TcpListener::bind(("::1", port)).unwrap();
        assert_eq!(at("localhost", port).ok().map(number), Some(std::process::id()));
        drop(first);
        assert_eq!(at("localhost", port).ok().map(|one| one.at), Some(Ipv6Addr::LOCALHOST.into()));
        drop(_second);
        assert_eq!(at("localhost", port).err(), Some(NoOwner::Nobody));
    }
}
