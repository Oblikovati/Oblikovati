// SPDX-License-Identifier: GPL-2.0-only
//! The choice of more than one file with Ctrl or Shift and a click.
use super::folder_browser::{FileFilter, FolderBrowser};

/// The keys that a user holds during a click on a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SelectionKeys {
    pub ctrl: bool,
    pub shift: bool,
}

impl SelectionKeys {
    pub(super) fn held(ui: &imgui::Ui) -> Self {
        let io = ui.io();
        Self {
            ctrl: io.key_ctrl,
            shift: io.key_shift,
        }
    }

    pub(super) fn extends(self) -> bool {
        self.ctrl || self.shift
    }
}

impl FolderBrowser {
    /// Change the chosen files with a click that has Ctrl or Shift; the answer is the file name
    /// when exactly one file stays chosen.
    /// Example: `browser.extend_selection("b.odd", keys, filter)`.
    pub(super) fn extend_selection(
        &mut self,
        name: &str,
        keys: SelectionKeys,
        filter: FileFilter<'_>,
    ) -> Option<String> {
        let chosen = if keys.shift {
            self.range_to(name, filter)
        } else {
            self.toggled(name)
        };
        self.folder_highlight = None;
        self.choose_files(chosen)
    }

    /// Show `names` as chosen; one name is the same state as a click without keys gives.
    pub(super) fn choose_files(&mut self, mut names: Vec<String>) -> Option<String> {
        self.selected = (names.len() == 1).then(|| names.remove(0));
        self.several = names;
        self.selected.clone()
    }

    fn chosen_files(&self) -> Vec<String> {
        let one = self.selected.iter();
        one.chain(&self.several).cloned().collect()
    }

    fn toggled(&self, name: &str) -> Vec<String> {
        let mut chosen = self.chosen_files();
        let count = chosen.len();
        chosen.retain(|kept| kept != name);
        if chosen.len() == count {
            chosen.push(name.to_owned());
        }
        chosen
    }

    fn file_names(&self, filter: FileFilter<'_>) -> Vec<String> {
        let rows = self.sorted_rows(filter).into_iter();
        let files = rows.filter(|row| !row.is_folder);
        files.map(|row| row.name.clone()).collect()
    }

    /// The files between the first chosen file and `name`, in the order of the list.
    fn range_to(&self, name: &str, filter: FileFilter<'_>) -> Vec<String> {
        let files = self.file_names(filter);
        let place = |wanted: &str| files.iter().position(|file| file == wanted);
        let first = self.chosen_files().first().and_then(|file| place(file));
        let Some(end) = place(name) else {
            return self.chosen_files();
        };
        let start = first.unwrap_or(end);
        let mut range = files[start.min(end)..=start.max(end)].to_vec();
        if start > end {
            // The anchor stays first, so the next Shift+click measures from the same file.
            range.reverse();
        }
        range
    }
}

#[cfg(test)]
#[path = "file_multi_select_tests.rs"]
mod tests;
