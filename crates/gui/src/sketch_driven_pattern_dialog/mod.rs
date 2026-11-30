// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Pattern Sketch Driven Pattern (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::{SessionPresets, draw_properties_header};
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::{
    document_sketch::DocumentSketchId, feature::FeatureId, sketch::SketchEntityId,
};
pub use types::{
    GuiSketchDrivenPatternAction, GuiSketchDrivenPatternAutoPoints,
    GuiSketchDrivenPatternBasePoint, GuiSketchDrivenPatternComputeMethod,
    GuiSketchDrivenPatternEditSeed, GuiSketchDrivenPatternOrientation, GuiSketchDrivenPatternPick,
    GuiSketchDrivenPatternPickKind, GuiSketchDrivenPatternPickTarget,
    GuiSketchDrivenPatternPreview, GuiSketchDrivenPatternPreviewState,
    GuiSketchDrivenPatternRequest,
};

pub(super) const PANEL_WINDOW_TITLE: &str = "Sketch Driven Pattern";
pub(super) const EDIT_FAILURE_TITLE: &str = "Edit Sketch Driven Pattern Failure";

#[derive(Clone, Debug, PartialEq)]
struct SketchDrivenPresetFields {
    orientation: GuiSketchDrivenPatternOrientation,
    compute_method: GuiSketchDrivenPatternComputeMethod,
}

pub(crate) struct SketchDrivenPatternDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) pick_target: GuiSketchDrivenPatternPickTarget,
    pub(super) sources: Vec<FeatureId>,
    pub(super) point_sketch: Option<DocumentSketchId>,
    pub(super) points: Vec<SketchEntityId>,
    pub(super) orientation: GuiSketchDrivenPatternOrientation,
    pub(super) reference_face: Option<Vec<u8>>,
    pub(super) reference_face_label: Option<String>,
    pub(super) base_point: Option<GuiSketchDrivenPatternBasePoint>,
    pub(super) base_point_label: Option<String>,
    pub(super) target_body: Option<Vec<u8>>,
    pub(super) target_body_label: Option<String>,
    pub(super) compute_method: GuiSketchDrivenPatternComputeMethod,
    pub(super) method_expanded: bool,
    preview_hidden: bool,
    presets: SessionPresets<SketchDrivenPresetFields>,
    attempted: Option<GuiSketchDrivenPatternRequest>,
    pub(super) submitted: Option<GuiSketchDrivenPatternRequest>,
    pub(super) reopen_after_commit: bool,
    consumed_pick: Option<GuiSketchDrivenPatternPick>,
    pub(super) edit_failure: Option<String>,
    pub(super) edit_failure_open: bool,
}

impl Default for SketchDrivenPatternDialog {
    fn default() -> Self {
        let mut presets = SessionPresets::default();
        presets.shown = true;
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            pick_target: GuiSketchDrivenPatternPickTarget::Features,
            sources: Vec::new(),
            point_sketch: None,
            points: Vec::new(),
            orientation: GuiSketchDrivenPatternOrientation::Identical,
            reference_face: None,
            reference_face_label: None,
            base_point: None,
            base_point_label: None,
            target_body: None,
            target_body_label: None,
            compute_method: GuiSketchDrivenPatternComputeMethod::Identical,
            method_expanded: false,
            preview_hidden: false,
            presets,
            attempted: None,
            submitted: None,
            reopen_after_commit: false,
            consumed_pick: None,
            edit_failure: None,
            edit_failure_open: false,
        }
    }
}

impl DockableWindow for SketchDrivenPatternDialog {}

impl SketchDrivenPatternDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(PANEL_WINDOW_TITLE, &self.dock)
    }

    pub(crate) fn open(
        &mut self,
        state: &GuiCommandState,
        edit: Option<FeatureId>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.document = state.document;
        self.editing = edit;
        self.dock.set_open(self.document.is_some());
        self.attempted = None;
        self.submitted = None;
        self.reopen_after_commit = false;
        self.preview_hidden = false;
        self.method_expanded = false;
        self.consumed_pick = state.sketch_driven_pattern_pick.clone();
        self.edit_failure = None;
        self.edit_failure_open = false;

        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|b| b.sketch_driven_pattern_edits.get(&id))
        {
            self.presets.clear_selection();
            self.sources = seed.sources.clone();
            self.point_sketch = Some(seed.point_sketch);
            self.points = seed.points.clone();
            self.orientation = seed.orientation;
            self.reference_face = seed.reference_face.clone();
            self.reference_face_label = seed.reference_face_label.clone();
            self.base_point = seed.base_point.clone();
            self.base_point_label = seed.base_point_label.clone();
            self.target_body = seed.target_body.clone();
            self.target_body_label = seed.target_body_label.clone();
            self.compute_method = seed.compute_method;
            self.pick_target = GuiSketchDrivenPatternPickTarget::Features;
            actions.push(GuiShellAction::SketchDrivenPattern(
                GuiSketchDrivenPatternAction::OpenEdit(id),
            ));
            actions.push(GuiShellAction::SketchDrivenPattern(
                GuiSketchDrivenPatternAction::SetPickTarget(self.pick_target),
            ));
            return;
        }

        self.sources.clear();
        self.reference_face = None;
        self.reference_face_label = None;
        self.base_point = None;
        self.base_point_label = None;
        self.target_body = None;
        self.target_body_label = None;
        if let Some(auto) = state
            .browser
            .as_ref()
            .and_then(|b| b.sketch_driven_pattern_auto_points.as_ref())
        {
            self.point_sketch = Some(auto.sketch);
            self.points = auto.points.clone();
        } else {
            self.point_sketch = None;
            self.points.clear();
        }
        if let Some(saved) = self.presets.initial_fields() {
            self.apply_preset(saved);
        } else {
            self.orientation = GuiSketchDrivenPatternOrientation::Identical;
            self.compute_method = GuiSketchDrivenPatternComputeMethod::Identical;
        }
        self.pick_target = GuiSketchDrivenPatternPickTarget::Features;
        actions.push(GuiShellAction::SketchDrivenPattern(
            GuiSketchDrivenPatternAction::Open,
        ));
        actions.push(GuiShellAction::SketchDrivenPattern(
            GuiSketchDrivenPatternAction::SetPickTarget(self.pick_target),
        ));
    }

    pub(super) fn set_pick_target(
        &mut self,
        target: GuiSketchDrivenPatternPickTarget,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.pick_target = target;
        actions.push(GuiShellAction::SketchDrivenPattern(
            GuiSketchDrivenPatternAction::SetPickTarget(target),
        ));
    }

    fn current_preset(&self) -> SketchDrivenPresetFields {
        SketchDrivenPresetFields {
            orientation: self.orientation,
            compute_method: self.compute_method,
        }
    }

    fn apply_preset(&mut self, preset: SketchDrivenPresetFields) {
        self.orientation = preset.orientation;
        self.compute_method = preset.compute_method;
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::SketchDrivenPattern(
                GuiSketchDrivenPatternAction::Clear,
            ));
        }
        self.editing = None;
        self.attempted = None;
        self.submitted = None;
        self.reopen_after_commit = false;
        self.edit_failure = None;
        self.edit_failure_open = false;
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_some()
            && (self.document != state.document || state.authoring != GuiAuthoringContext::Part)
        {
            self.close(actions);
            return;
        }
        if let Some(submitted) = &self.submitted
            && state.document_generation != Some(submitted.generation)
        {
            self.presets.record_accepted(self.current_preset());
            if self.reopen_after_commit {
                self.reopen_after_commit = false;
                self.open(state, None, actions);
            } else {
                self.close(actions);
            }
        }
    }

    pub(super) fn has_required_selections(&self) -> bool {
        let has_points = self.point_sketch.is_some() && !self.points.is_empty();
        let has_features = !self.sources.is_empty();
        let has_ref_face = match self.orientation {
            GuiSketchDrivenPatternOrientation::Identical => true,
            GuiSketchDrivenPatternOrientation::ReferenceFace => self.reference_face.is_some(),
        };
        has_points && has_features && has_ref_face
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiSketchDrivenPatternRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiSketchDrivenPatternRequest {
            document,
            generation,
            feature: self.editing,
            sources: self.sources.clone(),
            point_sketch: self.point_sketch,
            points: self.points.clone(),
            orientation: self.orientation,
            reference_face: self.reference_face.clone(),
            base_point: self.base_point.clone(),
            target_body: self.target_body.clone(),
            compute_method: self.compute_method,
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState) {
        let Some(pick) = &state.sketch_driven_pattern_pick else {
            return;
        };
        if self.consumed_pick.as_ref() == Some(pick) {
            return;
        }
        self.consumed_pick = Some(pick.clone());
        match &pick.kind {
            GuiSketchDrivenPatternPickKind::Feature {
                id,
                target_body,
                target_body_label,
            } => {
                if !self.sources.contains(id) {
                    self.sources.push(*id);
                }
                if self.target_body.is_none() && target_body.is_some() {
                    self.target_body = target_body.clone();
                    self.target_body_label = target_body_label.clone();
                }
            }
            GuiSketchDrivenPatternPickKind::SketchPoints { sketch, points } => {
                self.point_sketch = Some(*sketch);
                self.points = points.clone();
            }
            GuiSketchDrivenPatternPickKind::BasePoint { point, label } => {
                self.base_point = Some(point.clone());
                self.base_point_label = Some(label.clone());
            }
            GuiSketchDrivenPatternPickKind::ReferenceFace { face, label } => {
                self.reference_face = Some(face.clone());
                self.reference_face_label = Some(label.clone());
            }
            GuiSketchDrivenPatternPickKind::Solid { body, label } => {
                self.target_body = Some(body.clone());
                self.target_body_label = Some(label.clone());
            }
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
        ),
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.synchronize(state, actions);
        if self.document.is_none() {
            return;
        }
        self.consume_picks(state);
        let height = ((area.bottom - area.top) - 16.0).clamp(380.0, 580.0);
        widget_abi::fit_viewport_properties(ui, PANEL_WINDOW_TITLE, area, [292.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, PANEL_WINDOW_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let header = draw_properties_header(
                ui,
                icons,
                PANEL_WINDOW_TITLE,
                "##sdp-adv",
                &mut self.presets.shown,
                Some((self.preview_hidden, true)),
                |_| {},
            );
            if header.toggle_preview {
                self.preview_hidden = !self.preview_hidden;
            }
            let had_popup = self.presets.popup_open;
            if let Some(chosen) = self.presets.draw(
                ui,
                icons,
                "sketch-driven-pattern",
                "New Sketch Driven Pattern Default",
                Some(self.current_preset()),
                "Sketch Driven Pattern Preset",
            ) {
                self.apply_preset(chosen);
            }
            ui.separator();
            let footer_h = 44.0;
            let body_h = (ui.content_region_avail()[1] - footer_h).max(180.0);
            ui.child_window("##sdp-body").size([0.0, body_h]).build(|| {
                self.draw_input_geometry(ui, state, actions);
                ui.separator();
                self.draw_placement(ui, actions);
                ui.separator();
                self.draw_output_geometry(ui, actions);
                if let Some(preview) = &state.sketch_driven_pattern_preview
                    && let GuiSketchDrivenPatternPreview::Failed(msg) = &preview.result
                    && self.editing.is_none()
                {
                    ui.spacing();
                    ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
                }
            });
            self.refresh_preview(state, actions);
            ui.separator();
            self.draw_footer_controls(
                ui,
                state,
                had_popup || self.presets.popup_open || self.edit_failure.is_some(),
                actions,
            );
        });
        if self.draw_edit_failure_modal(ui, state) {
            self.close(actions);
            return;
        }
        if !open {
            self.close(actions);
        }
    }

    fn refresh_preview(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let request = self.request(state).filter(|req| {
            GuiShellAction::SketchDrivenPattern(GuiSketchDrivenPatternAction::Preview(Box::new(
                req.clone(),
            )))
            .dispatchable(state)
        });
        if self.attempted != request {
            self.attempted = request.clone();
            match request {
                Some(req) => {
                    actions.push(GuiShellAction::SketchDrivenPattern(
                        GuiSketchDrivenPatternAction::Preview(Box::new(req)),
                    ));
                }
                None => actions.push(GuiShellAction::SketchDrivenPattern(
                    GuiSketchDrivenPatternAction::Clear,
                )),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_face_orientation_requires_face_before_ready() {
        let mut dialog = SketchDrivenPatternDialog::default();
        dialog.sources.push(FeatureId(4));
        dialog.point_sketch = Some(DocumentSketchId(2));
        dialog.points = vec![SketchEntityId(1), SketchEntityId(2)];
        assert!(dialog.has_required_selections());
        dialog.orientation = GuiSketchDrivenPatternOrientation::ReferenceFace;
        assert!(!dialog.has_required_selections());
        dialog.reference_face = Some(vec![1, 2, 3]);
        assert!(dialog.has_required_selections());
        dialog.points.clear();
        assert!(!dialog.has_required_selections());
    }
}
