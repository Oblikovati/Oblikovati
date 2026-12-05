// SPDX-License-Identifier: GPL-2.0-only
//! Shared Return target menu (`Return to Parent`, `Return to Top`) for QAT and Ribbon (#3960).
use crate::{GuiAssemblyInPlaceAction, GuiCommandState, GuiShellAction};
use imgui::Ui;

const RIBBON_MENU: &str = "##ribbon-in-place-return-menu";

/// Primary action executed by the Return button or key-tip:
/// finishes an active 2D sketch first (#3955), or returns one in-place assembly level (#3960).
pub(crate) fn primary_return_action(state: &GuiCommandState) -> Option<GuiShellAction> {
    if GuiShellAction::FinishSketch.enabled(state) {
        return Some(GuiShellAction::FinishSketch);
    }
    let parent = GuiShellAction::AssemblyInPlace(GuiAssemblyInPlaceAction::ReturnToParent);
    parent.enabled(state).then_some(parent)
}

/// Draw the `Return to Parent` and `Return to Top` menu items with explicit disabled states.
pub(crate) fn draw_return_targets_menu(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let parent = GuiShellAction::AssemblyInPlace(GuiAssemblyInPlaceAction::ReturnToParent);
    let top = GuiShellAction::AssemblyInPlace(GuiAssemblyInPlaceAction::ReturnToTop);
    if ui
        .menu_item_config("Return to Parent")
        .enabled(parent.enabled(state))
        .build()
    {
        actions.push(parent);
    }
    if ui
        .menu_item_config("Return to Top")
        .enabled(top.enabled(state))
        .build()
    {
        actions.push(top);
    }
}

/// Draw the Ribbon `Return` panel with a primary Return button and a target flyout menu.
pub(crate) fn draw_ribbon_return_panel(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let cell = icons.appearance.single_cell();
    let arrow_width = 18.0;
    let main_width = (cell[0] - arrow_width - 2.0).max(24.0);
    icons.command_button(
        ui,
        "Return",
        GuiShellAction::AssemblyInPlace(GuiAssemblyInPlaceAction::ReturnToParent),
        state,
        [main_width, cell[1]],
        actions,
    );
    ui.same_line_with_spacing(0.0, 2.0);
    if ui.button_with_size("v##ribbon-in-place-return", [arrow_width, cell[1]]) {
        ui.open_popup(RIBBON_MENU);
    }
    let _padding = ui.push_style_var(imgui::StyleVar::WindowPadding([8.0, 4.0]));
    if let Some(_menu) = ui.begin_popup(RIBBON_MENU) {
        draw_return_targets_menu(ui, state, actions);
        ui.dummy([0.0, 2.0]);
    }
}
