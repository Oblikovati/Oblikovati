// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Modify Finish (#3918).
mod catalog;
mod controls;
pub mod types;

use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiFinishAction, GuiFinishEditSeed, GuiFinishPick, GuiFinishPreview, GuiFinishPreviewState,
    GuiFinishRequest, GuiFinishSelectionMode, GuiFinishType,
};

pub(crate) struct FinishDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) body: Option<Vec<u8>>,
    pub(super) included_faces: Vec<Vec<u8>>,
    pub(super) excluded_faces: Vec<Vec<u8>>,
    pub(super) selection_mode: GuiFinishSelectionMode,
    pub(super) finish_type: GuiFinishType,
    pub(super) process: String,
    pub(super) appearance: String,
    pub(super) thickness: String,
    pub(super) hardness: String,
    pub(super) depth: String,
    pub(super) description: String,
    pub(super) short_description: String,
    pub(super) comment: String,
    pub(super) export_all_parameters: bool,
    pub(super) last_area_mm2: f64,
    pub(super) input_geometry_open: bool,
    pub(super) behavior_open: bool,
    pub(super) advanced_open: bool,
    preview_hidden: bool,
    presets_shown: bool,
    attempted: Option<GuiFinishRequest>,
    pub(super) submitted: Option<GuiFinishRequest>,
    consumed_pick_seq: u64,
}

impl Default for FinishDialog {
    fn default() -> Self {
        let preset = catalog::default_preset(GuiFinishType::Appearance);
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            body: None,
            included_faces: Vec::new(),
            excluded_faces: Vec::new(),
            selection_mode: GuiFinishSelectionMode::Include,
            finish_type: GuiFinishType::Appearance,
            process: preset.process.to_owned(),
            appearance: preset.appearance.to_owned(),
            thickness: preset.thickness.to_owned(),
            hardness: preset.hardness.to_owned(),
            depth: preset.depth.to_owned(),
            description: preset.description.to_owned(),
            short_description: preset.short_description.to_owned(),
            comment: String::new(),
            export_all_parameters: false,
            last_area_mm2: 0.0,
            input_geometry_open: true,
            behavior_open: true,
            advanced_open: true,
            preview_hidden: false,
            presets_shown: false,
            attempted: None,
            submitted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl crate::dockable_window::DockableWindow for FinishDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(FinishDialog, "Finish");

crate::feature_properties::part_dialog_macros::impl_part_refresh_preview!(
    FinishDialog,
    Finish,
    GuiFinishAction
);

impl FinishDialog {
    fn apply_preset(&mut self, preset: &catalog::FinishPreset) {
        self.process = preset.process.to_owned();
        self.appearance = preset.appearance.to_owned();
        self.thickness = preset.thickness.to_owned();
        self.hardness = preset.hardness.to_owned();
        self.depth = preset.depth.to_owned();
        self.description = preset.description.to_owned();
        self.short_description = preset.short_description.to_owned();
    }

    pub(super) fn select_finish_type(&mut self, kind: GuiFinishType) {
        self.finish_type = kind;
        let preset = catalog::default_preset(kind);
        self.apply_preset(preset);
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let valid_context = state.authoring == GuiAuthoringContext::Part
            || (state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
                && !state.active_express());
        if self.document.is_some() && (self.document != state.document || !valid_context) {
            self.close(actions);
            return;
        }
        if let Some(submitted) = &self.submitted
            && state.document_generation != Some(submitted.generation)
        {
            self.close(actions);
        }
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiFinishRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiFinishRequest {
            document,
            generation,
            feature: self.editing,
            body: self.body.clone(),
            included_faces: self.included_faces.clone(),
            excluded_faces: self.excluded_faces.clone(),
            finish_type: self.finish_type,
            process: self.process.clone(),
            appearance: self.appearance.clone(),
            thickness: self.thickness.clone(),
            hardness: self.hardness.clone(),
            depth: self.depth.clone(),
            description: self.description.clone(),
            short_description: self.short_description.clone(),
            comment: self.comment.clone(),
            export_all_parameters: self.export_all_parameters,
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState) {
        let Some(pick) = &state.finish_pick else {
            return;
        };
        if pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        match self.selection_mode {
            GuiFinishSelectionMode::Include => {
                if self.body.as_deref() != Some(pick.body.as_slice()) {
                    self.body = Some(pick.body.clone());
                    self.included_faces.clear();
                    self.excluded_faces.clear();
                }
                self.excluded_faces.retain(|face| face != &pick.face);
                if !self.included_faces.iter().any(|face| face == &pick.face) {
                    self.included_faces.push(pick.face.clone());
                }
            }
            GuiFinishSelectionMode::Exclude => {
                // Reject excluding a face if it is not among a multi-face included set
                // (e.g. clicking the sole included face leaves Exclude at "Select Faces").
                let effective_after = self
                    .included_faces
                    .iter()
                    .filter(|face| {
                        *face != &pick.face && !self.excluded_faces.iter().any(|ex| ex == *face)
                    })
                    .count();
                let is_included = self.included_faces.iter().any(|face| face == &pick.face);
                if is_included
                    && effective_after >= 1
                    && !self.excluded_faces.iter().any(|face| face == &pick.face)
                {
                    self.excluded_faces.push(pick.face.clone());
                }
            }
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    FinishDialog,
    GuiShellAction::Finish(GuiFinishAction::Clear),
    |this| {
        this.editing = None;
        this.body = None;
        this.included_faces.clear();
        this.excluded_faces.clear();
        this.attempted = None;
        this.submitted = None;
        this.last_area_mm2 = 0.0;
    }
);

crate::feature_properties::part_dialog_macros::impl_part_panel!(
    FinishDialog,
    sync: synchronize,
    |this, ui, state, ctx, actions| {
        let (area, icons) = ctx;
        this.consume_picks(state);
        if let Some(preview) = &state.finish_preview
            && let GuiFinishPreview::Ready { area_mm2 } = preview.result
        {
            this.last_area_mm2 = area_mm2;
        }
        let title = this
            .editing
            .and_then(|id| {
                state.browser.as_ref().and_then(|b| {
                    b.features
                        .iter()
                        .find(|f| f.id == id)
                        .map(|f| f.name.as_str())
                })
            })
            .unwrap_or("Finish");
        let (mut presets_shown, mut preview_hidden) = (this.presets_shown, this.preview_hidden);
        let open = crate::feature_properties::part_dialog::draw_part_properties_window::<FinishDialog>(
            ui,
            (area, icons),
            "Finish",
            title,
            "##finish-adv",
            (280.0, 580.0, 320.0),
            &mut presets_shown,
            &mut preview_hidden,
            |ui| {
                this.draw_input_geometry(ui, state);
                ui.separator();
                this.draw_behavior(ui);
                ui.separator();
                this.draw_advanced_properties(ui);
                this.refresh_preview(state, actions);
                ui.separator();
                this.draw_footer(ui, state, actions);
            },
        );
        this.presets_shown = presets_shown;
        this.preview_hidden = preview_hidden;
        if !open {
            this.close(actions);
        }
    }
);

crate::feature_properties::part_dialog_macros::impl_part_open!(
    FinishDialog,
    with_actions,
    |this, state, edit, actions| {
        this.preview_hidden = false;
        this.selection_mode = GuiFinishSelectionMode::Include;
        this.input_geometry_open = true;
        this.behavior_open = true;
        this.advanced_open = true;
        this.consumed_pick_seq = state.finish_pick.as_ref().map_or(0, |p| p.sequence);
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.finish_edits.get(&id))
        {
            this.body = seed.body.clone();
            this.included_faces = seed.included_faces.clone();
            this.excluded_faces = seed.excluded_faces.clone();
            this.finish_type = seed.finish_type;
            this.process = seed.process.clone();
            this.appearance = seed.appearance.clone();
            this.thickness = seed.thickness.clone();
            this.hardness = seed.hardness.clone();
            this.depth = seed.depth.clone();
            this.description = seed.description.clone();
            this.short_description = seed.short_description.clone();
            this.comment = seed.comment.clone();
            this.export_all_parameters = seed.export_all_parameters;
            this.last_area_mm2 = seed.area_mm2;
            actions.push(GuiShellAction::Finish(GuiFinishAction::OpenEdit(id)));
            return;
        }
        this.body = None;
        this.included_faces.clear();
        this.excluded_faces.clear();
        this.comment.clear();
        this.export_all_parameters = false;
        this.last_area_mm2 = 0.0;
        this.select_finish_type(GuiFinishType::Appearance);
        if this.document.is_some() {
            actions.push(GuiShellAction::Finish(GuiFinishAction::Open));
        }
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::{types::DOCUMENT_ASSEMBLY, wire::DocumentInfo};

    fn assembly_state(document: u64, express: bool) -> GuiCommandState {
        GuiCommandState {
            document: Some(document),
            document_type: Some(DOCUMENT_ASSEMBLY),
            authoring: GuiAuthoringContext::OtherDocument,
            documents: vec![DocumentInfo {
                id: document,
                name: "Assembly1.oad".into(),
                express,
                ..DocumentInfo::default()
            }],
            ..GuiCommandState::default()
        }
    }

    #[test]
    fn finish_dialog_stays_open_for_full_assembly_and_closes_for_express() {
        let mut dialog = FinishDialog::default();
        let mut actions = Vec::new();
        let full = assembly_state(7, false);
        dialog.open(&full, None, &mut actions);
        assert_eq!(dialog.document, Some(7));
        assert_eq!(actions, vec![GuiShellAction::Finish(GuiFinishAction::Open)]);

        actions.clear();
        dialog.synchronize(&full, &mut actions);
        assert_eq!(dialog.document, Some(7));
        assert!(actions.is_empty());

        let express = assembly_state(7, true);
        dialog.synchronize(&express, &mut actions);
        assert_eq!(dialog.document, None);
        assert_eq!(
            actions,
            vec![GuiShellAction::Finish(GuiFinishAction::Clear)]
        );
    }
}
