// SPDX-License-Identifier: GPL-2.0-only
//! ImGui controls for the Place Joint / Edit Joint property window.
use crate::GuiShellAction;
use crate::assembly_joint_dialog::types::{GuiAssemblyJointAction, GuiJointDialogSnapshot};
use crate::declarative::view_models::{
    GuiAssemblyJointType as AssemblyJointType, GuiJointDialogTab as JointDialogTab,
};
use imgui::{StyleColor, Ui};

const ERR_COLOR: [f32; 4] = [0.95, 0.25, 0.25, 1.0];

pub(super) fn draw_dialog_body(
    ui: &Ui,
    dialog: &GuiJointDialogSnapshot,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_tab_bar(ui, dialog, actions);
    ui.separator();
    match dialog.tab {
        JointDialogTab::Joint => draw_joint_tab(ui, dialog, actions),
        JointDialogTab::Limits => draw_limits_tab(ui, dialog, actions),
    }
    ui.separator();
    draw_footer_buttons(ui, dialog, actions);
}

fn draw_tab_bar(ui: &Ui, dialog: &GuiJointDialogSnapshot, actions: &mut Vec<GuiShellAction>) {
    for (tab, label) in [
        (JointDialogTab::Joint, "Joint"),
        (JointDialogTab::Limits, "Limits"),
    ] {
        let active = dialog.tab == tab;
        let _hl = active.then(|| {
            ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::ButtonActive))
        });
        if ui.button(label) {
            push(actions, GuiAssemblyJointAction::SelectTab(tab));
        }
        ui.same_line();
    }
    ui.new_line();
}

fn draw_joint_tab(ui: &Ui, dialog: &GuiJointDialogSnapshot, actions: &mut Vec<GuiShellAction>) {
    ui.text("Type:");
    ui.same_line();
    if let Some(_combo) = ui.begin_combo("##joint-type", dialog.joint_type.label()) {
        for jt in AssemblyJointType::ALL {
            let selected = jt == dialog.joint_type;
            let label = format!("[{}] {}", jt.icon_name(), jt.label());
            if ui.selectable_config(label).selected(selected).build() {
                push(actions, GuiAssemblyJointAction::SelectType(jt));
            }
        }
    } else if dialog.type_dropdown_open {
        for jt in AssemblyJointType::ALL {
            let selected = jt == dialog.joint_type;
            let label = format!("[{}] {}", jt.icon_name(), jt.label());
            if ui.selectable_config(label).selected(selected).build() {
                push(actions, GuiAssemblyJointAction::SelectType(jt));
            }
        }
    }

    ui.text("Connect:");
    ui.same_line();
    selector_button(ui, "Origin 1", dialog.active_selector == 0, 0, actions);
    ui.same_line();
    selector_button(ui, "Origin 2", dialog.active_selector == 1, 1, actions);
    ui.same_line();
    let flip_disabled = ui.begin_disabled(!dialog.align_controls_active);
    if ui.button("Flip Connect") {
        push(actions, GuiAssemblyJointAction::ToggleConnectFlip);
    }
    drop(flip_disabled);

    ui.text("Align:");
    ui.same_line();
    let align_disabled = ui.begin_disabled(!dialog.align_controls_active);
    let _ = ui.button("Align 1");
    ui.same_line();
    let _ = ui.button("Align 2");
    ui.same_line();
    if ui.button("Invert Align") {
        push(actions, GuiAssemblyJointAction::ToggleAlignFlip);
    }
    drop(align_disabled);

    let gap_disabled = ui.begin_disabled(!dialog.gap_enabled);
    let mut gap = dialog.gap_text.clone();
    let _err = dialog
        .gap_invalid
        .then(|| ui.push_style_color(StyleColor::Text, ERR_COLOR));
    if ui.input_text("Gap", &mut gap).build() {
        push(actions, GuiAssemblyJointAction::SetGapText(gap));
    }
    drop(_err);
    drop(gap_disabled);

    let mut name = dialog.name_text.clone();
    if ui.input_text("Name", &mut name).build() {
        push(actions, GuiAssemblyJointAction::SetName(name));
    }

    let mut suppress = dialog.suppress;
    if ui.checkbox("Suppress", &mut suppress) {
        push(actions, GuiAssemblyJointAction::SetSuppress(suppress));
    }
    ui.same_line();
    let mut auto_play = dialog.automatic_playing;
    if ui.checkbox("Automatic Playing", &mut auto_play) {
        push(
            actions,
            GuiAssemblyJointAction::SetAutomaticPlaying(auto_play),
        );
    }
    ui.same_line();
    let play_disabled = ui.begin_disabled(!dialog.play_control_active);
    if ui.button("Animate") {
        push(actions, GuiAssemblyJointAction::AnimatePreview);
    }
    drop(play_disabled);
}

fn draw_limits_tab(ui: &Ui, dialog: &GuiJointDialogSnapshot, actions: &mut Vec<GuiShellAction>) {
    ui.text("Angular");
    let ang_disabled = ui.begin_disabled(!dialog.angular_active);
    let mut a_start_chk = dialog.angular_start_checked;
    if ui.checkbox("Start##ang", &mut a_start_chk) {
        push(
            actions,
            GuiAssemblyJointAction::SetAngularStartChecked(a_start_chk),
        );
    }
    ui.same_line();
    let _d = ui.begin_disabled(!dialog.angular_start_checked);
    let mut a_start = dialog.angular_start_text.clone();
    if ui.input_text("##ang-start", &mut a_start).build() {
        push(
            actions,
            GuiAssemblyJointAction::SetAngularStartText(a_start),
        );
    }
    drop(_d);

    let mut a_curr = dialog.angular_current_text.clone();
    if ui.input_text("Current (i)##ang-curr", &mut a_curr).build() {
        push(
            actions,
            GuiAssemblyJointAction::SetAngularCurrentText(a_curr),
        );
    }

    let mut a_end_chk = dialog.angular_end_checked;
    if ui.checkbox("End##ang", &mut a_end_chk) {
        push(
            actions,
            GuiAssemblyJointAction::SetAngularEndChecked(a_end_chk),
        );
    }
    ui.same_line();
    let _d = ui.begin_disabled(!dialog.angular_end_checked);
    let mut a_end = dialog.angular_end_text.clone();
    if ui.input_text("##ang-end", &mut a_end).build() {
        push(actions, GuiAssemblyJointAction::SetAngularEndText(a_end));
    }
    drop(_d);
    drop(ang_disabled);

    ui.separator();
    ui.text("Linear");
    let lin_disabled = ui.begin_disabled(!dialog.linear_active);
    let mut l_start_chk = dialog.linear_start_checked;
    if ui.checkbox("Start##lin", &mut l_start_chk) {
        push(
            actions,
            GuiAssemblyJointAction::SetLinearStartChecked(l_start_chk),
        );
    }
    ui.same_line();
    let _d = ui.begin_disabled(!dialog.linear_start_checked);
    let mut l_start = dialog.linear_start_text.clone();
    if ui.input_text("##lin-start", &mut l_start).build() {
        push(actions, GuiAssemblyJointAction::SetLinearStartText(l_start));
    }
    drop(_d);

    let mut l_curr = dialog.linear_current_text.clone();
    if ui.input_text("Current (i)##lin-curr", &mut l_curr).build() {
        push(
            actions,
            GuiAssemblyJointAction::SetLinearCurrentText(l_curr),
        );
    }

    let mut l_end_chk = dialog.linear_end_checked;
    if ui.checkbox("End##lin", &mut l_end_chk) {
        push(
            actions,
            GuiAssemblyJointAction::SetLinearEndChecked(l_end_chk),
        );
    }
    ui.same_line();
    let _d = ui.begin_disabled(!dialog.linear_end_checked);
    let mut l_end = dialog.linear_end_text.clone();
    if ui.input_text("##lin-end", &mut l_end).build() {
        push(actions, GuiAssemblyJointAction::SetLinearEndText(l_end));
    }
    drop(_d);
    drop(lin_disabled);
}

fn draw_footer_buttons(
    ui: &Ui,
    dialog: &GuiJointDialogSnapshot,
    actions: &mut Vec<GuiShellAction>,
) {
    let ok_d = ui.begin_disabled(!dialog.ok_enabled);
    if ui.button("OK") {
        push(actions, GuiAssemblyJointAction::Accept);
    }
    drop(ok_d);
    ui.same_line();
    if ui.button("Cancel") {
        push(actions, GuiAssemblyJointAction::Close);
    }
    ui.same_line();
    let apply_d = ui.begin_disabled(!dialog.apply_enabled);
    if ui.button("Apply") {
        push(actions, GuiAssemblyJointAction::Apply);
    }
    drop(apply_d);
}

fn selector_button(
    ui: &Ui,
    label: &str,
    active: bool,
    index: u8,
    actions: &mut Vec<GuiShellAction>,
) {
    let _hl = active
        .then(|| ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::ButtonActive)));
    if ui.button(label) {
        push(actions, GuiAssemblyJointAction::SetActiveSelector(index));
    }
}

fn push(actions: &mut Vec<GuiShellAction>, action: GuiAssemblyJointAction) {
    actions.push(GuiShellAction::AssemblyJoint(Box::new(action)));
}
