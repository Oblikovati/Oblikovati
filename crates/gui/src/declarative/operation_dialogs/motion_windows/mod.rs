// SPDX-License-Identifier: GPL-2.0-only
//! Drive and Modify: the windows that move the components of one relationship (#4433). The host
//! owns the values, because each position is solved on a copy of the assembly.

mod drive;
mod types;

pub use types::{
    GuiDriveInputs, GuiDrivePlay, GuiDriveWindow, GuiModifyField, GuiModifyWindow, GuiMotionAction,
    GuiMotionWindow,
};

use crate::accessibility::record_input;
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction, widget_abi};
use imgui::{Condition, StyleColor, Ui, WindowFlags};

const POSITION: [f32; 2] = [460., 200.];
const WRONG: [f32; 4] = [0.95, 0.25, 0.2, 1.];

pub(super) fn draw(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let mut asked = Vec::new();
    match &state.motion_window {
        Some(GuiMotionWindow::Drive(window)) => drive::draw(ui, window, &mut asked),
        Some(GuiMotionWindow::Modify(window)) => modify(ui, window, &mut asked),
        None => {}
    }
    actions.extend(asked.into_iter().map(GuiShellAction::Motion));
}

/// A floating window; its close button asks for Close.
fn floating(
    ui: &Ui,
    title: &str,
    width: f32,
    asked: &mut Vec<GuiMotionAction>,
    body: impl FnOnce(&mut Vec<GuiMotionAction>),
) {
    let mut open = true;
    let window = ui.window(title).opened(&mut open);
    let window = window.position(POSITION, Condition::Appearing);
    let window = window.size([width, 0.], Condition::Always);
    window.flags(WindowFlags::NO_DOCKING).build(|| {
        crate::accessibility::record_dialog(ui, title);
        body(&mut *asked);
    });
    if !open {
        asked.push(GuiMotionAction::Close);
    }
}

fn modify(ui: &Ui, window: &GuiModifyWindow, asked: &mut Vec<GuiMotionAction>) {
    let (title, accept) = match window.is_joint {
        true => ("Modify Joint", "Accept"),
        false => ("Edit Dimension", "OK"),
    };
    floating(ui, title, 320., asked, |asked| {
        ui.plain_text(&window.name);
        for (index, field) in window.fields.iter().enumerate() {
            let color = field
                .is_wrong
                .then(|| ui.push_style_color(StyleColor::Text, WRONG));
            let mut text = field.text.clone();
            if input(ui, &field.caption, &mut text) {
                asked.push(GuiMotionAction::Field(index, text));
            }
            drop(color);
        }
        footer(ui, accept, (window.can_accept, &window.refusal), asked);
    });
}

fn footer(
    ui: &Ui,
    accept: &str,
    (can_accept, refusal): (bool, &str),
    asked: &mut Vec<GuiMotionAction>,
) {
    if !refusal.is_empty() {
        ui.plain_text_wrapped(refusal);
    }
    ui.separator();
    if button(ui, accept, can_accept) {
        asked.push(GuiMotionAction::Accept);
    }
    ui.same_line();
    if button(ui, "Cancel", true) {
        asked.push(GuiMotionAction::Close);
    }
}

fn button(ui: &Ui, label: &str, enabled: bool) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    widget_abi::button(ui, label, [0.; 2])
}

fn input(ui: &Ui, caption: &str, text: &mut String) -> bool {
    ui.plain_text(caption);
    ui.same_line_with_pos(130.);
    ui.set_next_item_width(-1.);
    let changed = ui.input_text(format!("##motion-{caption}"), text).build();
    record_input(ui, caption, text, true);
    changed
}
