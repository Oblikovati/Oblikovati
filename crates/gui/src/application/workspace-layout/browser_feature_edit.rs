// SPDX-License-Identifier: GPL-2.0-only
use super::*;

pub(crate) fn feature_edit_action(
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
) -> GuiShellAction {
    if browser.fillet_edits.contains_key(&feature.id) {
        return GuiShellAction::OpenFilletEdit(feature.id);
    }
    if browser.chamfer_edits.contains_key(&feature.id) {
        return GuiShellAction::OpenChamferEdit(feature.id);
    }
    GuiShellAction::OpenExtrudeEdit(feature.id)
}

pub(super) fn feature_double_click_action(
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
) -> Option<GuiShellAction> {
    Some(feature_edit_action(browser, feature))
}

pub(super) fn feature_edit_label(
    _browser: &GuiModelBrowser,
    _feature: &GuiBrowserFeature,
) -> &'static str {
    "Edit Feature"
}

pub(super) fn datum_visibility_menu_item(
    ui: &imgui::Ui,
    state: &crate::GuiCommandState,
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    if !matches!(feature.kind, "Work Plane" | "Work Axis" | "Work Point") {
        return;
    }
    let visible = !browser.hidden_datums.contains(&feature.id);
    if ui.menu_item_config("Visibility").selected(visible).build() {
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: crate::GuiBrowserChoice::DatumVisible {
                feature: feature.id,
                visible: !visible,
            },
        });
    }
}

pub(super) fn is_feature_selected(
    browser: &GuiModelBrowser,
    feature: oblikovati_foundation::DatumFeatureId,
) -> bool {
    browser.selected_feature == Some(feature) || browser.selected_features.contains(&feature)
}

pub(super) fn feature_click_action(
    ui: &imgui::Ui,
    document: u64,
    feature: oblikovati_foundation::DatumFeatureId,
    asks_menu: bool,
) -> GuiShellAction {
    let toggle = !asks_menu
        && !ui.is_mouse_double_clicked(imgui::MouseButton::Left)
        && (ui.io().key_shift || ui.io().key_ctrl);
    if toggle {
        GuiShellAction::BrowserChoice {
            document,
            choice: crate::GuiBrowserChoice::ToggleFeatureSelection(feature),
        }
    } else {
        GuiShellAction::SelectBrowserFeature { document, feature }
    }
}

pub(super) fn feature_delete_menu_item(
    ui: &imgui::Ui,
    state: &crate::GuiCommandState,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    let delete = GuiShellAction::BrowserChoice {
        document: state.document.unwrap_or(0),
        choice: crate::GuiBrowserChoice::DeleteItems {
            sketches: Vec::new(),
            features: vec![feature.id],
        },
    };
    let enabled = delete.dispatchable(state)
        && state.authoring != crate::GuiAuthoringContext::Sketch
        && state.active_spatial_sketch.is_none();
    if ui.menu_item_config("Delete").enabled(enabled).build() {
        actions.push(delete);
    }
}
