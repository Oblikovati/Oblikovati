// SPDX-License-Identifier: GPL-2.0-only
//! Select the component that the views and the parts list of a drawing layout show (#4429). The
//! host keeps the file name and makes the drawing after OK.

use crate::accessible_controls::AccessibleControls;
use crate::widget_abi::button;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const TITLE: &str = "Select Component";
const FIELD: &str = "Document Name";
const FIELD_WIDTH: f32 = 420.;

/// What the user does with the Select Component dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiLayoutAnswer {
    /// Select a different file in the Open dialog.
    Browse,
    /// Make the drawing with the shown component.
    Accept,
    /// Make no drawing.
    Cancel,
}

#[derive(Default)]
pub(crate) struct LayoutComponentUi {
    is_shown: bool,
}

impl LayoutComponentUi {
    fn follow(&mut self, ui: &Ui, is_asked: bool) {
        if is_asked && !self.is_shown {
            ui.open_popup(TITLE);
        }
        self.is_shown = is_asked;
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        // The Open dialog of Browse takes the place of this one until it gives its answer.
        let is_covered = state.chooses_model_file;
        let file = state.layout_component.as_ref().filter(|_| !is_covered);
        self.follow(ui, file.is_some());
        let config = ui.modal_popup_config(TITLE).always_auto_resize(true);
        let Some(_dialog) = config.begin_popup() else {
            return;
        };
        match file {
            Some(file) => actions.extend(contents(ui, file)),
            None => ui.close_current_popup(),
        }
    }
}

fn contents(ui: &Ui, file: &str) -> Option<GuiShellAction> {
    crate::accessibility::record_dialog(ui, TITLE);
    let answer = browse_row(ui, file).or_else(|| answer_row(ui, !file.is_empty()));
    answer.map(GuiShellAction::LayoutComponent)
}

fn browse_row(ui: &Ui, file: &str) -> Option<GuiLayoutAnswer> {
    ui.plain_text("Select the component that the layout shows.");
    ui.plain_text(FIELD);
    ui.set_next_item_width(FIELD_WIDTH);
    let mut shown = file.to_owned();
    ui.input_text("##layout-component", &mut shown)
        .read_only(true)
        .build();
    crate::accessibility::record_input(ui, FIELD, file, true);
    ui.same_line();
    button(ui, "Browse", [0.; 2]).then_some(GuiLayoutAnswer::Browse)
}

fn answer_row(ui: &Ui, has_component: bool) -> Option<GuiLayoutAnswer> {
    let disabled = ui.begin_disabled(!has_component);
    let accepts = button(ui, "OK", [0.; 2]);
    drop(disabled);
    ui.same_line();
    let cancels = button(ui, "Cancel", [0.; 2]) || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
    let accepted = accepts.then_some(GuiLayoutAnswer::Accept);
    accepted.or(cancels.then_some(GuiLayoutAnswer::Cancel))
}
