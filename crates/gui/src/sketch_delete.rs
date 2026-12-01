// SPDX-License-Identifier: GPL-2.0-only
use crate::{
    GuiAuthoringContext, GuiBrowserChoice, GuiBrowserSketch, GuiCommandState, GuiShellAction,
};
pub(crate) fn append_keyboard_delete(
    ui: &imgui::Ui,
    state: &GuiCommandState,
    home_active: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    if !ui.is_key_pressed_no_repeat(imgui::Key::Delete)
        || ui.io().want_text_input
        || ui.is_any_item_active()
    {
        return;
    }
    let sketch_action = GuiShellAction::DeleteSketchSelection;
    if sketch_action.enabled(state) {
        if !actions.contains(&sketch_action) {
            actions.push(sketch_action);
        }
        return;
    }
    if home_active
        || state.authoring == GuiAuthoringContext::Sketch
        || state.active_spatial_sketch.is_some()
        || crate::widget_abi::any_popup_open(ui)
    {
        return;
    }
    let (Some(document), Some(browser)) = (state.document, state.browser.as_ref()) else {
        return;
    };
    let sketches = browser.selected_sketches.clone();
    let mut features = browser.selected_features.clone();
    if features.is_empty()
        && let Some(feature) = browser.selected_feature
    {
        features.push(feature);
    }
    if sketches.is_empty() && features.is_empty() {
        return;
    }
    let action = GuiShellAction::BrowserChoice {
        document,
        choice: GuiBrowserChoice::DeleteItems { sketches, features },
    };
    if action.dispatchable(state) && !actions.contains(&action) {
        actions.push(action);
    }
}

pub(crate) fn sketch_delete_menu(
    ui: &imgui::Ui,
    state: &GuiCommandState,
    row: &GuiBrowserSketch,
    view: &mut crate::application::workspace_layout::browser_view::BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let delete = GuiShellAction::BrowserChoice {
        document: state.document.unwrap_or(0),
        choice: GuiBrowserChoice::DeleteItems {
            sketches: vec![row.id],
            features: Vec::new(),
        },
    };
    let enabled = delete.dispatchable(state)
        && state.authoring != GuiAuthoringContext::Sketch
        && state.active_spatial_sketch.is_none()
        && row.consumed_by.is_none();
    let chosen = ui.menu_item_config("Delete").enabled(enabled).build();
    #[cfg(test)]
    {
        view.test_delete_bounds = Some([ui.item_rect_min(), ui.item_rect_max()]);
    }
    let _ = view;
    if chosen {
        actions.push(delete);
    }
}
