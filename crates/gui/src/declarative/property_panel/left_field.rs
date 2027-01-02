// SPDX-License-Identifier: GPL-2.0-only
//! The check of a length when the user leaves its field (#4429).

use super::{GenericPropertyPanel, PropertyPanelEvent};
use crate::{
    accessible_controls::AccessibleControls as _,
    declarative::snap_spacing::{LeftSpacing, left_snap_spacing},
};
use imgui::{MouseButton, Ui};
use oblikovati_command_core::PanelValue;
use std::cell::{Cell, RefCell};

const SIZE: [f32; 2] = [380.0, 120.0];

/// The fields that the keyboard left and entered in one frame.
#[derive(Default)]
pub(super) struct FieldTrail {
    left: RefCell<Option<String>>,
    entered: RefCell<Option<String>>,
    /// The user clicked a field that only shows a value.
    shown_only: Cell<bool>,
}

impl FieldTrail {
    /// Look at the field that was drawn last.
    pub(super) fn note(&self, ui: &Ui, field: &str, enabled: bool) {
        let clicks = !enabled && ui.is_mouse_clicked(MouseButton::Left);
        if clicks && crate::widget_abi::disabled_item_mouse_hovered(ui) {
            self.shown_only.set(true);
        }
        if ui.is_item_deactivated_after_edit() {
            *self.left.borrow_mut() = Some(field.to_owned());
        }
        if ui.is_item_active() {
            *self.entered.borrow_mut() = Some(field.to_owned());
        }
    }
}

/// The question that stays open until the user sees that a value is not possible.
#[derive(Default)]
pub(super) struct ValueWarning {
    message: Option<String>,
    is_new: bool,
    /// The field that had the keyboard when the warning came.
    next_field: Option<String>,
}

impl ValueWarning {
    fn new(message: Option<String>, next_field: Option<String>) -> Self {
        Self {
            message,
            is_new: true,
            next_field,
        }
    }

    /// True when the user closes the warning in this frame.
    fn draw(&mut self, ui: &Ui, panel: &str) -> bool {
        let title = &format!("{panel}##value-warning");
        if std::mem::take(&mut self.is_new) {
            ui.open_popup(title);
        }
        let Some(message) = &self.message else {
            return false;
        };
        let display = ui.io().display_size;
        let origin = [0, 1].map(|axis| ((display[axis] - SIZE[axis]) * 0.5).max(0.0));
        crate::widget_abi::fit_dialog(ui, title, origin, SIZE);
        let is_read = draw_question(ui, title, message);
        if is_read {
            self.message = None;
        }
        is_read
    }
}

/// True when the user answers with the button or with Escape.
fn draw_question(ui: &Ui, title: &str, message: &str) -> bool {
    let Some(_dialog) = ui.modal_dialog(title) else {
        return false;
    };
    ui.plain_text_wrapped(message);
    let is_read = ui.push_button("OK") || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
    if is_read {
        ui.close_current_popup();
    }
    is_read
}

impl GenericPropertyPanel {
    /// Write the length of the field that the user left in full, and warn about a bad one.
    pub(super) fn settle_left_field(
        &mut self,
        ui: &Ui,
        trail: FieldTrail,
        events: &mut Vec<PropertyPanelEvent>,
    ) {
        let entered = trail.entered.into_inner();
        self.note_last_field(entered.as_ref(), trail.shown_only.get());
        if let Some(field) = trail.left.into_inner() {
            self.check_left_field(&field, entered, events);
        }
        let title = self.spec.as_ref().map(|spec| spec.title.clone());
        if self.warning.draw(ui, title.as_deref().unwrap_or_default()) {
            // The warning took the keyboard from the field that the user went to.
            self.pending_focus = self.warning.next_field.take();
        }
    }

    fn note_last_field(&mut self, entered: Option<&String>, clicked_shown_only: bool) {
        if entered.is_some() {
            self.last_field = entered.cloned();
        }
        if clicked_shown_only {
            // A click on a value that nobody can change does not take the keyboard away.
            self.pending_focus.clone_from(&self.last_field);
        }
    }

    fn check_left_field(
        &mut self,
        field: &str,
        entered: Option<String>,
        events: &mut Vec<PropertyPanelEvent>,
    ) {
        let left = self.spec.as_ref();
        let Some(left) = left.and_then(|spec| left_snap_spacing(spec, field)) else {
            return;
        };
        let LeftSpacing { text, warning } = left;
        let changed = text.and_then(|text| self.edit_field(field, PanelValue::Expression(text)));
        events.extend(changed);
        if warning.is_some() {
            // Enter also leaves the field, and it must not accept the bad value.
            events.retain(|event| *event != PropertyPanelEvent::Confirm);
            self.warning = ValueWarning::new(warning, entered);
        }
    }
}
