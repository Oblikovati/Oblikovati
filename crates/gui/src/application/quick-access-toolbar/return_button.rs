// SPDX-License-Identifier: GPL-2.0-only
//! Quick-access Return split button: finishes active sketch (#3955) or returns through
//! nested in-place assembly edit levels with `Return to Parent` and `Return to Top` (#3960).
use crate::assembly_in_place_dialog::return_menu::{
    draw_return_targets_menu, primary_return_action,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const RETURN_MENU: &str = "##quick-access-return-menu";
const RETURN_DISABLED_TIP: &str =
    "Return requires an active sketch edit or in-place component edit.";

pub(super) fn primary_action(state: &GuiCommandState) -> Option<GuiShellAction> {
    primary_return_action(state)
}

pub(super) fn button(
    ui: &Ui,
    label: &str,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let primary = primary_action(state);
    let disabled = ui.begin_disabled(primary.is_none());
    let clicked = ui.button(label);
    drop(disabled);
    if clicked && let Some(action) = primary {
        actions.push(action);
    } else if primary.is_none()
        && ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED)
    {
        ui.tooltip_text(RETURN_DISABLED_TIP);
    }
    ui.same_line_with_spacing(0.0, 2.0);
    if ui.button("v##quick-access-return") {
        ui.open_popup(RETURN_MENU);
    }
    let _padding = ui.push_style_var(imgui::StyleVar::WindowPadding([8.0, 4.0]));
    if let Some(_menu) = ui.begin_popup(RETURN_MENU) {
        draw_return_targets_menu(ui, state, actions);
        ui.dummy([0.0, 2.0]);
    }
}
