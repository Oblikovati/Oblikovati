// SPDX-License-Identifier: GPL-2.0-only
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::{
    GuiAuthoringContext, GuiBrowserChoice, GuiBrowserSketch, GuiCommandState, GuiModelBrowser,
    GuiShellAction,
};
use oblikovati_foundation::{DatumFeatureId as FeatureId, DocumentSketchId};

pub(crate) const DELETE_SKETCH_TITLE: &str = "Delete Sketch";
const WARNING_COLOR: [f32; 4] = [0.96, 0.78, 0.18, 1.0];

#[derive(Clone, Debug)]
struct PendingSketchDelete {
    document: u64,
    sketches: Vec<DocumentSketchId>,
    features: Vec<FeatureId>,
    sketch_names: Vec<String>,
    dependent_feature_names: Vec<String>,
}

/// Modal confirmation shown when deleting a sketch that is consumed by one or more features.
#[derive(Debug, Default)]
pub(crate) struct SketchDeleteConfirmation {
    pending: Option<PendingSketchDelete>,
    popup_opened: bool,
}

impl SketchDeleteConfirmation {
    pub(crate) fn request(
        &mut self,
        document: u64,
        sketches: Vec<DocumentSketchId>,
        features: Vec<FeatureId>,
        sketch_names: Vec<String>,
        dependent_feature_names: Vec<String>,
    ) {
        self.pending = Some(PendingSketchDelete {
            document,
            sketches,
            features,
            sketch_names,
            dependent_feature_names,
        });
        self.popup_opened = false;
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.pending.is_some() && !self.popup_opened
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        let stale = state.browser.is_none()
            || self
                .pending
                .as_ref()
                .is_some_and(|pending| Some(pending.document) != state.document);
        if stale {
            self.pending = None;
            self.popup_opened = false;
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &imgui::Ui,
        document: Option<u64>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(pending) = self.pending.clone() else {
            self.popup_opened = false;
            return;
        };
        if Some(pending.document) != document {
            self.pending = None;
            self.popup_opened = false;
            return;
        }
        if !self.popup_opened {
            ui.open_popup(DELETE_SKETCH_TITLE);
            self.popup_opened = true;
        }
        let Some(_modal) = ui
            .modal_popup_config(DELETE_SKETCH_TITLE)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return;
        };
        crate::declarative::accessible_values::record_modal(ui, DELETE_SKETCH_TITLE);
        let sketches_label = pending.sketch_names.join(", ");
        let features_label = pending.dependent_feature_names.join(", ");
        ui.colored_text(WARNING_COLOR, "!");
        ui.same_line();
        ui.plain_text(format!(
            "Deleting {sketches_label} will affect dependent feature(s): {features_label}."
        ));
        ui.spacing();
        ui.plain_text("Delete the sketch and its dependent feature(s)?");
        ui.separator();
        let confirm = crate::widget_abi::button(ui, "OK", [80.0, 0.0]);
        ui.same_line();
        let cancel = crate::widget_abi::button(ui, "Cancel", [80.0, 0.0])
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
        if confirm {
            if let Some(done) = self.pending.take() {
                actions.push(GuiShellAction::BrowserChoice {
                    document: done.document,
                    choice: GuiBrowserChoice::DeleteItems {
                        sketches: done.sketches,
                        features: done.features,
                    },
                });
            }
            self.popup_opened = false;
            ui.close_current_popup();
        } else if cancel {
            self.pending = None;
            self.popup_opened = false;
            ui.close_current_popup();
        }
    }
}

pub(crate) fn key(
    ui: &imgui::Ui,
    state: &GuiCommandState,
    home: &crate::application::home_recent_documents::HomeWorkspace,
    workspace: &mut crate::application::workspace_layout::WorkspaceLayout,
    actions: &mut Vec<GuiShellAction>,
) {
    append_keyboard_delete(ui, state, home.active, &mut workspace.view, actions);
}

pub(crate) fn append_keyboard_delete(
    ui: &imgui::Ui,
    state: &GuiCommandState,
    home_active: bool,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    if !ui.is_key_pressed_no_repeat(imgui::Key::Delete)
        || ui.io().want_text_input
        || ui.is_any_item_active()
        // The key deletes a row of a tolerance table there, and not the selected dimension.
        || state.dimension_properties.is_some()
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
    if request_consumed_confirmation(document, browser, &sketches, &features, view) {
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
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let document = state.document.unwrap_or(0);
    let delete = GuiShellAction::BrowserChoice {
        document,
        choice: GuiBrowserChoice::DeleteItems {
            sketches: vec![row.id],
            features: Vec::new(),
        },
    };
    let enabled = delete.dispatchable(state)
        && state.authoring != GuiAuthoringContext::Sketch
        && state.active_spatial_sketch.is_none();
    let chosen = ui.menu_row_config("Delete").enabled(enabled).build();
    #[cfg(test)]
    {
        view.test_delete_bounds = Some([ui.item_rect_min(), ui.item_rect_max()]);
    }
    if !chosen {
        return;
    }
    if let Some(consumer_id) = row.consumed_by {
        let feature_name = state
            .browser
            .as_ref()
            .and_then(|browser| browser.features.iter().find(|f| f.id == consumer_id))
            .map(|feature| feature.name.clone())
            .unwrap_or_else(|| "dependent feature".into());
        view.sketch_delete.request(
            document,
            vec![row.id],
            vec![consumer_id],
            vec![row.name.clone()],
            vec![feature_name],
        );
    } else {
        actions.push(delete);
    }
}

fn request_consumed_confirmation(
    document: u64,
    browser: &GuiModelBrowser,
    sketches: &[DocumentSketchId],
    features: &[FeatureId],
    view: &mut BrowserView,
) -> bool {
    let mut all_features = features.to_vec();
    let mut sketch_names = Vec::new();
    let mut dependent_names = Vec::new();
    for &sketch_id in sketches {
        let Some(sketch) = browser.sketches.iter().find(|s| s.id == sketch_id) else {
            continue;
        };
        let Some(consumer_id) = sketch.consumed_by else {
            continue;
        };
        if !all_features.contains(&consumer_id) {
            all_features.push(consumer_id);
            sketch_names.push(sketch.name.clone());
            let name = browser
                .features
                .iter()
                .find(|f| f.id == consumer_id)
                .map(|f| f.name.clone())
                .unwrap_or_else(|| "dependent feature".into());
            dependent_names.push(name);
        }
    }
    if dependent_names.is_empty() {
        return false;
    }
    view.sketch_delete.request(
        document,
        sketches.to_vec(),
        all_features,
        sketch_names,
        dependent_names,
    );
    true
}
