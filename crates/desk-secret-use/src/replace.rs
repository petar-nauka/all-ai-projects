//! Takes the values out of what a command prints, in whatever pieces it comes.
//!
//! Each value is known in several forms. A run of signs that stands in a form is replaced when it
//! is long enough: half of the form, but never under 8 signs and never over 16. Only what may still
//! become such a run is held back.
use desk_secrets::Hidden;
use std::sync::Arc;
use std::sync::atomic::{Ordering, compiler_fence};

/// A shorter value is refused: to replace it would spoil the text and tell the value.
pub(crate) const SHORTEST: usize = 8;
const LONGEST_RUN: usize = 16;
/// So many bytes may stand between two signs of a value and still be skipped.
const LONGEST_HELD: usize = 64 * 1024;

/// Something whose place in memory is wiped when it is let go.
pub(crate) struct Wiped<T: Copy + Default = u8>(pub Vec<T>);

impl<T: Copy + Default> Drop for Wiped<T> {
    fn drop(&mut self) {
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

/// Long enough to be found in a text without spoiling it.
pub(crate) fn is_long_enough(value: &str) -> bool {
    value.chars().filter(|c| !c.is_whitespace()).count() >= SHORTEST
}

struct Form {
    /// As it is compared: small letters, nothing that is skipped.
    text: Wiped,
    /// So many signs in a row are replaced.
    run: usize,
    /// Where each run of `text` begins, in the order of the runs.
    sorted: Vec<u32>,
    /// Whose form it is, from 1.
    secret: u8,
}

impl Form {
    fn new(text: Wiped, secret: u8) -> Option<Self> {
        let run = text.0.len().div_ceil(2).clamp(SHORTEST, LONGEST_RUN);
        let last = text.0.len().checked_sub(run)?;
        let mut sorted: Vec<u32> = (0..=last as u32).collect();
        sorted.sort_unstable_by_key(|&at| &text.0[at as usize..][..run]);
        Some(Self { text, run, sorted, secret })
    }

    /// Whether a run begins with these signs. All of a run is a beginning too.
    fn begins(&self, signs: &[u8]) -> bool {
        let at = |place: u32| &self.text.0[place as usize..][..signs.len()];
        let first = self.sorted.partition_point(|&place| at(place) < signs);
        self.sorted.get(first).is_some_and(|&place| at(place) == signs)
    }
}

/// The values of one command in all their forms.
pub(crate) struct Forms {
    list: Vec<Form>,
    /// What is written in the place of each.
    marks: Vec<String>,
    /// One bit for the last four signs of each run, so that most text costs one look.
    ends: Vec<u64>,
}

impl Forms {
    /// `secrets`: the name that is shown, and the value.
    pub fn of<'a>(secrets: impl IntoIterator<Item = (&'a str, &'a Hidden)>) -> Self {
        let mut all = Self { list: Vec::new(), marks: Vec::new(), ends: vec![0; 1024] };
        for (name, value) in secrets.into_iter().take(u8::MAX as usize) {
            all.marks.push(format!("[{name}]"));
            let mut known: Vec<Wiped> = Vec::new();
            for form in forms(value.expose()) {
                let form = Wiped(form.0.iter().filter_map(|&b| compared(b)).collect());
                if !known.iter().any(|k| k.0 == form.0) {
                    known.push(form);
                }
            }
            all.list.extend(known.into_iter().filter_map(|t| Form::new(t, all.marks.len() as u8)));
        }
        for form in &all.list {
            for end in form.text.0[form.run - 4..].windows(4) {
                let (word, bit) = place([end[0], end[1], end[2], end[3]]);
                all.ends[word] |= bit;
            }
        }
        all
    }

    /// A text that came whole.
    pub fn clean(self: &Arc<Self>, text: &str) -> String {
        let (mut cleaner, mut out) = (Cleaner::new(self.clone()), Vec::new());
        cleaner.put(text.as_bytes(), &mut out);
        cleaner.finish(&mut out);
        String::from_utf8_lossy(&out).into_owned()
    }

    fn may_end(&self, signs: &[u8]) -> bool {
        signs.last_chunk().is_some_and(|end| {
            let (word, bit) = place(*end);
            self.ends[word] & bit != 0
        })
    }
}

/// One of 65,536 bits. Two ends can have the same one: then the look that follows says no.
fn place(end: [u8; 4]) -> (usize, u64) {
    let number = u32::from_le_bytes(end).wrapping_mul(0x9e37_79b1) >> 16;
    (number as usize / 64, 1 << (number % 64))
}

/// Capital and small letters are the same. `None` for what may stand between two signs: spaces,
/// line ends, and the zeros of a text of Windows.
fn compared(byte: u8) -> Option<u8> {
    match byte {
        0 | b' ' | b'\t'..=b'\r' => None,
        _ => Some(byte.to_ascii_lowercase()),
    }
}

fn forms(value: &str) -> Vec<Wiped> {
    let bytes = value.as_bytes();
    let wide = Wiped(value.encode_utf16().flat_map(u16::to_le_bytes).collect());
    let mut all = vec![
        Wiped(bytes.to_vec()),
        json(value, false, "", false),
        json(value, true, "", false),
        // PHP writes `\/`; Go and .NET write some signs by their number.
        json(value, false, "", true),
        json(value, true, "", true),
        json(value, false, "<>&", false),
        json(value, true, "<>&'\"+`", false),
        json(value, true, "<>&'\"+`/=", false),
        // `encodeURIComponent` leaves these as they are, others do not.
        percent(bytes, b"-_.~"),
        percent(bytes, b"-_.~!'()*"),
        Wiped(bytes.iter().map(|&b| if b == b' ' { b'+' } else { b }).collect()),
    ];
    if !value.is_ascii() {
        all.push(Wiped(wide.0.clone()));
        all.extend(
            [one_byte(value, windows_1251), one_byte(value, console_866)].into_iter().flatten(),
        );
    }
    for source in [bytes, &wide.0] {
        all.push(hexadecimal(source));
        for letters in [b"+/", b"-_"] {
            all.extend((0..3).map(|shift| base64(source, shift, letters)));
        }
    }
    all
}

/// As inside the quotes of JSON; `plain` writes all that is not ASCII as `\u0430`, and `numbered` are signs that are
/// written so too. `slash`: as `\/`.
fn json(value: &str, plain: bool, numbered: &str, slash: bool) -> Wiped {
    let mut out = Wiped(Vec::with_capacity(value.len() * 6));
    let mut units = [0; 2];
    for c in value.chars() {
        match c {
            '/' if slash => out.0.extend(b"\\/"),
            '"' | '\\' if !numbered.contains(c) => out.0.extend([b'\\', c as u8]),
            '\n' => out.0.extend(b"\\n"),
            '\r' => out.0.extend(b"\\r"),
            '\t' => out.0.extend(b"\\t"),
            c if (c as u32) < 0x20 || (plain && !c.is_ascii()) || numbered.contains(c) => {
                for unit in c.encode_utf16(&mut units) {
                    out.0.extend(b"\\u");
                    out.0.extend([12, 8, 4, 0].map(|by| digit((*unit >> by) as u8 & 15)));
                }
            }
            c => out.0.extend(c.encode_utf8(&mut [0; 4]).as_bytes()),
        }
    }
    out
}

fn percent(bytes: &[u8], kept: &[u8]) -> Wiped {
    let mut out = Wiped(Vec::with_capacity(bytes.len() * 3));
    for &b in bytes {
        if b.is_ascii_alphanumeric() || kept.contains(&b) {
            out.0.push(b);
        } else {
            out.0.extend([b'%', digit(b >> 4), digit(b & 15)]);
        }
    }
    out
}

fn hexadecimal(bytes: &[u8]) -> Wiped {
    Wiped(bytes.iter().flat_map(|&b| [digit(b >> 4), digit(b & 15)]).collect())
}

fn digit(value: u8) -> u8 {
    b"0123456789abcdef"[value as usize]
}

/// The letters that the value decides alone when `shift` other bytes stand before it.
fn base64(bytes: &[u8], shift: usize, last_two: &[u8; 2]) -> Wiped {
    let bit = |n: usize| (bytes[n / 8] >> (7 - n % 8)) & 1;
    let first = (shift * 8).div_ceil(6) * 6 - shift * 8;
    let whole = (bytes.len() * 8 - first) / 6;
    let letter = |n: usize| {
        let six = (0..6).fold(0, |all, i| all << 1 | bit(first + n * 6 + i));
        match six {
            0..=25 => b'A' + six,
            26..=51 => b'a' + six - 26,
            52..=61 => b'0' + six - 52,
            _ => last_two[six as usize - 62],
        }
    };
    Wiped((0..whole).map(letter).collect())
}

/// In a set of 256 signs, as programs with no Unicode print. `None` when a sign is not in it.
fn one_byte(value: &str, of: fn(u32) -> Option<u8>) -> Option<Wiped> {
    let sign = |c: char| if c.is_ascii() { Some(c as u8) } else { of(c as u32) };
    value.chars().map(sign).collect::<Option<Vec<u8>>>().map(Wiped)
}

/// The letters from А to я; the other signs of the set are not worth a table here.
fn windows_1251(c: u32) -> Option<u8> {
    (0x410..=0x44f).contains(&c).then(|| (c - 0x410 + 0xc0) as u8)
}

fn console_866(c: u32) -> Option<u8> {
    match c {
        0x410..=0x43f => Some((c - 0x410 + 0x80) as u8),
        0x440..=0x44f => Some((c - 0x440 + 0xe0) as u8),
        _ => None,
    }
}

/// Where the text stands in an order to a terminal, for example one for a colour.
enum Order {
    None,
    Begun,
    Inside,
}

/// One stream of output.
pub(crate) struct Cleaner {
    forms: Arc<Forms>,
    order: Order,
    /// What is not given on yet, and beside each byte whose value it belongs to, or 0.
    held: Vec<u8>,
    owners: Vec<u8>,
    /// The signs in `held` as they are compared, and where each stands.
    signs: Vec<u8>,
    places: Vec<usize>,
    /// The owner of the last byte that went.
    before: u8,
}

impl Cleaner {
    pub fn new(forms: Arc<Forms>) -> Self {
        let (held, owners, signs, places) = Default::default();
        Self { forms, order: Order::None, held, owners, signs, places, before: 0 }
    }

    /// Adds to `out` what is certain by now.
    pub fn put(&mut self, bytes: &[u8], out: &mut Vec<u8>) {
        for &byte in bytes {
            self.held.push(byte);
            self.owners.push(0);
            if let Some(sign) = self.sign(byte) {
                self.signs.push(sign);
                self.places.push(self.held.len() - 1);
                self.look();
            }
        }
        let from = self.undecided().filter(|from| self.held.len() - from <= LONGEST_HELD);
        self.release(from.unwrap_or(self.held.len()), out);
    }

    /// A message ends here, and who reads it must not wait for the next one. A value that goes on after it is
    /// known only by what comes then.
    pub fn end_of_message(&mut self, out: &mut Vec<u8>) {
        self.finish(out);
        (self.before, self.order) = (0, Order::None);
    }

    /// Nothing more comes.
    pub fn finish(&mut self, out: &mut Vec<u8>) {
        self.release(self.held.len(), out);
    }

    fn sign(&mut self, byte: u8) -> Option<u8> {
        match (&self.order, byte) {
            (_, 0x1b) => self.order = Order::Begun,
            (Order::Begun, b'[') => self.order = Order::Inside,
            // Of the other orders only the beginning is skipped: a title could hold a value.
            (Order::Begun, _) => self.order = Order::None,
            (Order::Inside, b' '..=b'?') => {}
            (Order::Inside, b'@'..=b'~') => self.order = Order::None,
            _ => {
                self.order = Order::None;
                return compared(byte);
            }
        }
        None
    }

    /// Whether a run ends with the last sign.
    fn look(&mut self) {
        if !self.forms.may_end(&self.signs) {
            return;
        }
        for form in &self.forms.list {
            let Some(first) = self.signs.len().checked_sub(form.run) else { continue };
            if form.begins(&self.signs[first..]) {
                for owner in &mut self.owners[self.places[first]..] {
                    if *owner == 0 {
                        *owner = form.secret;
                    }
                }
            }
        }
    }

    /// From where on the text may still become a run.
    fn undecided(&self) -> Option<usize> {
        let signs = self.signs.len();
        let first = (signs.saturating_sub(LONGEST_RUN - 1)..signs).find(|&first| {
            let end = &self.signs[first..];
            self.forms.list.iter().any(|f| f.run > end.len() && f.begins(end))
        });
        first.map(|first| self.places[first])
    }

    fn release(&mut self, to: usize, out: &mut Vec<u8>) {
        for (&byte, &owner) in self.held[..to].iter().zip(&self.owners) {
            if owner == 0 {
                out.push(byte);
            } else if owner != self.before {
                out.extend(self.forms.marks[owner as usize - 1].as_bytes());
            }
            self.before = owner;
        }
        let signs = self.places.partition_point(|&place| place < to);
        self.places.drain(..signs);
        self.places.iter_mut().for_each(|place| *place -= to);
        for (list, gone) in [(&mut self.held, to), (&mut self.signs, signs), (&mut self.owners, to)]
        {
            let left = list.len() - gone;
            list.copy_within(gone.., 0);
            wipe(&mut list[left..]);
            list.truncate(left);
        }
    }
}

impl Drop for Cleaner {
    fn drop(&mut self) {
        wipe(&mut self.held);
        wipe(&mut self.signs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "sk_ExAmple-7f3a/Not+Real=9c2d";

    fn forms_of(value: &str) -> Arc<Forms> {
        Arc::new(Forms::of([("Ключ", &Hidden::new(value.into()))]))
    }

    fn cleaned(value: &str, text: &[u8]) -> String {
        let whole = in_pieces(value, text, text.len().max(1));
        for size in [1, 2, 3, 7, 16] {
            assert_eq!(in_pieces(value, text, size), whole, "in pieces of {size}");
        }
        String::from_utf8_lossy(&whole).into_owned()
    }

    fn in_pieces(value: &str, text: &[u8], size: usize) -> Vec<u8> {
        let (mut cleaner, mut out) = (Cleaner::new(forms_of(value)), Vec::new());
        text.chunks(size).for_each(|piece| cleaner.put(piece, &mut out));
        cleaner.finish(&mut out);
        out
    }

    fn hides(value: &str, text: &str) {
        assert_eq!(cleaned(value, format!("a: {text}; b").as_bytes()), "a: [Ключ]; b", "{text}");
    }

    #[test]
    fn a_text_without_the_value_is_not_touched() {
        let text = "\x1b[32mok\x1b[0m sk_ExA 7f3a\r\nNot Real\0 \u{448} 100%\n";
        assert_eq!(cleaned(KEY, text.as_bytes()), text);
        let bytes: Vec<u8> = (0..=255).collect();
        assert_eq!(in_pieces(KEY, &bytes, 9), bytes);
    }

    #[test]
    fn the_value_goes_wherever_it_stands() {
        assert_eq!(cleaned(KEY, KEY.as_bytes()), "[Ключ]");
        hides(KEY, KEY);
        hides(KEY, &KEY.to_uppercase());
        assert_eq!(cleaned(KEY, format!("{KEY}\n{KEY}!").as_bytes()), "[Ключ]\n[Ключ]!");
    }

    #[test]
    fn known_ways_of_writing_are_found() {
        // Written by Node 24, not by this code: JSON, two addresses, hexadecimal, base64.
        let value = "Ab\"c\\d е'(1)&x y=z!0";
        for text in [
            r#"Ab\"c\\d е'(1)&x y=z!0"#,
            r#"Ab\"c\\d \u0435'(1)&x y=z!0"#,
            "Ab%22c%5Cd%20%D0%B5'(1)%26x%20y%3Dz!0",
            "Ab%22c%5Cd%20%D0%B5%27%281%29%26x%20y%3Dz%210",
            "416222635c6420d0b527283129267820793d7a2130",
            "41 62 22 63 5C 64 20 D0 B5 27 28 31 29 26 78 20 79 3D 7A 21 30",
        ] {
            hides(value, text);
        }
    }

    /// PHP, Go and .NET write some signs in another way inside a text, and the client reads the same.
    #[test]
    fn json_of_other_languages_is_found() {
        let value = "a/b+c/d+e/f+g/h+<i&j>";
        for text in [
            r"a\/b+c\/d+e\/f+g\/h+<i&j>",
            r"a/b\u002Bc/d\u002Be/f\u002Bg/h\u002B\u003Ci\u0026j\u003E",
            r"a/b+c/d+e/f+g/h+\u003ci\u0026j\u003e",
            r"a\u002fb\u002bc\u002fd\u002be\u002ff\u002bg\u002fh\u002b\u003ci\u0026j\u003e",
        ] {
            let secret = Hidden::new(value.into());
            let forms = Arc::new(Forms::of([("К", &secret)]));
            let message = format!("{{\"key\":\"{text}\"}}");
            assert_eq!(forms.clean(&message), "{\"key\":\"[К]\"}", "{text}");
        }
    }

    #[test]
    fn base64_is_found_at_each_shift() {
        // base64 of "u:" + KEY, "us:" + KEY and "usr:" + KEY, as in a header of a request.
        for (user, written) in [
            ("u", "dTpza19FeEFtcGxlLTdmM2EvTm90K1JlYWw9OWMyZA=="),
            ("us", "dXM6c2tfRXhBbXBsZS03ZjNhL05vdCtSZWFsPTljMmQ="),
            ("usr", "dXNyOnNrX0V4QW1wbGUtN2YzYS9Ob3QrUmVhbD05YzJk"),
        ] {
            let text = cleaned(KEY, format!("Basic {written}\n").as_bytes());
            assert!(text.contains("[Ключ]") && text.len() < 30, "{user}: {text}");
        }
    }

    #[test]
    fn the_text_of_windows_is_found_in_all_its_forms() {
        let wide: Vec<u8> = KEY.encode_utf16().flat_map(u16::to_le_bytes).collect();
        // The zero after the last sign is no part of the value.
        assert_eq!(cleaned(KEY, &wide), "[Ключ]\0");
        let text = String::from_utf8(hexadecimal(&wide).0.clone()).unwrap();
        assert!(cleaned(KEY, text.as_bytes()).starts_with("[Ключ]"));
        let text = base64(&wide, 0, b"+/");
        assert!(cleaned(KEY, &text.0).starts_with("[Ключ]"));
    }

    #[test]
    fn a_value_with_cyrillic_letters_is_found_in_the_old_sets_too() {
        let value = "тайнаДума-12";
        let sets: [&[u8]; 2] = [
            b"\xf2\xe0\xe9\xed\xe0\xc4\xf3\xec\xe0-12",
            b"\xe2\xa0\xa9\xad\xa0\x84\xe3\xac\xa0-12",
        ];
        for text in sets {
            assert_eq!(cleaned(value, text), "[Ключ]");
        }
        let wide: Vec<u8> = value.encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert!(cleaned(value, &wide).starts_with("[Ключ]"));
    }

    #[test]
    fn what_stands_between_the_signs_does_not_hide_the_value() {
        hides(KEY, "sk_ExAmple-7f3a/\r\nNot+Real=9c2d");
        hides(KEY, "sk_ExAmple\x1b[31;1m-7f3a/\x1b[0mNot+Real=9c2d");
        hides(KEY, "s k _ E x A m p l e - 7 f 3 a / N o t + R e a l = 9 c 2 d");
    }

    #[test]
    fn a_value_inside_an_order_for_a_title_is_found() {
        let text = format!("\x1b]0;{KEY}\x07 ok");
        assert_eq!(cleaned(KEY, text.as_bytes()), "\x1b]0;[Ключ]\x07 ok");
    }

    #[test]
    fn half_of_it_goes_and_less_stays() {
        // 29 signs: 15 in a row are enough.
        assert_eq!(cleaned(KEY, b"<sk_ExAmple-7f3a>"), "<[Ключ]>");
        assert_eq!(cleaned(KEY, b"<sk_ExAmple-7f3>"), "<sk_ExAmple-7f3>");
        // A long one goes from 16 signs on, so that the lines of a dump do not show it.
        let long: String = (0..40).map(|n| format!("{:02x}", n * 37 % 256)).collect();
        assert_eq!(cleaned(&long, &long.as_bytes()[20..36]), "[Ключ]");
        assert_eq!(cleaned(&long, &long.as_bytes()[20..35]), &long[20..35]);
    }

    #[test]
    fn other_text_in_the_middle_leaves_at_most_the_smaller_piece() {
        let text = "sk_ExAmple-7f3a/<br>Not+Real=9c2d";
        assert_eq!(cleaned(KEY, text.as_bytes()), "[Ключ]<br>Not+Real=9c2d");
    }

    #[test]
    fn two_values_have_each_its_own_name() {
        let (a, b) = (Hidden::new("first-value-1".into()), Hidden::new("other_word_22".into()));
        let forms = Arc::new(Forms::of([("А", &a), ("Б", &b)]));
        assert_eq!(forms.clean("x first-value-1other_word_22 y"), "x [А][Б] y");
    }

    #[test]
    fn only_what_may_become_a_run_is_held_back() {
        let (mut cleaner, mut out) = (Cleaner::new(forms_of(KEY)), Vec::new());
        cleaner.put(b"Working. ", &mut out);
        assert_eq!(out, b"Working. ");
        cleaner.put(b"sk_Ex", &mut out);
        assert_eq!(out, b"Working. ");
        cleaner.put(b"it?", &mut out);
        assert_eq!(out, b"Working. sk_Exit?");
        cleaner.put(b"sk", &mut out);
        cleaner.finish(&mut out);
        assert_eq!(out, b"Working. sk_Exit?sk");
    }

    #[test]
    fn what_is_held_back_has_a_limit() {
        let (mut cleaner, mut out) = (Cleaner::new(forms_of(KEY)), Vec::new());
        cleaner.put(b"sk_Ex", &mut out);
        for _ in 0..100 {
            cleaner.put(&[b' '; 4096], &mut out);
        }
        assert!(cleaner.held.len() <= LONGEST_HELD && out.len() > 300_000);
    }

    #[test]
    fn a_long_value_is_ready_soon_and_found() {
        let long: String =
            (0u32..9000).map(|n| format!("{:07x}", n.wrapping_mul(2_654_435_761) >> 4)).collect();
        let forms = forms_of(&long);
        assert_eq!(forms.clean(&format!("-{}-", &long[5000..9000])), "-[Ключ]-");
    }

    /// `cargo test --release --lib -- --ignored --nocapture`: only a measure.
    #[test]
    #[ignore = "a measure"]
    fn how_long_eight_megabytes_take() {
        let forms = forms_of(KEY);
        for line in ["0123456789 abcdefghi deadbeef ", "Compiling the shop: 12 of 40 files, тест\n"]
        {
            let text = line.repeat(8 * 1024 * 1024 / line.len());
            let (mut cleaner, mut out) = (Cleaner::new(forms.clone()), Vec::new());
            let begun = std::time::Instant::now();
            text.as_bytes().chunks(64 * 1024).for_each(|piece| cleaner.put(piece, &mut out));
            println!("{:?}", begun.elapsed());
        }
    }

    #[test]
    fn the_length_counts_what_can_be_compared() {
        assert!(is_long_enough("12345678") && is_long_enough("паролата"));
        assert!(!is_long_enough("1234567") && !is_long_enough("1 2 3 4 5 6 7"));
    }
}
