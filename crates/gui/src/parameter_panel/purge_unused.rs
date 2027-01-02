// SPDX-License-Identifier: GPL-2.0-only
//! The list of the user parameters that nothing reads. The user marks the ones to delete.

use super::import_xml::cancelled;
use super::row_filter::is_unused;
use crate::accessible_controls::AccessibleControls;
use crate::{GuiParameterAction, GuiParameterSnapshot};
use imgui::Ui;

const TITLE: &str = "Purge Unused Parameters";

#[derive(Default)]
pub(super) struct ParameterPurge {
    rows: Vec<PurgeRow>,
}

struct PurgeRow {
    parameter: u64,
    name: String,
    marked: bool,
}

impl ParameterPurge {
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        view: &GuiParameterSnapshot,
        actions: &mut Vec<GuiParameterAction>,
    ) {
        if crate::widget_abi::button(ui, "Purge Unused...", [0.; 2]) {
            self.list(view);
            ui.open_popup(TITLE);
        }
        let Some(_popup) = ui.modal_dialog(TITLE) else {
            return;
        };
        self.draw_rows(ui);
        self.draw_answers(ui, view.document, actions);
    }

    fn draw_answers(&self, ui: &Ui, document: u64, actions: &mut Vec<GuiParameterAction>) {
        if crate::widget_abi::button(ui, "OK", [0.; 2]) {
            actions.extend(self.request(document));
            ui.close_current_popup();
        }
        ui.same_line();
        if cancelled(ui) {
            ui.close_current_popup();
        }
    }

    fn list(&mut self, view: &GuiParameterSnapshot) {
        let unused = view.rows.iter().filter(|row| is_unused(row));
        let marked = unused.map(|row| PurgeRow {
            parameter: row.parameter,
            name: row.detail.parameter_info.name.clone(),
            marked: true,
        });
        self.rows = marked.collect();
    }

    fn draw_rows(&mut self, ui: &Ui) {
        if self.rows.is_empty() {
            return ui.plain_text("Each user parameter is in use.");
        }
        ui.plain_text("Delete these user parameters:");
        for row in &mut self.rows {
            ui.check_row(&row.name, &mut row.marked);
        }
    }

    fn request(&self, document: u64) -> Option<GuiParameterAction> {
        let marked = self.rows.iter().filter(|row| row.marked);
        let parameters: Vec<_> = marked.map(|row| row.parameter).collect();
        (!parameters.is_empty()).then_some(GuiParameterAction::PurgeUnused {
            document,
            parameters,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::parameter_view;
    use super::*;

    #[test]
    fn only_marked_unused_user_parameters_are_deleted() {
        let mut view = parameter_view();
        view.rows[1].detail.dependents = Some(vec!["width".into()]);
        let mut purge = ParameterPurge::default();
        purge.list(&view);
        let names: Vec<_> = purge.rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, ["width", "material"]);
        purge.rows[0].marked = false;
        let expected = GuiParameterAction::PurgeUnused {
            document: view.document,
            parameters: vec![view.rows[2].parameter],
        };
        assert_eq!(purge.request(view.document), Some(expected));
        purge.rows[1].marked = false;
        assert_eq!(purge.request(view.document), None);
    }
}
