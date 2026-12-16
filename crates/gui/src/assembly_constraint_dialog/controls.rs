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
        crate::accessibility::record_last_item(
            ui,
            crate::GuiAccessibleRole::StatusBar,
            warning,
            true,
        );
        let ok = ui.button("OK##constraint-range-warn-ok");
        crate::accessibility::record_button(ui, "OK", true);
        if ok {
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
        let clicked = ui.button(label);
        crate::accessibility::record_button(ui, label, true);
        if clicked && snap.tab != tab {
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
        let clicked = ui.button(label);
        crate::accessibility::record_button(ui, label, true);
        if clicked && snap.type_index != type_idx {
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
        let clicked = ui.button(&label);
        crate::accessibility::record_button(ui, &label, !third_disabled);
        if clicked {
            push(actions, GuiAssemblyConstraintAction::SetActiveSelector(idx));
        }
        if idx == 1 {
            ui.same_line();
            let opened = ui.button("v##sel2-menu");
            crate::accessibility::record_button(ui, "v##sel2-menu", true);
            if opened {
                ui.open_popup("sel2-mode-popup");
            }
            ui.popup("sel2-mode-popup", || {
                if crate::accessibility::menu_item_selected(
                    ui,
                    "Single Selection",
                    !snap.multiselect,
                ) {
                    push(actions, GuiAssemblyConstraintAction::SetMultiselect(false));
                }
                if crate::accessibility::menu_item_selected(ui, "Multiselect", snap.multiselect) {
                    push(actions, GuiAssemblyConstraintAction::SetMultiselect(true));
                }
            });
        }
    }
    if snap.multiselect && !snap.second_refs.is_empty() {
        ui.same_line();
        let label = format!("Selections ({})", snap.second_refs.len());
        ui.text(&label);
        crate::accessibility::record_last_item(
            ui,
            crate::GuiAccessibleRole::StatusBar,
            &label,
            true,
        );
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
        let clicked = ui.button(label);
        crate::accessibility::record_button(ui, label, true);
        if clicked && snap.solution != sol {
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
    let input_id = format!("{label}##val");
    let edited = ui.input_text(&input_id, &mut text).build();
    crate::accessibility::record_input(ui, label, !value_disabled);
    if edited {
        push(actions, GuiAssemblyConstraintAction::SetValueText(text));
    }
    drop(_red);
    drop(_dis);
    if snap.unit == AssemblyConstraintUnit::Millimeters && label == "Offset" {
        ui.same_line();
        let opened = ui.button("v##offset-menu");
        crate::accessibility::record_button(ui, "Offset Menu", true);
        if opened {
            ui.open_popup("offset-field-popup");
        }
        ui.popup("offset-field-popup", || {
            let _ = crate::accessibility::menu_item(ui, "Measure");
            let _ = crate::accessibility::menu_item(ui, "Select Feature Dimension");
            let _ = crate::accessibility::menu_item(ui, "Parameters");
            ui.separator();
            if crate::accessibility::menu_item(ui, "0.000 mm") {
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
    if crate::accessibility::checkbox(ui, "Suppress", &mut suppress, true) {
        push(actions, GuiAssemblyConstraintAction::SetSuppress(suppress));
    }
    ui.same_line();
    let _dis_prev = ui.begin_disabled(snap.suppress);
    let mut preview = snap.preview;
    if crate::accessibility::checkbox(ui, "Preview", &mut preview, !snap.suppress) {
        push(actions, GuiAssemblyConstraintAction::SetPreview(preview));
    }
    drop(_dis_prev);
    let _ = ui.button("Help");
    crate::accessibility::record_button(ui, "Help", true);
    ui.same_line();
    let _dis_ok = ui.begin_disabled(!snap.ok_enabled);
    let ok = ui.button("OK");
    crate::accessibility::record_button(ui, "OK", snap.ok_enabled);
    if ok {
        push(actions, GuiAssemblyConstraintAction::Accept);
    }
    drop(_dis_ok);
    ui.same_line();
    let cancel = ui.button("Cancel");
    crate::accessibility::record_button(ui, "Cancel", true);
    if cancel {
        push(actions, GuiAssemblyConstraintAction::Close);
    }
    if matches!(snap.mode, GuiAssemblyConstraintMode::Place) {
        ui.same_line();
        let _dis_apply = ui.begin_disabled(!snap.apply_enabled);
        let apply = ui.button("Apply");
        crate::accessibility::record_button(ui, "Apply", snap.apply_enabled);
        if apply {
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
    let toggled = ui.button(toggle_label);
    crate::accessibility::record_button(ui, toggle_label, true);
    if toggled {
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
    let name_edited = ui.input_text("Name", &mut name).build();
    crate::accessibility::record_input(ui, "Name", true);
    if name_edited {
        push(actions, GuiAssemblyConstraintAction::SetName(name));
    }
    ui.text("Limits");
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StatusBar, "Limits", true);
    let supported = limits_supported(snap);
    let _dis = ui.begin_disabled(!supported);
    let resting_label = if snap.unit == AssemblyConstraintUnit::Degrees {
        "Use Angle As Resting Position"
    } else {
        "Use Offset As Resting Position"
    };
    let mut use_resting = snap.use_resting;
    if crate::accessibility::checkbox(ui, resting_label, &mut use_resting, supported) {
        push(
            actions,
            GuiAssemblyConstraintAction::SetUseResting(use_resting),
        );
    }
    let mut max_en = snap.max_enabled;
    if crate::accessibility::checkbox(ui, "Maximum", &mut max_en, supported) {
        push(actions, GuiAssemblyConstraintAction::SetMaxEnabled(max_en));
    }
    ui.same_line();
    let max_active = snap.max_enabled && supported;
    let _dis_max = ui.begin_disabled(!max_active);
    let _red_max = snap
        .max_invalid
        .then(|| ui.push_style_color(StyleColor::Text, RED_TEXT));
    let mut max_text = snap.max_text.clone();
    ui.set_next_item_width(110.0);
    let max_edited = ui.input_text("##max-val", &mut max_text).build();
    crate::accessibility::record_input(ui, "Maximum Value", max_active);
    if max_edited {
        push(actions, GuiAssemblyConstraintAction::SetMaxText(max_text));
    }
    drop(_red_max);
    drop(_dis_max);

    let mut min_en = snap.min_enabled;
    if crate::accessibility::checkbox(ui, "Minimum", &mut min_en, supported) {
        push(actions, GuiAssemblyConstraintAction::SetMinEnabled(min_en));
    }
    ui.same_line();
    let min_active = snap.min_enabled && supported;
    let _dis_min = ui.begin_disabled(!min_active);
    let _red_min = snap
        .min_invalid
        .then(|| ui.push_style_color(StyleColor::Text, RED_TEXT));
    let mut min_text = snap.min_text.clone();
    ui.set_next_item_width(110.0);
    let min_edited = ui.input_text("##min-val", &mut min_text).build();
    crate::accessibility::record_input(ui, "Minimum Value", min_active);
    if min_edited {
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
