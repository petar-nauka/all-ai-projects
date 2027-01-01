//! Windows Hello beside the password: Windows signs one text of ours after a face, a finger or the
//! PIN, and what is made of the signature opens the key of the file. It is never the only way: Windows
//! can lose its key, and nothing promises that it signs the same way for ever.
use crate::SecretError;
use crate::aead::{self, digest, random};
use crate::digits::{bytes, digits};
use crate::hidden::Hidden;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fmt;

const PURPOSE: &[u8] = b"Project Desk, the key of the secrets under Windows Hello";

/// Who signs after he has shown himself. Each call may wait for him, so none is for the thread of a
/// window. A refusal is one of the troubles of [`SecretError`] that begin with `Hello`.
pub trait Signer: fmt::Debug + Send + Sync {
    /// Makes a key of its own with this name.
    fn make(&self, name: &str) -> Result<(), SecretError>;
    fn sign(&self, name: &str, text: &[u8]) -> Result<Vec<u8>, SecretError>;
    /// Lets the key go, if it is there.
    fn forget(&self, name: &str);
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct HelloLock {
    /// Of the key that Windows holds. It says nothing of him.
    pub(crate) name: String,
    /// What is signed: chosen by chance, once.
    text: String,
    /// The key of the file, closed.
    key: String,
    #[serde(flatten)]
    more: Map<String, Value>,
}

impl HelloLock {
    /// He is asked three times: for the key that is made, and for two signatures. When the two are not
    /// the same it would open nothing later, so it is not switched on.
    pub(crate) fn new(signer: &dyn Signer, key: &Hidden) -> Result<Self, SecretError> {
        let (mut own, mut text) = ([0; 16], [0; 32]);
        random(&mut own)?;
        random(&mut text)?;
        let name = format!("Project Desk secrets {}", digits(&own));
        signer.make(&name)?;
        let closed = closed(signer, &name, &text, key);
        let closed = closed.inspect_err(|_| signer.forget(&name))?;
        Ok(Self { name, text: digits(&text), key: digits(&closed), more: Map::new() })
    }

    pub(crate) fn open(&self, signer: &dyn Signer) -> Result<Hidden, SecretError> {
        let (Some(text), Some(closed)) = (bytes(&self.text), bytes(&self.key)) else {
            return Err(SecretError::Damaged);
        };
        let under = signed(signer, &self.name, &text)?;
        aead::open(&under, &closed, PURPOSE)?.ok_or(SecretError::HelloRefused(0))
    }
}

fn closed(
    signer: &dyn Signer,
    name: &str,
    text: &[u8],
    key: &Hidden,
) -> Result<Vec<u8>, SecretError> {
    let (one, two) = (signed(signer, name, text)?, signed(signer, name, text)?);
    let closed = aead::close(&one, key.bytes(), PURPOSE)?;
    let opened = aead::open(&two, &closed, PURPOSE)?;
    if opened.is_some_and(|opened| opened.bytes() == key.bytes()) {
        Ok(closed)
    } else {
        Err(SecretError::HelloUnfit)
    }
}

fn signed(signer: &dyn Signer, name: &str, text: &[u8]) -> Result<Hidden, SecretError> {
    let signature = Hidden::raw(signer.sign(name, text)?);
    if signature.bytes().is_empty() {
        return Err(SecretError::HelloRefused(0));
    }
    digest(signature.bytes())
}
