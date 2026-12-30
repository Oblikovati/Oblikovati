// SPDX-License-Identifier: GPL-2.0-only
//! Escape in the Parameters window closes only the innermost item: a list, a menu, a question or
//! the text of a cell first, then an editor, then the window.

use super::ParameterPanel;
use imgui::{Key, Ui};

/// Who has the keyboard after the last frame.
#[derive(Default)]
pub(super) struct KeyboardUse {
    pub(super) has_focus: bool,
    /// A popup or a cell of the window has the keys.
    pub(super) is_busy_inside: bool,
}

/// A popup or a cell uses the Escape of this frame. Ask before the window is drawn, because the
/// question and the cell close during the drawing.
pub(super) fn is_used_inside(ui: &Ui) -> bool {
    crate::widget_abi::any_popup_open(ui) || ui.is_any_item_active()
}

impl ParameterPanel {
    pub(super) fn close_on_escape(&mut self, ui: &Ui, is_used_inside: bool) {
        if is_used_inside || !ui.is_key_pressed_no_repeat(Key::Escape) {
            return;
        }
        if !self.close_editors() {
            self.open.set_open(false);
        }
    }

    /// The window or one of its editors has the keyboard, thus Escape is not for the active tool.
    pub(crate) fn takes_escape(&self) -> bool {
        self.open.is_open() && (self.keyboard.has_focus || self.has_open_editor())
    }

    /// The next Escape closes the window itself, because nothing in it uses the key.
    pub(crate) fn closes_on_escape(&self) -> bool {
        self.takes_escape() && !self.keyboard.is_busy_inside && !self.has_open_editor()
    }

    fn has_open_editor(&self) -> bool {
        self.value_list.is_shown()
            || self.property_format.is_shown()
            || self.tolerance.is_open()
            || self.group.is_shown()
            || self.link_picker.is_shown()
    }

    /// True when an editor was open.
    fn close_editors(&mut self) -> bool {
        let was_open = self.has_open_editor();
        self.value_list.close();
        self.property_format.close();
        self.tolerance.close();
        self.group.close();
        self.link_picker.close();
        was_open
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{panel_request, parameter_view};
    use crate::{GuiFrameEngine, GuiInputEvent, GuiKey};

    fn escape(engine: &mut GuiFrameEngine) {
        for pressed in [true, false] {
            let mut request = panel_request();
            let key = GuiKey::Escape;
            request.events.push(GuiInputEvent::Key { key, pressed });
            engine.frame(&request).unwrap();
        }
    }

    #[test]
    fn escape_closes_the_editor_and_then_the_window() {
        let mut engine = GuiFrameEngine::new().unwrap();
        engine.frame(&panel_request()).unwrap();
        let view = parameter_view();
        engine.set_parameter_snapshot(Some(view.clone())).unwrap();
        engine.set_parameters_open(true);
        let row = view.rows[0].parameter;
        engine.edit_parameter_tolerance(view.document, row).unwrap();
        engine.frame(&panel_request()).unwrap();
        escape(&mut engine);
        assert!(engine.parameters_open());
        escape(&mut engine);
        assert!(!engine.parameters_open());
    }
}
