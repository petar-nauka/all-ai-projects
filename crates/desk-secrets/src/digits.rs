//! Bytes as they stand in the file: two digits for each.

pub(crate) fn digits(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn bytes(digits: &str) -> Option<Vec<u8>> {
    let one = |digit: u8| char::from(digit).to_digit(16);
    let pairs = digits.as_bytes().chunks(2);
    pairs
        .map(|pair| match pair {
            [high, low] => Some((one(*high)? * 16 + one(*low)?) as u8),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_there_and_back() {
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(bytes(&digits(&all)).unwrap(), all);
        for wrong in ["0", "zz", "+1", "0я"] {
            assert!(bytes(wrong).is_none(), "{wrong}");
        }
    }
}
