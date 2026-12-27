// SPDX-License-Identifier: GPL-2.0-only
//! A temporary folder that lives as long as the test process.
//!
//! Rust drops no `static`, and a killed process drops nothing. Each test process thus left a
//! scenario checkout of 45 MB in the temporary directory (#4432). A small watcher process now
//! waits for the end of the input pipe, which the system closes at each kind of process end.

use std::{
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

const WATCHER: &str = "import shutil, sys
sys.stdin.buffer.read()
shutil.rmtree(sys.argv[1], ignore_errors=True)";

/// The folder and its watcher. Keep it in a `static`.
pub(crate) struct RunFolder {
    path: PathBuf,
    _watcher: Child,
}

impl RunFolder {
    /// Make an empty folder; its name starts with `prefix`.
    pub(crate) fn new(prefix: &str) -> Result<Self, String> {
        let folder = tempfile::Builder::new().prefix(prefix).tempdir();
        let folder = folder.map_err(|cause| format!("temporary folder {prefix:?}: {cause}"))?;
        let watcher = watcher_of(folder.path())
            .spawn()
            .map_err(|cause| format!("watcher of {}: {cause}", folder.path().display()))?;
        Ok(Self {
            path: folder.keep(),
            _watcher: watcher,
        })
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// End the watch as the end of the process does, and wait for the removal.
    #[cfg(test)]
    pub(crate) fn close(mut self) -> std::io::Result<()> {
        drop(self._watcher.stdin.take());
        self._watcher.wait().map(drop)
    }
}

fn watcher_of(folder: &Path) -> Command {
    let mut command = Command::new(python());
    command.args(["-I", "-c", WATCHER]).arg(folder);
    // An open output of a child makes the test runner report a leak.
    command.stdin(Stdio::piped()).stdout(Stdio::null());
    command.stderr(Stdio::null());
    // The test runner stops the process group of a slow test; the watcher must stay.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    command
}

/// The name of the Python interpreter on this system.
pub(crate) const fn python() -> &'static str {
    if cfg!(windows) { "python" } else { "python3" }
}
