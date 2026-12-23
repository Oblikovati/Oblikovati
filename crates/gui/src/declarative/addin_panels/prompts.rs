// SPDX-License-Identifier: GPL-2.0-only
//! A question of an add-in with one button for each answer (#4423).

use super::{pen::PanelPen, windows::draw_answer};
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_api::{types::PROMPT_ALLOW_REMEMBER, wire::ShowPromptArgs};
use oblikovati_command_core::AddInPanelEvent;

const WIDTH: f32 = 440.;

/// The message decides the height; the rows below it are the check box and the buttons.
pub(super) fn size(ui: &Ui, spec: &ShowPromptArgs) -> [f32; 2] {
    let text = ui.calc_text_size_with_opts(&spec.message, false, WIDTH - 40.);
    [WIDTH, text[1] + 5. * ui.frame_height_with_spacing()]
}

pub(super) fn draw(pen: &mut PanelPen, spec: &ShowPromptArgs, remember: &mut bool) {
    pen.text(&spec.message);
    if spec.restriction == PROMPT_ALLOW_REMEMBER {
        pen.ui.check_row("Remember my answer", remember);
    }
    pen.ui.separator();
    let appears = pen.ui.is_window_appearing();
    for (index, answer) in spec.buttons.iter().flatten().enumerate() {
        if appears && usize::try_from(spec.default) == Ok(index) {
            pen.ui.set_keyboard_focus_here();
        }
        if draw_answer(pen, answer, true) {
            pen.send(AddInPanelEvent::PromptAnswered {
                prompt: spec.id.clone(),
                answer: answer.clone(),
                remembered: *remember,
            });
        }
    }
}
