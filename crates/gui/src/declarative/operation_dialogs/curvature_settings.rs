// SPDX-License-Identifier: GPL-2.0-only
//! The Curvature Settings window: the density and the height of the curvature combs (#4430).

use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::CurvatureCombLook;

const TITLE: &str = "Curvature Settings";
const TRACK_WIDTH: f32 = 220.0;
const MAXIMUM: u8 = 100;

/// What the user does with the Curvature Settings window.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiCurvatureChange, GuiShellAction};
/// let open = GuiShellAction::CurvatureSettings(GuiCurvatureChange::Open);
/// assert_ne!(open, GuiShellAction::CurvatureSettings(GuiCurvatureChange::Cancel));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiCurvatureChange {
    Open,
    /// Show the combs with a look that the user did not accept yet.
    Preview(CurvatureCombLook),
    Apply(CurvatureCombLook),
    Accept(CurvatureCombLook),
    /// Close the window; the combs get the look that the user applied last.
    Cancel,
}

/// The sliders of the open window, before the user applies them.
#[derive(Default)]
pub(crate) struct CurvatureSettingsUi {
    staged: Option<CurvatureCombLook>,
    veil: crate::widget_abi::ModalVeil,
}

impl CurvatureSettingsUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        // The user compares the combs with their curve while a slider moves, thus the sketch must
        // keep its own colors behind the window (#4430).
        self.veil.lift(ui, state.curvature_settings.is_some());
        match state.curvature_settings {
            Some(applied) => self.draw_window(ui, applied, actions),
            None => self.staged = None,
        }
    }

    fn draw_window(
        &mut self,
        ui: &Ui,
        applied: CurvatureCombLook,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.staged.is_none() {
            ui.open_popup(TITLE);
        }
        let staged = self.staged.get_or_insert(applied);
        if let Some(_dialog) = ui.modal_dialog(TITLE) {
            draw_curvature_body(ui, staged, applied, actions);
        }
    }
}

fn draw_curvature_body(
    ui: &Ui,
    staged: &mut CurvatureCombLook,
    applied: CurvatureCombLook,
    actions: &mut Vec<GuiShellAction>,
) {
    let before = *staged;
    draw_slider(ui, "Density", &mut staged.density);
    draw_slider(ui, "Height", &mut staged.height);
    if *staged != before {
        actions.push(change(GuiCurvatureChange::Preview(*staged)));
    }
    ui.separator();
    draw_answers(ui, (*staged, applied), actions);
}

/// The track has no number, because its ends have no unit.
fn draw_slider(ui: &Ui, name: &str, value: &mut u8) {
    ui.plain_text(name);
    ui.plain_text("Minimum");
    ui.same_line();
    ui.set_next_item_width(TRACK_WIDTH);
    let track = ui.slider_config(format!("##{name}"), 0, MAXIMUM);
    track.display_format("").build(value);
    ui.tell_slider(name, &value.to_string());
    ui.same_line();
    ui.plain_text("Maximum");
}

fn draw_answers(
    ui: &Ui,
    (staged, applied): (CurvatureCombLook, CurvatureCombLook),
    actions: &mut Vec<GuiShellAction>,
) {
    draw_accept_buttons(ui, staged, staged == applied, actions);
    ui.same_line();
    if ui.push_button("Cancel") {
        ui.close_current_popup();
        actions.push(change(GuiCurvatureChange::Cancel));
    }
}

fn draw_accept_buttons(
    ui: &Ui,
    staged: CurvatureCombLook,
    unchanged: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let _disabled = ui.begin_disabled(unchanged);
    if ui.push_button("OK") {
        ui.close_current_popup();
        actions.push(change(GuiCurvatureChange::Accept(staged)));
    }
    ui.same_line();
    if ui.push_button("Apply") {
        actions.push(change(GuiCurvatureChange::Apply(staged)));
    }
}

fn change(change: GuiCurvatureChange) -> GuiShellAction {
    GuiShellAction::CurvatureSettings(change)
}
