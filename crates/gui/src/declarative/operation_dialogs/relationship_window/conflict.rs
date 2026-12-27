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
    ui.window(WARNING)
        .opened(&mut open)
        .position(POSITION, Condition::Appearing)
        .size(SIZE, Condition::Always)
        .flags(WindowFlags::NO_DOCKING)
        .build(|| draw_conflict_body(ui, warning, asked));
    if !open {
        asked.push(GuiRelationshipAction::Answer(GuiConflictAnswer::Cancel));
    }
}

fn draw_conflict_body(
    ui: &Ui,
    warning: GuiRelationshipConflict,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    crate::accessibility::record_dialog(ui, WARNING);
    ui.plain_text_wrapped(explanation(warning));
    for (label, answer) in choices(warning) {
        if crate::widget_abi::button(ui, label, BUTTON) {
            asked.push(GuiRelationshipAction::Answer(answer));
        }
    }
}

const fn explanation(warning: GuiRelationshipConflict) -> &'static str {
    match (warning.undo, warning.count) {
        (Some(_), _) => {
            "The assembly cannot be solved. The relationship conflicts with existing relationships."
        }
        (None, 0 | 1) => {
            "The assembly cannot be solved. The new relationship conflicts with existing \
             relationships."
        }
        _ => {
            "The assembly cannot be solved. The new relationships conflict with existing \
             relationships."
        }
    }
}

const SINGLE_CHOICES: [(&str, GuiConflictAnswer); 4] = [
    ("Edit the relationship", GuiConflictAnswer::Edit),
    ("Cancel the operation", GuiConflictAnswer::Cancel),
    ("Accept the relationship", GuiConflictAnswer::Accept),
    ("Diagnose the relationship", GuiConflictAnswer::Diagnose),
];

const MULTI_CHOICES: [(&str, GuiConflictAnswer); 4] = [
    ("Edit the relationships", GuiConflictAnswer::Edit),
    ("Cancel the operation", GuiConflictAnswer::Cancel),
    ("Accept the relationships", GuiConflictAnswer::Accept),
    ("Diagnose the relationships", GuiConflictAnswer::Diagnose),
];

const fn choices(warning: GuiRelationshipConflict) -> [(&'static str, GuiConflictAnswer); 4] {
    use GuiConflictAnswer::{Accept, Cancel, Diagnose, Edit};
    match (warning.undo, warning.count) {
        (Some(undo), _) => [
            ("Edit the relationship", Edit),
            (undo, Cancel),
            ("Continue", Accept),
            ("Diagnose the relationship", Diagnose),
        ],
        (None, 0 | 1) => SINGLE_CHOICES,
        _ => MULTI_CHOICES,
    }
}
