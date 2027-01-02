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
        let Some(pending) = self.take_matching_pending(document) else {
            return;
        };
        if !std::mem::replace(&mut self.popup_opened, true) {
            ui.open_popup(DELETE_SKETCH_TITLE);
        }
        let cfg = ui.modal_popup_config(DELETE_SKETCH_TITLE);
        if let Some(_modal) = cfg.always_auto_resize(true).begin_popup() {
            self.draw_modal_body(ui, &pending, actions);
        }
    }

    fn take_matching_pending(&mut self, document: Option<u64>) -> Option<PendingSketchDelete> {
        let pending = self
            .pending
            .clone()
            .filter(|p| Some(p.document) == document);
        if pending.is_none() {
            (self.pending, self.popup_opened) = (None, false);
        }
        pending
    }

    fn draw_modal_body(
        &mut self,
        ui: &imgui::Ui,
        pending: &PendingSketchDelete,
        actions: &mut Vec<GuiShellAction>,
    ) {
        draw_delete_warning_text(ui, pending);
        let confirm = crate::widget_abi::button(ui, "OK", [80.0, 0.0]);
        ui.same_line();
        let cancel = crate::widget_abi::button(ui, "Cancel", [80.0, 0.0])
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
        if confirm {
            self.confirm_delete(ui, actions);
        } else if cancel {
            self.pending = None;
            self.popup_opened = false;
            ui.close_current_popup();
        }
    }

    fn confirm_delete(&mut self, ui: &imgui::Ui, actions: &mut Vec<GuiShellAction>) {
        if let Some(done) = self.pending.take() {
            let choice = GuiBrowserChoice::DeleteItems {
                sketches: done.sketches,
                features: done.features,
            };
            actions.push(GuiShellAction::BrowserChoice {
                document: done.document,
                choice,
            });
        }
        self.popup_opened = false;
        ui.close_current_popup();
    }
}

fn draw_delete_warning_text(ui: &imgui::Ui, pending: &PendingSketchDelete) {
    crate::declarative::accessible_values::record_modal(ui, DELETE_SKETCH_TITLE);
    let sketches = pending.sketch_names.join(", ");
    let features = pending.dependent_feature_names.join(", ");
    ui.colored_text(WARNING_COLOR, "!");
    ui.same_line();
    ui.plain_text(format!(
        "Deleting {sketches} will affect dependent feature(s): {features}."
    ));
    ui.spacing();
    ui.plain_text("Delete the sketch and its dependent feature(s)?");
    ui.separator();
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
    if !delete_key_ready(ui, state) {
        return;
    }
    let sketch_action = GuiShellAction::DeleteSketchSelection;
    if sketch_action.enabled(state) {
        if !actions.contains(&sketch_action) {
            actions.push(sketch_action);
        }
    } else if !browser_delete_blocked(ui, state, home_active) {
        delete_selected_browser_items(state, view, actions);
    }
}

fn delete_key_ready(ui: &imgui::Ui, state: &GuiCommandState) -> bool {
    ui.is_key_pressed_no_repeat(imgui::Key::Delete)
        && !ui.io().want_text_input
        && !ui.is_any_item_active()
        // The key deletes a row of a tolerance table there, and not the selected dimension.
        && state.dimension_properties.is_none()
}

fn browser_delete_blocked(ui: &imgui::Ui, state: &GuiCommandState, home_active: bool) -> bool {
    home_active
        || state.authoring == GuiAuthoringContext::Sketch
        || state.active_spatial_sketch.is_some()
        || crate::widget_abi::any_popup_open(ui)
}

fn selected_delete_targets(browser: &GuiModelBrowser) -> (Vec<DocumentSketchId>, Vec<FeatureId>) {
    let mut features = browser.selected_features.clone();
    if features.is_empty()
        && let Some(feature) = browser.selected_feature
    {
        features.push(feature);
    }
    (browser.selected_sketches.clone(), features)
}

fn delete_selected_browser_items(
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let (Some(document), Some(browser)) = (state.document, state.browser.as_ref()) else {
        return;
    };
    let (sketches, features) = selected_delete_targets(browser);
    let empty = sketches.is_empty() && features.is_empty();
    if empty || request_consumed_confirmation(document, browser, &sketches, &features, view) {
        return;
    }
    let choice = GuiBrowserChoice::DeleteItems { sketches, features };
    let action = GuiShellAction::BrowserChoice { document, choice };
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
    let doc = state.document.unwrap_or(0);
    let delete = delete_sketch_action(doc, row.id);
    let ready = delete.dispatchable(state) && can_delete_sketch(state);
    let chosen = ui.menu_row_config("Delete").enabled(ready).build();
    #[cfg(test)]
    {
        view.test_delete_bounds = Some([ui.item_rect_min(), ui.item_rect_max()]);
    }
    if chosen {
        dispatch_sketch_delete((doc, state, row), delete, view, actions);
    }
}

fn can_delete_sketch(state: &GuiCommandState) -> bool {
    state.authoring != GuiAuthoringContext::Sketch && state.active_spatial_sketch.is_none()
}

fn delete_sketch_action(document: u64, id: DocumentSketchId) -> GuiShellAction {
    let choice = GuiBrowserChoice::DeleteItems {
        sketches: vec![id],
        features: Vec::new(),
    };
    GuiShellAction::BrowserChoice { document, choice }
}

fn dispatch_sketch_delete(
    (doc, state, row): (u64, &GuiCommandState, &GuiBrowserSketch),
    delete: GuiShellAction,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(consumer) = row.consumed_by else {
        return actions.push(delete);
    };
    let name = consumer_display_name(state, consumer);
    view.sketch_delete.request(
        doc,
        vec![row.id],
        vec![consumer],
        vec![row.name.clone()],
        vec![name],
    );
}

fn consumer_display_name(state: &GuiCommandState, consumer: FeatureId) -> String {
    state.browser.as_ref().map_or_else(
        || "dependent feature".into(),
        |b| feature_display_name(b, consumer),
    )
}

fn request_consumed_confirmation(
    document: u64,
    browser: &GuiModelBrowser,
    sketches: &[DocumentSketchId],
    features: &[FeatureId],
    view: &mut BrowserView,
) -> bool {
    let (all, names, deps) = collect_consumed_dependents(browser, sketches, features);
    if deps.is_empty() {
        return false;
    }
    view.sketch_delete
        .request(document, sketches.to_vec(), all, names, deps);
    true
}

fn collect_consumed_dependents(
    browser: &GuiModelBrowser,
    sketches: &[DocumentSketchId],
    features: &[FeatureId],
) -> (Vec<FeatureId>, Vec<String>, Vec<String>) {
    let (mut all, mut names, mut deps) = (features.to_vec(), Vec::new(), Vec::new());
    for sketch in sketches
        .iter()
        .filter_map(|id| browser.sketches.iter().find(|s| s.id == *id))
    {
        if let Some(id) = sketch.consumed_by
            && !all.contains(&id)
        {
            all.push(id);
            names.push(sketch.name.clone());
            deps.push(feature_display_name(browser, id));
        }
    }
    (all, names, deps)
}

fn feature_display_name(browser: &GuiModelBrowser, id: FeatureId) -> String {
    browser
        .features
        .iter()
        .find(|f| f.id == id)
        .map(|f| f.name.clone())
        .unwrap_or_else(|| "dependent feature".into())
}
