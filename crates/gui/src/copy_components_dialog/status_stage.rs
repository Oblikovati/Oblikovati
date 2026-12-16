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
    crate::accessibility::record_list_item(ui, "Copy Components: Status", true);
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
        crate::accessibility::record_list_item(ui, "(no components selected)", true);
        return;
    }
    for (index, row) in copy_state.rows.iter().enumerate() {
        let _id = ui.push_id(format!("copy-row-{index}"));
        let selected = copy_state.focused_row == Some(index);
        let (badge, color) = status_badge(row.status);
        ui.text_colored(color, badge);
        crate::accessibility::record_list_item(ui, badge, true);
        ui.same_line();
        let clicked = ui
            .selectable_config(&row.occurrence_name)
            .selected(selected)
            .build();
        crate::accessibility::record_tree_item(ui, &row.occurrence_name, true);
        if clicked {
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
    if crate::accessibility::button(ui, label, [0., 0.], target.is_some())
        && let Some(index) = target
    {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::SetRowStatus { index, status },
        ));
    }
}

fn draw_options(ui: &Ui, copy_state: &GuiCopyComponentsState, actions: &mut Vec<GuiShellAction>) {
    let mut copy_rels = copy_state.copy_relationships;
    if crate::accessibility::checkbox(ui, "Copy Relationships", &mut copy_rels, true) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::SetCopyRelationships(copy_rels),
        ));
    }
    let mut ground = copy_state.ground_new_components;
    if crate::accessibility::checkbox(ui, "Ground New Components", &mut ground, true) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::SetGroundNewComponents(ground),
        ));
    }
    let toggle_label = if copy_state.additional_options_expanded {
        "Additional Options <<"
    } else {
        "Additional Options >>"
    };
    if crate::accessibility::button(ui, toggle_label, [0., 0.], true) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::SetAdditionalOptionsExpanded(
                !copy_state.additional_options_expanded,
            ),
        ));
    }
    if copy_state.additional_options_expanded {
        let mut reuse_std = copy_state.reuse_standard_content;
        if crate::accessibility::checkbox(
            ui,
            "Reuse Standard Content and Factory Parts",
            &mut reuse_std,
            true,
        ) {
            actions.push(GuiShellAction::CopyComponents(
                GuiCopyComponentsAction::SetReuseStandardContent(reuse_std),
            ));
        }
    }
}

fn draw_footer(ui: &Ui, copy_state: &GuiCopyComponentsState, actions: &mut Vec<GuiShellAction>) {
    let can_next = copy_state.can_advance_to_file_names();
    let disabled = ui.begin_disabled(!can_next);
    if crate::accessibility::button(ui, "Next", [90., 0.], can_next) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::Next,
        ));
    }
    drop(disabled);
    ui.same_line();
    if crate::accessibility::button(ui, "Cancel", [90., 0.], true) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::Cancel,
        ));
    }
}
