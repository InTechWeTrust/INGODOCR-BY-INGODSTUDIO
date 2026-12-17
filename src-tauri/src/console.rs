// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Output for a program that never opens a console of its own. Pipes and files given by the caller are used as
//! they are; when output is not redirected and the program was started from a terminal, it writes into that
//! terminal (AttachConsole to the parent). Started from Explorer, nothing appears and nothing is printed.

#[cfg(windows)]
pub fn attach() {
    use windows_sys::Win32::{
        Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE},
        Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING},
        System::Console::{
            ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
        },
    };
    let missing = |h: HANDLE| h.is_null() || h == INVALID_HANDLE_VALUE;
    // SAFETY: plain Win32 calls on this process's own standard handles.
    unsafe {
        let (out, err) = (GetStdHandle(STD_OUTPUT_HANDLE), GetStdHandle(STD_ERROR_HANDLE));
        if !missing(out) && !missing(err) {
            return;
        }
        if AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
            return;
        }
        let name: Vec<u16> = "CONOUT$\0".encode_utf16().collect();
        let con = CreateFileW(
            name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        if missing(con) {
            return;
        }
        if missing(out) {
            SetStdHandle(STD_OUTPUT_HANDLE, con);
        }
        if missing(err) {
            SetStdHandle(STD_ERROR_HANDLE, con);
        }
    }
}

#[cfg(not(windows))]
pub fn attach() {}

/// A small message window (used only when the program is opened with no arguments).
#[cfg(windows)]
pub fn notice(title: &str, text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MessageBoxW};
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (t, m) = (wide(title), wide(text));
    // SAFETY: both strings are NUL-terminated and live for the call.
    unsafe {
        MessageBoxW(std::ptr::null_mut(), m.as_ptr(), t.as_ptr(), MB_OK | MB_ICONINFORMATION);
    }
}

#[cfg(not(windows))]
pub fn notice(_title: &str, text: &str) {
    println!("{text}");
}
