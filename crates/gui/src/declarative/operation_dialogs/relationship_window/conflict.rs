// SPDX-License-Identifier: GPL-2.0-only
//! The warning before relationships that the solver cannot hold together. The assembly does not
//! change before the answer.

use super::{GuiConflictAnswer, GuiRecoverWindow, GuiRelationshipAction, GuiRelationshipConflict};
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

const TREATMENTS: [&str; 5] = ["Edit", "Delete", "Suppress", "Isolate and Edit", "Diagnose"];

pub(super) fn draw_recover(
    ui: &Ui,
    recover: &GuiRecoverWindow,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    let mut next = recover.clone();
    let modal = super::super::modal_frame::ModalFrame {
        title: "Recover",
        size: [480., 240.],
        is_new: true,
    };
    let _ = modal.draw(ui, || {
        draw_recover_body(ui, &mut next, asked);
        Option::<()>::None
    });
    if next != *recover {
        asked.insert(0, GuiRelationshipAction::Recover(next));
    }
}

fn draw_recover_body(
    ui: &Ui,
    recover: &mut GuiRecoverWindow,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    crate::accessibility::record_dialog(ui, "Recover");
    match recover.step {
        0 => draw_recover_identify(ui, &recover.name),
        1 => draw_recover_examine(ui, &mut recover.highlighted),
        _ => draw_recover_treat(ui, &mut recover.treatment),
    }
    ui.separator();
    draw_recover_footer(ui, recover, asked);
}

fn draw_recover_identify(ui: &Ui, name: &str) {
    ui.plain_text("Identify");
    ui.plain_text_wrapped(format!("{name}: inconsistent relationship."));
}

fn draw_recover_examine(ui: &Ui, highlighted: &mut bool) {
    ui.plain_text("Examine");
    ui.plain_text_wrapped(
        "The relationship is inconsistent with another and one must be edited, deleted or suppressed.",
    );
    let label = if *highlighted {
        "Unhighlight Problem"
    } else {
        "Highlight Problem"
    };
    if crate::widget_abi::button(ui, label, [180., 0.]) {
        *highlighted = !*highlighted;
    }
}

fn draw_recover_treat(ui: &Ui, treatment: &mut u8) {
    ui.plain_text("Treat");
    for (idx, label) in TREATMENTS.iter().enumerate() {
        if ui.radio_row(label, usize::from(*treatment) == idx) {
            *treatment = idx as u8;
        }
    }
}

fn draw_recover_footer(
    ui: &Ui,
    rec: &mut GuiRecoverWindow,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    let btn = |label| crate::widget_abi::button(ui, label, [80., 0.]);
    if rec.step > 0 {
        rec.step -= u8::from(btn("Back"));
        ui.same_line();
    }
    if rec.step < 2 {
        rec.step += u8::from(btn("Next"));
    } else if btn("Finish") {
        asked.push(GuiRelationshipAction::RecoverFinish);
    }
    ui.same_line();
    if btn("Cancel") {
        asked.push(GuiRelationshipAction::Close);
    }
}
