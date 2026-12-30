// SPDX-License-Identifier: GPL-2.0-only
//! The file window for a project that the list does not have (#4429).

use super::ModalFrame;
use crate::declarative::addin_panels::file_dialog::FileChoice;
use imgui::Ui;
use oblikovati_api::wire::ShowFileDialogArgs;
use std::path::PathBuf;

const TITLE: &str = "Open Project";
const FILTER: &str = "Project Files (*.opj)|*.opj";

pub(super) struct ProjectFileWindow {
    spec: ShowFileDialogArgs,
    files: FileChoice,
    pub(super) is_new: bool,
}

impl ProjectFileWindow {
    /// Start in `folder`.
    pub(super) fn new(folder: String) -> Self {
        let spec = ShowFileDialogArgs {
            filter: FILTER.into(),
            initial_dir: folder,
            ..Default::default()
        };
        Self {
            files: FileChoice::new(&spec),
            spec,
            is_new: true,
        }
    }

    /// The outer value closes the window; the inner one is the chosen file.
    pub(super) fn draw(&mut self, ui: &Ui) -> Option<Option<PathBuf>> {
        let frame = ModalFrame {
            title: TITLE,
            size: [640., 420.],
            is_new: std::mem::take(&mut self.is_new),
        };
        frame.draw(ui, || {
            crate::accessibility::record_dialog(ui, TITLE);
            let entered = self.files.fields(ui, &self.spec);
            let paths = self.files.buttons(ui, &self.spec, entered)?;
            Some(paths.into_iter().next().map(PathBuf::from))
        })
    }
}
