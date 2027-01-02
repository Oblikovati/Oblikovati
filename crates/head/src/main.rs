// SPDX-License-Identifier: GPL-2.0-only
// A Windows desktop application must not open a console window of its own.
#![cfg_attr(windows, windows_subsystem = "windows")]
use std::{io, process::ExitCode};

/// A GUI-subsystem executable starts without standard handles; when a terminal launched it,
/// reattach that terminal so command-line output and errors still reach it.
#[cfg(windows)]
#[allow(unsafe_code)]
mod parent_console {
    use std::{ffi::c_void, fs::OpenOptions, os::windows::io::IntoRawHandle};

    type Handle = *mut c_void;
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    const STD_OUTPUT_HANDLE: u32 = -11_i32 as u32;
    const STD_ERROR_HANDLE: u32 = -12_i32 as u32;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
        fn GetStdHandle(standard_handle: u32) -> Handle;
        fn SetStdHandle(standard_handle: u32, handle: Handle) -> i32;
    }
    fn unset(handle: Handle) -> bool {
        handle.is_null() || handle as isize == -1
    }
    /// Keep redirected or piped handles untouched; only fill in missing ones from the parent console.
    pub(super) fn attach() {
        // SAFETY: these kernel32 calls take plain integers or handles this function owns; the
        // opened console handle is intentionally leaked as the process-wide standard handle.
        unsafe {
            let output_missing = unset(GetStdHandle(STD_OUTPUT_HANDLE));
            let error_missing = unset(GetStdHandle(STD_ERROR_HANDLE));
            if (!output_missing && !error_missing) || AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
                return;
            }
            if let Ok(console) = OpenOptions::new().write(true).open("CONOUT$") {
                redirect_missing(console.into_raw_handle(), output_missing, error_missing);
            }
        }
    }

    // SAFETY: `handle` must be a valid, process-owned console handle (e.g. from `CONOUT$`)
    // that remains live for the lifetime of the process, because standard handles are not closed.
    unsafe fn redirect_missing(handle: Handle, output_missing: bool, error_missing: bool) {
        if output_missing {
            // SAFETY: caller guarantees `handle` is a valid, leaked process-wide console handle.
            unsafe { SetStdHandle(STD_OUTPUT_HANDLE, handle) };
        }
        if error_missing {
            // SAFETY: caller guarantees `handle` is a valid, leaked process-wide console handle.
            unsafe { SetStdHandle(STD_ERROR_HANDLE, handle) };
        }
    }
}

fn main() -> ExitCode {
    #[cfg(windows)]
    parent_console::attach();
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let outcome = if arguments == [std::ffi::OsString::from(oblikovati_script::WORKER_ARGUMENT)] {
        oblikovati_script::worker_stdio()
    } else {
        oblikovati_head::run(&arguments, &mut io::stdout().lock())
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("oblikovati: {error}");
            ExitCode::FAILURE
        }
    }
}
