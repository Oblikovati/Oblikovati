// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Modify Thicken/Offset (#3918).
mod controls;
pub mod types;

use crate::declarative::view_models::feature::{
    ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean, ThickenDirection,
    ThickenOutputMode,
};
use crate::feature_properties::SessionPresets;
use crate::icons::GuiRibbonIcons;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiThickenOffsetAction, GuiThickenOffsetEditSeed, GuiThickenOffsetPick,
    GuiThickenOffsetPreview, GuiThickenOffsetPreviewState, GuiThickenOffsetRequest,
};

pub(super) const PANEL_WINDOW_TITLE: &str = "Thicken/Offset";
pub(super) const EDIT_ERROR_TITLE: &str = "Edit Thicken";

#[derive(Clone, Debug, PartialEq)]
pub(super) struct ThickenPresetFields {
    pub(super) output: ThickenOutputMode,
    pub(super) distance_text: String,
    pub(super) direction: ThickenDirection,
    pub(super) boolean: ThickenBoolean,
    pub(super) automatic_face_chain: bool,
    pub(super) automatic_blending: bool,
}

pub(crate) struct ThickenOffsetDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) target_body: Option<Vec<u8>>,
    pub(super) faces: Vec<Vec<u8>>,
    pub(super) output: ThickenOutputMode,
    pub(super) distance_text: String,
    pub(super) direction: ThickenDirection,
    pub(super) boolean: ThickenBoolean,
    pub(super) automatic_face_chain: bool,
    pub(super) automatic_blending: bool,
    pub(super) allow_approximation: bool,
    pub(super) approximation_type: ThickenApproximationType,
    pub(super) approximation_tolerance: ThickenApproximationTolerance,
    pub(super) approximation_percent_text: String,
    preview_hidden: bool,
    pub(super) input_geometry_open: bool,
    pub(super) advanced_open: bool,
    presets: SessionPresets<ThickenPresetFields>,
    attempted: Option<GuiThickenOffsetRequest>,
    pub(super) submitted: Option<GuiThickenOffsetRequest>,
    pub(super) reopen_after_commit: bool,
    consumed_pick: Option<GuiThickenOffsetPick>,
    pub(super) edit_error: Option<String>,
    pub(super) edit_error_open: bool,
}

impl Default for ThickenOffsetDialog {
    fn default() -> Self {
        let mut presets = SessionPresets::default();
        presets.shown = true;
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            target_body: None,
            faces: Vec::new(),
            output: ThickenOutputMode::Solid,
            distance_text: "1 mm".to_string(),
            direction: ThickenDirection::Positive,
            boolean: ThickenBoolean::Join,
            automatic_face_chain: false,
            automatic_blending: false,
            allow_approximation: false,
            approximation_type: ThickenApproximationType::Mean,
            approximation_tolerance: ThickenApproximationTolerance::Optimized,
            approximation_percent_text: "0,0 %".to_string(),
            preview_hidden: false,
            input_geometry_open: true,
            advanced_open: true,
            presets,
            attempted: None,
            submitted: None,
            reopen_after_commit: false,
            consumed_pick: None,
            edit_error: None,
            edit_error_open: false,
        }
    }
}

impl crate::dockable_window::DockableWindow for ThickenOffsetDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    ThickenOffsetDialog,
    PANEL_WINDOW_TITLE
);

impl ThickenOffsetDialog {
    fn current_preset(&self) -> ThickenPresetFields {
        ThickenPresetFields {
            output: self.output,
            distance_text: self.distance_text.clone(),
            direction: self.direction,
            boolean: self.boolean,
            automatic_face_chain: self.automatic_face_chain,
            automatic_blending: self.automatic_blending,
        }
    }

    fn apply_preset(&mut self, preset: ThickenPresetFields) {
        self.output = preset.output;
        self.distance_text = preset.distance_text;
        self.direction = preset.direction;
        self.boolean = preset.boolean;
        self.automatic_face_chain = preset.automatic_face_chain;
        self.automatic_blending = preset.automatic_blending;
    }

    pub(super) fn parsed_distance_cm(&self) -> Option<f64> {
        let cm = parse_distance_cm(&self.distance_text)?;
        match self.output {
            ThickenOutputMode::Solid if cm > 0.0 => Some(cm),
            ThickenOutputMode::Surface if cm >= 0.0 => Some(cm),
            _ => None,
        }
    }

    pub(super) fn parsed_approximation_percent(&self) -> Option<f64> {
        let trimmed = self.approximation_percent_text.trim();
        let value = trimmed.parse::<f64>().ok()?;
        (value.is_finite() && value > 0.0 && value <= 100.0).then_some(value)
    }

    pub(super) fn approximation_valid(&self) -> bool {
        if !self.allow_approximation
            || self.approximation_tolerance != ThickenApproximationTolerance::Specified
        {
            return true;
        }
        self.parsed_approximation_percent().is_some()
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiThickenOffsetRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        let approx_pct = if self.allow_approximation
            && self.approximation_tolerance == ThickenApproximationTolerance::Specified
        {
            self.parsed_approximation_percent()
        } else {
            None
        };
        Some(GuiThickenOffsetRequest {
            document,
            generation,
            feature: self.editing,
            target_body: self.target_body.clone(),
            faces: self.faces.clone(),
            output: self.output,
            distance: self.parsed_distance_cm(),
            direction: self.direction,
            boolean: self.boolean,
            automatic_face_chain: self.automatic_face_chain,
            automatic_blending: self.automatic_blending,
            allow_approximation: self.allow_approximation,
            approximation_type: self.approximation_type,
            approximation_tolerance: self.approximation_tolerance,
            approximation_percent: approx_pct,
            approximation_valid: self.approximation_valid(),
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState) {
        let Some(pick) = &state.thicken_offset_pick else {
            return;
        };
        if self.consumed_pick.as_ref() == Some(pick) {
            return;
        }
        self.consumed_pick = Some(pick.clone());
        if self.target_body.as_ref() != Some(&pick.target_body) {
            self.target_body = Some(pick.target_body.clone());
            self.faces = pick.faces.clone();
            return;
        }
        for face in &pick.faces {
            if !self.faces.iter().any(|existing| existing == face) {
                self.faces.push(face.clone());
            }
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: crate::application::document_creation::workspaces::WorkspaceArea,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.sync_before_docking(state, actions);
        if self.document.is_none() {
            return;
        }
        self.consume_picks(state);
        let header_title = match self.output {
            ThickenOutputMode::Solid => "Thicken/Offset",
            ThickenOutputMode::Surface => "OffsetSrf",
        };
        let spec = crate::feature_properties::part_dialog::PartPanelSpec {
            title: header_title,
            window_title: PANEL_WINDOW_TITLE,
            adv_popup_id: "##thicken-adv",
            body_id: "##thicken-body",
            size: (280.0, 640.0, 480.0),
            min_body_h: 160.0,
            preset_key: "thicken-offset",
            default_label: "New Thicken Default",
            popup_title: "Thicken Preset",
        };
        let open = crate::feature_properties::part_dialog::run_part_preset_window(
            self,
            ui,
            state,
            (area, icons),
            &spec,
            actions,
        );
        if self.draw_edit_error_modal(ui) {
            self.close(actions);
            return;
        }
        if !open {
            self.close(actions);
        }
    }

    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        self.draw_input_geometry(ui, actions);
        ui.separator();
        self.draw_behavior_controls(ui, actions);
        ui.separator();
        self.draw_output_controls(ui, state);
        ui.separator();
        self.draw_advanced_properties(ui);
        if let Some(preview) = &state.thicken_offset_preview
            && let GuiThickenOffsetPreview::Failed(msg) = &preview.result
            && self.editing.is_none()
        {
            ui.spacing();
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_part_dialog_sync_and_preview! {
    ThickenOffsetDialog,
    shell_variant: ThickenOffset,
    action: GuiThickenOffsetAction,
    reopen_with_actions: |this: &mut ThickenOffsetDialog, state, actions| {
        this.open(state, None, actions);
    }
}

crate::feature_properties::part_dialog_macros::impl_part_edit_preset_wiring! {
    dialog: ThickenOffsetDialog,
    preset: ThickenPresetFields,
    shell_variant: ThickenOffset,
    action: GuiThickenOffsetAction,
    error: (edit_error, edit_error_open),
    apply_preset: |this, preset, actions| {
        this.apply_preset(preset);
        actions.push(GuiShellAction::ThickenOffset(
            GuiThickenOffsetAction::SetAutomaticFaceChain(this.automatic_face_chain),
        ));
    },
    draw_body: |this, ui, state, actions| this.draw_body(ui, state, actions)
}

pub(super) use crate::feature_properties::part_dialog::{format_mm_distance, parse_distance_cm};

pub(super) fn format_locale_percent(pct: f64) -> String {
    format!("{pct:.1} %").replace('.', ",")
}

crate::feature_properties::part_dialog_macros::impl_part_open!(
    ThickenOffsetDialog,
    with_actions,
    |this, state, edit, actions| {
        this.reopen_after_commit = false;
        this.preview_hidden = false;
        this.consumed_pick = state.thicken_offset_pick.clone();
        this.edit_error = None;
        this.edit_error_open = false;
        this.input_geometry_open = true;
        this.advanced_open = true;
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.thicken_offset_edits.get(&id))
        {
            this.presets.clear_selection();
            this.target_body = Some(seed.target_body.clone());
            this.faces = seed.faces.clone();
            this.output = seed.output;
            this.distance_text = format_mm_distance(seed.distance);
            this.direction = seed.direction;
            this.boolean = seed.boolean;
            this.automatic_face_chain = seed.automatic_face_chain;
            this.automatic_blending = seed.automatic_blending;
            this.allow_approximation = seed.allow_approximation;
            this.approximation_type = seed.approximation_type;
            this.approximation_tolerance = seed.approximation_tolerance;
            this.approximation_percent_text = match seed.approximation_percent {
                Some(pct) => format_locale_percent(pct),
                None => "0,0 %".to_string(),
            };
            actions.push(GuiShellAction::ThickenOffset(
                GuiThickenOffsetAction::SetAutomaticFaceChain(this.automatic_face_chain),
            ));
            return;
        }
        this.target_body = None;
        this.faces.clear();
        this.allow_approximation = false;
        this.approximation_type = ThickenApproximationType::Mean;
        this.approximation_tolerance = ThickenApproximationTolerance::Optimized;
        this.approximation_percent_text = "0,0 %".to_string();
        if let Some(saved) = this.presets.initial_fields() {
            this.apply_preset(saved);
        } else {
            this.output = ThickenOutputMode::Solid;
            this.distance_text = "1 mm".to_string();
            this.direction = ThickenDirection::Positive;
            this.boolean = ThickenBoolean::Join;
            this.automatic_face_chain = false;
            this.automatic_blending = false;
        }
        actions.push(GuiShellAction::ThickenOffset(
            GuiThickenOffsetAction::SetAutomaticFaceChain(this.automatic_face_chain),
        ));
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_and_approximation_validation_match_thicken_offset_rules() {
        let mut dialog = ThickenOffsetDialog {
            distance_text: "0".into(),
            ..Default::default()
        };
        assert!(dialog.parsed_distance_cm().is_none());
        dialog.output = ThickenOutputMode::Surface;
        assert_eq!(dialog.parsed_distance_cm(), Some(0.0));
        dialog.distance_text = "-1".into();
        assert!(dialog.parsed_distance_cm().is_none());
        dialog.distance_text = "5 mm".into();
        assert_eq!(dialog.parsed_distance_cm(), Some(0.5));

        dialog.allow_approximation = true;
        dialog.approximation_tolerance = ThickenApproximationTolerance::Specified;
        dialog.approximation_percent_text = format_locale_percent(1.0);
        assert_eq!(dialog.approximation_percent_text, "1,0 %");
        assert!(!dialog.approximation_valid());
        dialog.approximation_percent_text = "1".into();
        assert!(dialog.approximation_valid());
        assert_eq!(dialog.parsed_approximation_percent(), Some(1.0));
        dialog.allow_approximation = false;
        assert!(dialog.approximation_valid());
    }
}
