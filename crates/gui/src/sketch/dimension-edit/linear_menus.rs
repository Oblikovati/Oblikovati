// SPDX-License-Identifier: GPL-2.0-only
//! Linear dimension orientation context menu and duplicate-dimension warning modal.
use crate::{GuiCommandState, GuiDimensionAction, GuiFrameRequest, GuiShellAction};
use imgui::{Key, Ui};

pub(super) const DUPLICATE_TITLE: &str = "Create Linear Dimension";
const ORIENTATION_MENU: &str = "##dimension-orientation-menu";

pub(super) fn duplicate_warning(
    ui: &Ui,
    request: &GuiFrameRequest,
    duplicate_open: &mut bool,
    duplicate_id: &mut Option<u64>,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let Some(draft) = request.commands.dimension_draft.as_ref().filter(|d| {
        d.committed.is_none()
            && !d.choice_required
            && d.refusal.as_deref() == Some(crate::dimensions::DUPLICATE_DIMENSION_REFUSAL)
    }) else {
        if duplicate_id.take().is_some()
            && let Some(_popup) = ui.begin_modal_popup(DUPLICATE_TITLE)
        {
            ui.close_current_popup();
        }
        return false;
    };
    *duplicate_open = true;
    if *duplicate_id != Some(draft.id) {
        *duplicate_id = Some(draft.id);
        ui.open_popup(DUPLICATE_TITLE);
    }
    let Some(_popup) = ui.begin_modal_popup(DUPLICATE_TITLE) else {
        return true;
    };
    ui.text(crate::dimensions::DUPLICATE_DIMENSION_REFUSAL);
    if crate::widget_abi::button(ui, "Cancel", [0.; 2]) || ui.is_key_pressed_no_repeat(Key::Escape)
    {
        actions.push(GuiShellAction::Dimension(GuiDimensionAction::Cancel {
            id: draft.id,
        }));
        ui.close_current_popup();
        *duplicate_id = None;
    }
    true
}

pub(crate) fn orientation_menu(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(current) = state.dimension_orientation.as_deref() else {
        return;
    };
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(ORIENTATION_MENU);
    }
    let Some(_popup) = ui.begin_popup(ORIENTATION_MENU) else {
        return;
    };
    for (label, value) in [
        ("Aligned", "aligned"),
        ("Horizontal", "horizontal"),
        ("Vertical", "vertical"),
    ] {
        let action = GuiShellAction::Dimension(GuiDimensionAction::SetOrientation(value.into()));
        if ui
            .menu_item_config(label)
            .selected(current == value)
            .enabled(action.enabled(state))
            .build()
        {
            actions.push(action);
        }
    }
}
