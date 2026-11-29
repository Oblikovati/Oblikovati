// SPDX-License-Identifier: GPL-2.0-only
//! Draft base-view settings in the dockable Drawing View form until confirmed or cancelled.
use super::base_view_modals::{BaseViewModals, DependentWarningDecision, UnsavedWarningDecision};
use super::base_view_tabs::{next_view_name, orientation_index, preferred_source, style_index};
use crate::dockable_window::DockableWindow;
use crate::{GuiBaseViewRequest, GuiCommandState, GuiProjectedViewRequest, GuiShellAction};
use imgui::{Key, Ui};
use oblikovati_api::types::{DRAWING_VIEW_DETAIL, DRAWING_VIEW_PROJECTED};
use oblikovati_model::drawing::format_scale;

pub(super) const ORIENTATIONS: [(&str, &str); 7] = [
    ("Front", "front"),
    ("Top", "top"),
    ("Bottom", "bottom"),
    ("Left", "left"),
    ("Right", "right"),
    ("Back", "back"),
    ("Isometric", "iso"),
];
pub(super) const SCALE_PRESETS: [(&str, f64); 7] = [
    ("1:1", 1.0),
    ("1:2", 0.5),
    ("1:4", 0.25),
    ("1:10", 0.1),
    ("1:50", 0.02),
    ("1:100", 0.01),
    ("2:1", 2.0),
];
pub(super) const STYLES: [(&str, &str); 3] = [
    ("Hidden Line", "hiddenLine"),
    ("Hidden Line Removed", "hiddenLineRemoved"),
    ("Shaded", "shaded"),
];

#[derive(Default)]
pub(super) struct BaseViewDialog {
    requested: bool,
    drawing: Option<u64>,
    dock_state: crate::dockable_lifecycle::DockableState,
    pub(super) editing_view: Option<String>,
    pub(super) editing_is_detail: bool,
    pub(super) parent_scale: Option<f64>,
    pub(super) scale_from_base: bool,
    original_orientation: usize,
    pub(super) source: Option<u64>,
    pub(super) source_path: Option<String>,
    pub(super) unsaved_source_id: Option<u64>,
    pub(super) view_name: String,
    pub(super) orientation: usize,
    pub(super) style: usize,
    pub(super) scale_text: String,
    pub(super) scale: f64,
    center: [f64; 2],
    pub(super) show_label: bool,
    pub(super) label_format: Option<String>,
    projected: Vec<GuiProjectedViewRequest>,
    pub(super) model_state: usize,
    pub(super) design_view: usize,
    pub(super) thread_feature: bool,
    pub(super) tangent_edges: bool,
    pub(super) interference_edges: bool,
    pub(super) view_justification: usize,
    pub(super) surface_bodies: bool,
    pub(super) mesh_bodies: bool,
    pub(super) work_features: bool,
    pub(super) model_dimensions: bool,
    previewed: bool,
    preview_dirty: bool,
    pub(super) modals: BaseViewModals,
}
impl DockableWindow for BaseViewDialog {}
impl BaseViewDialog {
    pub(super) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Drawing View", &self.dock_state)
    }
    fn set_document(&mut self, document: Option<u64>) {
        self.drawing = document;
        self.dock_state.set_open(document.is_some());
    }
    pub(super) fn request(&mut self) {
        self.requested = true;
    }
    pub(super) fn needs_frame(&self) -> bool {
        self.requested || self.modals.needs_frame()
    }
    pub(super) fn is_open_for_create(&self) -> bool {
        self.drawing.is_some() && self.editing_view.is_none() && self.has_saved_source()
    }
    pub(super) fn add_projected_at(&mut self, sheet_mm: [f64; 2]) {
        if !self.is_open_for_create() {
            return;
        }
        let dx = sheet_mm[0] - self.center[0];
        let dy = sheet_mm[1] - self.center[1];
        let (direction, center) = if dy.abs() >= dx.abs() {
            let dir = if dy < 0. { "below" } else { "above" };
            (dir, [self.center[0], sheet_mm[1]])
        } else {
            let dir = if dx < 0. { "left" } else { "right" };
            (dir, [sheet_mm[0], self.center[1]])
        };
        if let Some(existing) = self.projected.iter_mut().find(|p| p.direction == direction) {
            existing.center = center;
        } else {
            self.projected.push(GuiProjectedViewRequest {
                direction: direction.into(),
                center,
            });
        }
        self.preview_dirty = true;
    }
    pub(super) fn open_edit(&mut self, state: &GuiCommandState, view_name: &str) {
        let Some(drawing_id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&drawing_id) else {
            return;
        };
        let sheet = &drawing.sheets()[drawing.active_sheet()];
        let Some(view) = sheet.views.iter().find(|v| v.name == view_name) else {
            return;
        };
        self.reset_defaults(state);
        self.set_document(Some(drawing_id));
        self.editing_view = Some(view.name.clone());
        self.editing_is_detail = view.kind == DRAWING_VIEW_DETAIL;
        self.parent_scale = view
            .parent_view
            .as_deref()
            .and_then(|parent| sheet.views.iter().find(|v| v.name == parent))
            .map(|parent| parent.scale);
        self.scale_from_base = view
            .detail
            .as_ref()
            .is_some_and(|spec| spec.scale_from_base);
        self.source = preferred_source(state);
        self.source_path = view.source_model.clone().or_else(|| {
            (!drawing.model_reference().is_empty()).then(|| drawing.model_reference().to_owned())
        });
        self.view_name = view.display_identifier().to_owned();
        self.orientation = orientation_index(view.orientation);
        self.original_orientation = self.orientation;
        self.style = style_index(view.style);
        self.scale = view.scale;
        self.scale_text = format_scale(view.scale);
        self.center = [view.center_x_mm, view.center_y_mm];
        self.show_label = view.show_label();
        self.label_format = None;
        self.projected.clear();
        self.preview_dirty = !self.editing_is_detail;
    }
    pub(super) fn sync_before_docking(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.requested {
            return;
        }
        if self.drawing != state.document
            || state.document_type != Some(oblikovati_api::types::DOCUMENT_DRAWING)
        {
            self.set_document(None);
        }
        if self.drawing.is_none() && self.previewed {
            actions.push(GuiShellAction::PreviewDrawingBaseView(None));
            self.previewed = false;
        }
    }
    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.requested && self.previewed {
            actions.push(GuiShellAction::PreviewDrawingBaseView(None));
            self.previewed = false;
        }
        if std::mem::take(&mut self.requested) {
            self.open(state);
        }
        self.sync_before_docking(state, actions);
        self.handle_unsaved_modal(ui, actions);
        let Some(drawing) = self.drawing else { return };
        crate::widget_abi::fit_dialog(ui, "Drawing View", [20., 180.], [400., 410.]);
        let mut open = true;
        let mut edited = false;
        Self::dockable_window(ui, "Drawing View", &mut open).build(|| {
            if let Some(_tabs) = ui.tab_bar("##drawing-view-tabs") {
                if let Some(_tab) = ui.tab_item("Component") {
                    edited |= self.component_tab(ui, state);
                }
                if let Some(_tab) = ui.tab_item("Display Options") {
                    self.display_options_tab(ui);
                }
                if let Some(_tab) = ui.tab_item("Recovery Options") {
                    self.recovery_options_tab(ui);
                }
            }
            ui.separator();
            self.controls(ui, state, drawing, actions);
        });
        if let Some(path) = self.modals.draw_file_chooser(ui) {
            self.source_path = Some(path);
            self.source = None;
            self.preview_dirty = true;
        }
        if let Some(decision) = self.modals.draw_dependent_warning(ui)
            && decision == DependentWarningDecision::Confirm
        {
            self.commit_request(drawing, state, actions);
            return;
        }
        if let Some(Some(formatted)) = self.modals.draw_format_text(ui) {
            self.label_format = Some(formatted);
        }
        if edited && !self.editing_is_detail {
            self.preview_dirty = true;
        }
        if self.drawing.is_some()
            && self.preview_dirty
            && !self.editing_is_detail
            && self.has_saved_source()
        {
            if let Some(request) = self.build_request(drawing)
                && GuiShellAction::PreviewDrawingBaseView(Some(Box::new(request.clone())))
                    .dispatchable(state)
            {
                actions.push(GuiShellAction::PreviewDrawingBaseView(Some(Box::new(
                    request,
                ))));
                self.previewed = true;
            }
            self.preview_dirty = false;
        }
        if !open {
            self.close_and_clear(actions);
        }
    }
    fn handle_unsaved_modal(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let Some(decision) = self.modals.draw_unsaved_warning(ui) else {
            return;
        };
        match decision {
            UnsavedWarningDecision::Save => {
                if let Some(source) = self.unsaved_source_id.take() {
                    actions.push(GuiShellAction::ActivateDocument(
                        oblikovati_api::wire::ActivateDocumentArgs { id: source },
                    ));
                    actions.push(GuiShellAction::Save);
                }
                self.close_and_clear(actions);
            }
            UnsavedWarningDecision::Cancel => {
                self.unsaved_source_id = None;
                self.close_and_clear(actions);
            }
        }
    }
    fn open(&mut self, state: &GuiCommandState) {
        self.reset_defaults(state);
        self.source = preferred_source(state);
        if let Some(source_id) = self.source {
            let saved_path = state
                .document_storage
                .get(&source_id)
                .and_then(|s| s.path.as_deref())
                .filter(|p| !p.trim().is_empty())
                .map(str::to_owned);
            if let Some(path) = saved_path {
                self.source_path = Some(path);
                self.set_document(state.document);
                self.preview_dirty = true;
                return;
            }
            let name = state
                .documents
                .iter()
                .find(|row| row.id == source_id)
                .map_or_else(|| "Part".into(), |row| row.name.clone());
            self.unsaved_source_id = Some(source_id);
            self.set_document(None);
            self.modals.request_unsaved_warning(name);
            return;
        }
        self.set_document(state.document);
    }
    fn reset_defaults(&mut self, state: &GuiCommandState) {
        self.editing_view = None;
        self.editing_is_detail = false;
        self.parent_scale = None;
        self.scale_from_base = false;
        self.source = None;
        self.source_path = None;
        self.unsaved_source_id = None;
        self.orientation = 0;
        self.original_orientation = 0;
        self.style = 0;
        self.scale = 1.0;
        self.scale_text = "1:1".into();
        self.show_label = false;
        self.label_format = None;
        self.projected.clear();
        self.tangent_edges = true;
        self.thread_feature = true;
        self.interference_edges = false;
        self.view_justification = 0;
        self.surface_bodies = false;
        self.mesh_bodies = false;
        self.work_features = false;
        self.model_dimensions = false;
        self.preview_dirty = false;
        self.view_name = next_view_name(state);
        self.center = state
            .document
            .and_then(|id| state.drawing_documents.get(&id))
            .and_then(|drawing| {
                drawing.sheets()[drawing.active_sheet()]
                    .dimensions_mm()
                    .ok()
            })
            .map_or([210., 160.], |size| [size[0] * 0.5, size[1] * 0.62]);
    }
    fn controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        drawing: u64,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let request = self.build_request(drawing);
        let enabled = request.as_ref().is_some_and(|req| {
            GuiShellAction::CreateDrawingBaseView(Box::new(req.clone())).dispatchable(state)
        });
        let disabled = ui.begin_disabled(!enabled);
        let confirm = crate::widget_abi::button(ui, "OK", [80., 0.])
            || (ui.is_window_focused() && ui.is_key_pressed_no_repeat(Key::Enter));
        drop(disabled);
        if enabled && confirm {
            if let Some(dependents) = self.dependent_views_for_reorient(state, drawing) {
                self.modals.request_dependent_warning(dependents);
            } else {
                self.commit_request(drawing, state, actions);
            }
        }
        ui.same_line();
        if crate::widget_abi::button(ui, "Cancel", [80., 0.])
            || (!self.modals.needs_frame()
                && ui.is_window_focused()
                && ui.is_key_pressed_no_repeat(Key::Escape))
        {
            self.close_and_clear(actions);
        }
    }
    fn dependent_views_for_reorient(
        &self,
        state: &GuiCommandState,
        drawing_id: u64,
    ) -> Option<Vec<String>> {
        let editing = self.editing_view.as_deref()?;
        if self.orientation == self.original_orientation {
            return None;
        }
        let drawing = state.drawing_documents.get(&drawing_id)?;
        let sheet = &drawing.sheets()[drawing.active_sheet()];
        let dependents: Vec<String> = sheet
            .views
            .iter()
            .filter(|v| {
                v.kind == DRAWING_VIEW_PROJECTED && v.parent_view.as_deref() == Some(editing)
            })
            .map(|v| v.name.clone())
            .collect();
        (!dependents.is_empty()).then_some(dependents)
    }
    fn commit_request(
        &mut self,
        drawing: u64,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(req) = self.build_request(drawing)
            && GuiShellAction::CreateDrawingBaseView(Box::new(req.clone())).dispatchable(state)
        {
            actions.push(GuiShellAction::CreateDrawingBaseView(Box::new(req)));
            self.set_document(None);
            self.previewed = false;
            self.preview_dirty = false;
        }
    }
    fn close_and_clear(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.previewed {
            actions.push(GuiShellAction::PreviewDrawingBaseView(None));
            self.previewed = false;
        }
        self.preview_dirty = false;
        self.set_document(None);
    }
    fn has_saved_source(&self) -> bool {
        self.editing_view.is_some()
            || self
                .source_path
                .as_deref()
                .is_some_and(|path| !path.trim().is_empty())
    }
    fn build_request(&self, drawing: u64) -> Option<GuiBaseViewRequest> {
        if !self.has_saved_source() {
            return None;
        }
        Some(GuiBaseViewRequest {
            drawing,
            source: self.source.unwrap_or(0),
            source_path: self.source_path.clone(),
            editing_view: self.editing_view.clone(),
            name: self.view_name.clone(),
            orientation: ORIENTATIONS[self.orientation].1.into(),
            style: STYLES[self.style].1.into(),
            scale: self.scale,
            center: self.center,
            show_label: self.show_label,
            label_text: self.label_format.clone(),
            scale_from_base: self.editing_is_detail.then_some(self.scale_from_base),
            projected: self.projected.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::wire::DocumentInfo;

    #[test]
    fn pre_dock_sync_does_not_consume_a_new_request() {
        let mut dialog = BaseViewDialog::default();
        dialog.request();
        dialog.sync_before_docking(&GuiCommandState::default(), &mut Vec::new());
        assert!(dialog.requested);
    }
    #[test]
    fn document_change_closes_base_view_and_clears_preview_once() {
        let mut dialog = BaseViewDialog::default();
        dialog.set_document(Some(3));
        dialog.previewed = true;
        let mut actions = Vec::new();
        dialog.sync_before_docking(&GuiCommandState::default(), &mut actions);
        dialog.sync_before_docking(&GuiCommandState::default(), &mut actions);
        assert!(dialog.drawing.is_none());
        assert_eq!(actions, [GuiShellAction::PreviewDrawingBaseView(None)]);
    }
    #[test]
    fn existing_reference_selects_its_open_part() {
        let mut state = GuiCommandState {
            document: Some(3),
            ..Default::default()
        };
        state.documents = vec![
            DocumentInfo {
                id: 1,
                name: "First".into(),
                type_: "part".into(),
                ..Default::default()
            },
            DocumentInfo {
                id: 2,
                name: "Second".into(),
                type_: "part".into(),
                ..Default::default()
            },
        ];
        let mut drawing = oblikovati_model::drawing::DrawingDocument::new();
        drawing.set_model_reference("/parts/second.opd").unwrap();
        state.drawing_documents.insert(3, drawing);
        state.document_storage.insert(
            2,
            crate::GuiDocumentStorage {
                path: Some("/parts/second.opd".into()),
                unsaved_edits: false,
            },
        );
        assert_eq!(preferred_source(&state), Some(2));
        state.documents.retain(|row| row.id != 2);
        assert_eq!(preferred_source(&state), Some(1));
        state.documents.clear();
        assert_eq!(preferred_source(&state), None);
    }
}
