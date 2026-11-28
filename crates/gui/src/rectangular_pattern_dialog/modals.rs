// SPDX-License-Identifier: GPL-2.0-only
//! Edit/Create failure recovery modal owned by the Rectangular Pattern Properties panel (#3918).
use crate::widget_abi;
use imgui::Ui;

pub(super) const EDIT_FAILED_TITLE: &str = "Edit rectangular pattern failed";

#[derive(Default)]
pub(super) struct PatternErrorModal {
    message: Option<String>,
    opened: bool,
}

pub(super) enum PatternModalOutcome {
    None,
    ReturnToEdit,
    CancelAndClose,
}

impl PatternErrorModal {
    pub(super) fn reset(&mut self) {
        self.message = None;
        self.opened = false;
    }

    pub(super) fn show(&mut self, message: String) {
        self.message = Some(message);
    }

    pub(super) fn is_active(&self) -> bool {
        self.message.is_some()
    }

    pub(super) fn draw(&mut self, ui: &Ui) -> PatternModalOutcome {
        if self.message.is_some() && !self.opened {
            ui.open_popup(EDIT_FAILED_TITLE);
        }
        self.opened = self.message.is_some();
        let Some(_popup) = ui
            .modal_popup_config(EDIT_FAILED_TITLE)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return PatternModalOutcome::None;
        };
        let Some(message) = self.message.clone() else {
            ui.close_current_popup();
            return PatternModalOutcome::None;
        };
        ui.text(EDIT_FAILED_TITLE);
        if !message.is_empty() && message != EDIT_FAILED_TITLE {
            ui.text_wrapped(&message);
        }
        ui.spacing();
        if widget_abi::button(ui, "Edit", [68.0, 28.0]) {
            self.reset();
            ui.close_current_popup();
            return PatternModalOutcome::ReturnToEdit;
        }
        ui.same_line_with_spacing(0.0, 8.0);
        if widget_abi::button(ui, "Cancel", [68.0, 28.0])
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
        {
            self.reset();
            ui.close_current_popup();
            return PatternModalOutcome::CancelAndClose;
        }
        PatternModalOutcome::None
    }
}
