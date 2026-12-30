// SPDX-License-Identifier: GPL-2.0-only
//! The question for the XML file with parameters to add and to change.

use crate::GuiParameterAction;
use crate::accessible_controls::AccessibleControls;
use imgui::{Key, Ui};

const TITLE: &str = "Import Parameters from XML";

#[derive(Default)]
pub(super) struct ParameterImportXml {
    filename: String,
}

impl ParameterImportXml {
    /// The button of the tool bar and its question. The owner tells a refusal in the window.
    pub(super) fn draw(&mut self, ui: &Ui, document: u64, actions: &mut Vec<GuiParameterAction>) {
        if crate::widget_abi::button(ui, "Import from XML...", [0.; 2]) {
            ui.open_popup(TITLE);
        }
        let Some(_popup) = ui.modal_dialog(TITLE) else {
            return;
        };
        self.draw_name(ui);
        if crate::widget_abi::button(ui, "Open", [0.; 2]) {
            actions.extend(self.request(document));
            ui.close_current_popup();
        }
        ui.same_line();
        if cancelled(ui) {
            ui.close_current_popup();
        }
    }

    fn draw_name(&mut self, ui: &Ui) {
        ui.plain_text("File name:");
        ui.set_next_item_width(280.);
        ui.input_text("##import-xml-file", &mut self.filename)
            .build();
        ui.tell_field("File name", &self.filename);
    }

    fn request(&self, document: u64) -> Option<GuiParameterAction> {
        let filename = self.filename.trim();
        (!filename.is_empty()).then(|| GuiParameterAction::ImportXml {
            document,
            filename: filename.to_owned(),
        })
    }
}

/// Cancel or Escape in a question of the window.
pub(super) fn cancelled(ui: &Ui) -> bool {
    crate::widget_abi::button(ui, "Cancel", [0.; 2]) || ui.is_key_pressed_no_repeat(Key::Escape)
}

#[test]
fn a_question_without_a_name_asks_for_nothing() {
    let mut import = ParameterImportXml::default();
    assert_eq!(import.request(7), None);
    import.filename = " part.xml ".into();
    let expected = GuiParameterAction::ImportXml {
        document: 7,
        filename: "part.xml".into(),
    };
    assert_eq!(import.request(7), Some(expected));
}
