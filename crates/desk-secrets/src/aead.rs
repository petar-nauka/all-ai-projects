//! AES-256-GCM, SHA-256 and the random numbers, all of Windows itself (CNG).
use crate::SecretError;
use crate::hidden::Hidden;
use std::ptr::{from_ref, null, null_mut};
use windows_sys::Win32::Foundation::{NTSTATUS, STATUS_AUTH_TAG_MISMATCH};
use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_AES_GCM_ALG_HANDLE, BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO,
    BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO_VERSION, BCRYPT_KEY_HANDLE, BCRYPT_SHA256_ALG_HANDLE,
    BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptDecrypt, BCryptDestroyKey, BCryptEncrypt,
    BCryptGenRandom, BCryptGenerateSymmetricKey, BCryptHash,
};

/// The length of a key, in bytes.
pub(crate) const KEY: usize = 32;
/// Another one for each closing. It stands before the rest, in clear.
const NONCE: usize = 12;
const TAG: usize = 16;

pub(crate) fn random(place: &mut [u8]) -> Result<(), SecretError> {
    let long = length(place)?;
    // SAFETY: the place is ours and has this length.
    said(unsafe {
        BCryptGenRandom(null_mut(), place.as_mut_ptr(), long, BCRYPT_USE_SYSTEM_PREFERRED_RNG)
    })
}

/// SHA-256: a key out of something longer that nobody can guess. Not for a password.
pub(crate) fn digest(bytes: &[u8]) -> Result<Hidden, SecretError> {
    let long = length(bytes)?;
    let mut key = Hidden::raw(vec![0; KEY]);
    // SAFETY: both places have the lengths that are given.
    said(unsafe {
        BCryptHash(
            BCRYPT_SHA256_ALG_HANDLE,
            null(),
            0,
            bytes.as_ptr(),
            long,
            key.bytes_mut().as_mut_ptr(),
            KEY as u32,
        )
    })?;
    Ok(key)
}

/// Encrypts. `bound` is not in the result, and the same is needed again to open it.
pub(crate) fn close(key: &Hidden, clear: &[u8], bound: &[u8]) -> Result<Vec<u8>, SecretError> {
    let key = Key::new(key)?;
    let long = length(clear)?;
    let mut out = vec![0; NONCE + TAG + clear.len()];
    let (nonce, rest) = out.split_at_mut(NONCE);
    let (tag, closed) = rest.split_at_mut(TAG);
    random(nonce)?;
    let mode = mode(nonce, tag, bound)?;
    let mut written = 0;
    // SAFETY: all that `mode` names lives until the call returns, and `closed` is as long as `clear`.
    said(unsafe {
        BCryptEncrypt(
            key.0,
            clear.as_ptr(),
            long,
            from_ref(&mode).cast(),
            null_mut(),
            0,
            closed.as_mut_ptr(),
            long,
            &mut written,
            0,
        )
    })?;
    Ok(out)
}

/// `None` when the key is another one, or anything was changed.
pub(crate) fn open(
    key: &Hidden,
    closed: &[u8],
    bound: &[u8],
) -> Result<Option<Hidden>, SecretError> {
    let Some((nonce, rest)) = closed.split_at_checked(NONCE) else { return Ok(None) };
    let Some((tag, closed)) = rest.split_at_checked(TAG) else { return Ok(None) };
    let key = Key::new(key)?;
    let long = length(closed)?;
    let (mut nonce, mut tag) = (nonce.to_vec(), tag.to_vec());
    let mode = mode(&mut nonce, &mut tag, bound)?;
    // Wiped when it is let go, also after a refusal.
    let mut clear = Hidden::raw(vec![0; closed.len()]);
    let mut written = 0;
    // SAFETY: as above.
    let status = unsafe {
        BCryptDecrypt(
            key.0,
            closed.as_ptr(),
            long,
            from_ref(&mode).cast(),
            null_mut(),
            0,
            clear.bytes_mut().as_mut_ptr(),
            long,
            &mut written,
            0,
        )
    };
    if status == STATUS_AUTH_TAG_MISMATCH {
        return Ok(None);
    }
    said(status)?;
    Ok(Some(clear))
}

struct Key(BCRYPT_KEY_HANDLE);

impl Key {
    fn new(key: &Hidden) -> Result<Self, SecretError> {
        let long = length(key.bytes())?;
        let mut handle = null_mut();
        // SAFETY: Windows copies the key, and makes the place for it by itself.
        said(unsafe {
            BCryptGenerateSymmetricKey(
                BCRYPT_AES_GCM_ALG_HANDLE,
                &mut handle,
                null_mut(),
                0,
                key.bytes().as_ptr(),
                long,
                0,
            )
        })?;
        Ok(Self(handle))
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: it was given by Windows and is let go once.
        unsafe { BCryptDestroyKey(self.0) };
    }
}

/// It holds places and no lifetimes: what is given here must live as long as it.
fn mode(
    nonce: &mut [u8],
    tag: &mut [u8],
    bound: &[u8],
) -> Result<BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO, SecretError> {
    Ok(BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO {
        cbSize: size_of::<BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO>() as u32,
        dwInfoVersion: BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO_VERSION,
        pbNonce: nonce.as_mut_ptr(),
        cbNonce: length(nonce)?,
        // Windows only reads it.
        pbAuthData: bound.as_ptr().cast_mut(),
        cbAuthData: length(bound)?,
        pbTag: tag.as_mut_ptr(),
        cbTag: length(tag)?,
        ..Default::default()
    })
}

fn length(bytes: &[u8]) -> Result<u32, SecretError> {
    u32::try_from(bytes.len()).map_err(|_| SecretError::LongValue)
}

fn said(status: NTSTATUS) -> Result<(), SecretError> {
    if status < 0 { Err(SecretError::Windows(status as u32)) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::digits::{bytes, digits};

    const CLEAR: &[u8] = b"example-shop-key-not-real";

    fn key(byte: u8) -> Hidden {
        Hidden::raw(vec![byte; KEY])
    }

    /// The first example of FIPS 180-4.
    #[test]
    fn the_digest_is_the_one_that_others_make() {
        let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(digits(digest(b"abc").unwrap().bytes()), expected);
    }

    /// The cipher is the one that others mean by this name: test case 16 of the paper on GCM by
    /// McGrew and Viega.
    #[test]
    fn it_opens_what_others_have_closed() {
        let half = "feffe9928665731c6d6a8f9467308308";
        let key = Hidden::raw(bytes(&half.repeat(2)).unwrap());
        let closed = [
            "cafebabefacedbaddecaf888",
            "76fc6ece0f4e1768cddf8853bb2d551b",
            "522dc1f099567d07f47f37a32a84427d643a8cdcbfe5c0c97598a2bd2555d1aa",
            "8cb08e48590dbb3da7b08b1056828838c5f61e6393ba7a0abcc9f662",
        ]
        .concat();
        let bound = bytes("feedfacedeadbeeffeedfacedeadbeefabaddad2").unwrap();
        let clear = open(&key, &bytes(&closed).unwrap(), &bound).unwrap().unwrap();
        let expected = [
            "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a72",
            "1c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ]
        .concat();
        assert_eq!(digits(clear.bytes()), expected);
    }

    #[test]
    fn it_comes_back_the_same_and_is_closed_otherwise_each_time() {
        let (one, two) =
            (close(&key(1), CLEAR, b"a").unwrap(), close(&key(1), CLEAR, b"a").unwrap());
        assert!(one != two && one[..NONCE] != two[..NONCE]);
        assert!(!one.windows(CLEAR.len()).any(|w| w == CLEAR));
        for closed in [one, two] {
            assert_eq!(open(&key(1), &closed, b"a").unwrap().unwrap().bytes(), CLEAR);
        }
    }

    #[test]
    fn another_key_another_word_or_one_changed_byte_do_not_open_it() {
        let closed = close(&key(1), CLEAR, b"a").unwrap();
        assert!(open(&key(2), &closed, b"a").unwrap().is_none());
        assert!(open(&key(1), &closed, b"b").unwrap().is_none());
        for at in 0..closed.len() {
            let mut other = closed.clone();
            other[at] ^= 1;
            assert!(open(&key(1), &other, b"a").unwrap().is_none(), "byte {at}");
            assert!(open(&key(1), &closed[..at], b"a").unwrap().is_none(), "cut at {at}");
        }
    }
}
