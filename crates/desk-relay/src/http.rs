//! As much of HTTP/1.1 as one kind of request needs. What is not understood is refused.

use std::io::{BufRead, Error, ErrorKind, Read, Result, Write};

const LONGEST_HEAD: u64 = 64 * 1024;
/// A long conversation with pictures.
pub const LONGEST_BODY: usize = 32 * 1024 * 1024;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Head {
    pub method: String,
    pub path: String,
    host: Option<String>,
    authorization: Option<String>,
    /// The conversation that asks, by the word of OpenCode, and the one that it is a helper of.
    pub conversation: Option<String>,
    pub helps: Option<String>,
    length: Option<usize>,
    /// Something that the program never sends: a browser, another way to send the body, one name twice.
    strange: bool,
    pub waits: bool,
}

impl Head {
    /// `None` when the other side closed before a word.
    pub fn read(from: &mut impl BufRead) -> Result<Option<Self>> {
        let mut from = from.take(LONGEST_HEAD);
        let mut line = String::new();
        if from.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let mut words = line.trim_end().split(' ');
        let (Some(method), Some(path), Some("HTTP/1.1"), None) =
            (words.next(), words.next(), words.next(), words.next())
        else {
            return Err(bad());
        };
        let mut head = Self { method: method.into(), path: path.into(), ..Self::default() };
        loop {
            line.clear();
            from.read_line(&mut line)?;
            // Cut in the middle, or longer than the most.
            let whole = line.strip_suffix('\n').ok_or_else(bad)?;
            let whole = whole.strip_suffix('\r').unwrap_or(whole);
            if whole.is_empty() {
                return Ok(Some(head));
            }
            let (name, value) = whole.split_once(':').ok_or_else(bad)?;
            head.take(&name.to_ascii_lowercase(), value.trim());
        }
    }

    fn take(&mut self, name: &str, value: &str) {
        let mut once = |place: &mut Option<String>| {
            let twice = place.replace(value.into()).is_some();
            self.strange |= twice;
        };
        match name {
            "host" => once(&mut self.host),
            "authorization" => once(&mut self.authorization),
            "x-opencode-session-id" => once(&mut self.conversation),
            "x-opencode-parent-session-id" => once(&mut self.helps),
            "content-length" => {
                let digits = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
                let length = value.parse().ok().filter(|_| digits);
                self.strange |= length.is_none() || self.length.is_some();
                self.length = length;
            }
            // A page in a browser always says where it is from. The program does not.
            "origin" | "transfer-encoding" | "content-encoding" | "upgrade" => self.strange = true,
            "expect" => self.waits = true,
            _ => {}
        }
    }

    /// Whether it is meant for this relay and knows its word. The host is looked at, because a page of
    /// the web can give its own name the address of this computer.
    pub fn is_for(&self, port: u16, word: &str) -> bool {
        let host = format!("127.0.0.1:{port}");
        let said = self.authorization.as_deref().and_then(|a| a.strip_prefix("Bearer "));
        !self.strange && self.host.as_ref() == Some(&host) && said.is_some_and(|s| same(s, word))
    }

    pub fn body(&self, from: &mut impl Read) -> Result<Vec<u8>> {
        let length = self.length.filter(|length| *length <= LONGEST_BODY).ok_or_else(bad)?;
        // It grows as it comes, so that a number alone takes no memory.
        let mut body = Vec::new();
        from.take(length as u64).read_to_end(&mut body)?;
        if body.len() == length { Ok(body) } else { Err(ErrorKind::UnexpectedEof.into()) }
    }
}

fn bad() -> Error {
    ErrorKind::InvalidData.into()
}

/// Takes as long for a word that is wrong at its first letter as for one that is wrong at its last.
fn same(one: &str, other: &str) -> bool {
    let all = one.bytes().zip(other.bytes());
    one.len() == other.len() && all.fold(0, |sum, (a, b)| sum | (a ^ b)) == 0
}

/// A refusal of the relay itself, in the form in which the program expects an error of the service.
pub fn refuse(to: &mut impl Write, status: u32, why: &str) -> Result<()> {
    let body = serde_json::json!({ "error": { "message": why, "type": "relay" } }).to_string();
    let length = body.len();
    write!(
        to,
        "HTTP/1.1 {status} Refused\r\nContent-Type: application/json\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
    )?;
    to.flush()
}

/// An answer that goes on as it comes. When it breaks, the end is left out, so that the other side
/// does not take a part for the whole.
pub fn begin(to: &mut impl Write) -> Result<()> {
    write!(
        to,
        "HTTP/1.1 200 Answer\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n"
    )?;
    to.flush()
}

pub fn piece(to: &mut impl Write, piece: &[u8]) -> Result<()> {
    if piece.is_empty() {
        return Ok(());
    }
    let mut all = format!("{:x}\r\n", piece.len()).into_bytes();
    all.extend_from_slice(piece);
    all.extend_from_slice(b"\r\n");
    to.write_all(&all)?;
    to.flush()
}

pub fn end(to: &mut impl Write) -> Result<()> {
    to.write_all(b"0\r\n\r\n")?;
    to.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(lines: &str) -> Option<Head> {
        let text = format!("POST /v1/x HTTP/1.1\r\n{lines}\r\n");
        Head::read(&mut text.as_bytes()).ok().flatten()
    }

    #[test]
    fn only_who_knows_the_word_and_the_place_is_heard() {
        let good = "Host: 127.0.0.1:7\r\nauthorization: Bearer word\r\n";
        assert!(head(good).unwrap().is_for(7, "word"));
        for bad in [
            "Host: 127.0.0.1:7\r\n",
            "Authorization: Bearer word\r\n",
            "Host: 127.0.0.1:8\r\nAuthorization: Bearer word\r\n",
            "Host: localhost:7\r\nAuthorization: Bearer word\r\n",
            "Host: evil.example\r\nAuthorization: Bearer word\r\n",
            "Host: 127.0.0.1:7\r\nAuthorization: Bearer Word\r\n",
            "Host: 127.0.0.1:7\r\nAuthorization: Bearer word1\r\n",
            "Host: 127.0.0.1:7\r\nAuthorization: Bearer \r\n",
            "Host: 127.0.0.1:7\r\nAuthorization: Basic word\r\n",
            &format!("{good}Origin: https://evil.example\r\n"),
            &format!("{good}Authorization: Bearer word\r\n"),
            &format!("{good}Host: 127.0.0.1:7\r\n"),
            &format!("{good}Transfer-Encoding: chunked\r\n"),
            &format!("{good}Content-Encoding: gzip\r\n"),
            &format!("{good}Content-Length: 5\r\nContent-Length: 6\r\n"),
            &format!("{good}Content-Length: +5\r\n"),
        ] {
            assert!(!head(bad).unwrap().is_for(7, "word"), "{bad}");
        }
    }

    #[test]
    fn a_head_that_is_cut_strange_or_endless_is_not_read() {
        for bad in [
            "POST /v1/x HTTP/1.1\r\nHost: a",
            "POST /v1/x HTTP/1.1\r\n",
            "POST /v1/x HTTP/1.0\r\n\r\n",
            "POST /v1/x y HTTP/1.1\r\n\r\n",
            "hello\r\n\r\n",
            "POST /v1/x HTTP/1.1\r\nno colon\r\n\r\n",
        ] {
            assert!(Head::read(&mut bad.as_bytes()).is_err(), "{bad}");
        }
        let endless = format!("POST /v1/x HTTP/1.1\r\nA: {}\r\n\r\n", "b".repeat(70_000));
        assert!(Head::read(&mut endless.as_bytes()).is_err());
        assert_eq!(Head::read(&mut "".as_bytes()).unwrap(), None);
    }

    #[test]
    fn a_body_is_whole_or_none() {
        let body = |length: &str, body: &str| {
            head(&format!("Content-Length: {length}\r\n")).unwrap().body(&mut body.as_bytes()).ok()
        };
        assert_eq!(body("3", "abcdef").as_deref(), Some(b"abc".as_slice()));
        assert_eq!(body("9", "abc"), None);
        assert_eq!(body("999999999999", "abc"), None);
        assert_eq!(head("").unwrap().body(&mut "abc".as_bytes()).ok(), None);
    }
}
