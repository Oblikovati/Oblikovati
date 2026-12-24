// SPDX-License-Identifier: GPL-2.0-only
//! Floating Precision Selection ("Select Other") window for overlapping part picks (#4364).

use crate::accessible_controls::AccessibleControls;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiBrowserChoice, GuiCommandState, GuiPartSelectOther, GuiShellAction};
use imgui::{Condition, StyleColor, Ui, WindowFlags};

const PART_SELECT_OTHER_WINDOW: &str = "##part-select-other-control";

/// Draw the floating Precision Selection ("Select Other") box when a part click hits overlapping entities.
///
/// Example: called from `GuiFrameEngine::draw_controls` when the document workspace is active.
pub(crate) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(select_other) = active_part_select_other(state) else {
        return;
    };
    let document = state.document.unwrap_or(0);
    let pos = window_position(area);
    let _bg = ui.push_style_color(StyleColor::WindowBg, [0.16, 0.17, 0.20, 0.96]);
    ui.window(PART_SELECT_OTHER_WINDOW)
        .position(pos, Condition::Always)
        .flags(window_flags())
        .build(|| draw_body(ui, document, select_other, actions));
}

fn active_part_select_other(state: &GuiCommandState) -> Option<&GuiPartSelectOther> {
    state
        .browser
        .as_ref()
        .and_then(|browser| browser.part_select_other.as_ref())
        .filter(|session| !session.candidates.is_empty())
}

fn window_position(area: WorkspaceArea) -> [f32; 2] {
    [
        (area.left + area.right) * 0.5 - 100.0,
        (area.top + area.bottom) * 0.5 - 90.0,
    ]
}

fn window_flags() -> WindowFlags {
    WindowFlags::NO_TITLE_BAR
        | WindowFlags::NO_RESIZE
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::ALWAYS_AUTO_RESIZE
}

fn draw_body(
    ui: &Ui,
    document: u64,
    select_other: &GuiPartSelectOther,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::accessibility::record_dialog(ui, "Select Other");
    ui.text_disabled("Select Other");
    crate::accessibility::record_last_item(
        ui,
        crate::GuiAccessibleRole::Button,
        "Select Other",
        true,
    );
    ui.same_line();
    if ui.small_push_button("X##part-select-other-close") {
        actions.push(GuiShellAction::BrowserChoice {
            document,
            choice: GuiBrowserChoice::PartSelectOtherDismiss,
        });
    }
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::Button, "X", true);
    ui.separator();
    draw_candidates(ui, document, select_other, actions);
}

fn draw_candidates(
    ui: &Ui,
    document: u64,
    select_other: &GuiPartSelectOther,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, label) in select_other.candidates.iter().enumerate() {
        let selected = index == select_other.active_index;
        let row_label = format!("{label}##part-select-other-{index}");
        if ui.choice_row_config(&row_label).selected(selected).build() {
            actions.push(GuiShellAction::BrowserChoice {
                document,
                choice: GuiBrowserChoice::PartSelectOtherChoose(index),
            });
        }
        crate::accessibility::record_last_item_checked(
            ui,
            crate::GuiAccessibleRole::ListItem,
            label,
            true,
            Some(selected),
        );
    }
}
