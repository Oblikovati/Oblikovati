// SPDX-License-Identifier: GPL-2.0-only
//! The warning before relationships that the solver cannot hold together. The assembly does not
//! change before the answer.

use super::{GuiConflictAnswer, GuiRelationshipAction, GuiRelationshipConflict};
use crate::accessible_controls::AccessibleControls;
use imgui::{Condition, Ui, WindowFlags};

const WARNING: &str = "Assembly Solver Warning";
const POSITION: [f32; 2] = [440., 260.];
const SIZE: [f32; 2] = [520., 0.];
const BUTTON: [f32; 2] = [330., 0.];

pub(super) fn draw(
    ui: &Ui,
    warning: GuiRelationshipConflict,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    let mut open = true;
    let window = ui.window(WARNING).opened(&mut open);
    let window = window.position(POSITION, Condition::Appearing);
    let window = window.size(SIZE, Condition::Always);
    window.flags(WindowFlags::NO_DOCKING).build(|| {
        crate::accessibility::record_dialog(ui, WARNING);
        ui.plain_text_wrapped(explanation(warning));
        for (label, answer) in choices(warning) {
            if crate::widget_abi::button(ui, label, BUTTON) {
                asked.push(GuiRelationshipAction::Answer(answer));
            }
        }
    });
    if !open {
        asked.push(GuiRelationshipAction::Answer(GuiConflictAnswer::Cancel));
    }
}

const fn explanation(warning: GuiRelationshipConflict) -> &'static str {
    match (warning.unsuppress, warning.count) {
        (true, _) => {
            "The assembly cannot be solved. The relationship that you turn on conflicts with \
             existing relationships."
        }
        (false, 0 | 1) => {
            "The assembly cannot be solved. The new relationship conflicts with existing \
             relationships."
        }
        _ => {
            "The assembly cannot be solved. The new relationships conflict with existing \
             relationships."
        }
    }
}

const fn choices(warning: GuiRelationshipConflict) -> [(&'static str, GuiConflictAnswer); 4] {
    use GuiConflictAnswer::{Accept, Cancel, Diagnose, Edit};
    match (warning.unsuppress, warning.count) {
        (true, _) => [
            ("Edit the relationship", Edit),
            ("Undo this change to suppression status", Cancel),
            ("Continue", Accept),
            ("Diagnose the relationship", Diagnose),
        ],
        (false, 0 | 1) => [
            ("Edit the relationship", Edit),
            ("Cancel the operation", Cancel),
            ("Accept the relationship", Accept),
            ("Diagnose the relationship", Diagnose),
        ],
        _ => [
            ("Edit the relationships", Edit),
            ("Cancel the operation", Cancel),
            ("Accept the relationships", Accept),
            ("Diagnose the relationships", Diagnose),
        ],
    }
}
