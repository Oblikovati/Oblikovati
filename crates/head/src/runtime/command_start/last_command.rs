// SPDX-License-Identifier: GPL-2.0-only
//! Reinvoke Last: the last command that the user started runs again on the current picks (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;

const REINVOKE: &str = "Edit.ReinvokeLast";
const NO_COMMAND: &str = "Reinvoke Last: no command ran before in this session.";
/// A change of the picks or of the camera, the end of a tool, and Undo or Redo are between two runs
/// of one command.
const PASSED_OVER: [&str; 6] = [
    "select.",
    "view.",
    "tool.",
    "edit.undo",
    "edit.redo",
    "edit.reinvokelast",
];

/// The command that Reinvoke Last starts.
#[derive(Debug, Default)]
pub(in crate::runtime) struct LastCommand(Option<String>);

impl LastCommand {
    fn note(&mut self, command: &str) {
        let lower = command.to_ascii_lowercase();
        if !PASSED_OVER.iter().any(|name| lower.starts_with(name)) {
            self.0 = Some(command.to_owned());
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn note_last_command(&mut self, command: &str) {
        self.frame.last_command.note(command);
    }

    /// Start the last command again; `false` when `command` is another command.
    pub(in crate::runtime) fn try_reinvoke_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        if command != REINVOKE {
            return Ok(false);
        }
        let last = self.frame.last_command.0.clone();
        self.start_command(&last.ok_or(NO_COMMAND)?)?;
        Ok(true)
    }
}

#[cfg(test)]
#[path = "last_command_tests.rs"]
mod tests;
