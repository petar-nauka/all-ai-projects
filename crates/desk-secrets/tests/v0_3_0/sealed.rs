//! The two calls of Windows that encrypt for the user who is logged in (DPAPI).
use crate::SecretError;
use crate::error::refused;
use crate::hidden::wipe;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_INVALID_DATA, ERROR_INVALID_PARAMETER, ERROR_INVALID_PASSWORD,
    LocalFree, NTE_BAD_KEY_STATE,
};
use windows_sys::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};

fn blob(bytes: &[u8]) -> Result<CRYPT_INTEGER_BLOB, SecretError> {
    let long = u32::try_from(bytes.len()).map_err(|_| SecretError::LongValue)?;
    // Windows only reads what is given to it so.
    Ok(CRYPT_INTEGER_BLOB { cbData: long, pbData: bytes.as_ptr().cast_mut() })
}

/// What Windows gave back: copied out, wiped and freed.
fn taken(out: &CRYPT_INTEGER_BLOB) -> Vec<u8> {
    if out.pbData.is_null() {
        return Vec::new();
    }
    // SAFETY: Windows gave this many bytes at this place, and nobody else has them.
    unsafe {
        let bytes = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
        let mine = bytes.to_vec();
        wipe(bytes);
        LocalFree(out.pbData.cast());
        mine
    }
}

/// `purpose` is needed again to open it: what was made for one purpose does not open for another.
/// It is no password; it stands in this program for everybody to read.
pub(crate) fn seal(clear: &[u8], purpose: &str) -> Result<Vec<u8>, SecretError> {
    let (clear, purpose) = (blob(clear)?, blob(purpose.as_bytes())?);
    let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
    // SAFETY: both inputs live until the call returns, and `out` is freed in `taken`. No
    // description is given: it would stand in the result in clear.
    let done = unsafe {
        CryptProtectData(
            &clear,
            null(),
            &purpose,
            null(),
            null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
    };
    if done == 0 { Err(refused()) } else { Ok(taken(&out)) }
}

pub(crate) fn unseal(sealed: &[u8], purpose: &str) -> Result<Vec<u8>, SecretError> {
    let (sealed, purpose) = (blob(sealed)?, blob(purpose.as_bytes())?);
    let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
    // SAFETY: as above.
    let done = unsafe {
        CryptUnprotectData(
            &sealed,
            null_mut(),
            &purpose,
            null(),
            null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
    };
    if done != 0 {
        return Ok(taken(&out));
    }
    Err(match refused() {
        // The second for one that is empty.
        SecretError::Windows(ERROR_INVALID_DATA | ERROR_INVALID_PARAMETER) => SecretError::Damaged,
        // The key of the user that made it is not here, or does not open any more.
        SecretError::Windows(code)
            if code == NTE_BAD_KEY_STATE as u32
                || [ERROR_FILE_NOT_FOUND, ERROR_INVALID_PASSWORD].contains(&code) =>
        {
            SecretError::NotOpened
        }
        other => other,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLEAR: &[u8] = b"example-shop-key-not-real";

    #[test]
    fn it_comes_back_the_same_and_is_not_there_in_clear() {
        let sealed = seal(CLEAR, "a test").unwrap();
        assert!(!sealed.windows(CLEAR.len()).any(|w| w == CLEAR));
        assert_eq!(unseal(&sealed, "a test").unwrap(), CLEAR);
        assert_eq!(unseal(&seal(b"", "a test").unwrap(), "a test").unwrap(), b"");
    }

    #[test]
    fn another_purpose_does_not_open_it() {
        let sealed = seal(CLEAR, "a test").unwrap();
        assert!(matches!(unseal(&sealed, "another"), Err(SecretError::Damaged)));
    }

    #[test]
    fn one_changed_byte_is_noticed_wherever_it_is() {
        let sealed = seal(CLEAR, "a test").unwrap();
        for at in 0..sealed.len() {
            let mut other = sealed.clone();
            other[at] ^= 1;
            let opened = unseal(&other, "a test");
            // Windows does not look at each byte of its own beginning; what it opens is the same.
            assert!(opened.is_err() || opened.is_ok_and(|same| same == CLEAR), "byte {at}");
        }
        assert!(unseal(&sealed[..sealed.len() - 1], "a test").is_err());
        assert!(unseal(b"", "a test").is_err());
    }

    /// Made by another user or on another computer: the key that the beginning names is not here.
    #[test]
    fn a_key_that_is_not_here_is_told_from_damage() {
        let mut sealed = seal(CLEAR, "a test").unwrap();
        // The version (4 bytes), the provider (16), the version of the key (4), then its name.
        sealed[24..40].copy_from_slice(&[0x5a; 16]);
        let opened = unseal(&sealed, "a test");
        assert!(matches!(opened, Err(SecretError::NotOpened)), "{opened:?}");
    }
}
