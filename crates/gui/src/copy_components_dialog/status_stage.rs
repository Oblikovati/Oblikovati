// SPDX-License-Identifier: GPL-2.0-only
//! Status stage UI for Copy Components: hierarchy, Copy/Reuse/Exclude controls, and options.
use super::types::{GuiCopyComponentsAction, GuiCopyComponentsState};
use crate::GuiShellAction;
use crate::declarative::view_models::GuiCopyComponentStatus as CopyComponentStatus;
use imgui::{StyleColor, Ui};

const BLUE_MARKER: [f32; 4] = [0.18, 0.45, 0.92, 1.0];
const YELLOW_MARKER: [f32; 4] = [0.92, 0.78, 0.16, 1.0];
const GRAY_MARKER: [f32; 4] = [0.55, 0.58, 0.62, 1.0];

pub(super) fn draw(
    ui: &Ui,
    copy_state: &GuiCopyComponentsState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Copy Components: Status");
    ui.separator();
    draw_hierarchy(ui, copy_state, actions);
    ui.separator();
    draw_status_controls(ui, copy_state, actions);
    ui.separator();
    draw_options(ui, copy_state, actions);
    ui.separator();
    draw_footer(ui, copy_state, actions);
}

fn draw_hierarchy(ui: &Ui, copy_state: &GuiCopyComponentsState, actions: &mut Vec<GuiShellAction>) {
    ui.text(format!("Assembly: {}", copy_state.assembly_name));
    if copy_state.rows.is_empty() {
        ui.text_disabled("  (no components selected)");
        return;
    }
    for (index, row) in copy_state.rows.iter().enumerate() {
        let _id = ui.push_id(format!("copy-row-{index}"));
        let selected = copy_state.focused_row == Some(index);
        let (badge, color) = status_badge(row.status);
        ui.text_colored(color, badge);
        ui.same_line();
        if ui
            .selectable_config(&row.occurrence_name)
            .selected(selected)
            .build()
        {
            actions.push(GuiShellAction::CopyComponents(
                GuiCopyComponentsAction::FocusRow(index),
            ));
        }
    }
}

fn status_badge(status: CopyComponentStatus) -> (&'static str, [f32; 4]) {
    match status {
        CopyComponentStatus::Copy => ("[Blue Copy]", BLUE_MARKER),
        CopyComponentStatus::Reuse => ("[Yellow Reuse]", YELLOW_MARKER),
        CopyComponentStatus::Exclude => ("[Gray Exclude]", GRAY_MARKER),
    }
}

fn draw_status_controls(
    ui: &Ui,
    copy_state: &GuiCopyComponentsState,
    actions: &mut Vec<GuiShellAction>,
) {
    let target = copy_state.active_row_index();
    let disabled = ui.begin_disabled(target.is_none());
    ui.text("Status:");
    ui.same_line();
    status_button(
        ui,
        "Blue Copy",
        BLUE_MARKER,
        target,
        CopyComponentStatus::Copy,
        actions,
    );
    ui.same_line();
    status_button(
        ui,
        "Yellow Reuse",
        YELLOW_MARKER,
        target,
        CopyComponentStatus::Reuse,
        actions,
    );
    ui.same_line();
    status_button(
        ui,
        "Gray Exclude",
        GRAY_MARKER,
        target,
        CopyComponentStatus::Exclude,
        actions,
    );
    drop(disabled);
}

fn status_button(
    ui: &Ui,
    label: &str,
    color: [f32; 4],
    target: Option<usize>,
    status: CopyComponentStatus,
    actions: &mut Vec<GuiShellAction>,
) {
    let _bg = crate::widget_abi::push_style_color(ui, StyleColor::Button, color);
    let _txt = crate::widget_abi::push_style_color(
        ui,
        StyleColor::Text,
        if status == CopyComponentStatus::Reuse {
            [0.08, 0.08, 0.08, 1.0]
        } else {
            [1.0, 1.0, 1.0, 1.0]
        },
    );
    if crate::widget_abi::button(ui, label, [0., 0.])
        && let Some(index) = target
    {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::SetRowStatus { index, status },
        ));
    }
}

fn draw_options(ui: &Ui, copy_state: &GuiCopyComponentsState, actions: &mut Vec<GuiShellAction>) {
    let mut copy_rels = copy_state.copy_relationships;
    if ui.checkbox("Copy Relationships", &mut copy_rels) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::SetCopyRelationships(copy_rels),
        ));
    }
    let mut ground = copy_state.ground_new_components;
    if ui.checkbox("Ground New Components", &mut ground) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::SetGroundNewComponents(ground),
        ));
    }
    let toggle_label = if copy_state.additional_options_expanded {
        "Additional Options <<"
    } else {
        "Additional Options >>"
    };
    if crate::widget_abi::button(ui, toggle_label, [0., 0.]) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::SetAdditionalOptionsExpanded(
                !copy_state.additional_options_expanded,
            ),
        ));
    }
    if copy_state.additional_options_expanded {
        let mut reuse_std = copy_state.reuse_standard_content;
        if ui.checkbox("Reuse Standard Content and Factory Parts", &mut reuse_std) {
            actions.push(GuiShellAction::CopyComponents(
                GuiCopyComponentsAction::SetReuseStandardContent(reuse_std),
            ));
        }
    }
}

fn draw_footer(ui: &Ui, copy_state: &GuiCopyComponentsState, actions: &mut Vec<GuiShellAction>) {
    let disabled = ui.begin_disabled(!copy_state.can_advance_to_file_names());
    if crate::widget_abi::button(ui, "Next", [90., 0.]) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::Next,
        ));
    }
    drop(disabled);
    ui.same_line();
    if crate::widget_abi::button(ui, "Cancel", [90., 0.]) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::Cancel,
        ));
    }
}
