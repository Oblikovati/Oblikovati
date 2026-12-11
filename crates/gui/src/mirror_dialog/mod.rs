// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Pattern Mirror (#3918).
mod controls;
pub mod types;

use crate::feature_properties::SessionPresets;
use crate::{GuiCommandState, GuiShellAction};
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiMirrorAction, GuiMirrorComputeMethod, GuiMirrorEditSeed, GuiMirrorMode,
    GuiMirrorOriginPlane, GuiMirrorPick, GuiMirrorPickKind, GuiMirrorPickTarget, GuiMirrorPlaneRef,
    GuiMirrorPreview, GuiMirrorPreviewState, GuiMirrorRequest, GuiMirrorSolidOperation,
};

pub(super) const PANEL_WINDOW_TITLE: &str = "Mirror";
pub(super) const EDIT_FAILURE_TITLE: &str = "Edit Mirror Pattern Failure";

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MirrorPresetFields {
    mode: GuiMirrorMode,
    compute_method: GuiMirrorComputeMethod,
    remove_original: bool,
    solid_operation: GuiMirrorSolidOperation,
}

pub(crate) struct MirrorDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) mode: GuiMirrorMode,
    pub(super) pick_target: GuiMirrorPickTarget,
    pub(super) sources: Vec<FeatureId>,
    pub(super) target_body: Option<Vec<u8>>,
    pub(super) target_body_label: Option<String>,
    pub(super) plane_ref: Option<GuiMirrorPlaneRef>,
    pub(super) plane_origin: Option<[f64; 3]>,
    pub(super) plane_normal: Option<[f64; 3]>,
    pub(super) plane_label: String,
    pub(super) remove_original: bool,
    pub(super) solid_operation: GuiMirrorSolidOperation,
    pub(super) compute_method: GuiMirrorComputeMethod,
    pub(super) included_surfaces: Vec<FeatureId>,
    pub(super) options_expanded: bool,
    preview_hidden: bool,
    presets: SessionPresets<MirrorPresetFields>,
    attempted: Option<GuiMirrorRequest>,
    pub(super) submitted: Option<GuiMirrorRequest>,
    pub(super) reopen_after_commit: bool,
    consumed_pick: Option<GuiMirrorPick>,
    pub(super) edit_failure: Option<String>,
    pub(super) edit_failure_open: bool,
}

impl Default for MirrorDialog {
    fn default() -> Self {
        let mut presets = SessionPresets::default();
        presets.shown = true;
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            mode: GuiMirrorMode::Features,
            pick_target: GuiMirrorPickTarget::Features,
            sources: Vec::new(),
            target_body: None,
            target_body_label: None,
            plane_ref: None,
            plane_origin: None,
            plane_normal: None,
            plane_label: String::new(),
            remove_original: false,
            solid_operation: GuiMirrorSolidOperation::NewSolid,
            compute_method: GuiMirrorComputeMethod::Identical,
            included_surfaces: Vec::new(),
            options_expanded: false,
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

impl crate::dockable_window::DockableWindow for MirrorDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    MirrorDialog,
    PANEL_WINDOW_TITLE
);

impl MirrorDialog {
    pub(super) fn switch_mode(&mut self, mode: GuiMirrorMode, actions: &mut Vec<GuiShellAction>) {
        self.mode = mode;
        // Switching between feature and solid mode clears target entities while preserving the mirror plane.
        self.sources.clear();
        self.target_body = None;
        self.target_body_label = None;
        self.included_surfaces.clear();
        let target = match mode {
            GuiMirrorMode::Features => GuiMirrorPickTarget::Features,
            GuiMirrorMode::Solid => GuiMirrorPickTarget::Solids,
        };
        self.set_pick_target(target, actions);
    }

    pub(super) fn set_pick_target(
        &mut self,
        target: GuiMirrorPickTarget,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.pick_target = target;
        actions.push(GuiShellAction::Mirror(GuiMirrorAction::SetPickTarget(
            target,
        )));
    }

    pub(super) fn select_origin_plane(&mut self, plane: GuiMirrorOriginPlane) {
        self.plane_ref = Some(GuiMirrorPlaneRef::Origin(plane));
        self.plane_origin = Some([0.0; 3]);
        self.plane_normal = Some(plane.normal());
        self.plane_label = plane.label().to_string();
    }

    fn current_preset(&self) -> MirrorPresetFields {
        MirrorPresetFields {
            mode: self.mode,
            compute_method: self.compute_method,
            remove_original: self.remove_original,
            solid_operation: self.solid_operation,
        }
    }

    fn apply_preset(&mut self, preset: MirrorPresetFields) {
        self.mode = preset.mode;
        self.compute_method = preset.compute_method;
        self.remove_original = preset.remove_original;
        self.solid_operation = preset.solid_operation;
    }

    pub(super) fn has_required_selections(&self) -> bool {
        let has_plane = self.plane_ref.is_some() || self.plane_normal.is_some();
        let has_source = match self.mode {
            GuiMirrorMode::Features => !self.sources.is_empty(),
            GuiMirrorMode::Solid => self.target_body.is_some(),
        };
        has_plane && has_source
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiMirrorRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiMirrorRequest {
            document,
            generation,
            feature: self.editing,
            mode: self.mode,
            sources: self.sources.clone(),
            target_body: self.target_body.clone(),
            plane_ref: self.plane_ref,
            origin: self.plane_origin,
            normal: self.plane_normal,
            remove_original: self.remove_original,
            solid_operation: self.solid_operation,
            compute_method: self.compute_method,
            included_surfaces: self.included_surfaces.clone(),
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState) {
        let Some(pick) = &state.mirror_pick else {
            return;
        };
        if self.consumed_pick.as_ref() == Some(pick) {
            return;
        }
        self.consumed_pick = Some(pick.clone());
        match &pick.kind {
            GuiMirrorPickKind::Feature(id) => {
                if self.mode == GuiMirrorMode::Features && !self.sources.contains(id) {
                    self.sources.push(*id);
                }
            }
            GuiMirrorPickKind::Solid { body, label } => {
                if self.mode == GuiMirrorMode::Solid {
                    self.target_body = Some(body.clone());
                    self.target_body_label = Some(label.clone());
                }
            }
            GuiMirrorPickKind::Surface(id) => {
                if self.mode == GuiMirrorMode::Solid && !self.included_surfaces.contains(id) {
                    self.included_surfaces.push(*id);
                }
            }
            GuiMirrorPickKind::Plane {
                plane_ref,
                origin,
                normal,
                label,
            } => {
                self.plane_ref = Some(*plane_ref);
                self.plane_origin = Some(*origin);
                self.plane_normal = Some(*normal);
                self.plane_label = label.clone();
            }
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_part_dialog_sync_and_preview! {
    MirrorDialog,
    sync_fn: synchronize,
    shell_variant: Mirror,
    action: GuiMirrorAction,
    reopen_with_actions: |this: &mut MirrorDialog, state, actions| {
        this.open(state, None, actions);
    }
}

crate::feature_properties::part_dialog_macros::impl_part_edit_preset_wiring! {
    dialog: MirrorDialog,
    preset: MirrorPresetFields,
    shell_variant: Mirror,
    action: GuiMirrorAction,
    error: (edit_failure, edit_failure_open),
    apply_preset: |this, preset, _actions| this.apply_preset(preset),
    draw_body: |this, ui, state, actions| {
        this.draw_mode_selector(ui, actions);
        ui.separator();
        this.draw_selection_controls(ui, state, actions);
        if let Some(preview) = &state.mirror_preview
            && let GuiMirrorPreview::Failed(msg) = &preview.result
            && this.editing.is_none()
        {
            ui.spacing();
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    },
    panel: {
        sync: synchronize,
        id: "mirror",
        size: (284.0, 560.0, 360.0),
        min_body_h: 160.0,
        modal: |this, ui, state| this.draw_edit_failure_modal(ui, state),
        pre: |this, state, _actions| this.consume_picks(state)
    }
}

crate::feature_properties::part_dialog_macros::impl_part_open!(
    MirrorDialog,
    with_actions,
    |this, state, edit, actions| {
        this.reopen_after_commit = false;
        this.preview_hidden = false;
        this.options_expanded = false;
        this.consumed_pick = state.mirror_pick.clone();
        this.edit_failure = None;
        this.edit_failure_open = false;

        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.mirror_edits.get(&id))
        {
            this.presets.clear_selection();
            this.mode = seed.mode;
            this.sources = seed.sources.clone();
            this.target_body = seed.target_body.clone();
            this.target_body_label = seed.target_body_label.clone();
            this.plane_ref = seed.plane_ref;
            this.plane_origin = Some(seed.origin);
            this.plane_normal = Some(seed.normal);
            this.plane_label = seed.plane_label.clone();
            this.remove_original = seed.remove_original;
            this.solid_operation = seed.solid_operation;
            this.compute_method = seed.compute_method;
            this.included_surfaces = seed.included_surfaces.clone();
            this.pick_target = match this.mode {
                GuiMirrorMode::Features => GuiMirrorPickTarget::Features,
                GuiMirrorMode::Solid => GuiMirrorPickTarget::Solids,
            };
            actions.push(GuiShellAction::Mirror(GuiMirrorAction::OpenEdit(id)));
            actions.push(GuiShellAction::Mirror(GuiMirrorAction::SetPickTarget(
                this.pick_target,
            )));
            return;
        }

        this.sources.clear();
        this.target_body = None;
        this.target_body_label = None;
        this.plane_ref = None;
        this.plane_origin = None;
        this.plane_normal = None;
        this.plane_label.clear();
        this.included_surfaces.clear();
        if let Some(saved) = this.presets.initial_fields() {
            this.apply_preset(saved);
        } else {
            this.mode = GuiMirrorMode::Features;
            this.compute_method = GuiMirrorComputeMethod::Identical;
            this.remove_original = false;
            this.solid_operation = GuiMirrorSolidOperation::NewSolid;
        }
        this.pick_target = match this.mode {
            GuiMirrorMode::Features => GuiMirrorPickTarget::Features,
            GuiMirrorMode::Solid => GuiMirrorPickTarget::Solids,
        };
        actions.push(GuiShellAction::Mirror(GuiMirrorAction::Open));
        actions.push(GuiShellAction::Mirror(GuiMirrorAction::SetPickTarget(
            this.pick_target,
        )));
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_mode_preserves_mirror_plane_and_clears_sources() {
        let mut dialog = MirrorDialog::default();
        dialog.select_origin_plane(GuiMirrorOriginPlane::Yz);
        dialog.sources.push(FeatureId(2));
        assert!(dialog.has_required_selections());
        let mut actions = Vec::new();
        dialog.switch_mode(GuiMirrorMode::Solid, &mut actions);
        assert_eq!(
            dialog.plane_ref,
            Some(GuiMirrorPlaneRef::Origin(GuiMirrorOriginPlane::Yz))
        );
        assert!(!dialog.has_required_selections());
        dialog.switch_mode(GuiMirrorMode::Features, &mut actions);
        assert_eq!(
            dialog.plane_ref,
            Some(GuiMirrorPlaneRef::Origin(GuiMirrorOriginPlane::Yz))
        );
        assert!(dialog.sources.is_empty());
        assert!(!dialog.has_required_selections());
    }
}
