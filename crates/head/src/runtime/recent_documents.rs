// SPDX-License-Identifier: GPL-2.0-only
//! The files that the user opened or saved, for Home and the File menu (#4308).

use super::{DesktopRuntime, prompt_preferences};
use oblikovati_gui::{GuiCommandState, GuiRecentAction, GuiRecentDocument};
use oblikovati_workspace::DocumentFiles;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

/// The key in `options.yaml`; earlier versions of the application use the same one.
const SECTION: &str = "recent_documents";
/// A pinned file stays; the oldest files after this number go away.
const MOST_UNPINNED: usize = 50;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecentFile {
    path: String,
    #[serde(default)]
    last_opened: u64,
    #[serde(default)]
    pinned: bool,
}

#[derive(Default)]
pub(super) struct RecentFiles {
    files: Vec<RecentFile>,
    rows: Vec<GuiRecentDocument>,
    /// The paths of the open documents at the last frame.
    open: BTreeSet<String>,
}

impl RecentFiles {
    pub(super) fn load(options: &Path) -> Result<Self, String> {
        let files = prompt_preferences::load_section(options, SECTION)?;
        let mut recent = Self {
            files: files.unwrap_or_default(),
            ..Self::default()
        };
        recent.refresh_rows();
        Ok(recent)
    }

    fn note(&mut self, path: &str, last_opened: u64) {
        let known = self.files.iter().position(|file| file.path == path);
        let pinned = known.is_some_and(|index| self.files.remove(index).pinned);
        let file = RecentFile {
            path: path.to_owned(),
            last_opened,
            pinned,
        };
        self.files.insert(0, file);
        let mut unpinned = 0;
        self.files.retain(|file| {
            unpinned += usize::from(!file.pinned);
            file.pinned || unpinned <= MOST_UNPINNED
        });
    }

    fn change(&mut self, action: &GuiRecentAction) {
        match action {
            GuiRecentAction::Remove(path) => self.files.retain(|file| file.path != *path),
            GuiRecentAction::ClearUnpinned => self.files.retain(|file| file.pinned),
            GuiRecentAction::SetPinned { path, pinned } => {
                for file in self.files.iter_mut().filter(|file| file.path == *path) {
                    file.pinned = *pinned;
                }
            }
        }
    }

    /// Reads the date and the size of each file, thus only after a change of the list.
    fn refresh_rows(&mut self) {
        let now = SystemTime::now();
        let row = |file: &RecentFile| {
            GuiRecentDocument::of_file(&file.path, file.last_opened, file.pinned, now)
        };
        self.rows = self.files.iter().map(row).collect();
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Put each file at the top of the list when it becomes the file of an open document.
    pub(super) fn note_open_files(&mut self) {
        let open = self.open_document_paths();
        if open == self.frame.recent.open {
            return;
        }
        let before = std::mem::replace(&mut self.frame.recent.open, open.clone());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        let mut changed = false;
        for path in open.difference(&before) {
            self.frame.recent.note(path, now);
            changed = true;
        }
        if let Err(cause) = self.keep_recent_files(changed) {
            self.status_message = cause;
        }
    }

    fn open_document_paths(&self) -> BTreeSet<String> {
        self.workspace
            .documents()
            .iter()
            .filter(|(id, _)| !self.workspace.is_background_document(**id))
            .filter_map(|(_, doc)| doc.path())
            .map(|it| it.to_string_lossy().into_owned())
            .collect()
    }

    pub(super) fn change_recent_files(&mut self, action: &GuiRecentAction) -> Result<(), String> {
        self.frame.recent.change(action);
        self.keep_recent_files(true)
    }

    /// Without an options file the list stays in effect for this session.
    fn keep_recent_files(&mut self, changed: bool) -> Result<(), String> {
        if !changed {
            return Ok(());
        }
        self.frame.recent.refresh_rows();
        let Some(options) = &self.frame.prompt_prefs_path else {
            return Ok(());
        };
        prompt_preferences::save_section(options, SECTION, &self.frame.recent.files)
    }

    pub(super) fn apply_recent_files(&self, commands: &mut GuiCommandState) {
        commands
            .recent_documents
            .clone_from(&self.frame.recent.rows);
    }
}
