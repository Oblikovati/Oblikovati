// SPDX-License-Identifier: GPL-2.0-only
//! The file window for the source of a new table.

use super::GuiTableAction;
use crate::GuiCommandState;
use crate::declarative::addin_panels::file_dialog::FileChoice;
use crate::declarative::operation_dialogs::modal_frame::{ModalFrame, withdraw};
use imgui::Ui;
use oblikovati_api::wire::ShowFileDialogArgs;

const TITLE: &str = "Open##table-source";
const SIZE: [f32; 2] = [900., 560.];
const FILTER: &str = "All Data Files (*.oad;*.opd;*.xlsx;*.xls;*.csv)|*.oad;*.opd;*.xlsx;*.xls;*.csv|\
Model Files (*.oad;*.opd)|*.oad;*.opd|Spreadsheet Files (*.xlsx;*.xls)|*.xlsx;*.xls|\
CSV Files (*.csv)|*.csv";

#[derive(Default)]
pub(super) struct SourceWindow {
    open: Option<(ShowFileDialogArgs, FileChoice)>,
}

impl SourceWindow {
    /// The host asks one time, and it takes the request back after the answer.
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        asked: &mut Vec<GuiTableAction>,
    ) {
        let Some(folder) = &state.table_source_folder else {
            if self.open.take().is_some() {
                withdraw(ui, TITLE);
            }
            return;
        };
        let is_new = self.open.is_none();
        let (spec, files) = self.open.get_or_insert_with(|| choice_in(folder));
        let chosen = draw_source_modal(ui, is_new, spec, files);
        if let Some(paths) = chosen {
            asked.push(GuiTableAction::Source(paths.into_iter().next()));
        }
    }
}

fn draw_source_modal(
    ui: &Ui,
    is_new: bool,
    spec: &ShowFileDialogArgs,
    files: &mut FileChoice,
) -> Option<Vec<String>> {
    let frame = ModalFrame {
        title: TITLE,
        size: SIZE,
        is_new,
    };
    frame.draw(ui, || {
        let entered = files.fields(ui, spec);
        files.buttons(ui, spec, entered)
    })
}

fn choice_in(folder: &str) -> (ShowFileDialogArgs, FileChoice) {
    let spec = ShowFileDialogArgs {
        filter: FILTER.into(),
        initial_dir: folder.to_owned(),
        ..Default::default()
    };
    let files = FileChoice::new(&spec);
    (spec, files)
}
