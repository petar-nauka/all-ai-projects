//! The Ctrl keys of PowerShell with a layout that is not Latin.
//!
//! PSReadLine, which reads the line in PowerShell, names a Ctrl key by the letter that the key
//! writes: with a Bulgarian layout Ctrl+C is "Ctrl+ц" to it, a key that does nothing, and the
//! letter goes into the line (PowerShell/PSReadLine, issue 1393). So a PowerShell is started
//! with the same keys under those names too. That is said to the one process on its command
//! line: nothing is written on the disk, and the profile of the user is not touched.

use desk_pty::Start;
use std::ffi::OsString;
use std::ptr::null_mut;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayout, GetKeyboardLayoutList, HKL, MAPVK_VK_TO_VSC, MapVirtualKeyExW, ToUnicodeEx,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

/// A letter of a layout and the Latin letter of the same key.
type Pair = (char, char);

/// Changes nothing when `start` is not a PowerShell that somebody types in, or when every
/// layout of the user is Latin.
pub fn with_ctrl_keys(start: &mut Start) {
    let name = start.program.file_name().unwrap_or_default();
    if !["powershell.exe", "pwsh.exe"].iter().any(|p| name.eq_ignore_ascii_case(p)) {
        return;
    }
    if let Some(all) = arguments_with(&start.arguments, &first_of_each(layouts())) {
        start.arguments = all;
    }
}

/// The arguments with the keys said after them, or nothing if they must stay as they are.
fn arguments_with(arguments: &[OsString], pairs: &[Pair]) -> Option<Vec<OsString>> {
    if pairs.is_empty() {
        return None;
    }
    let is = |argument: &OsString, name: &str| argument.eq_ignore_ascii_case(name);
    let plain = |a: &OsString| ["-NoLogo", "-NoProfile", "-NoExit"].iter().any(|name| is(a, name));
    let keys = keys(pairs);
    let mut all = arguments.to_vec();
    match arguments {
        [before @ .., command, text]
            if is(command, "-Command")
                && !is(text, "-")
                && before.iter().all(plain)
                && before.iter().any(|a| is(a, "-NoExit")) =>
        {
            let last = all.last_mut()?;
            last.push("; ");
            last.push(keys);
        }
        _ if arguments.iter().all(plain) => {
            if !arguments.iter().any(|a| is(a, "-NoExit")) {
                all.push("-NoExit".into());
            }
            all.extend(["-Command".into(), keys.into()]);
        }
        _ => return None,
    }
    Some(all)
}

/// What PowerShell is told: each Ctrl key does under the letter of the layout what it does
/// under the Latin one, after the profile of the user has had its say. A key that does nothing
/// there writes its control character, as with an English layout. The names are compared with
/// their case: "Ctrl+C" is another key, with Shift.
fn keys(pairs: &[Pair]) -> String {
    let pairs: Vec<_> = pairs.iter().map(|(own, latin)| format!("'{own}{latin}'")).collect();
    format!(
        "& {{ if (-not (Get-Module PSReadLine)) {{ return }}; \
         $all = New-Object Collections.Hashtable; \
         foreach ($key in Get-PSReadLineKeyHandler -Bound) {{ $all[$key.Key] = $key.Function }}; \
         foreach ($pair in {}) {{ try {{ \
         $own = 'Ctrl+' + $pair[0]; $latin = 'Ctrl+' + $pair[1]; \
         if ($all[$own]) {{ continue }}; \
         if ($all[$latin]) {{ Set-PSReadLineKeyHandler -Chord $own -Function $all[$latin] -ErrorAction Stop }} \
         else {{ Set-PSReadLineKeyHandler -Chord $own -BriefDescription $latin -ErrorAction Stop -ScriptBlock \
         ([scriptblock]::Create('[Microsoft.PowerShell.PSConsoleReadLine]::Insert([string][char]' + \
         ([int]$pair[1] - 96) + ')')) }} \
         }} catch {{ }} }} }}",
        pairs.join(",")
    )
}

fn first_of_each(layouts: impl IntoIterator<Item = Vec<Pair>>) -> Vec<Pair> {
    let mut pairs: Vec<Pair> = vec![];
    for (own, latin) in layouts.into_iter().flatten() {
        if pairs.iter().all(|(known, _)| *known != own) {
            pairs.push((own, latin));
        }
    }
    pairs
}

/// The letters of the layouts of the user, the one that is on now first: a new program starts
/// with that one. The layouts are only read.
fn layouts() -> Vec<Vec<Pair>> {
    let mut all: [HKL; 32] = [null_mut(); 32];
    // SAFETY: the list has room for as many as are asked for; a window that is gone gives the
    // thread 0, which is this one.
    let (now, count) = unsafe {
        let thread = GetWindowThreadProcessId(GetForegroundWindow(), null_mut());
        (GetKeyboardLayout(thread), GetKeyboardLayoutList(all.len() as i32, all.as_mut_ptr()))
    };
    let listed = &all[..usize::try_from(count).unwrap_or(0).min(all.len())];
    std::iter::once(now).chain(listed.iter().copied()).map(letters).collect()
}

fn letters(layout: HKL) -> Vec<Pair> {
    let letter = |latin: char| {
        let key = latin.to_ascii_uppercase() as u32;
        let (nothing_held, mut out) = ([0u8; 256], [0u16; 8]);
        // SAFETY: the sizes are those of the two buffers. 4: the state of the keyboard, a dead
        // key that waits for its letter, stays as it is.
        let written = unsafe {
            let place = MapVirtualKeyExW(key, MAPVK_VK_TO_VSC, layout);
            let (state, size) = (nothing_held.as_ptr(), out.len() as i32);
            ToUnicodeEx(key, place, state, out.as_mut_ptr(), size, 4, layout)
        };
        let own = char::from_u32(u32::from(out[0]))?;
        (written == 1 && !own.is_ascii() && own.is_alphabetic()).then_some((own, latin))
    };
    ('a'..='z').filter_map(letter).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_pty::Size;
    use std::process::Command;

    const PAIRS: [Pair; 2] = [('ц', 'c'), ('д', 'd')];

    fn given(arguments: &[&str]) -> Option<Vec<String>> {
        let arguments: Vec<_> = arguments.iter().map(OsString::from).collect();
        let all = arguments_with(&arguments, &PAIRS)?;
        Some(all.into_iter().map(|a| a.into_string().unwrap()).collect())
    }

    #[test]
    fn a_plain_powershell_gets_a_command_and_stays_open() {
        let all = given(&["-NoLogo"]).unwrap();
        assert_eq!(all[..3], ["-NoLogo", "-NoExit", "-Command"]);
        assert!(all[3].contains("'цc','дd'"), "{}", all[3]);
        assert_eq!(all.len(), 4);
        assert_eq!(given(&[]).unwrap()[..2], ["-NoExit", "-Command"]);
    }

    #[test]
    fn a_command_that_is_there_runs_first_and_as_it_was() {
        let all = given(&["-nologo", "-NoProfile", "-NoExit", "-Command", "'one'"]).unwrap();
        assert_eq!(all[..4], ["-nologo", "-NoProfile", "-NoExit", "-Command"]);
        assert!(all[4].starts_with("'one'; "), "{}", all[4]);
        assert!(all[4].contains("'цc','дd'"));
        assert_eq!(all.len(), 5);
    }

    #[test]
    fn a_powershell_that_nobody_types_in_or_that_is_not_understood_is_left_alone() {
        for arguments in [
            &["-Command", "'one'"][..],
            &["-NoExit", "-Command", "-"],
            &["-NoExit", "-Command", "echo", "one"],
            &["-NoExit", "-Command"],
            &["-NoExit", "-File", "x.ps1"],
            &["-NoExit", "-c", "'one'"],
            &["-EncodedCommand", "AAAA"],
            &["-NonInteractive"],
            &["x.ps1"],
        ] {
            assert_eq!(given(arguments), None, "{arguments:?}");
        }
    }

    #[test]
    fn with_latin_layouts_only_nothing_is_added() {
        assert_eq!(arguments_with(&["-NoLogo".into()], &[]), None);
    }

    #[test]
    fn no_quote_that_a_command_line_would_break() {
        assert!(!given(&[]).unwrap()[2].contains('"'));
    }

    #[test]
    fn the_first_layout_decides_what_a_letter_is() {
        let layouts = [vec![('ц', 'c')], vec![], vec![('ц', 'w'), ('ъ', 'c')]];
        assert_eq!(first_of_each(layouts), [('ц', 'c'), ('ъ', 'c')]);
    }

    #[test]
    fn another_program_starts_as_before() {
        for program in [r"C:\Windows\System32\cmd.exe", r"C:\x\claude.exe", r"C:\powershell.exe\x"]
        {
            let mut start = Start {
                program: program.into(),
                arguments: vec!["-NoLogo".into()],
                folder: r"C:\".into(),
                variables: vec![],
                size: Size { columns: 80, rows: 25 },
            };
            with_ctrl_keys(&mut start);
            assert_eq!(start.arguments, ["-NoLogo"], "{program}");
        }
    }

    /// The real PowerShell, with no profile and with nothing typed in it. "Ctrl+D" is the key
    /// with Shift.
    #[test]
    fn powershell_takes_the_keys_as_they_are_with_an_english_layout() {
        let other = "Set-PSReadLineKeyHandler -Chord Ctrl+D -Function Undo";
        let mut all = given(&["-NoLogo", "-NoProfile", "-NoExit", "-Command", other]).unwrap();
        let seen = "; Get-PSReadLineKeyHandler -Bound | Where-Object { $_.Key -cmatch '[а-я]$' } | \
                    ForEach-Object { '{0:X4}={1}' -f [int]$_.Key[-1], $_.Function }; $p; exit";
        all.last_mut().unwrap().push_str(seen);
        let answer = Command::new("powershell.exe").args(&all).output().unwrap();
        let text = String::from_utf8_lossy(&answer.stdout);
        let mut lines: Vec<_> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        lines.sort();
        assert_eq!(lines, ["0434=Ctrl+d", "0446=CopyOrCancelLine"], "{answer:?}");
    }
}
