// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Modify Delete Face (#3918).
mod controls;
pub mod types;

use crate::icons::GuiRibbonIcons;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiDeleteFaceAction, GuiDeleteFaceEditSeed, GuiDeleteFacePick, GuiDeleteFacePreview,
    GuiDeleteFacePreviewState, GuiDeleteFaceRequest,
};

pub(crate) struct DeleteFaceDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) body: Option<Vec<u8>>,
    pub(super) faces: Vec<Vec<u8>>,
    pub(super) heal_remaining_faces: bool,
    pub(super) select_lump_or_void: bool,
    pub(super) input_geometry_open: bool,
    pub(super) behavior_open: bool,
    preview_hidden: bool,
    presets_shown: bool,
    attempted: Option<GuiDeleteFaceRequest>,
    pub(super) submitted: Option<GuiDeleteFaceRequest>,
    consumed_pick_seq: u64,
    pub(super) failure_modal: Option<String>,
}

impl Default for DeleteFaceDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            body: None,
            faces: Vec::new(),
            heal_remaining_faces: false,
            select_lump_or_void: false,
            input_geometry_open: true,
            behavior_open: true,
            preview_hidden: false,
            presets_shown: false,
            attempted: None,
            submitted: None,
            consumed_pick_seq: 0,
            failure_modal: None,
        }
    }
}

impl crate::dockable_window::DockableWindow for DeleteFaceDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(DeleteFaceDialog, "Delete Face");

crate::feature_properties::part_dialog_macros::impl_part_simple_sync_and_preview! {
    DeleteFaceDialog,
    sync_fn: sync_before_docking,
    shell_variant: DeleteFace,
    action: GuiDeleteFaceAction
}

impl DeleteFaceDialog {
    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiDeleteFaceRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiDeleteFaceRequest {
            document,
            generation,
            feature: self.editing,
            body: self.body.clone(),
            faces: self.faces.clone(),
            heal_remaining_faces: self.heal_remaining_faces,
            select_lump_or_void: self.select_lump_or_void,
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState) {
        let Some(pick) = &state.delete_face_pick else {
            return;
        };
        if pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        if self.body.as_deref() != Some(pick.body.as_slice()) {
            self.body = Some(pick.body.clone());
            self.faces.clear();
        }
        if !self.faces.iter().any(|face| face == &pick.face) {
            self.faces.push(pick.face.clone());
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
        let (mut presets_shown, mut preview_hidden) = (self.presets_shown, self.preview_hidden);
        let open = crate::feature_properties::part_dialog::draw_part_properties_window::<Self>(
            ui,
            (area, icons),
            "Delete Face",
            "Delete Face",
            "##delete-face-adv",
            (280.0, 310.0, 240.0),
            &mut presets_shown,
            &mut preview_hidden,
            |ui| {
                self.draw_input_geometry(ui);
                ui.separator();
                self.draw_behavior(ui);
                self.refresh_preview(state, actions);
                ui.separator();
                self.draw_footer(ui, state, actions);
            },
        );
        self.presets_shown = presets_shown;
        self.preview_hidden = preview_hidden;
        self.draw_failure_modal(ui, actions);
        if !open {
            self.close(actions);
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    DeleteFaceDialog,
    GuiShellAction::DeleteFace(GuiDeleteFaceAction::Clear),
    |this| {
        this.editing = None;
        this.body = None;
        this.faces.clear();
        this.attempted = None;
        this.submitted = None;
        this.failure_modal = None;
    }
);

crate::feature_properties::part_dialog_macros::impl_part_open!(
    DeleteFaceDialog,
    |this, state, edit| {
        this.preview_hidden = false;
        this.failure_modal = None;
        this.input_geometry_open = true;
        this.behavior_open = true;
        this.consumed_pick_seq = state.delete_face_pick.as_ref().map_or(0, |p| p.sequence);
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.delete_face_edits.get(&id))
        {
            this.body = Some(seed.body.clone());
            this.faces = seed.faces.clone();
            this.heal_remaining_faces = seed.heal_remaining_faces;
            this.select_lump_or_void = seed.select_lump_or_void;
            return;
        }
        this.body = None;
        this.faces.clear();
        this.heal_remaining_faces = false;
        this.select_lump_or_void = false;
    }
);
