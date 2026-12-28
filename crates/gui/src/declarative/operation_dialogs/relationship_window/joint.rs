// SPDX-License-Identifier: GPL-2.0-only
//! The controls of Place Joint and Edit Joint: the type, the origins, the gap, and the limits.

use super::{
    super::rows::{button, toggle},
    GuiConstraintDraft, GuiConstraintKind, GuiJointKind, GuiJointRange, GuiRelationshipAction,
    controls::selected_names,
};
use crate::accessibility::record_input;
use crate::accessible_controls::AccessibleControls;
use crate::widget_abi;
use imgui::{Condition, Ui, WindowFlags};

const FIELD_COLUMN: f32 = 130.;
const QUESTION: &str = "Joint Confirmation";

/// The rows of one motion.
struct MotionRows {
    caption: &'static str,
    zero: &'static str,
    /// A turn has two limits or none, because one angle does not limit it.
    has_pair: bool,
}

const ANGULAR: MotionRows = MotionRows {
    caption: "Angular",
    zero: "0.00 deg",
    has_pair: true,
};
const LINEAR: MotionRows = MotionRows {
    caption: "Linear",
    zero: "0.000 mm",
    has_pair: false,
};

pub(super) fn draw(
    ui: &Ui,
    kind: GuiJointKind,
    draft: &mut GuiConstraintDraft,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    let shows_limits = draft.joint.shows_limits;
    page_tabs(ui, &mut draft.joint.shows_limits);
    ui.separator();
    type_list(ui, kind, draft);
    if shows_limits {
        let (angular, linear) = kind.motions();
        draw_limits(ui, angular, linear, &mut draft.joint);
    } else {
        placement_page(ui, kind, draft, asked);
    }
}

fn draw_limits(ui: &Ui, angular: bool, linear: bool, joint: &mut super::GuiJointInputs) {
    let mut flags = (joint.angular_toggled_off, joint.drop_angular_on_commit);
    range(ui, &ANGULAR, angular, &mut joint.angular, &mut flags);
    range(ui, &LINEAR, linear, &mut joint.linear, &mut flags);
    (joint.angular_toggled_off, joint.drop_angular_on_commit) = flags;
}

fn page_tabs(ui: &Ui, shows_limits: &mut bool) {
    let before = *shows_limits;
    if toggle(ui, "Joint##tab", !before, true) {
        *shows_limits = false;
    }
    ui.same_line();
    if toggle(ui, "Limits##tab", before, true) {
        *shows_limits = true;
    }
}

fn placement_page(
    ui: &Ui,
    kind: GuiJointKind,
    draft: &mut GuiConstraintDraft,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    origins(ui, draft);
    // A wrong value must not turn off the field that has it (#4433).
    let has_gap = has_origins(draft) && kind != GuiJointKind::Ball;
    field(ui, "Gap", has_gap, &mut draft.value);
    field(ui, "Name", true, &mut draft.name);
    ui.check_row("Suppress", &mut draft.suppressed);
    ui.same_line();
    ui.check_row("Preview", &mut draft.preview);
    if animation(ui, draft) {
        asked.push(GuiRelationshipAction::Animate);
    }
}

/// True when the user presses Animate.
fn animation(ui: &Ui, draft: &mut GuiConstraintDraft) -> bool {
    let is_pressed = button(ui, "Animate", has_origins(draft));
    ui.same_line();
    let mut plays_alone = !draft.joint.plays_by_hand;
    if ui.check_row("Automatic Playing", &mut plays_alone) {
        draft.joint.plays_by_hand = !plays_alone;
    }
    is_pressed
}

fn type_list(ui: &Ui, kind: GuiJointKind, draft: &mut GuiConstraintDraft) {
    let list = ui.drop_list("##joint-type", kind.label());
    let name = format!("Type: {}", kind.label());
    let Some(_list) = list.name(name).open() else {
        return;
    };
    for choice in GuiJointKind::ALL {
        let row = ui.choice_row_config(choice.label());
        if row.selected(choice == kind).build() {
            draft.kind = GuiConstraintKind::Joint(choice);
        }
    }
}

fn has_origins(draft: &GuiConstraintDraft) -> bool {
    draft.sides[..2].iter().all(|side| !side.is_empty())
}

fn origins(ui: &Ui, draft: &mut GuiConstraintDraft) {
    draw_origin_buttons(ui, draft);
    alignment(ui, draft);
    selected_names(ui, draft);
    for (index, side) in draft.joint.alignment.iter().enumerate() {
        if let Some(side) = side {
            ui.plain_text(format!("Align {}: {}", index + 1, side.label));
        }
    }
}

fn draw_origin_buttons(ui: &Ui, draft: &mut GuiConstraintDraft) {
    ui.plain_text("Connect");
    for (index, label) in ["Origin 1", "Origin 2"].into_iter().enumerate() {
        ui.same_line();
        let takes_click = draft.joint.aligning.is_none() && draft.active == index;
        if toggle(ui, label, takes_click, true) {
            draft.joint.aligning = None;
            draft.active = index;
            draft.joint.replaces_origin = !draft.sides[index].is_empty();
        }
    }
    ui.same_line();
    if toggle(ui, "Flip Connect", draft.joint.flip, has_origins(draft)) {
        draft.joint.flip = !draft.joint.flip;
    }
}

/// The direction of each origin about the axis of the joint. A second click on a button with a
/// direction removes the direction.
fn alignment(ui: &Ui, draft: &mut GuiConstraintDraft) {
    ui.plain_text("Align");
    let has_origins = has_origins(draft);
    let joint = &mut draft.joint;
    for (index, label) in ["Align 1", "Align 2"].into_iter().enumerate() {
        ui.same_line();
        let is_active = joint.aligning == Some(index);
        let on = is_active || joint.alignment[index].is_some();
        if toggle(ui, label, on, has_origins) {
            let removed = joint.alignment[index].take().is_some();
            joint.aligning = (!removed && !is_active).then_some(index);
        }
    }
    ui.same_line();
    if toggle(ui, "Invert Align", joint.inverted, has_origins) {
        joint.inverted = !joint.inverted;
    }
}

fn field(ui: &Ui, caption: &str, enabled: bool, value: &mut String) {
    ui.plain_text(caption);
    ui.same_line_with_pos(FIELD_COLUMN);
    ui.set_next_item_width(-1.);
    let _disabled = ui.begin_disabled(!enabled);
    ui.input_text(format!("##joint-{caption}"), value).build();
    record_input(ui, caption, value, enabled);
}

fn range(
    ui: &Ui,
    rows: &MotionRows,
    enabled: bool,
    range: &mut GuiJointRange,
    flags: &mut (bool, bool),
) {
    let _id = ui.push_id(rows.caption);
    ui.plain_text(rows.caption);
    let _disabled = ui.begin_disabled(!enabled);
    end(ui, rows, (0, enabled), range, flags);
    draw_current_range(ui, rows, enabled, range);
    end(ui, rows, (1, enabled), range, flags);
}

fn draw_current_range(ui: &Ui, rows: &MotionRows, enabled: bool, range: &mut GuiJointRange) {
    if range.current.is_empty() {
        rows.zero.clone_into(&mut range.current);
    }
    ui.plain_text("Current");
    ui.same_line_with_pos(FIELD_COLUMN);
    ui.set_next_item_width(-1.);
    ui.input_text("##current", &mut range.current).build();
    let label = format!("{} Current (i)", rows.caption);
    record_input(ui, &label, &range.current, enabled);
    if ui.is_item_hovered() {
        ui.tip_text("The position of the joint between Start and End");
    }
}

/// A check box with the value of one end of the motion.
fn end(
    ui: &Ui,
    rows: &MotionRows,
    (index, has_motion): (usize, bool),
    range: &mut GuiJointRange,
    flags: &mut (bool, bool),
) {
    let caption = ["Start", "End"][index];
    let mut is_on = range.end_mut(index).is_some();
    if ui.check_row(caption, &mut is_on) {
        toggle_end(rows, index, is_on, range, flags);
    }
    draw_end_value(ui, rows, (index, has_motion), caption, range, flags);
}

fn toggle_end(
    rows: &MotionRows,
    index: usize,
    is_on: bool,
    range: &mut GuiJointRange,
    (angular_off, drop_angular): &mut (bool, bool),
) {
    range.switch(index, is_on, rows.zero);
    if rows.has_pair {
        range.switch(1 - index, is_on, rows.zero);
        if !is_on {
            *angular_off = true;
        }
    } else if !is_on && *angular_off {
        *drop_angular = true;
    }
}

fn draw_end_value(
    ui: &Ui,
    rows: &MotionRows,
    (index, has_motion): (usize, bool),
    caption: &str,
    range: &mut GuiJointRange,
    flags: &mut (bool, bool),
) {
    ui.same_line_with_pos(FIELD_COLUMN);
    ui.set_next_item_width(-1.);
    let kept = kept_or_zero(&range.kept[index], rows.zero);
    let value = range.end_mut(index);
    let is_active = has_motion && value.is_some();
    if draw_end_input(ui, rows.caption, caption, kept, (is_active, value)) && rows.has_pair {
        *flags = (false, false);
    }
}

fn draw_end_input(
    ui: &Ui,
    row_caption: &str,
    caption: &str,
    kept: String,
    (is_active, value): (bool, &mut Option<String>),
) -> bool {
    let _disabled = ui.begin_disabled(!is_active);
    let mut text = value.clone().unwrap_or(kept);
    let changed = ui
        .input_text(format!("##{caption}-value"), &mut text)
        .build();
    record_input(ui, &format!("{row_caption} {caption}"), &text, is_active);
    if changed && is_active {
        *value = Some(text);
        return true;
    }
    false
}

fn kept_or_zero(kept: &str, zero: &str) -> String {
    if kept.is_empty() { zero } else { kept }.to_owned()
}

/// The question about a selection that can give an unwanted result.
pub(super) fn question(ui: &Ui, text: &str, asked: &mut Vec<GuiRelationshipAction>) {
    let mut open = true;
    let window = ui.window(QUESTION).opened(&mut open);
    let window = window.position([460., 280.], Condition::Appearing);
    let window = window.size([460., 0.], Condition::Always);
    window.flags(WindowFlags::NO_DOCKING).build(|| {
        crate::accessibility::record_dialog(ui, QUESTION);
        ui.plain_text_wrapped(text);
        for (label, answer) in [("Yes", true), ("No", false)] {
            if widget_abi::button(ui, label, [100., 0.]) {
                asked.push(GuiRelationshipAction::Confirm(answer));
            }
            ui.same_line();
        }
    });
    if !open {
        asked.push(GuiRelationshipAction::Confirm(false));
    }
}
