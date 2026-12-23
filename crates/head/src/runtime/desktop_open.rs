// SPDX-License-Identifier: GPL-2.0-only
//! Show a folder or a web page with the program that the desktop has for it (#4308).

use std::process::{Command, Stdio};

/// The one door to other programs of the desktop; a test puts a fake in its place.
pub(super) trait DesktopOpener: Send {
    fn open(&self, target: &str) -> Result<(), String>;
}

pub(super) struct NativeOpener;

impl DesktopOpener for NativeOpener {
    fn open(&self, target: &str) -> Result<(), String> {
        let program = opener_program();
        let mut child = Command::new(program)
            .arg(target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|cause| format!("open {target:?} with {program}: {cause}"))?;
        // A child that nobody waits for stays in the process table.
        std::thread::spawn(move || child.wait());
        Ok(())
    }
}

impl Default for Box<dyn DesktopOpener> {
    fn default() -> Self {
        Box::new(NativeOpener)
    }
}

const fn opener_program() -> &'static str {
    if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    }
}
