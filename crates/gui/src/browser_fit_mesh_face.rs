// SPDX-License-Identifier: GPL-2.0-only
//! Model Browser context menu for Fit Mesh Face (`Surface1`, ...) features (#3918).
use crate::application::model_browser::browser_root::find_in_window;
use crate::application::workspace_layout::browser_view::{BrowserBranch, BrowserView};
use crate::{
    GuiBrowserFeature, GuiCommandState, GuiFitMeshFaceAction, GuiModelBrowser, GuiShellAction,
};
use imgui::Ui;

/// Render the Fit Mesh Face feature context menu; returns true when handled.
pub(crate) fn fit_mesh_face_menu(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    if !browser.fit_mesh_face_edits.contains_key(&feature.id) {
        return false;
    }
    let edit = GuiShellAction::FitMeshFace(GuiFitMeshFaceAction::OpenEdit(feature.id));
    if ui
        .menu_item_config("Edit Feature")
        .enabled(edit.enabled(state))
        .build()
    {
        actions.push(edit);
    }
    let repeat = GuiShellAction::FitMeshFace(GuiFitMeshFaceAction::OpenRepeat);
    if ui
        .menu_item_config("Repeat Fit Mesh Face")
        .enabled(repeat.enabled(state))
        .build()
    {
        actions.push(repeat);
    }
    let redefine = GuiShellAction::FitMeshFace(GuiFitMeshFaceAction::OpenRedefine(feature.id));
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
    true
}
