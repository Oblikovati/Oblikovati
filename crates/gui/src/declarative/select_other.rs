// SPDX-License-Identifier: GPL-2.0-only
//! The Select Other control: it goes through the components behind the one that was clicked
//! (#4364, #4433).

use crate::accessible_controls::AccessibleControls;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiBrowserChoice, GuiCommandState, GuiPartSelectOther, GuiShellAction};
use imgui::{Condition, Ui, WindowFlags};

const WINDOW: &str = "##select-other-control";
const LIST: &str = "##select-other-list";

const SELECT_OTHER_FLAGS: WindowFlags = WindowFlags::NO_TITLE_BAR
    .union(WindowFlags::NO_RESIZE)
    .union(WindowFlags::NO_MOVE)
    .union(WindowFlags::NO_SAVED_SETTINGS)
    .union(WindowFlags::ALWAYS_AUTO_RESIZE);

/// Draw the control while the host has more than one candidate.
/// Example: `FrameStage` calls it when the document workspace is active.
pub(crate) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(other) = &state.select_other else {
        return;
    };
    let Some(active) = other.candidates.get(other.active_index) else {
        return;
    };
    let middle = [(area.left + area.right) * 0.5, area.top + 24.0];
    let doc = state.document.unwrap_or(0);
    draw_select_other_window(ui, middle, (other, active, doc), actions);
}

fn draw_select_other_window(
    ui: &Ui,
    middle: [f32; 2],
    (other, active, document): (&GuiPartSelectOther, &str, u64),
    actions: &mut Vec<GuiShellAction>,
) {
    ui.window(WINDOW)
        .position(middle, Condition::Always)
        .position_pivot([0.5, 0.0])
        .flags(SELECT_OTHER_FLAGS)
        .build(|| {
            let choice = draw_choice(ui, other, active);
            actions.extend(choice.map(|choice| GuiShellAction::BrowserChoice { document, choice }));
        });
}

/// The button with the active candidate opens the list; X keeps the first pick.
fn draw_choice(ui: &Ui, other: &GuiPartSelectOther, active: &str) -> Option<GuiBrowserChoice> {
    crate::accessibility::record_dialog(ui, "Select Other");
    if crate::widget_abi::button(ui, &format!("{active} v"), [0.0; 2]) {
        ui.open_popup(LIST);
    }
    ui.same_line();
    let closed = crate::widget_abi::button(ui, "X", [0.0; 2]);
    let dismissed = closed.then_some(GuiBrowserChoice::PartSelectOtherDismiss);
    chosen_row(ui, other).or(dismissed)
}

fn chosen_row(ui: &Ui, other: &GuiPartSelectOther) -> Option<GuiBrowserChoice> {
    let _list = ui.popup_menu(LIST)?;
    let mut chosen = None;
    for (index, name) in other.candidates.iter().enumerate() {
        let is_active = index == other.active_index;
        let label = format!("{name}##select-other-{index}");
        if ui.choice_row_config(&label).selected(is_active).build() {
            chosen = Some(GuiBrowserChoice::PartSelectOtherChoose(index));
        }
        let role = crate::GuiAccessibleRole::ListItem;
        crate::accessibility::record_last_item_checked(ui, role, name, true, Some(is_active));
    }
    chosen
}
