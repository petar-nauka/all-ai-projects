//! What a sandbox like the `unelevated` one of Codex does with the pipe. It starts a program with a
//! token that may write only where the capabilities, the logon or everybody may, made in the same
//! way as `windows-sandbox-rs/src/token.rs` of Codex 0.180.0 makes it. Codex itself does not run.
mod common;

use common::{DESK_SECRET, KEY, desk};
use desk_words::name;
use std::fs::{self, File};
use std::io::Error;
use std::mem::zeroed;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation, WAIT_OBJECT_0,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{
    CreateRestrictedToken, CreateWellKnownSid, DISABLE_MAX_PRIVILEGE, GetSecurityDescriptorDacl,
    GetTokenInformation, LUA_TOKEN, SID_AND_ATTRIBUTES, SetTokenInformation, TOKEN_ALL_ACCESS,
    TOKEN_DEFAULT_DACL, TOKEN_GROUPS, TokenDefaultDacl, TokenLogonSid, WRITE_RESTRICTED,
    WinWorldSid,
};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, CreateProcessAsUserW, GetCurrentProcess,
    GetExitCodeProcess, OpenProcessToken, PROCESS_INFORMATION, STARTF_USESTDHANDLES, STARTUPINFOW,
    WaitForSingleObject,
};

fn good(done: i32) {
    assert!(done != 0, "{}", Error::last_os_error());
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// What `desk-secret list` says when it runs with such a token.
fn says(variable: &(&str, &str), restricted: bool, folder: &Path) -> String {
    let said = folder.join(format!("said-{restricted}"));
    let output = File::create(&said).unwrap();
    // SAFETY: each call gets handles that are open and buffers that are as long as is said; all
    // of them live until the end of the block.
    unsafe {
        let mut own: HANDLE = null_mut();
        good(OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &mut own));
        let own = OwnedHandle::from_raw_handle(own);
        let (mut everybody, mut length) = ([0u64; 16], 128);
        good(CreateWellKnownSid(
            WinWorldSid,
            null_mut(),
            everybody.as_mut_ptr().cast(),
            &mut length,
        ));
        let mut groups = [0u64; 64];
        let size = size_of_val(&groups) as u32;
        good(GetTokenInformation(
            own.as_raw_handle(),
            TokenLogonSid,
            groups.as_mut_ptr().cast(),
            size,
            &mut length,
        ));
        let logon = (*groups.as_ptr().cast::<TOKEN_GROUPS>()).Groups[0].Sid;
        let list = [everybody.as_mut_ptr().cast(), logon]
            .map(|sid| SID_AND_ATTRIBUTES { Sid: sid, Attributes: 0 });
        let (flags, count) = if restricted {
            (DISABLE_MAX_PRIVILEGE | LUA_TOKEN | WRITE_RESTRICTED, 2)
        } else {
            (DISABLE_MAX_PRIVILEGE | LUA_TOKEN, 0)
        };
        let mut token: HANDLE = null_mut();
        good(CreateRestrictedToken(
            own.as_raw_handle(),
            flags,
            0,
            null(),
            0,
            null(),
            count,
            list.as_ptr(),
            &mut token,
        ));
        let token = OwnedHandle::from_raw_handle(token);
        // What the program makes for itself is open to its own logon, as Codex does it too. With
        // the rule that it has by itself the program cannot even begin.
        let mut text = null_mut();
        good(ConvertSidToStringSidW(logon, &mut text));
        let length = (0..).take_while(|&i| *text.add(i) != 0).count();
        let logon = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
        let rule = wide(&format!("D:(A;;GA;;;{logon})(A;;RC;;;OW)"));
        let (mut rules, mut list, mut there, mut own) = (null_mut(), null_mut(), 0, 0);
        good(ConvertStringSecurityDescriptorToSecurityDescriptorW(
            rule.as_ptr(),
            SDDL_REVISION_1,
            &mut rules,
            null_mut(),
        ));
        good(GetSecurityDescriptorDacl(rules, &mut there, &mut list, &mut own));
        let list = TOKEN_DEFAULT_DACL { DefaultDacl: list };
        let size = size_of::<TOKEN_DEFAULT_DACL>() as u32;
        good(SetTokenInformation(
            token.as_raw_handle(),
            TokenDefaultDacl,
            (&raw const list).cast(),
            size,
        ));

        let mut line = wide(&format!("\"{DESK_SECRET}\" list"));
        let variables = format!(
            "{}={}\0SystemRoot={}\0",
            variable.0,
            variable.1,
            std::env::var("SystemRoot").unwrap()
        );
        let variables = wide(&variables);
        good(SetHandleInformation(
            output.as_raw_handle(),
            HANDLE_FLAG_INHERIT,
            HANDLE_FLAG_INHERIT,
        ));
        let mut info: STARTUPINFOW = zeroed();
        info.cb = size_of::<STARTUPINFOW>() as u32;
        info.dwFlags = STARTF_USESTDHANDLES;
        info.hStdOutput = output.as_raw_handle();
        info.hStdError = output.as_raw_handle();
        let mut new: PROCESS_INFORMATION = zeroed();
        good(CreateProcessAsUserW(
            token.as_raw_handle(),
            wide(DESK_SECRET).as_ptr(),
            line.as_mut_ptr(),
            null(),
            null(),
            1,
            CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
            variables.as_ptr().cast(),
            null(),
            &info,
            &mut new,
        ));
        drop(OwnedHandle::from_raw_handle(new.hThread));
        let process = OwnedHandle::from_raw_handle(new.hProcess);
        assert_eq!(WaitForSingleObject(process.as_raw_handle(), 20_000), WAIT_OBJECT_0);
        let mut code = 0;
        good(GetExitCodeProcess(process.as_raw_handle(), &mut code));
        println!("restricted: {restricted}, code {code:#x}");
    }
    fs::read_to_string(said).unwrap()
}

#[test]
fn a_token_that_may_not_write_does_not_reach_the_pipe() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    let variable = (desk_secret_use::VARIABLE, talk.word.as_str());
    // The same start without that list reaches it, and is then no part of the session.
    let reached = says(&variable, false, &desk.root);
    assert_eq!(
        reached,
        concat!("desk-secret: this is not a running session of \"", name!(), "\"\n")
    );
    let refused = says(&variable, true, &desk.root);
    assert_eq!(
        refused,
        concat!(
            "desk-secret: cannot reach \"",
            name!(),
            "\" from inside a sandbox; this command has to run outside it\n"
        )
    );
}
