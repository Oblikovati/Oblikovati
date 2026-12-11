// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Pattern Sketch Driven Pattern (#3918).
mod controls;
pub mod types;

use crate::feature_properties::SessionPresets;
use crate::{GuiCommandState, GuiShellAction};
use oblikovati_foundation::{
    DatumFeatureId as FeatureId, DocumentSketchId, SketchLocalEntityId as SketchEntityId,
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
pub(crate) struct SketchDrivenPresetFields {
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

impl crate::dockable_window::DockableWindow for SketchDrivenPatternDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    SketchDrivenPatternDialog,
    PANEL_WINDOW_TITLE
);

impl SketchDrivenPatternDialog {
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
}

crate::feature_properties::part_dialog_macros::impl_part_dialog_sync_and_preview! {
    SketchDrivenPatternDialog,
    sync_fn: synchronize,
    shell_variant: SketchDrivenPattern,
    action: GuiSketchDrivenPatternAction,
    reopen_with_actions: |this: &mut SketchDrivenPatternDialog, state, actions| {
        this.open(state, None, actions);
    }
}

crate::feature_properties::part_dialog_macros::impl_part_edit_preset_wiring! {
    dialog: SketchDrivenPatternDialog,
    preset: SketchDrivenPresetFields,
    shell_variant: SketchDrivenPattern,
    action: GuiSketchDrivenPatternAction,
    error: (edit_failure, edit_failure_open),
    apply_preset: |this, preset, _actions| this.apply_preset(preset),
    draw_body: |this, ui, state, actions| {
        this.draw_input_geometry(ui, state, actions);
        ui.separator();
        this.draw_placement(ui, actions);
        ui.separator();
        this.draw_output_geometry(ui, actions);
        if let Some(preview) = &state.sketch_driven_pattern_preview
            && let GuiSketchDrivenPatternPreview::Failed(msg) = &preview.result
            && this.editing.is_none()
        {
            ui.spacing();
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    },
    panel: {
        sync: synchronize,
        id: "sketch-driven-pattern",
        size: (292.0, 580.0, 380.0),
        min_body_h: 180.0,
        modal: |this, ui, state| this.draw_edit_failure_modal(ui, state),
        pre: |this, state, _actions| this.consume_picks(state)
    }
}

crate::feature_properties::part_dialog_macros::impl_part_open!(
    SketchDrivenPatternDialog,
    with_actions,
    |this, state, edit, actions| {
        this.reopen_after_commit = false;
        this.preview_hidden = false;
        this.method_expanded = false;
        this.consumed_pick = state.sketch_driven_pattern_pick.clone();
        this.edit_failure = None;
        this.edit_failure_open = false;

        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|b| b.sketch_driven_pattern_edits.get(&id))
        {
            this.presets.clear_selection();
            this.sources = seed.sources.clone();
            this.point_sketch = Some(seed.point_sketch);
            this.points = seed.points.clone();
            this.orientation = seed.orientation;
            this.reference_face = seed.reference_face.clone();
            this.reference_face_label = seed.reference_face_label.clone();
            this.base_point = seed.base_point.clone();
            this.base_point_label = seed.base_point_label.clone();
            this.target_body = seed.target_body.clone();
            this.target_body_label = seed.target_body_label.clone();
            this.compute_method = seed.compute_method;
            this.pick_target = GuiSketchDrivenPatternPickTarget::Features;
            actions.push(GuiShellAction::SketchDrivenPattern(
                GuiSketchDrivenPatternAction::OpenEdit(id),
            ));
            actions.push(GuiShellAction::SketchDrivenPattern(
                GuiSketchDrivenPatternAction::SetPickTarget(this.pick_target),
            ));
            return;
        }

        this.sources.clear();
        this.reference_face = None;
        this.reference_face_label = None;
        this.base_point = None;
        this.base_point_label = None;
        this.target_body = None;
        this.target_body_label = None;
        if let Some(auto) = state
            .browser
            .as_ref()
            .and_then(|b| b.sketch_driven_pattern_auto_points.as_ref())
        {
            this.point_sketch = Some(auto.sketch);
            this.points = auto.points.clone();
        } else {
            this.point_sketch = None;
            this.points.clear();
        }
        if let Some(saved) = this.presets.initial_fields() {
            this.apply_preset(saved);
        } else {
            this.orientation = GuiSketchDrivenPatternOrientation::Identical;
            this.compute_method = GuiSketchDrivenPatternComputeMethod::Identical;
        }
        this.pick_target = GuiSketchDrivenPatternPickTarget::Features;
        actions.push(GuiShellAction::SketchDrivenPattern(
            GuiSketchDrivenPatternAction::Open,
        ));
        actions.push(GuiShellAction::SketchDrivenPattern(
            GuiSketchDrivenPatternAction::SetPickTarget(this.pick_target),
        ));
    }
);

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
