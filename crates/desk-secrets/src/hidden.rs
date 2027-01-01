use std::fmt;
use std::sync::atomic::{Ordering, compiler_fence};

/// A value in clear. It is not printed, not compared and not copied by accident, and its place in
/// memory is wiped when it is let go. What Windows, a page or another program made of it is not
/// reached by that.
pub struct Hidden(Vec<u8>);

impl Hidden {
    /// Takes the text over, so that no second copy of it stays. Give it a text that was made in one
    /// piece: one that grew has left its earlier pieces in memory.
    pub fn new(text: String) -> Self {
        Self(text.into_bytes())
    }

    /// `None` when it is no text; the bytes are wiped then too.
    pub(crate) fn from_bytes(bytes: Vec<u8>) -> Option<Self> {
        Self(bytes).if_text()
    }

    pub(crate) fn if_text(self) -> Option<Self> {
        std::str::from_utf8(&self.0).is_ok().then_some(self)
    }

    /// For a key, which is no text and never goes out of here.
    pub(crate) fn raw(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// The value itself. Who calls this answers for where it goes.
    pub fn expose(&self) -> &str {
        // Only text ever goes out.
        std::str::from_utf8(&self.0).unwrap_or_default()
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub(crate) fn bytes_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }

    /// What is cut off is wiped with the rest.
    pub(crate) fn cut(&mut self, long: usize) {
        self.0.truncate(long);
    }
}

impl fmt::Debug for Hidden {
    /// Not even its length.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Hidden(…)")
    }
}

impl Drop for Hidden {
    fn drop(&mut self) {
        // What lies behind the end too: a text that was longer once left something there.
        self.0.resize(self.0.capacity(), 0);
        wipe(&mut self.0);
    }
}

/// Writes zeros in a way that the compiler does not leave out.
pub(crate) fn wipe<T: Copy + Default>(place: &mut [T]) {
    for one in place {
        // SAFETY: the reference is valid for a write.
        unsafe { std::ptr::write_volatile(one, T::default()) };
    }
    compiler_fence(Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_not_printed() {
        let hidden = Hidden::new("example-shop-key-not-real".into());
        assert_eq!(format!("{hidden:?} {hidden:#?}"), "Hidden(…) Hidden(…)");
        assert_eq!(hidden.expose(), "example-shop-key-not-real");
    }

    #[test]
    fn what_is_no_text_is_no_value() {
        assert!(Hidden::from_bytes(vec![0xff, 0xfe]).is_none());
        assert_eq!(Hidden::from_bytes("ключ".into()).unwrap().expose(), "ключ");
    }

    #[test]
    fn wiping_leaves_zeros() {
        let mut bytes = *b"example";
        wipe(&mut bytes);
        assert_eq!(bytes, [0; 7]);
    }
}
