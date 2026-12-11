// SPDX-License-Identifier: GPL-2.0-only
//! ImGui control rendering for Place Constraint / Edit Constraint.
use crate::GuiShellAction;
use crate::assembly_constraint_dialog::types::{
    GuiAssemblyConstraintAction, GuiAssemblyConstraintMode, GuiConstraintDialogSnapshot,
};
use crate::declarative::view_models::assembly_dialogs::{
    GuiAssemblyConstraintTab as AssemblyConstraintTab,
    GuiAssemblyConstraintUnit as AssemblyConstraintUnit,
};
use imgui::{StyleColor, Ui};

const RED_TEXT: [f32; 4] = [0.95, 0.25, 0.25, 1.0];
const ACTIVE_BTN: [f32; 4] = [0.22, 0.48, 0.78, 1.0];

pub(super) fn draw_dialog_body(
    ui: &Ui,
    snap: &GuiConstraintDialogSnapshot,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_tabs(ui, snap, actions);
    ui.separator();
    draw_type_buttons(ui, snap, actions);
    ui.separator();
    draw_selectors(ui, snap, actions);
    draw_solutions(ui, snap, actions);
    draw_value_field(ui, snap, actions);
    ui.separator();
    draw_command_row(ui, snap, actions);
    if snap.expanded {
        ui.separator();
        draw_expanded_section(ui, snap, actions);
    }
    if let Some(warning) = &snap.warning {
        ui.separator();
        ui.text_colored(RED_TEXT, warning);
        if ui.button("OK##constraint-range-warn-ok") {
            push(actions, GuiAssemblyConstraintAction::AcknowledgeWarning);
        }
    }
}

fn push(actions: &mut Vec<GuiShellAction>, action: GuiAssemblyConstraintAction) {
    actions.push(GuiShellAction::AssemblyConstraint(action));
}

fn draw_tabs(ui: &Ui, snap: &GuiConstraintDialogSnapshot, actions: &mut Vec<GuiShellAction>) {
    let tabs = [
        ("Assembly", AssemblyConstraintTab::Assembly),
        ("Motion", AssemblyConstraintTab::Motion),
        ("Transitional", AssemblyConstraintTab::Transitional),
        ("Constraint Set", AssemblyConstraintTab::ConstraintSet),
    ];
    for (idx, (label, tab)) in tabs.into_iter().enumerate() {
        if idx > 0 {
            ui.same_line();
        }
        let _active =
            (snap.tab == tab).then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BTN));
        if ui.button(label) && snap.tab != tab {
            push(actions, GuiAssemblyConstraintAction::SelectTab(tab));
        }
    }
}

fn draw_type_buttons(
    ui: &Ui,
    snap: &GuiConstraintDialogSnapshot,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Type");
    let labels: &[&str] = match snap.tab {
        AssemblyConstraintTab::Assembly => &["Mate", "Angle", "Tangent", "Insert", "Symmetry"],
        AssemblyConstraintTab::Motion => &["Rotation", "Rotation-Translation"],
        AssemblyConstraintTab::Transitional => &["Transitional##type"],
        AssemblyConstraintTab::ConstraintSet => &["Constraint Set##type"],
    };
    for (idx, label) in labels.iter().enumerate() {
        if idx > 0 {
            ui.same_line();
        }
        let type_idx = idx as u8;
        let _active = (snap.type_index == type_idx)
            .then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BTN));
        if ui.button(label) && snap.type_index != type_idx {
            push(actions, GuiAssemblyConstraintAction::SelectType(type_idx));
        }
    }
}

fn draw_selectors(ui: &Ui, snap: &GuiConstraintDialogSnapshot, actions: &mut Vec<GuiShellAction>) {
    ui.text("Selections");
    let count: u8 = match (snap.tab, snap.type_index) {
        (AssemblyConstraintTab::Assembly, 1 | 4) => 3,
        _ => 2,
    };
    for idx in 0..count {
        if idx > 0 {
            ui.same_line();
        }
        let third_disabled = idx == 2
            && snap.tab == AssemblyConstraintTab::Assembly
            && snap.type_index == 1
            && snap.solution != 2;
        let _dis = ui.begin_disabled(third_disabled);
        let _active = (snap.active_selector == idx && !third_disabled)
            .then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BTN));
        let label = format!("{}##sel-{idx}", idx + 1);
        if ui.button(&label) {
            push(actions, GuiAssemblyConstraintAction::SetActiveSelector(idx));
        }
        if idx == 1 {
            ui.same_line();
            if ui.button("v##sel2-menu") {
                ui.open_popup("sel2-mode-popup");
            }
            ui.popup("sel2-mode-popup", || {
                if ui
                    .menu_item_config("Single Selection")
                    .selected(!snap.multiselect)
                    .build()
                {
                    push(actions, GuiAssemblyConstraintAction::SetMultiselect(false));
                }
                if ui
                    .menu_item_config("Multiselect")
                    .selected(snap.multiselect)
                    .build()
                {
                    push(actions, GuiAssemblyConstraintAction::SetMultiselect(true));
                }
            });
        }
    }
    if snap.multiselect && !snap.second_refs.is_empty() {
        ui.same_line();
        ui.text(format!("Selections ({})", snap.second_refs.len()));
    }
}

fn draw_solutions(ui: &Ui, snap: &GuiConstraintDialogSnapshot, actions: &mut Vec<GuiShellAction>) {
    let labels: &[&str] = match (snap.tab, snap.type_index) {
        (AssemblyConstraintTab::Assembly, 0) => &["Mate##sol", "Flush##sol"],
        (AssemblyConstraintTab::Assembly, 1) => &[
            "Directed Angle",
            "Undirected Angle",
            "Explicit Reference Vector",
        ],
        (AssemblyConstraintTab::Assembly, 2) => &["Inside", "Outside"],
        (AssemblyConstraintTab::Assembly, 3) => &["Opposed", "Aligned"],
        (AssemblyConstraintTab::Assembly, 4) => &["Solution 1", "Solution 2"],
        (AssemblyConstraintTab::Motion, 0) => &["Forward##rot", "Reverse##rot"],
        (AssemblyConstraintTab::Motion, 1) => &["Forward##rt", "Reverse##rt"],
        _ => &[],
    };
    if labels.is_empty() {
        return;
    }
    ui.text("Solution");
    for (idx, label) in labels.iter().enumerate() {
        if idx > 0 {
            ui.same_line();
        }
        let sol = idx as u8;
        let _active =
            (snap.solution == sol).then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BTN));
        if ui.button(label) && snap.solution != sol {
            push(actions, GuiAssemblyConstraintAction::SelectSolution(sol));
        }
    }
}

fn draw_value_field(
    ui: &Ui,
    snap: &GuiConstraintDialogSnapshot,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(label) = (match (snap.tab, snap.type_index) {
        (AssemblyConstraintTab::Assembly, 0 | 2 | 3) => Some("Offset"),
        (AssemblyConstraintTab::Assembly, 1) => Some("Angle"),
        (AssemblyConstraintTab::Motion, 0) => Some("Ratio"),
        (AssemblyConstraintTab::Motion, 1) => Some("Distance"),
        _ => None,
    }) else {
        return;
    };
    let value_disabled =
        (snap.max_enabled || snap.min_enabled) && !snap.use_resting && limits_supported(snap);
    let _dis = ui.begin_disabled(value_disabled);
    let _red = snap
        .value_invalid
        .then(|| ui.push_style_color(StyleColor::Text, RED_TEXT));
    let mut text = snap.value_text.clone();
    ui.set_next_item_width(140.0);
    if ui.input_text(label, &mut text).build() {
        push(actions, GuiAssemblyConstraintAction::SetValueText(text));
    }
    drop(_red);
    drop(_dis);
    if snap.unit == AssemblyConstraintUnit::Millimeters && label == "Offset" {
        ui.same_line();
        if ui.button("v##offset-menu") {
            ui.open_popup("offset-field-popup");
        }
        ui.popup("offset-field-popup", || {
            let _ = ui.menu_item("Measure");
            let _ = ui.menu_item("Select Feature Dimension");
            let _ = ui.menu_item("Parameters");
            ui.separator();
            if ui.menu_item("0.000 mm") {
                push(
                    actions,
                    GuiAssemblyConstraintAction::SetValueText("0.000 mm".into()),
                );
            }
        });
    }
}

fn draw_command_row(
    ui: &Ui,
    snap: &GuiConstraintDialogSnapshot,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut suppress = snap.suppress;
    if ui.checkbox("Suppress", &mut suppress) {
        push(actions, GuiAssemblyConstraintAction::SetSuppress(suppress));
    }
    ui.same_line();
    let _dis_prev = ui.begin_disabled(snap.suppress);
    let mut preview = snap.preview;
    if ui.checkbox("Preview", &mut preview) {
        push(actions, GuiAssemblyConstraintAction::SetPreview(preview));
    }
    drop(_dis_prev);
    let _ = ui.button("Help");
    ui.same_line();
    let _dis_ok = ui.begin_disabled(!snap.ok_enabled);
    if ui.button("OK") {
        push(actions, GuiAssemblyConstraintAction::Accept);
    }
    drop(_dis_ok);
    ui.same_line();
    if ui.button("Cancel") {
        push(actions, GuiAssemblyConstraintAction::Close);
    }
    if matches!(snap.mode, GuiAssemblyConstraintMode::Place) {
        ui.same_line();
        let _dis_apply = ui.begin_disabled(!snap.apply_enabled);
        if ui.button("Apply") {
            push(actions, GuiAssemblyConstraintAction::Apply);
        }
        drop(_dis_apply);
    }
    ui.same_line();
    let toggle_label = if snap.expanded {
        "<<##expand"
    } else {
        ">>##expand"
    };
    if ui.button(toggle_label) {
        push(
            actions,
            GuiAssemblyConstraintAction::SetExpanded(!snap.expanded),
        );
    }
}

fn draw_expanded_section(
    ui: &Ui,
    snap: &GuiConstraintDialogSnapshot,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut name = snap.name_text.clone();
    ui.set_next_item_width(180.0);
    if ui.input_text("Name", &mut name).build() {
        push(actions, GuiAssemblyConstraintAction::SetName(name));
    }
    ui.text("Limits");
    let supported = limits_supported(snap);
    let _dis = ui.begin_disabled(!supported);
    let resting_label = if snap.unit == AssemblyConstraintUnit::Degrees {
        "Use Angle As Resting Position"
    } else {
        "Use Offset As Resting Position"
    };
    let mut use_resting = snap.use_resting;
    if ui.checkbox(resting_label, &mut use_resting) {
        push(
            actions,
            GuiAssemblyConstraintAction::SetUseResting(use_resting),
        );
    }
    let mut max_en = snap.max_enabled;
    if ui.checkbox("Maximum", &mut max_en) {
        push(actions, GuiAssemblyConstraintAction::SetMaxEnabled(max_en));
    }
    ui.same_line();
    let _dis_max = ui.begin_disabled(!snap.max_enabled || !supported);
    let _red_max = snap
        .max_invalid
        .then(|| ui.push_style_color(StyleColor::Text, RED_TEXT));
    let mut max_text = snap.max_text.clone();
    ui.set_next_item_width(110.0);
    if ui.input_text("##max-val", &mut max_text).build() {
        push(actions, GuiAssemblyConstraintAction::SetMaxText(max_text));
    }
    drop(_red_max);
    drop(_dis_max);

    let mut min_en = snap.min_enabled;
    if ui.checkbox("Minimum", &mut min_en) {
        push(actions, GuiAssemblyConstraintAction::SetMinEnabled(min_en));
    }
    ui.same_line();
    let _dis_min = ui.begin_disabled(!snap.min_enabled || !supported);
    let _red_min = snap
        .min_invalid
        .then(|| ui.push_style_color(StyleColor::Text, RED_TEXT));
    let mut min_text = snap.min_text.clone();
    ui.set_next_item_width(110.0);
    if ui.input_text("##min-val", &mut min_text).build() {
        push(actions, GuiAssemblyConstraintAction::SetMinText(min_text));
    }
    drop(_red_min);
    drop(_dis_min);
    drop(_dis);
}

fn limits_supported(snap: &GuiConstraintDialogSnapshot) -> bool {
    match (snap.tab, snap.type_index) {
        (AssemblyConstraintTab::Assembly, 0 | 2 | 3) => true,
        (AssemblyConstraintTab::Assembly, 1) => snap.solution != 0,
        _ => false,
    }
}
