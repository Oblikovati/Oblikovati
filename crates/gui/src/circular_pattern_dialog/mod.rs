// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Pattern Circular Pattern (#3918).
mod controls;
mod footer;
pub mod types;

use self::footer::{format_degrees, format_mm, parse_number_prefix};

use crate::dockable_window::DockableWindow;
use crate::feature_properties::{SessionPresets, draw_properties_header};
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::FeatureId;
pub use types::{
    GuiCircularPatternAction, GuiCircularPatternAxisRef, GuiCircularPatternComputeMethod,
    GuiCircularPatternEditSeed, GuiCircularPatternInclusion, GuiCircularPatternIrregularMember,
    GuiCircularPatternOrientation, GuiCircularPatternOriginAxis, GuiCircularPatternPick,
    GuiCircularPatternPickKind, GuiCircularPatternPickTarget, GuiCircularPatternPointRef,
    GuiCircularPatternPreview, GuiCircularPatternPreviewState, GuiCircularPatternRequest,
    GuiCircularPatternSpacing,
};

pub(super) const PANEL_WINDOW_TITLE: &str = "Circular Pattern";
pub(super) const EDIT_FAILURE_TITLE: &str = "Edit circular pattern failed";

#[derive(Clone, Debug, PartialEq)]
struct CircularPresetFields {
    spacing: GuiCircularPatternSpacing,
    orientation: GuiCircularPatternOrientation,
    compute_method: GuiCircularPatternComputeMethod,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct IrregularRowDraft {
    pub(super) member_index: Option<u32>,
    pub(super) angle_text: String,
}

pub(crate) struct CircularPatternDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) pick_target: GuiCircularPatternPickTarget,
    pub(super) sources: Vec<FeatureId>,
    pub(super) count_text: String,
    pub(super) angle_text: String,
    pub(super) spacing: GuiCircularPatternSpacing,
    pub(super) axis_ref: Option<GuiCircularPatternAxisRef>,
    pub(super) axis_origin: Option<[f64; 3]>,
    pub(super) axis_direction: Option<[f64; 3]>,
    pub(super) axis_label: String,
    pub(super) mid_plane: bool,
    pub(super) orientation: GuiCircularPatternOrientation,
    pub(super) base_point: Option<GuiCircularPatternPointRef>,
    pub(super) base_point_label: String,
    pub(super) irregular_rows: Vec<IrregularRowDraft>,
    pub(super) compute_method: GuiCircularPatternComputeMethod,
    pub(super) extents_expanded: bool,
    pub(super) boundary_face: Option<Vec<u8>>,
    pub(super) boundary_label: String,
    pub(super) offset_text: String,
    pub(super) inclusion: GuiCircularPatternInclusion,
    pub(super) occurrence_base: Option<GuiCircularPatternPointRef>,
    pub(super) occurrence_base_label: String,
    pub(super) enter_submitted: bool,
    preview_hidden: bool,
    presets: SessionPresets<CircularPresetFields>,
    attempted: Option<GuiCircularPatternRequest>,
    pub(super) submitted: Option<GuiCircularPatternRequest>,
    pub(super) reopen_after_commit: bool,
    pub(super) consumed_pick: Option<GuiCircularPatternPick>,
    pub(super) edit_failure: Option<String>,
    pub(super) edit_failure_open: bool,
}

impl Default for CircularPatternDialog {
    fn default() -> Self {
        let mut presets = SessionPresets::default();
        presets.shown = true;
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            pick_target: GuiCircularPatternPickTarget::Features,
            sources: Vec::new(),
            count_text: "6".to_string(),
            angle_text: "360 deg".to_string(),
            spacing: GuiCircularPatternSpacing::Sweep,
            axis_ref: None,
            axis_origin: None,
            axis_direction: None,
            axis_label: String::new(),
            mid_plane: false,
            orientation: GuiCircularPatternOrientation::Rotational,
            base_point: None,
            base_point_label: String::new(),
            irregular_rows: Vec::new(),
            compute_method: GuiCircularPatternComputeMethod::Identical,
            extents_expanded: false,
            boundary_face: None,
            boundary_label: String::new(),
            offset_text: "0 mm".to_string(),
            inclusion: GuiCircularPatternInclusion::Centroid,
            occurrence_base: None,
            occurrence_base_label: String::new(),
            enter_submitted: false,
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

impl DockableWindow for CircularPatternDialog {}

impl CircularPatternDialog {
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
        self.enter_submitted = false;
        self.consumed_pick = state.circular_pattern_pick.clone();
        self.edit_failure = None;
        self.edit_failure_open = false;

        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.circular_pattern_edits.get(&id))
        {
            self.presets.clear_selection();
            self.hydrate_from_seed(seed);
            self.pick_target = GuiCircularPatternPickTarget::Features;
            actions.push(GuiShellAction::CircularPattern(
                GuiCircularPatternAction::OpenEdit(id),
            ));
            actions.push(GuiShellAction::CircularPattern(
                GuiCircularPatternAction::SetPickTarget(self.pick_target),
            ));
            return;
        }

        self.reset_new_draft();
        if let Some(saved) = self.presets.initial_fields() {
            self.apply_preset(saved);
        }
        self.pick_target = GuiCircularPatternPickTarget::Features;
        actions.push(GuiShellAction::CircularPattern(
            GuiCircularPatternAction::Open,
        ));
        actions.push(GuiShellAction::CircularPattern(
            GuiCircularPatternAction::SetPickTarget(self.pick_target),
        ));
    }

    fn hydrate_from_seed(&mut self, seed: &GuiCircularPatternEditSeed) {
        self.sources = seed.sources.clone();
        self.count_text = seed.count.to_string();
        self.angle_text = format_degrees(seed.angle_degrees);
        self.spacing = seed.spacing;
        self.axis_ref = seed.axis_ref;
        self.axis_origin = Some(seed.axis_origin);
        self.axis_direction = Some(seed.axis_direction);
        self.axis_label = seed.axis_label.clone();
        self.mid_plane = seed.mid_plane;
        self.orientation = seed.orientation;
        self.base_point = seed.base_point;
        self.base_point_label = seed.base_point_label.clone();
        self.irregular_rows = seed
            .irregular_members
            .iter()
            .map(|entry| IrregularRowDraft {
                member_index: Some(entry.member_index),
                angle_text: format_degrees(entry.angle_radians.to_degrees()),
            })
            .collect();
        self.compute_method = seed.compute_method;
        self.boundary_face = seed.boundary_face.clone();
        self.boundary_label = seed.boundary_label.clone();
        self.offset_text = format_mm(seed.offset_mm);
        self.inclusion = seed.inclusion;
        self.occurrence_base = seed.occurrence_base;
        self.occurrence_base_label = seed.occurrence_base_label.clone();
        self.extents_expanded = seed.boundary_face.is_some();
    }

    fn reset_new_draft(&mut self) {
        let fresh = Self::default();
        self.sources.clear();
        self.count_text = fresh.count_text;
        self.angle_text = fresh.angle_text;
        self.spacing = fresh.spacing;
        self.axis_ref = None;
        self.axis_origin = None;
        self.axis_direction = None;
        self.axis_label.clear();
        self.mid_plane = false;
        self.orientation = fresh.orientation;
        self.base_point = None;
        self.base_point_label.clear();
        self.irregular_rows.clear();
        self.compute_method = fresh.compute_method;
        self.extents_expanded = false;
        self.boundary_face = None;
        self.boundary_label.clear();
        self.offset_text = fresh.offset_text;
        self.inclusion = fresh.inclusion;
        self.occurrence_base = None;
        self.occurrence_base_label.clear();
    }

    pub(super) fn set_pick_target(
        &mut self,
        target: GuiCircularPatternPickTarget,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.pick_target = target;
        actions.push(GuiShellAction::CircularPattern(
            GuiCircularPatternAction::SetPickTarget(target),
        ));
    }

    fn current_preset(&self) -> CircularPresetFields {
        CircularPresetFields {
            spacing: self.spacing,
            orientation: self.orientation,
            compute_method: self.compute_method,
        }
    }

    fn apply_preset(&mut self, preset: CircularPresetFields) {
        self.spacing = preset.spacing;
        self.orientation = preset.orientation;
        self.compute_method = preset.compute_method;
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::CircularPattern(
                GuiCircularPatternAction::Clear,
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

    pub(super) fn parsed_count(&self) -> Option<u32> {
        self.count_text
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|&n| n >= 1)
    }

    pub(super) fn parsed_angle_degrees(&self) -> Option<f64> {
        parse_number_prefix(&self.angle_text).filter(|v| v.is_finite() && *v > 0.0)
    }

    pub(super) fn parsed_offset_mm(&self) -> Option<f64> {
        parse_number_prefix(&self.offset_text).filter(|v| v.is_finite())
    }

    pub(super) fn has_required_selections(&self) -> bool {
        let has_axis = self.axis_ref.is_some() || self.axis_direction.is_some();
        let has_count = self.parsed_count().is_some();
        let has_angle = self.parsed_angle_degrees().is_some();
        let has_offset = self.parsed_offset_mm().is_some();
        let extents_ok = self.boundary_face.is_none()
            || self.inclusion != GuiCircularPatternInclusion::BasePoint
            || self.occurrence_base.is_some();
        !self.sources.is_empty() && has_axis && has_count && has_angle && has_offset && extents_ok
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiCircularPatternRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        let count = self.parsed_count()?;
        let angle_degrees = self.parsed_angle_degrees()?;
        let offset_mm = self.parsed_offset_mm()?;
        let irregular_members = self
            .irregular_rows
            .iter()
            .filter_map(|row| {
                let member_index = row.member_index?;
                let deg = parse_number_prefix(&row.angle_text)?;
                deg.is_finite()
                    .then_some(GuiCircularPatternIrregularMember {
                        member_index,
                        angle_radians: deg.to_radians(),
                    })
            })
            .collect();
        Some(GuiCircularPatternRequest {
            document,
            generation,
            feature: self.editing,
            sources: self.sources.clone(),
            count,
            angle_degrees,
            spacing: self.spacing,
            axis_ref: self.axis_ref,
            axis_origin: self.axis_origin,
            axis_direction: self.axis_direction,
            mid_plane: self.mid_plane,
            orientation: self.orientation,
            base_point: self.base_point,
            irregular_members,
            compute_method: self.compute_method,
            boundary_face: self.boundary_face.clone(),
            offset_mm,
            inclusion: self.inclusion,
            occurrence_base: self.occurrence_base,
            preview_hidden: self.preview_hidden,
        })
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
        self.enter_submitted = false;
        let height = ((area.bottom - area.top) - 16.0).clamp(420.0, 660.0);
        widget_abi::fit_viewport_properties(ui, PANEL_WINDOW_TITLE, area, [324.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, PANEL_WINDOW_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let header = draw_properties_header(
                ui,
                icons,
                PANEL_WINDOW_TITLE,
                "##circular-adv",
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
                "circular-pattern",
                "New Circular Pattern Default",
                Some(self.current_preset()),
                "Circular Pattern Preset",
            ) {
                self.apply_preset(chosen);
            }
            ui.separator();
            let footer_h = 44.0;
            let body_h = (ui.content_region_avail()[1] - footer_h).max(180.0);
            ui.child_window("##circular-body")
                .size([0.0, body_h])
                .build(|| {
                    self.draw_body_controls(ui, state, actions);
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
            GuiShellAction::CircularPattern(GuiCircularPatternAction::Preview(Box::new(
                req.clone(),
            )))
            .dispatchable(state)
        });
        if self.attempted != request {
            self.attempted = request.clone();
            match request {
                Some(req) => {
                    actions.push(GuiShellAction::CircularPattern(
                        GuiCircularPatternAction::Preview(Box::new(req)),
                    ));
                }
                None => actions.push(GuiShellAction::CircularPattern(
                    GuiCircularPatternAction::Clear,
                )),
            }
        }
    }
}
