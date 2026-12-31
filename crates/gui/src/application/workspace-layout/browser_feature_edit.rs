// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::accessible_controls::AccessibleControls;

fn is_datum_kind(kind: &str) -> bool {
    matches!(kind, "Work Plane" | "Work Axis" | "Work Point" | "UCS")
}

pub(super) fn datum_visibility_menu_item(
    ui: &imgui::Ui,
    state: &crate::GuiCommandState,
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    if !is_datum_kind(feature.kind) {
        return;
    }
    let visible = !browser.hidden_datums.contains(&feature.id);
    if ui.menu_row_config("Visibility").selected(visible).build() {
        let choice = crate::GuiBrowserChoice::DatumVisible {
            feature: feature.id,
            visible: !visible,
        };
        let document = state.document.unwrap_or(0);
        actions.push(GuiShellAction::BrowserChoice { document, choice });
    }
}

/// The rows for Auto-Resize and Grounded of a work plane of a part.
pub(super) fn plane_setting_menu_items(
    ui: &imgui::Ui,
    state: &crate::GuiCommandState,
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    let settings = plane_settings(browser, feature.id);
    for (label, marked, choice) in settings.into_iter().flatten() {
        if ui.menu_row_config(label).selected(marked).build() {
            let document = state.document.unwrap_or(0);
            actions.push(GuiShellAction::BrowserChoice { document, choice });
        }
    }
}

/// The name of each setting, its present value, and the choice that changes it.
fn plane_settings(
    browser: &GuiModelBrowser,
    feature: oblikovati_foundation::DatumFeatureId,
) -> Option<[(&'static str, bool, crate::GuiBrowserChoice); 2]> {
    use crate::GuiBrowserChoice as Choice;
    let follows = *browser.plane_auto_resize.get(&feature)?;
    let stays = browser.grounded_planes.contains(&feature);
    let (automatic, grounded) = (!follows, !stays);
    let resize = Choice::PlaneAutoResize { feature, automatic };
    let ground = Choice::PlaneGrounded { feature, grounded };
    Some([
        ("Auto-Resize", follows, resize),
        ("Grounded", stays, ground),
    ])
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
    if ui.menu_row_config("Delete").enabled(enabled).build() {
        actions.push(delete);
    }
}
