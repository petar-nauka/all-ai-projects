//! The names in a `.env` and nothing of its values. Whatever is not surely a name is left out, and nobody is
//! told that it was: how many lines, where and how long would say something of a value. So programs that read
//! such files in different ways are all held for right, and what one of them takes for a part of a value is none.

use std::collections::HashSet;

/// A longer one is none.
const LONGEST: usize = 64;
/// So long a value of these signs alone may go on in the next line.
const LONG_KEY: usize = 40;

/// Of a file as it stands on the disk. `None`: it is no text that is known here.
pub(crate) fn names_in(bytes: &[u8]) -> Option<Vec<String>> {
    Some(names(&text(bytes)?))
}

/// UTF-8, or the two-byte text of Windows with its mark, as PowerShell writes it.
fn text(bytes: &[u8]) -> Option<String> {
    let two = |rest: &[u8], one: fn([u8; 2]) -> u16| {
        let (pairs, left) = rest.as_chunks::<2>();
        let units: Vec<u16> = pairs.iter().map(|pair| one(*pair)).collect();
        left.is_empty().then(|| String::from_utf16(&units).ok()).flatten()
    };
    let text = match bytes {
        [0xff, 0xfe, rest @ ..] => two(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => two(rest, u16::from_be_bytes),
        [0xef, 0xbb, 0xbf, rest @ ..] | rest => str::from_utf8(rest).ok().map(Into::into),
    };
    // Two-byte text without its mark has these between its letters.
    text.filter(|text| !text.contains('\0'))
}

/// Where the next line stands.
enum At {
    Line,
    /// In a value that opened with this quote.
    Quote(char),
    /// Between `-----BEGIN` and `-----END`.
    Key,
    /// Behind `<<`, until a line with this word alone.
    Until(String),
    /// The line before ended with `\`.
    GoesOn,
    /// After a line without the form: until an empty one.
    Broken,
}

/// How a value, or a part of it, ends with its line.
enum Ends {
    Here,
    GoesOn,
    /// In this quote, with which the value begins.
    Open(char),
    /// Programs differ about it, or the quote stands inside the value: from here on nothing can be known. Were it
    /// taken for closed, each later quote would be taken the wrong way round.
    Unknown,
}

fn names(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let (mut all, mut known) = (vec![], HashSet::new());
    let (mut at, mut after_key) = (At::Line, false);
    for whole in text.split('\n') {
        let line = whole.trim();
        let is_after_key = std::mem::take(&mut after_key);
        at = match at {
            At::Quote(quote) => match behind_open(line, quote) {
                Ends::Here => At::Line,
                Ends::Open(_) => At::Quote(quote),
                _ => break,
            },
            At::Key if line.contains("-----END") => At::Broken,
            At::Key => At::Key,
            // With a space before or behind it is a part of the text.
            At::Until(word) if whole == word => At::Broken,
            At::Until(word) => At::Until(word),
            At::GoesOn if line.contains(is_quote) || leads_on(line).is_some() => break,
            At::GoesOn if goes_on(line) => At::GoesOn,
            At::GoesOn => At::Line,
            _ if line.is_empty() => At::Line,
            // What opens here is not followed.
            At::Broken if line.contains(is_quote) => break,
            At::Broken => leads_on(line).unwrap_or(At::Broken),
            At::Line => {
                let is_comment = line.starts_with('#');
                // Of a value in several lines perhaps only the first was made a comment.
                let said = line.trim_start_matches(['#', ' ', '\t']);
                match assigned(if is_comment { said } else { line }) {
                    None if is_comment => leads_on(line).unwrap_or(At::Line),
                    None if line.contains(is_quote) => break,
                    None => leads_on(line).unwrap_or(At::Broken),
                    Some((name, value)) => {
                        after_key = value.len() >= LONG_KEY && value.bytes().all(is_of_a_key);
                        let is_given = !is_comment && !is_of_a_value(name, value, is_after_key);
                        if is_given && known.insert(name) {
                            all.push(name.into());
                        }
                        match ends(value) {
                            Ends::Here => leads_on_unquoted(value).unwrap_or(At::Line),
                            Ends::GoesOn if leads_on(value).is_some() => break,
                            Ends::GoesOn => At::GoesOn,
                            Ends::Open(quote) => At::Quote(quote),
                            Ends::Unknown => break,
                        }
                    }
                }
            }
        };
    }
    all
}

/// Whether this stands before a `=` and is no name, but the last line of a key in base64 or base32, or a key.
fn is_of_a_value(name: &str, value: &str, after_key: bool) -> bool {
    let has = |what: fn(&u8) -> bool| name.as_bytes().iter().any(what);
    let (small, large, digit) =
        (has(u8::is_ascii_lowercase), has(u8::is_ascii_uppercase), has(u8::is_ascii_digit));
    let one_word = !name.contains('_');
    let is_key = name.split('_').any(|part| {
        let digits = part.bytes().filter(u8::is_ascii_digit).count();
        part.len() >= 32 || part.len() >= 16 && digits > 0
    });
    let is_end = after_key || small && large || one_word && (digit || large && name.len() >= 7);
    is_key || value.starts_with('=') || (value.is_empty() || value.starts_with('#')) && is_end
}

fn is_of_a_key(sign: u8) -> bool {
    sign.is_ascii_alphanumeric() || b"+/-_".contains(&sign)
}

fn is_quote(sign: char) -> bool {
    matches!(sign, '"' | '\'' | '`')
}

/// What a line outside quotes opens: a key between its marks, or a text up to a word.
fn leads_on(line: &str) -> Option<At> {
    if line.split_once("-----BEGIN").is_some_and(|(_, behind)| !behind.contains("-----END")) {
        return Some(At::Key);
    }
    let behind = line.split_once("<<")?.1.trim_start_matches(['<', '-', '~']).trim_start();
    let (word, rest) = match behind.chars().next().filter(|sign| is_quote(*sign)) {
        Some(quote) => behind[1..].split_once(quote).unwrap_or((behind, "")),
        None => behind.split_once(char::is_whitespace).unwrap_or((behind, "")),
    };
    // A word of more parts, or a second text behind the first: what is taken here is no line alone, so it
    // never ends.
    let is_whole = !rest.starts_with(|sign: char| !sign.is_whitespace()) && !rest.contains("<<");
    let word = if is_whole { word } else { line }.to_owned();
    (!word.is_empty()).then_some(At::Until(word))
}

/// The same for a value: what stands in quotes that close opens nothing.
fn leads_on_unquoted(value: &str) -> Option<At> {
    if value.starts_with(is_quote) { None } else { leads_on(value) }
}

/// The name and the value of a line that has the form.
fn assigned(line: &str) -> Option<(&str, &str)> {
    let (name, value) = line.split_once('=')?;
    let name = name.trim_end();
    let name =
        name.strip_prefix("export").filter(|rest| rest.starts_with([' ', '\t'])).unwrap_or(name);
    let name = name.trim_start();
    let first = name.bytes().next()?;
    let is_name = name.len() <= LONGEST
        && !first.is_ascii_digit()
        && name.bytes().all(|sign| sign.is_ascii_alphanumeric() || sign == b'_');
    // A `=` right behind is not trimmed away: it is no value.
    is_name.then(|| (name, value.trim_start()))
}

/// Whether a line ends with a `\` that stands for itself.
fn goes_on(line: &str) -> bool {
    line.bytes().rev().take_while(|sign| *sign == b'\\').count() % 2 == 1
}

fn ends(value: &str) -> Ends {
    if let Some(quote) = value.chars().next().filter(|sign| is_quote(*sign)) {
        return behind_open(&value[1..], quote);
    }
    let (mut before, mut rest) = (' ', value);
    while let Some(sign) = rest.chars().next() {
        rest = &rest[sign.len_utf8()..];
        match sign {
            '#' if before.is_whitespace() => return Ends::Here,
            '\\' => rest = rest.get(rest.chars().next().map_or(0, char::len_utf8)..).unwrap_or(""),
            quote if is_quote(quote) => match closing(rest, quote) {
                Closing::At(end) => rest = &rest[end + 1..],
                _ => return Ends::Unknown,
            },
            _ => {}
        }
        before = sign;
    }
    // What a shell runs for the value can have lines of its own.
    if value.split_once("$(").is_some_and(|(_, run)| !run.contains(')')) {
        return Ends::Unknown;
    }
    if goes_on(value) { Ends::GoesOn } else { Ends::Here }
}

/// What follows an opened quote, up to the end of the line.
fn behind_open(text: &str, quote: char) -> Ends {
    match closing(text, quote) {
        // A program of the shell writes the value, and may have quotes of its own.
        Closing::Nowhere if text.contains("<<") || text.contains("$(") => Ends::Unknown,
        Closing::Nowhere => Ends::Open(quote),
        Closing::Unknown => Ends::Unknown,
        Closing::At(end) => match text[end + 1..].trim_start() {
            behind if behind.is_empty() || behind.starts_with('#') => Ends::Here,
            _ => Ends::Unknown,
        },
    }
}

enum Closing {
    At(usize),
    Nowhere,
    /// A `\` stands before a quote. For some programs it still closes.
    Unknown,
}

fn closing(text: &str, quote: char) -> Closing {
    let mut escaped = false;
    let mut signs = text.char_indices();
    while let Some((at, sign)) = signs.next() {
        if sign == quote {
            return Closing::At(at);
        }
        if sign == '\\' && signs.next().is_some_and(|(_, next)| next == quote) {
            if quote != '"' {
                return Closing::Unknown;
            }
            escaped = true;
        }
    }
    if escaped { Closing::Unknown } else { Closing::Nowhere }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(text: &str) -> Vec<String> {
        names(text)
    }

    /// Each is followed by a name that is surely one where the reading goes on.
    fn is(text: &str, wanted: &[&str]) {
        assert_eq!(of(text), wanted, "{text}");
        assert_eq!(
            of(&text.replace('\n', "\r\n")),
            wanted,
            "with the line ends of Windows: {text}"
        );
    }

    #[test]
    fn plain_names() {
        is(
            "\n# the shop\nSHOP_URL=https://a.example/?b=c\nexport SHOP_KEY = abc # a word\n  port=1\nDB_PASS=\n\
             SHOP_KEY=again\napiKey=abc\nexported=1\n_X1=1",
            &["SHOP_URL", "SHOP_KEY", "port", "DB_PASS", "apiKey", "exported", "_X1"],
        );
    }

    #[test]
    fn a_line_without_the_form_closes_until_an_empty_one() {
        for broken in
            ["pasted-password", "1A=b", "a b=c", "a.b=c", "KEY: a", "export A", "=x", "КЛЮЧ=1"]
        {
            is(&format!("A=1\n{broken}\nhidden=x\n# c\nhidden=x\n\nB=1"), &["A", "B"]);
        }
        is(&format!("{}=1\nhidden=x\n\nB=1", "A".repeat(65)), &["B"]);
    }

    #[test]
    fn a_value_in_several_lines_in_quotes() {
        for quote in ['"', '\'', '`'] {
            let q = quote;
            is(&format!("A={q}x\nhidden=x\n\n# hidden\nhidden=y\n{q}\nB=1"), &["A", "B"]);
            is(&format!("A={q}x\nhidden=x{q} # c\nB=1"), &["A", "B"]);
            is(&format!("A={q}x\nhidden=x{q}y\nhidden=1\n\nhidden=1"), &["A"]);
            is(&format!("A={q}x\n\nhidden=x\n\n# c\nhidden=1"), &["A"]);
            is(&format!("#A={q}x\nhidden=x{q}\nB=1"), &["B"]);
            is(&format!("## export A={q}x\n\nhidden=x{q}\nB=1"), &["B"]);
        }
        is("A=\"a'b\nhidden='x\nhidden=x\"\nB=1", &["A", "B"]);
        is("A=\"$(cat <<E\nhidden=\"\nhidden=x\nE\n)\"", &["A"]);
        is("A=\"a # b\"\nB='a \"b'\nC=1", &["A", "B", "C"]);
    }

    #[test]
    fn where_programs_differ_about_the_quote_nothing_follows() {
        is("A=\"say \\\"x\\\"\"\nB=1", &["A", "B"]);
        is("A=\"C:\\dir\\\"\nB=1\n\nhidden=\"x\nhidden=y\"", &["A"]);
        is("A=\"C:\\dir\\\"\nB=\"\nhidden=x\n\"", &["A"]);
        is("A='it\\'s'\nhidden=1", &["A"]);
        is("A='C:\\dir\\'\nB='\nhidden=x\n'", &["A"]);
        is("A=\"x\"\"y\nhidden=x\n\nhidden=x\"", &["A"]);
        is("A=\"x\"\\\nhidden=x\n\nhidden=x", &["A"]);
        is("A=\"x\"y\nhidden=\"z\nhidden=x\n\nhidden=x\"", &["A"]);
        is("pasted \"x\nhidden=x\n\nhidden=x\"", &[]);
    }

    #[test]
    fn a_quote_inside_a_value() {
        // Also when the other one is not there yet: somebody may be writing the file now.
        is("A=it's\nhidden=1", &["A"]);
        is("A=x\"y\nhidden=z\"", &["A"]);
        is("#A=x\"y\nhidden=z\"", &[]);
        is("A=x\"y z\"'w'\nB=1 # don't\nC=\"1\"", &["A", "B", "C"]);
        is("A=x\\\"y\nB=\"1\"\nC=я\"я\"\\я", &["A", "B", "C"]);
    }

    #[test]
    fn a_text_up_to_a_word() {
        for opens in ["A<<EOF", "A=<<EOF", "A=$(cat <<-'EOF'"] {
            if opens.contains('\'') {
                is(&format!("{opens}\nhidden=x\n\nhidden=x\nEOF\n)\n\nhidden=1"), &["A"]);
                continue;
            }
            let all: &[&str] = if opens.contains('=') { &["A", "B"] } else { &["B"] };
            is(&format!("{opens}\nhidden=x\n\nhidden=x\nEOF\nhidden=x\n\nB=1"), all);
            is(&format!("{opens}\nhidden=x\n\nhidden=x"), &all[..all.len() - 1]);
            is(&format!("#{opens}\nhidden=x\n\nhidden=x\nEOF\n\nB=1"), &["B"]);
            is(&format!("1x\n{opens}\n\nhidden=x\nEOF\n\nB=1"), &["B"]);
        }
        // The word as a part of the text, one of two parts, and a second text.
        is("A=<<E\n  E\n\nhidden=x\nE \n\nhidden=x\nE\n\nB=1", &["A", "B"]);
        for opens in ["<<E-F", "<<'E F'", "<<'E'F", "<<\\E", "<<E <<F"] {
            is(&format!("A={opens}\nE\n\nhidden=x"), &["A"]);
        }
        is("A=<<'E F'\nhidden=x\nE F\n\nB=1", &["A", "B"]);
        is("A=\"1 << 2\"\nB=1", &["A", "B"]);
        is("A=$(\n\nhidden=x\n)", &["A"]);
    }

    #[test]
    fn a_line_that_goes_on() {
        is("A=x\\\nhidden=x\\\nhidden=x\nB=1", &["A", "B"]);
        is("#A=x\\\nhidden=x\nB=1", &["B"]);
        is("A=x\\\n<<E\nhidden=x\n\nhidden=x", &["A"]);
        is("A=C:\\dir\\\\\nB=1", &["A", "B"]);
        is("A=x\\\ny\"z\nhidden=x\n\nhidden=x\"", &["A"]);
    }

    #[test]
    fn a_key_between_its_marks() {
        let key = "-----BEGIN PRIVATE KEY-----\nProc-Type: 4\n\nhidden=x\n# hidden\nhidden=x\n-----END PRIVATE KEY-----";
        is(&format!("A={key}\nhidden=x\n\nB=1"), &["A", "B"]);
        is(&format!("A=\"{key}\"\nB=1"), &["A", "B"]);
        is(&format!("A=1\n{key}\n\nB=1"), &["A", "B"]);
        is(&format!("#A={key}\n\nB=1"), &["B"]);
        is("A=-----BEGIN K-----\\nabc=\\n-----END K-----\nB=1", &["A", "B"]);
        is("A=-----BEGIN K-----\nhidden=x\n\nhidden=x", &["A"]);
    }

    #[test]
    fn the_last_line_of_a_key_is_no_name() {
        for end in [
            "Qk1abc=",
            "QKABC==",
            "JBSWY3DP=",
            "JBSWYDP======",
            "Ab_c=",
            "b64=",
            "aB_x9Qk=",
            "MFRGGZDFMZTWQ=",
            "Qk1abc= ",
            "Qk1abc= # words",
            "b64=\t#",
            // A whole key before the sign.
            "AKIAIOSFODNN7EXAMPLE=x",
            concat!("ghp_", "16C7e42F292c6912E7710c838347Ae178B4a=x"),
            "abcdefabcdefabcdefabcdefabcdefab=x",
        ] {
            is(&format!("A=1\n{end}\nB=1"), &["A", "B"]);
        }
        let key = "MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSj";
        is(&format!("A={key}\nABC=\nB=1"), &["A", "B"]);
        is(&format!("A={key}\nMIIE\nhidden=\nhidden=1\n\nB=1"), &["A", "B"]);
        is(&format!("A={key}\nB=1"), &["A", "B"]);
        is("DEBUG=\nDB_PASSWORD_2=\ndb_host=", &["DEBUG", "DB_PASSWORD_2", "db_host"]);
    }

    #[test]
    fn only_text_that_is_known() {
        let (small, large): (Vec<u8>, Vec<u8>) = "\u{feff}A=я\r\nB=1"
            .encode_utf16()
            .map(|unit| (unit.to_le_bytes(), unit.to_be_bytes()))
            .fold((vec![], vec![]), |(mut small, mut large), (s, l)| {
                small.extend(s);
                large.extend(l);
                (small, large)
            });
        let wanted = Some(vec!["A".to_owned(), "B".to_owned()]);
        for bytes in [&small, &large, &"\u{feff}A=я\nB=1".into(), &"A=я\rB=1".into()] {
            assert_eq!(names_in(bytes), wanted);
        }
        for bytes in [&small[2..], &small[..small.len() - 1], &[b'A', b'=', 0xff], b"A=1\0"] {
            assert_eq!(names_in(bytes), None);
        }
        assert_eq!(names_in(b""), Some(vec![]));
    }

    /// Numbers by chance, and the same at each run.
    struct Chance(u64);

    impl Chance {
        fn of(&mut self, n: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) as usize % n
        }

        fn one<'a>(&mut self, all: &[&'a str]) -> &'a str {
            all[self.of(all.len())]
        }
    }

    /// Files as somebody could write them, whole or cut at any place, as while they are written. Each value carries
    /// what has the form of a name where it can. Nothing but our own names may come out.
    #[test]
    fn over_many_files_nothing_of_a_value_comes_out() {
        const MANY: [&str; 10] = [
            "leak=x",
            "leak=",
            "",
            "# leak",
            "export leak=1",
            "x leak=y",
            "{",
            "leak = z",
            "#leak=x",
            "leak",
        ];
        let mut chance = Chance(1);
        let mut given = 0;
        for turn in 0..20_000 {
            let mut text = String::new();
            for n in 0..1 + chance.of(6) {
                let inner = |chance: &mut Chance, more: &[&str]| {
                    let all = [&MANY[..], more].concat();
                    (0..1 + chance.of(4)).map(|_| chance.one(&all)).collect::<Vec<_>>().join("\n")
                };
                let value = match chance.of(14) {
                    0 | 1 => "plain".into(),
                    2 => format!("\"{}\"", inner(&mut chance, &["it's", "a`b", "<<E"])),
                    3 => format!("'{}'", inner(&mut chance, &["say \"x", "a`b"])),
                    4 => format!("`{}`", inner(&mut chance, &["it's", "say \"x"])),
                    5 => format!("-----BEGIN K-----\n{}\n-----END K-----", inner(&mut chance, &[])),
                    6 => "x\\\nleak=x\\\nleak=".into(),
                    7 => "\"say \\\"leak=\\\" x\"".into(),
                    8 => "a b # leak=x don't".into(),
                    9 => format!("<<E\n{}\nE", inner(&mut chance, &["it's", "  E", "E ", "\tE"])),
                    10 => "'C:\\'".into(),
                    11 => format!("x\"{}\"", inner(&mut chance, &[])),
                    _ => {
                        let (wide, long) = ([64, 76][chance.of(2)], 30 + chance.of(200));
                        let (signs, whole) = if chance.of(2) == 0 {
                            ("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_", 4)
                        } else {
                            ("ABCDEFGHIJKLMNOPQRSTUVWXYZ234567", 8)
                        };
                        let mut key: String = (0..long)
                            .map(|_| {
                                chance.one(&signs.split("").collect::<Vec<_>>()[1..signs.len() + 1])
                            })
                            .collect();
                        while key.len() % whole != 0 {
                            key.push('=');
                        }
                        let lines =
                            key.as_bytes().chunks(wide).map(|line| str::from_utf8(line).unwrap());
                        lines.collect::<Vec<_>>().join("\n")
                    }
                };
                let before = chance.one(&["", "export ", "#", "# "]);
                text +=
                    &format!("{before}N_{n}={value}\n{}", chance.one(&["", "\n", "# leak=x\n"]));
            }
            if chance.of(2) == 0 {
                text.truncate(chance.of(text.len()));
            }
            let text = text.replace('\n', chance.one(&["\n", "\r\n", "\r"]));
            let all = of(&text);
            given += all.len();
            let is_ours = |name: &String| name.strip_prefix("N_").is_some_and(|n| n.len() == 1);
            assert!(all.iter().all(is_ours), "turn {turn}: {all:?}\n{text}");
        }
        assert!(given > 10_000, "{given}");
    }
}
