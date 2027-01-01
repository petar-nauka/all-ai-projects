//! An address of a server, as far as it is allowed: nothing in it that he would not see, and no key.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fault {
    /// Not an address, or with signs that do not belong in one.
    NotOne,
    /// Over `http` to another computer everybody on the way reads it.
    Open,
    /// A key or a password stands in it. Its place is in „Тайни“.
    Key,
}

/// The names of a part after `?` that hold a key.
const KEYS: [&str; 10] =
    ["key", "apikey", "token", "accesstoken", "secret", "password", "pass", "pwd", "auth", "sig"];

pub(super) fn check(address: &str) -> Result<(), Fault> {
    // Only what an address is written with. A name with other letters is written `xn--…`, and so he sees that
    // it is not the one that it looks like.
    let sign = |c: char| c.is_ascii_alphanumeric() || "-._~:/?@!$&'()*+,;=%[]".contains(c);
    if address.len() > 2_000 || !address.chars().all(sign) {
        return Err(Fault::NotOne);
    }
    let (scheme, rest) = address.split_once("://").ok_or(Fault::NotOne)?;
    let safe = match scheme {
        "https" => true,
        "http" => false,
        _ => return Err(Fault::NotOne),
    };
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let (place, path) = rest.split_at(end);
    if place.contains('@') {
        return Err(Fault::Key);
    }
    let (host, port) = match place.strip_prefix('[') {
        Some(rest) => {
            let (host, port) = rest.split_once(']').ok_or(Fault::NotOne)?;
            (host, port.strip_prefix(':').or(port.is_empty().then_some("0")))
        }
        None => match place.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (place, Some("0")),
        },
    };
    if host.is_empty() || port.is_none_or(|port| port.parse::<u16>().is_err()) {
        return Err(Fault::NotOne);
    }
    if !(safe || is_here(host)) {
        return Err(Fault::Open);
    }
    let query = path.split_once('?').map_or("", |(_, query)| query);
    let holds = query.split('&').filter_map(|part| part.split_once('=')).any(|(name, value)| {
        let name: String =
            name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_lowercase();
        !value.is_empty() && KEYS.iter().any(|key| name == *key || name.ends_with(key))
    });
    if holds {
        return Err(Fault::Key);
    }
    // The door through which it is asked takes the same ones.
    desk_web::Address::of(address).map(|_| ()).ok_or(Fault::NotOne)
}

/// This computer.
fn is_here(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost") || ["127.0.0.1", "::1"].contains(&host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_safe_way_or_this_computer() {
        for good in [
            "https://n8n.example.com/mcp-server/http",
            "https://n8n.example.com:5678/mcp/4f?mode=read",
            "http://localhost:5678/mcp/x",
            "http://127.0.0.1/x",
            "http://[::1]:5678/",
            "https://example.com",
        ] {
            assert_eq!(check(good), Ok(()), "{good}");
        }
        for (bad, why) in [
            ("http://192.168.1.5:5678/mcp", Fault::Open),
            ("http://localhost.example.com/", Fault::Open),
            ("http://127.0.0.1.example.com/", Fault::Open),
            ("https://user:pass@example.com/", Fault::Key),
            ("https://localhost@example.com/", Fault::Key),
            ("https://example.com/mcp?api_key=1", Fault::Key),
            ("https://example.com/mcp?a=1&X-Token=2", Fault::Key),
            ("ftp://example.com", Fault::NotOne),
            ("example.com/mcp", Fault::NotOne),
            ("https://", Fault::NotOne),
            ("https://example.com:x/", Fault::NotOne),
            ("https://ex ample.com/", Fault::NotOne),
            ("https://ехample.com/", Fault::NotOne),
            ("https://example.com/#a", Fault::NotOne),
        ] {
            assert_eq!(check(bad), Err(why), "{bad}");
        }
    }
}
