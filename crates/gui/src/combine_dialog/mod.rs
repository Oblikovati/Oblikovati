// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Modify Combine (Join, Cut, Intersect, Keep Toolbodies, #3918).
mod controls;
pub mod types;

use crate::declarative::view_models::feature::CombineOperation;
use crate::feature_properties::SessionPresets;
use crate::icons::GuiRibbonIcons;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiCombineAction, GuiCombineEditSeed, GuiCombinePick, GuiCombinePickMode, GuiCombinePreview,
    GuiCombinePreviewState, GuiCombineRequest,
};

pub(super) const EDIT_ERROR_TITLE: &str = "Edit Combine Feature";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CombinePresetFields {
    pub(super) operation: CombineOperation,
    pub(super) keep_toolbodies: bool,
}

pub(crate) struct CombineDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) base_body: Option<Vec<u8>>,
    pub(super) tool_bodies: Vec<Vec<u8>>,
    pub(super) operation: CombineOperation,
    pub(super) keep_toolbodies: bool,
    pub(super) pick_mode: GuiCombinePickMode,
    preview_hidden: bool,
    pub(super) input_geometry_open: bool,
    presets: SessionPresets<CombinePresetFields>,
    attempted: Option<GuiCombineRequest>,
    pub(super) submitted: Option<GuiCombineRequest>,
    pub(super) reopen_after_commit: bool,
    consumed_pick: Option<GuiCombinePick>,
    pub(super) edit_error: Option<String>,
    pub(super) edit_error_open: bool,
}

impl Default for CombineDialog {
    fn default() -> Self {
        let mut presets = SessionPresets::default();
        presets.shown = true;
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            base_body: None,
            tool_bodies: Vec::new(),
            operation: CombineOperation::Join,
            keep_toolbodies: false,
            pick_mode: GuiCombinePickMode::Base,
            preview_hidden: false,
            input_geometry_open: true,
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

impl crate::dockable_window::DockableWindow for CombineDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(CombineDialog, "Combine");

impl CombineDialog {
    fn current_preset(&self) -> CombinePresetFields {
        CombinePresetFields {
            operation: self.operation,
            keep_toolbodies: self.keep_toolbodies,
        }
    }

    fn apply_preset(&mut self, preset: CombinePresetFields) {
        self.operation = preset.operation;
        self.keep_toolbodies = preset.keep_toolbodies;
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiCombineRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiCombineRequest {
            document,
            generation,
            feature: self.editing,
            base_body: self.base_body.clone(),
            tool_bodies: self.tool_bodies.clone(),
            operation: self.operation,
            keep_toolbodies: self.keep_toolbodies,
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(pick) = &state.combine_pick else {
            return;
        };
        if self.consumed_pick.as_ref() == Some(pick) {
            return;
        }
        self.consumed_pick = Some(pick.clone());
        match self.pick_mode {
            GuiCombinePickMode::Base => {
                self.tool_bodies.retain(|body| body != &pick.body);
                let was_empty = self.base_body.is_none();
                self.base_body = Some(pick.body.clone());
                if was_empty {
                    self.pick_mode = GuiCombinePickMode::Toolbodies;
                    actions.push(GuiShellAction::Combine(GuiCombineAction::SetPickMode(
                        self.pick_mode,
                    )));
                }
            }
            GuiCombinePickMode::Toolbodies => {
                if self.base_body.as_ref() == Some(&pick.body) {
                    return;
                }
                if !self.tool_bodies.iter().any(|body| body == &pick.body) {
                    self.tool_bodies.push(pick.body.clone());
                }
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
        self.consume_picks(state, actions);
        let open = crate::feature_properties::part_dialog::run_standard_part_preset_window(
            self,
            ui,
            state,
            (area, icons),
            "Combine",
            "combine",
            (280.0, 520.0, 320.0),
            120.0,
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
        self.draw_output_controls(ui);
        if let Some(preview) = &state.combine_preview
            && let GuiCombinePreview::Failed(msg) = &preview.result
            && self.editing.is_none()
        {
            ui.spacing();
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_part_dialog_sync_and_preview! {
    CombineDialog,
    shell_variant: Combine,
    action: GuiCombineAction,
    reopen_with_actions: |this: &mut CombineDialog, state, _actions| this.open(state, None)
}

crate::feature_properties::part_dialog_macros::impl_part_edit_preset_wiring! {
    dialog: CombineDialog,
    preset: CombinePresetFields,
    shell_variant: Combine,
    action: GuiCombineAction,
    error: (edit_error, edit_error_open),
    apply_preset: |this, preset, _actions| this.apply_preset(preset),
    draw_body: |this, ui, state, actions| this.draw_body(ui, state, actions)
}

crate::feature_properties::part_dialog_macros::impl_part_open!(
    CombineDialog,
    |this, state, edit| {
        this.reopen_after_commit = false;
        this.preview_hidden = false;
        this.consumed_pick = state.combine_pick.clone();
        this.edit_error = None;
        this.edit_error_open = false;
        this.input_geometry_open = true;
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.combine_edits.get(&id))
        {
            this.presets.clear_selection();
            this.base_body = Some(seed.base_body.clone());
            this.tool_bodies = seed.tool_bodies.clone();
            this.operation = seed.operation;
            this.keep_toolbodies = seed.keep_toolbodies;
            this.pick_mode = GuiCombinePickMode::Toolbodies;
            return;
        }
        this.base_body = None;
        this.tool_bodies.clear();
        this.pick_mode = GuiCombinePickMode::Base;
        if let Some(saved) = this.presets.initial_fields() {
            this.apply_preset(saved);
        } else {
            this.operation = CombineOperation::Join;
            this.keep_toolbodies = false;
        }
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GuiAuthoringContext;

    #[test]
    fn combine_picks_advance_from_base_to_multiple_tools_and_clear_restores_mode() {
        let mut dialog = CombineDialog::default();
        let state = GuiCommandState {
            document: Some(1),
            document_generation: Some(2),
            authoring: GuiAuthoringContext::Part,
            ..Default::default()
        };
        dialog.open(&state, None);
        assert_eq!(dialog.pick_mode, GuiCombinePickMode::Base);
        let mut actions = Vec::new();
        let mut with_pick = state.clone();
        with_pick.combine_pick = Some(GuiCombinePick {
            document: 1,
            generation: 2,
            sequence: 1,
            body: vec![1, 2, 3],
        });
        dialog.consume_picks(&with_pick, &mut actions);
        assert_eq!(dialog.base_body, Some(vec![1, 2, 3]));
        assert_eq!(dialog.pick_mode, GuiCombinePickMode::Toolbodies);

        with_pick.combine_pick = Some(GuiCombinePick {
            document: 1,
            generation: 2,
            sequence: 2,
            body: vec![4, 5, 6],
        });
        dialog.consume_picks(&with_pick, &mut actions);
        with_pick.combine_pick = Some(GuiCombinePick {
            document: 1,
            generation: 2,
            sequence: 3,
            body: vec![7, 8, 9],
        });
        dialog.consume_picks(&with_pick, &mut actions);
        assert_eq!(dialog.tool_bodies.len(), 2);
    }
}
