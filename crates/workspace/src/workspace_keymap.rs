// SPDX-License-Identifier: GPL-2.0-only
//! One keymap for the API, the Customize windows, the keyboard, and the Command Window (#4422).

use crate::{workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_command_core::{CommandVocabulary, Keymap};
use oblikovati_storage::DocumentFiles;
use std::sync::Arc;

impl<F: DocumentFiles> Workspace<F> {
    /// The shortcuts and the aliases of the user.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.keymap().catalog().iter().any(|row| row.action_id == "Sketch.Circle"));
    /// ```
    pub fn keymap(&self) -> &Arc<Keymap> {
        &self.state.preferences.keymap
    }

    /// Change the keymap and the keys that the window obeys together; a refused change does nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.change_keymap(|keymap| keymap.set_chord("edit.undo", "Ctrl+U")).unwrap();
    /// let chord = ws.router().effective_chord("Edit.Undo").unwrap();
    /// assert_eq!(chord.to_string(), "Ctrl+U");
    /// ```
    pub fn change_keymap(
        &mut self,
        change: impl FnOnce(&mut Keymap) -> Result<(), String>,
    ) -> Result<(), String> {
        self.state.change_keymap(change)
    }

    /// Replace the first word of `line` when it is an alias of the user.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.change_keymap(|keymap| keymap.set_alias("edit.undo", "BACK2")).unwrap();
    /// assert_eq!(ws.expand_alias("back2").unwrap(), "Edit.Undo");
    /// ```
    pub fn expand_alias(&self, line: &str) -> Result<String, String> {
        self.state.expand_alias(line)
    }
}

impl WorkspaceState {
    pub(crate) fn change_keymap(
        &mut self,
        change: impl FnOnce(&mut Keymap) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut keymap = self.preferences.keymap.as_ref().clone();
        change(&mut keymap)?;
        keymap.apply_to(&mut self.router)?;
        self.preferences.keymap = Arc::new(keymap);
        Ok(())
    }

    pub(crate) fn expand_alias(&self, line: &str) -> Result<String, String> {
        // The words after the start of a tool are its options and its values.
        if self.repl.active_tool().is_some() {
            return Ok(line.to_owned());
        }
        let trimmed = line.trim();
        let (word, arguments) = trimmed
            .split_once(char::is_whitespace)
            .unwrap_or((trimmed, ""));
        let keymap = &self.preferences.keymap;
        if let Some(command) = keymap.command_of_alias(word) {
            return Ok(format!("{command} {arguments}").trim_end().to_owned());
        }
        if !keymap.default_aliases() {
            refuse_default_alias(word)?;
        }
        Ok(line.to_owned())
    }
}

fn refuse_default_alias(word: &str) -> Result<(), String> {
    let command = CommandVocabulary::default_vocabulary().resolve(word);
    let is_alias = |canonical: &str| word.len() > 1 && !canonical.eq_ignore_ascii_case(word);
    match command.map(|spec| spec.canonical) {
        Some(canonical) if is_alias(canonical) => Err(format!(
            "command alias {word:?}: expected {canonical:?}, because the default aliases are off"
        )),
        _ => Ok(()),
    }
}
