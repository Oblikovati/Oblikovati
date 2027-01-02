// SPDX-License-Identifier: GPL-2.0-only
//! The Spline Tension window: how near an interpolation spline is to straight lines (#4430).

use crate::accessible_controls::AccessibleControls;
use crate::widget_abi::{ModalVeil, next_window_position};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Key, Ui};

const TITLE: &str = "Spline Tension";
const TRACK_WIDTH: f32 = 220.0;
const MAXIMUM: u8 = 100;
/// The place of the window in parts of the application, away from the curve in the middle.
const PLACE: [f32; 2] = [0.66, 0.2];

/// What the user does with the Spline Tension window.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiShellAction, GuiTensionChange};
/// let preview = GuiShellAction::SplineTension(GuiTensionChange::Preview(50));
/// assert_ne!(preview, GuiShellAction::SplineTension(GuiTensionChange::Cancel));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiTensionChange {
    /// Show the curve with a tension that the user did not accept yet.
    Preview(u8),
    Accept(u8),
    /// Close the window; the curve keeps the tension that it had.
    Cancel,
}

/// The slider of the open window, before the user accepts it.
#[derive(Default)]
pub(crate) struct SplineTensionUi {
    staged: Option<u8>,
    veil: ModalVeil,
}

impl SplineTensionUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        // The user compares two curves behind the window.
        self.veil.lift(ui, state.spline_tension.is_some());
        let Some(accepted) = state.spline_tension else {
            self.staged = None;
            return;
        };
        let staged = self.staged.get_or_insert_with(|| opened(ui, accepted));
        place_window(ui);
        if let Some(_dialog) = ui.modal_dialog(TITLE) {
            draw_tension_body(ui, staged, actions);
        }
    }
}

/// Open the window; the slider starts at the accepted tension.
fn opened(ui: &Ui, accepted: u8) -> u8 {
    ui.open_popup(TITLE);
    accepted
}

fn place_window(ui: &Ui) {
    let display = ui.io().display_size;
    next_window_position(ui, [0, 1].map(|axis| display[axis] * PLACE[axis]));
}

fn draw_tension_body(ui: &Ui, staged: &mut u8, actions: &mut Vec<GuiShellAction>) {
    let before = *staged;
    ui.plain_text("0");
    ui.same_line();
    ui.set_next_item_width(TRACK_WIDTH);
    let track = ui.slider_config("##tension", 0, MAXIMUM);
    track.display_format("").build(staged);
    ui.tell_slider("Tension", &staged.to_string());
    ui.same_line();
    ui.plain_text("100");
    if *staged != before {
        actions.push(change(GuiTensionChange::Preview(*staged)));
    }
    ui.separator();
    if let Some(answer) = tension_answer(ui, *staged) {
        ui.close_current_popup();
        actions.push(change(answer));
    }
}

fn tension_answer(ui: &Ui, staged: u8) -> Option<GuiTensionChange> {
    let accepted = ui.push_button("OK");
    ui.same_line();
    // The recorded application moves no thumb for Default and gives a new spline no other start
    // value (scenarios spline-interpolation-28 and 42), thus the button changes nothing.
    ui.push_button("Default");
    ui.same_line();
    let closed = ui.push_button("Close") || ui.is_key_pressed_no_repeat(Key::Escape);
    if accepted {
        return Some(GuiTensionChange::Accept(staged));
    }
    closed.then_some(GuiTensionChange::Cancel)
}

fn change(change: GuiTensionChange) -> GuiShellAction {
    GuiShellAction::SplineTension(change)
}
