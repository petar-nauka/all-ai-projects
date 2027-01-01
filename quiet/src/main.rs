//! desk-quiet: starts a program on a desktop of Windows of its own, which is never shown.
//!
//! `desk-quiet.exe <program> [arguments…]`
//!
//! The program gets the environment, the folder and the standard handles of the launcher. It and
//! every process that it starts live on a desktop that is not shown, so none of their windows is
//! on the screen and none of them can take the front or the keyboard. All that one script starts
//! shares one such desktop, as it shares the screen today: a second start finds the first.
//!
//! The launcher stays as the parent, and a script holds it as it holds the program today:
//! - when the program ends, the launcher ends with its exit code, and what the program left
//!   running is left as it is;
//! - when the launcher is ended (`child.kill()`), the program ends at once, and what it started is
//!   left to end as it does today when the program is ended: the WebView by itself;
//! - when the launcher is asked to close as a window is (`taskkill /PID` without `/F`), it passes
//!   the request on to the window of the program;
//! - when the process that started the launcher is gone, the launcher ends the program and all that
//!   it started: nothing stays where nobody can see it.
//!
//! Environment:
//! - `DESK_QUIET_SHOW`: anything but empty and `0` starts the program the usual way, on the
//!   desktop that is seen. Then a program that outlives its script stays, as it does today.
//! - `DESK_QUIET_DESKTOP`: the name of the desktop. Without it the desktop is the one of the
//!   process that started the launcher: one for a script.
//! - `DESK_QUIET_END_ALL`: anything but empty and `0`: when the launcher is ended, all that the
//!   program started ends at once with it.
//! - `DESK_QUIET_PID_FILE`: a file that gets the process number of the program.
#![windows_subsystem = "windows"]

use std::{
    env, fs, mem, process, ptr,
    sync::atomic::{AtomicIsize, AtomicU32, Ordering},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

use windows_sys::{
    Win32::{
        Foundation::{
            CloseHandle, FILETIME, GENERIC_ALL, GetLastError, HANDLE, HWND, INVALID_HANDLE_VALUE,
            LPARAM, LRESULT, WAIT_OBJECT_0, WPARAM,
        },
        System::{
            Console::{GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE},
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                TH32CS_SNAPPROCESS,
            },
            Environment::GetCommandLineW,
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
                JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
            },
            LibraryLoader::GetModuleHandleW,
            StationsAndDesktops::{
                CreateDesktopW, GetProcessWindowStation, GetUserObjectInformationW,
                SetThreadDesktop, UOI_NAME,
            },
            Threading::{
                CREATE_NO_WINDOW, CREATE_SUSPENDED, CreateProcessW, GetCurrentProcess,
                GetCurrentProcessId, GetExitCodeProcess, GetProcessTimes, INFINITE, OpenProcess,
                PROCESS_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
                ResumeThread, STARTF_FORCEOFFFEEDBACK, STARTF_USESTDHANDLES, STARTUPINFOW,
                TerminateProcess,
            },
        },
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DispatchMessageW, EnumWindows, GW_OWNER, GWL_EXSTYLE,
            GetWindow, GetWindowLongW, GetWindowThreadProcessId, IsWindowVisible, MSG,
            MsgWaitForMultipleObjects, PM_NOREMOVE, PM_REMOVE, PeekMessageW, PostMessageW,
            QS_ALLINPUT, RegisterClassW, WM_CLOSE, WNDCLASSW, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
            WS_EX_TOOLWINDOW,
        },
    },
    core::BOOL,
};

/// The exit codes of the launcher itself. Every other code is the one of the program.
const NOTHING_TO_START: u32 = 0xDE5C_0001;
const NO_DESKTOP: u32 = 0xDE5C_0002;
const NOT_STARTED: u32 = 0xDE5C_0003;
const NOT_HELD: u32 = 0xDE5C_0004;
const STARTER_GONE: u32 = 0xDE5C_0005;

/// The desktop of the program, for the thread that passes a closing on. 0: the one that is seen.
static DESKTOP: AtomicIsize = AtomicIsize::new(0);
/// The process number of the program.
static PROGRAM: AtomicU32 = AtomicU32::new(0);

fn fail(code: u32, what: &str) -> ! {
    eprintln!("desk-quiet: {what} (Windows error {})", unsafe {
        GetLastError()
    });
    process::exit(code as i32)
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// What follows the launcher's own name in the command line, exactly as it was written. It starts
/// with the program, quoted if its path has a space, as Node writes it.
fn rest_of_command_line() -> Vec<u16> {
    let mut all = Vec::new();
    unsafe {
        let mut at = GetCommandLineW();
        while *at != 0 {
            all.push(*at);
            at = at.add(1);
        }
    }
    let (quote, space, tab) = (u16::from(b'"'), u16::from(b' '), u16::from(b'\t'));
    let mut i = 0;
    if all.first() == Some(&quote) {
        i = 1;
        while i < all.len() && all[i] != quote {
            i += 1;
        }
        i = (i + 1).min(all.len());
    } else {
        while i < all.len() && all[i] != space && all[i] != tab {
            i += 1;
        }
    }
    while i < all.len() && (all[i] == space || all[i] == tab) {
        i += 1;
    }
    all[i..].to_vec()
}

/// The name of the window station of this process: `WinSta0` for a person at the computer.
fn station() -> Vec<u16> {
    let mut name = [0u16; 256];
    let mut needed = 0u32;
    let ok = unsafe {
        GetUserObjectInformationW(
            GetProcessWindowStation() as HANDLE,
            UOI_NAME,
            name.as_mut_ptr().cast(),
            mem::size_of_val(&name) as u32,
            &mut needed,
        )
    };
    if ok == 0 {
        return "WinSta0".encode_utf16().collect();
    }
    name.iter().copied().take_while(|c| *c != 0).collect()
}

fn born(process: HANDLE) -> Option<u64> {
    let mut times = [FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    }; 4];
    let [a, b, c, d] = &mut times;
    if unsafe { GetProcessTimes(process, a, b, c, d) } == 0 {
        return None;
    }
    Some((u64::from(times[0].dwHighDateTime) << 32) | u64::from(times[0].dwLowDateTime))
}

/// The process that started the launcher: a handle to see when it ends, its number, and when it
/// was made.
struct Starter {
    handle: HANDLE,
    number: u32,
    made: u64,
}

/// The process that started the launcher. None if it is gone already, if Windows does not let it
/// be watched, or if its number belongs by now to a younger process.
fn starter() -> Option<Starter> {
    unsafe {
        let me = GetCurrentProcessId();
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if all == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut one: PROCESSENTRY32W = mem::zeroed();
        one.dwSize = mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut parent = 0;
        let mut more = Process32FirstW(all, &mut one);
        while more != 0 {
            if one.th32ProcessID == me {
                parent = one.th32ParentProcessID;
                break;
            }
            more = Process32NextW(all, &mut one);
        }
        CloseHandle(all);
        if parent == 0 {
            return None;
        }
        let handle = OpenProcess(
            PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
            0,
            parent,
        );
        if handle.is_null() {
            return None;
        }
        match (born(handle), born(GetCurrentProcess())) {
            (Some(theirs), Some(mine)) if theirs <= mine => Some(Starter {
                handle,
                number: parent,
                made: theirs,
            }),
            _ => {
                CloseHandle(handle);
                None
            }
        }
    }
}

/// `taskkill /PID` without `/F` sends a closing to one window of a process: the one on top. The
/// launcher has one window, never shown, to receive it, and passes it on.
unsafe extern "system" fn window(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if message == WM_CLOSE {
        thread::spawn(pass_the_closing);
        return 0;
    }
    unsafe { DefWindowProcW(hwnd, message, w, l) }
}

/// The window of the program that gets the closing.
struct Choice {
    program: u32,
    /// The top one that a person could close: it would have a button on the bar of Windows.
    of_a_person: HWND,
    /// The top one of any kind.
    any: HWND,
}

/// A message reaches a window only from a thread on its desktop.
///
/// On the desktop that is seen, the window on top of a program is the one a person works in, and
/// `taskkill` closes that. On a desktop that is not shown Windows puts small windows of its own
/// above it (the sign of the keyboard language), so the launcher looks for the top window that a
/// person could close. A program that has none gets the closing in its top window, as from
/// `taskkill`.
fn pass_the_closing() {
    let desktop = DESKTOP.load(Ordering::SeqCst);
    let mut choice = Choice {
        program: PROGRAM.load(Ordering::SeqCst),
        of_a_person: ptr::null_mut(),
        any: ptr::null_mut(),
    };
    unsafe {
        if desktop != 0 && SetThreadDesktop(desktop as _) == 0 {
            return;
        }
        EnumWindows(Some(choose), ptr::from_mut(&mut choice) as LPARAM);
        let to = if choice.of_a_person.is_null() {
            choice.any
        } else {
            choice.of_a_person
        };
        if !to.is_null() {
            PostMessageW(to, WM_CLOSE, 0, 0);
        }
    }
}

unsafe extern "system" fn choose(hwnd: HWND, choice: LPARAM) -> BOOL {
    unsafe {
        let choice = &mut *(choice as *mut Choice);
        let mut owner = 0u32;
        GetWindowThreadProcessId(hwnd, &mut owner);
        if owner != choice.program {
            return 1;
        }
        if choice.any.is_null() {
            choice.any = hwnd;
        }
        // The rule of the bar of Windows: shown, and either marked as a window of a program, or
        // not owned, not a tool window and able to be the active one.
        let more = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let on_the_bar = more & WS_EX_APPWINDOW != 0
            || (GetWindow(hwnd, GW_OWNER).is_null()
                && more & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) == 0);
        if IsWindowVisible(hwnd) != 0 && on_the_bar {
            choice.of_a_person = hwnd;
            return 0;
        }
    }
    1
}

fn main() {
    // Windows shows the busy pointer for a program that has just started until it asks for its
    // first message. So that is the first thing done.
    let mut message: MSG = unsafe { mem::zeroed() };
    unsafe { PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_NOREMOVE) };

    let mut command = rest_of_command_line();
    if command.is_empty() {
        fail(
            NOTHING_TO_START,
            "no program was named: desk-quiet.exe <program> [arguments]",
        );
    }
    command.push(0);

    let on = |name: &str| env::var_os(name).is_some_and(|v| !v.is_empty() && v != "0");
    let shown = on("DESK_QUIET_SHOW");
    let end_all = on("DESK_QUIET_END_ALL");
    let starter = starter();

    // The desktop. It lives while a handle to it is open or a process is on it.
    let mut place: Vec<u16> = Vec::new();
    if !shown {
        let name = match (env::var("DESK_QUIET_DESKTOP"), &starter) {
            (Ok(name), _) if !name.is_empty() => name,
            // One desktop for all that one script starts. The WebView of a second start on the
            // same data joins the browser of the first, and that it can do only on one desktop.
            (_, Some(starter)) => format!("desk-quiet-{}-{:x}", starter.number, starter.made),
            _ => {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_millis());
                format!("desk-quiet-{}-{now:x}", process::id())
            }
        };
        if name.contains('\\') {
            fail(NO_DESKTOP, "the name of a desktop has no backslash");
        }
        let desktop = unsafe {
            CreateDesktopW(
                wide(&name).as_ptr(),
                ptr::null(),
                ptr::null(),
                0,
                GENERIC_ALL,
                ptr::null(),
            )
        };
        if desktop.is_null() {
            fail(NO_DESKTOP, "the desktop could not be made");
        }
        DESKTOP.store(desktop as isize, Ordering::SeqCst);
        place = station();
        place.push(u16::from(b'\\'));
        place.extend(name.encode_utf16());
        place.push(0);
    }

    // Two jobs, one inside the other. When the last handle to a job that is so marked closes,
    // Windows ends every process in it, and the launcher holds the only handles.
    // - `own` holds the program alone: what the program starts leaves it. Ending the launcher in
    //   any way ends the program, as ending the program does today.
    // - `all` holds the program and all that it starts. It is ended when the script is gone, and,
    //   if DESK_QUIET_END_ALL says so, when the launcher is ended.
    let all = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    let own = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    let mark = |job: HANDLE, how: u32| unsafe {
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = how;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            ptr::from_ref(&limits).cast(),
            mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    };
    if all.is_null()
        || own.is_null()
        || mark(
            own,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK,
        ) == 0
        || mark(
            all,
            if end_all {
                JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            } else {
                0
            },
        ) == 0
    {
        fail(NOT_HELD, "the jobs that hold the program could not be made");
    }

    let mut start: STARTUPINFOW = unsafe { mem::zeroed() };
    start.cb = mem::size_of::<STARTUPINFOW>() as u32;
    start.dwFlags = STARTF_USESTDHANDLES;
    unsafe {
        start.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
        start.hStdOutput = GetStdHandle(STD_OUTPUT_HANDLE);
        start.hStdError = GetStdHandle(STD_ERROR_HANDLE);
    }
    let mut how = CREATE_SUSPENDED;
    if !shown {
        start.lpDesktop = place.as_mut_ptr();
        // No busy pointer on the screen for a program that will not be seen.
        start.dwFlags |= STARTF_FORCEOFFFEEDBACK;
        // A console program gets no console window. Windows 11 would give that window to Windows
        // Terminal, which opens on the desktop that is seen. A program with a window of its own
        // is not touched by this.
        how |= CREATE_NO_WINDOW;
    }
    let mut made: PROCESS_INFORMATION = unsafe { mem::zeroed() };
    let ok = unsafe {
        CreateProcessW(
            ptr::null(),
            command.as_mut_ptr(),
            ptr::null(),
            ptr::null(),
            1,
            how,
            ptr::null(),
            ptr::null(),
            &start,
            &mut made,
        )
    };
    if ok == 0 {
        fail(NOT_STARTED, "the program could not be started");
    }
    // The outer job first: a job is put inside another by giving it a process of the other.
    if unsafe { AssignProcessToJobObject(all, made.hProcess) } == 0
        || unsafe { AssignProcessToJobObject(own, made.hProcess) } == 0
    {
        let error = unsafe { GetLastError() };
        unsafe { TerminateProcess(made.hProcess, NOT_HELD) };
        eprintln!("desk-quiet: the program could not be put in its jobs (Windows error {error})");
        process::exit(NOT_HELD as i32);
    }
    PROGRAM.store(made.dwProcessId, Ordering::SeqCst);
    if let Some(file) = env::var_os("DESK_QUIET_PID_FILE").filter(|f| !f.is_empty()) {
        let _ = fs::write(file, made.dwProcessId.to_string());
    }

    // The window that hears a closing. It is never shown.
    let class = wide("desk-quiet");
    unsafe {
        let module = GetModuleHandleW(ptr::null());
        let mut kind: WNDCLASSW = mem::zeroed();
        kind.lpfnWndProc = Some(window);
        kind.hInstance = module;
        kind.lpszClassName = class.as_ptr();
        RegisterClassW(&kind);
        CreateWindowExW(
            0,
            class.as_ptr(),
            class.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            module,
            ptr::null(),
        );
    }

    // A program that is seen may outlive its script, as it does today. One that is not seen may not.
    let mut watched = vec![made.hProcess];
    if !shown {
        watched.extend(starter.map(|s| s.handle));
    }

    unsafe {
        ResumeThread(made.hThread);
        CloseHandle(made.hThread);
    }

    loop {
        let woke = unsafe {
            MsgWaitForMultipleObjects(
                watched.len() as u32,
                watched.as_ptr(),
                0,
                INFINITE,
                QS_ALLINPUT,
            )
        };
        if woke == WAIT_OBJECT_0 {
            let mut code = 0u32;
            unsafe { GetExitCodeProcess(made.hProcess, &mut code) };
            // What the program left running is not ended here: a trial that looks for what stays
            // after a window must find it, and the WebView ends by itself, as it does today.
            mark(all, 0);
            process::exit(code as i32);
        } else if woke == WAIT_OBJECT_0 + watched.len() as u32 {
            while unsafe { PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
                unsafe { DispatchMessageW(&message) };
            }
        } else {
            // The starter is gone, or the wait itself failed: the program and all that it started end.
            unsafe { TerminateJobObject(all, STARTER_GONE) };
            process::exit(STARTER_GONE as i32);
        }
    }
}
