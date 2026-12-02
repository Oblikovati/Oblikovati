// SPDX-License-Identifier: GPL-2.0-only
//! Model Browser context menu for Copy Object / Composite features (#3918).
use crate::application::model_browser::browser_root::find_in_window;
use crate::application::workspace_layout::browser_view::{BrowserBranch, BrowserView};
use crate::{
    GuiBrowserFeature, GuiCommandState, GuiCopyObjectAction, GuiModelBrowser, GuiShellAction,
};
use imgui::Ui;

/// Render the Copy Object / Composite feature context menu; returns true when handled.
pub(crate) fn copy_object_menu(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    if !browser.copy_object_edits.contains_key(&feature.id) {
        return false;
    }
    draw_redefine_and_feature_footer(
        ui,
        state,
        feature,
        GuiShellAction::CopyObject(GuiCopyObjectAction::OpenRedefine(feature.id)),
        view,
        actions,
    );
    true
}

pub(crate) fn draw_redefine_and_feature_footer(
    ui: &Ui,
    state: &GuiCommandState,
    feature: &GuiBrowserFeature,
    redefine: GuiShellAction,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    if ui
        .menu_item_config("Redefine")
        .enabled(redefine.enabled(state))
        .build()
    {
        actions.push(redefine);
    }
    ui.separator();
    if ui.menu_item("Properties") {
        view.feature_properties.request(feature);
    }
    if ui.menu_item("Expand All Children") {
        view.open_branch(BrowserBranch::Feature(feature.id));
    }
    ui.menu_item("Collapse All Children");
    if ui.menu_item("Find in Window") {
        find_in_window(view, ui, actions);
    }
}
