// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Pattern Mirror (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::{SessionPresets, draw_properties_header};
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::FeatureId;
pub use types::{
    GuiMirrorAction, GuiMirrorComputeMethod, GuiMirrorEditSeed, GuiMirrorMode,
    GuiMirrorOriginPlane, GuiMirrorPick, GuiMirrorPickKind, GuiMirrorPickTarget, GuiMirrorPlaneRef,
    GuiMirrorPreview, GuiMirrorPreviewState, GuiMirrorRequest, GuiMirrorSolidOperation,
};

pub(super) const PANEL_WINDOW_TITLE: &str = "Mirror";
pub(super) const EDIT_FAILURE_TITLE: &str = "Edit Mirror Pattern Failure";

#[derive(Clone, Debug, PartialEq)]
struct MirrorPresetFields {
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

impl DockableWindow for MirrorDialog {}

impl MirrorDialog {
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
        self.options_expanded = false;
        self.consumed_pick = state.mirror_pick.clone();
        self.edit_failure = None;
        self.edit_failure_open = false;

        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.mirror_edits.get(&id))
        {
            self.presets.clear_selection();
            self.mode = seed.mode;
            self.sources = seed.sources.clone();
            self.target_body = seed.target_body.clone();
            self.target_body_label = seed.target_body_label.clone();
            self.plane_ref = seed.plane_ref;
            self.plane_origin = Some(seed.origin);
            self.plane_normal = Some(seed.normal);
            self.plane_label = seed.plane_label.clone();
            self.remove_original = seed.remove_original;
            self.solid_operation = seed.solid_operation;
            self.compute_method = seed.compute_method;
            self.included_surfaces = seed.included_surfaces.clone();
            self.pick_target = match self.mode {
                GuiMirrorMode::Features => GuiMirrorPickTarget::Features,
                GuiMirrorMode::Solid => GuiMirrorPickTarget::Solids,
            };
            actions.push(GuiShellAction::Mirror(GuiMirrorAction::OpenEdit(id)));
            actions.push(GuiShellAction::Mirror(GuiMirrorAction::SetPickTarget(
                self.pick_target,
            )));
            return;
        }

        self.sources.clear();
        self.target_body = None;
        self.target_body_label = None;
        self.plane_ref = None;
        self.plane_origin = None;
        self.plane_normal = None;
        self.plane_label.clear();
        self.included_surfaces.clear();
        if let Some(saved) = self.presets.initial_fields() {
            self.apply_preset(saved);
        } else {
            self.mode = GuiMirrorMode::Features;
            self.compute_method = GuiMirrorComputeMethod::Identical;
            self.remove_original = false;
            self.solid_operation = GuiMirrorSolidOperation::NewSolid;
        }
        self.pick_target = match self.mode {
            GuiMirrorMode::Features => GuiMirrorPickTarget::Features,
            GuiMirrorMode::Solid => GuiMirrorPickTarget::Solids,
        };
        actions.push(GuiShellAction::Mirror(GuiMirrorAction::Open));
        actions.push(GuiShellAction::Mirror(GuiMirrorAction::SetPickTarget(
            self.pick_target,
        )));
    }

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

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::Mirror(GuiMirrorAction::Clear));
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
        let height = ((area.bottom - area.top) - 16.0).clamp(360.0, 560.0);
        widget_abi::fit_viewport_properties(ui, PANEL_WINDOW_TITLE, area, [284.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, PANEL_WINDOW_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let header = draw_properties_header(
                ui,
                icons,
                PANEL_WINDOW_TITLE,
                "##mirror-adv",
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
                "mirror",
                "New Mirror Default",
                Some(self.current_preset()),
                "Mirror Preset",
            ) {
                self.apply_preset(chosen);
            }
            ui.separator();
            let footer_h = 44.0;
            let body_h = (ui.content_region_avail()[1] - footer_h).max(160.0);
            ui.child_window("##mirror-body")
                .size([0.0, body_h])
                .build(|| {
                    self.draw_mode_selector(ui, actions);
                    ui.separator();
                    self.draw_selection_controls(ui, state, actions);
                    if let Some(preview) = &state.mirror_preview
                        && let GuiMirrorPreview::Failed(msg) = &preview.result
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
            GuiShellAction::Mirror(GuiMirrorAction::Preview(Box::new(req.clone())))
                .dispatchable(state)
        });
        if self.attempted != request {
            self.attempted = request.clone();
            match request {
                Some(req) => {
                    actions.push(GuiShellAction::Mirror(GuiMirrorAction::Preview(Box::new(
                        req,
                    ))));
                }
                None => actions.push(GuiShellAction::Mirror(GuiMirrorAction::Clear)),
            }
        }
    }
}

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
