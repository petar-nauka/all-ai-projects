//! OpenCode gives a file before and after. The page shows lines that go and lines that come.

/// Around a change.
const NEAR: usize = 3;
/// Two texts whose lines give more pairs than this are not compared line by line.
const MOST: usize = 4_000_000;

/// ` `, `-` or `+` before each line. Where something that is the same is left out stands `@@` with the
/// number of the next line in the new file.
pub(crate) fn lines(old: &str, new: &str) -> String {
    let (a, b): (Vec<_>, Vec<_>) = (old.lines().collect(), new.lines().collect());
    let begin = a.iter().zip(&b).take_while(|(one, other)| one == other).count();
    let ends = a[begin..].iter().rev().zip(b[begin..].iter().rev());
    let end = ends.take_while(|(one, other)| one == other).count();
    let mut all: Vec<(char, &str)> = a[..begin].iter().map(|line| (' ', *line)).collect();
    all.extend(middle(&a[begin..a.len() - end], &b[begin..b.len() - end]));
    all.extend(a[a.len() - end..].iter().map(|line| (' ', *line)));
    if all.iter().all(|(sign, _)| *sign == ' ') {
        // Only what `lines` does not see: the end of the last line, or the kind of the ends.
        return if old == new { String::new() } else { "@@ \\r\\n, \\n\n".into() };
    }
    let changed: Vec<_> = (0..all.len()).filter(|at| all[*at].0 != ' ').collect();
    let (mut out, mut line, mut hidden, mut next) = (String::new(), 1, false, 0);
    for (at, (sign, text)) in all.iter().enumerate() {
        while changed.get(next).is_some_and(|c| c + NEAR < at) {
            next += 1;
        }
        if changed.get(next).is_some_and(|c| c.abs_diff(at) <= NEAR) {
            if std::mem::take(&mut hidden) {
                out += &format!("@@ {line}\n");
            }
            out.push(*sign);
            out += text;
            out.push('\n');
        } else {
            hidden = true;
        }
        line += usize::from(*sign != '-');
    }
    out
}

fn middle<'a>(a: &[&'a str], b: &[&'a str]) -> Vec<(char, &'a str)> {
    let gone = |from: &[&'a str]| from.iter().map(|line| ('-', *line)).collect::<Vec<_>>();
    let came = |from: &[&'a str]| from.iter().map(|line| ('+', *line)).collect::<Vec<_>>();
    if a.len().saturating_mul(b.len()) > MOST {
        return [gone(a), came(b)].concat();
    }
    // The longest part that both have, from each pair of places to the ends.
    let wide = b.len() + 1;
    let mut same = vec![0_u32; (a.len() + 1) * wide];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            same[i * wide + j] = if a[i] == b[j] {
                same[(i + 1) * wide + j + 1] + 1
            } else {
                same[(i + 1) * wide + j].max(same[i * wide + j + 1])
            };
        }
    }
    let (mut i, mut j, mut all) = (0, 0, vec![]);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            all.push((' ', a[i]));
            (i, j) = (i + 1, j + 1);
        } else if same[(i + 1) * wide + j] >= same[i * wide + j + 1] {
            all.push(('-', a[i]));
            i += 1;
        } else {
            all.push(('+', b[j]));
            j += 1;
        }
    }
    [all, gone(&a[i..]), came(&b[j..])].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_and_what_comes_with_its_neighbours() {
        assert_eq!(lines("", "a\nb\n"), "+a\n+b\n");
        assert_eq!(lines("a\nb\n", ""), "-a\n-b\n");
        assert_eq!(lines("a\nb\nc\n", "a\nx\nc\n"), " a\n-b\n+x\n c\n");
        assert_eq!(lines("a\n", "a\n"), "");
        assert_ne!(lines("a\r\n", "a\n"), "", "a change that cannot be seen is told");
    }

    #[test]
    fn far_from_a_change_nothing_is_shown_and_the_line_is_named() {
        let old: String = (1..=30).map(|n| format!("{n}\n")).collect();
        let new = old.replace("20\n", "twenty\n");
        assert_eq!(lines(&old, &new), "@@ 17\n 17\n 18\n 19\n-20\n+twenty\n 21\n 22\n 23\n");
        let twice = new.replace("5\n6\n", "5\nnew\n6\n");
        assert!(
            lines(&old, &twice).starts_with("@@ 3\n 3\n 4\n 5\n+new\n 6\n 7\n 8\n@@ 18\n 17\n")
        );
    }

    #[test]
    fn two_large_files_are_still_told_whole() {
        let of = |word: &str| (0..3_000).map(|n| format!("{word}{n}\n")).collect::<String>();
        let said = lines(&of("a"), &of("b"));
        assert_eq!(said.lines().filter(|l| l.starts_with('-')).count(), 3_000);
        assert_eq!(said.lines().filter(|l| l.starts_with('+')).count(), 3_000);
    }
}
