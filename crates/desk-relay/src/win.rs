//! The calls into Windows. All `unsafe` code of the library is here.

use std::io::{Error, Result};
use std::net::SocketAddr;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, NO_ERROR, WAIT_TIMEOUT};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_CONNECTIONS,
};
use windows_sys::Win32::Networking::WinSock::AF_INET;
use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom,
};
use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};
use windows_sys::Win32::System::WindowsProgramming::DRIVE_REMOTE;

/// A process that is held: as long as it is, Windows gives its number to no other.
pub struct Process {
    handle: OwnedHandle,
    pub id: u32,
}

impl Process {
    pub fn hold(id: u32) -> Result<Self> {
        // SAFETY: only numbers go in; the handle is new and ours.
        let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, id) };
        if handle.is_null() {
            return Err(Error::last_os_error());
        }
        // SAFETY: the handle is open, and nobody else has it.
        Ok(Self { handle: unsafe { OwnedHandle::from_raw_handle(handle) }, id })
    }

    pub fn runs(&self) -> bool {
        // SAFETY: the handle is open as long as `self` lives.
        unsafe { WaitForSingleObject(self.handle.as_raw_handle(), 0) == WAIT_TIMEOUT }
    }
}

/// Whether a drive stands for a place on the network, as Windows has it written. Not tried
/// with a real drive on the network.
pub fn is_far(drive: char) -> bool {
    let root: Vec<u16> = format!("{drive}:\\\0").encode_utf16().collect();
    // SAFETY: the text ends with a zero.
    unsafe { GetDriveTypeW(root.as_ptr()) == DRIVE_REMOTE }
}

/// Which process has the other end of a connection between two ports of this computer: `other` is the
/// port there, `ours` is the port here. `None` when Windows does not say.
pub fn at_the_other_end(other: SocketAddr, ours: u16) -> Option<u32> {
    let mut size = 0_u32;
    let mut room: Vec<u32> = Vec::new();
    for _ in 0..8 {
        // SAFETY: the room is as large as the size says, and aligned for rows of four-byte numbers.
        let answer = unsafe {
            let to = if room.is_empty() { null_mut() } else { room.as_mut_ptr().cast() };
            let (family, what) = (u32::from(AF_INET), TCP_TABLE_OWNER_PID_CONNECTIONS);
            GetExtendedTcpTable(to, &raw mut size, 0, family, what, 0)
        };
        match answer {
            NO_ERROR if !room.is_empty() => return find(&room, other, ours),
            // It may have grown since it was asked for its size.
            NO_ERROR | ERROR_INSUFFICIENT_BUFFER => {
                room = vec![0; size as usize / 4 + 1024];
                size = (room.len() * 4) as u32;
            }
            _ => return None,
        }
    }
    None
}

fn find(table: &[u32], other: SocketAddr, ours: u16) -> Option<u32> {
    const ROW: usize = size_of::<MIB_TCPROW_OWNER_PID>() / 4;
    let SocketAddr::V4(other) = other else { return None };
    let (count, rows) = table.split_first()?;
    // In a row: the state, the address and the port here, the address and the port there, the process.
    // A port stands in the order of the net, in the lower half of its number.
    let port = |number: u32| u16::from_be(number as u16);
    let address = u32::from_ne_bytes(other.ip().octets());
    let here = u32::from_ne_bytes([127, 0, 0, 1]);
    let ends = (other.port(), ours);
    rows.as_chunks::<ROW>()
        .0
        .iter()
        .take(*count as usize)
        .find(|row| (row[1], row[3]) == (address, here) && (port(row[2]), port(row[4])) == ends)
        .map(|row| row[5])
}

/// A word of 64 letters that nobody can guess.
pub fn random_word() -> Result<String> {
    let mut bytes = [0_u8; 32];
    // SAFETY: the place is as long as the length says; without an algorithm, as the flag asks.
    let answer = unsafe {
        let length = bytes.len() as u32;
        BCryptGenRandom(null_mut(), bytes.as_mut_ptr(), length, BCRYPT_USE_SYSTEM_PREFERRED_RNG)
    };
    if answer != 0 {
        return Err(Error::other("Windows gave no random number"));
    }
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Writes zeros over a text that is not needed any more.
pub fn wipe(text: &mut str) {
    // SAFETY: zeros are a valid text, and each byte is inside it.
    for byte in unsafe { text.as_bytes_mut() } {
        // SAFETY: the reference is valid for a write, which the compiler does not leave out.
        unsafe { std::ptr::write_volatile(byte, 0) };
    }
}
