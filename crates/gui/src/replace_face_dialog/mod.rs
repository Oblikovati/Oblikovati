// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Surface Replace Face (#3918).
mod controls;
pub mod types;

use crate::declarative::view_models::feature::ReplaceFaceTarget;
use crate::{GuiCommandState, GuiShellAction};
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiReplaceFaceAction, GuiReplaceFaceEditSeed, GuiReplaceFacePick, GuiReplaceFacePickMode,
    GuiReplaceFacePreview, GuiReplaceFacePreviewState, GuiReplaceFaceRequest,
};

pub(crate) struct ReplaceFaceDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) body: Option<Vec<u8>>,
    pub(super) existing_faces: Vec<Vec<u8>>,
    pub(super) new_faces: Vec<ReplaceFaceTarget>,
    pub(super) automatic_face_chain: bool,
    pub(super) pick_mode: GuiReplaceFacePickMode,
    pub(super) input_geometry_open: bool,
    preview_hidden: bool,
    presets_shown: bool,
    attempted: Option<GuiReplaceFaceRequest>,
    pub(super) submitted: Option<GuiReplaceFaceRequest>,
    consumed_pick_seq: u64,
    pub(super) failure_modal: Option<String>,
    pub(super) failure_modal_open: bool,
}

impl Default for ReplaceFaceDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            body: None,
            existing_faces: Vec::new(),
            new_faces: Vec::new(),
            automatic_face_chain: false,
            pick_mode: GuiReplaceFacePickMode::ExistingFaces,
            input_geometry_open: true,
            preview_hidden: false,
            presets_shown: false,
            attempted: None,
            submitted: None,
            consumed_pick_seq: 0,
            failure_modal: None,
            failure_modal_open: false,
        }
    }
}

impl crate::dockable_window::DockableWindow for ReplaceFaceDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    ReplaceFaceDialog,
    "Replace Face"
);

crate::feature_properties::part_dialog_macros::impl_part_simple_sync_and_preview! {
    ReplaceFaceDialog,
    sync_fn: synchronize,
    shell_variant: ReplaceFace,
    action: GuiReplaceFaceAction
}

impl ReplaceFaceDialog {
    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiReplaceFaceRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiReplaceFaceRequest {
            document,
            generation,
            feature: self.editing,
            body: self.body.clone(),
            existing_faces: self.existing_faces.clone(),
            new_faces: self.new_faces.clone(),
            automatic_face_chain: self.automatic_face_chain,
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(pick) = &state.replace_face_pick else {
            return;
        };
        if pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        let route_to_new = self.pick_mode == GuiReplaceFacePickMode::NewFaces
            || (pick.is_surface && !self.existing_faces.is_empty());
        if route_to_new {
            if self.pick_mode != GuiReplaceFacePickMode::NewFaces {
                self.pick_mode = GuiReplaceFacePickMode::NewFaces;
                actions.push(GuiShellAction::ReplaceFace(
                    GuiReplaceFaceAction::SetPickMode(self.pick_mode),
                ));
            }
            for face in &pick.faces {
                let target = ReplaceFaceTarget {
                    body: pick.body.clone(),
                    face: face.clone(),
                };
                if !self.new_faces.iter().any(|item| item.face == target.face)
                    && !self.existing_faces.iter().any(|item| item == &target.face)
                {
                    self.new_faces.push(target);
                }
            }
            return;
        }
        if self.body.as_deref() != Some(pick.body.as_slice()) {
            self.body = Some(pick.body.clone());
            self.existing_faces.clear();
        }
        for face in &pick.faces {
            if !self.existing_faces.iter().any(|item| item == face) {
                self.existing_faces.push(face.clone());
            }
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    ReplaceFaceDialog,
    GuiShellAction::ReplaceFace(GuiReplaceFaceAction::Clear),
    |this| {
        this.editing = None;
        this.body = None;
        this.existing_faces.clear();
        this.new_faces.clear();
        this.automatic_face_chain = false;
        this.pick_mode = GuiReplaceFacePickMode::ExistingFaces;
        this.attempted = None;
        this.submitted = None;
        this.failure_modal = None;
        this.failure_modal_open = false;
    }
);

crate::feature_properties::part_dialog_macros::impl_part_panel!(
    ReplaceFaceDialog,
    sync: synchronize,
    |this, ui, state, ctx, actions| {
        let (area, icons) = ctx;
        this.consume_picks(state, actions);
        let (mut presets_shown, mut preview_hidden) = (this.presets_shown, this.preview_hidden);
        let open = crate::feature_properties::part_dialog::draw_part_properties_window::<ReplaceFaceDialog>(
            ui,
            (area, icons),
            "Replace Face",
            "Replace Face",
            "##replace-face-adv",
            (280.0, 310.0, 240.0),
            &mut presets_shown,
            &mut preview_hidden,
            |ui| {
                this.draw_input_geometry(ui, actions);
                this.refresh_preview(state, actions);
                ui.separator();
                this.draw_footer(ui, state, actions);
            },
        );
        this.presets_shown = presets_shown;
        this.preview_hidden = preview_hidden;
        this.draw_failure_modal(ui, actions);
        if !open {
            this.close(actions);
        }
    }
);

crate::feature_properties::part_dialog_macros::impl_part_open!(
    ReplaceFaceDialog,
    with_actions,
    |this, state, edit, actions| {
        this.preview_hidden = false;
        this.failure_modal = None;
        this.failure_modal_open = false;
        this.input_geometry_open = true;
        this.pick_mode = GuiReplaceFacePickMode::ExistingFaces;
        this.consumed_pick_seq = state.replace_face_pick.as_ref().map_or(0, |p| p.sequence);
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.replace_face_edits.get(&id))
        {
            this.body = Some(seed.body.clone());
            this.existing_faces = seed.existing_faces.clone();
            this.new_faces = seed.new_faces.clone();
            this.automatic_face_chain = seed.automatic_face_chain;
        } else {
            this.body = None;
            this.existing_faces.clear();
            this.new_faces.clear();
            this.automatic_face_chain = false;
        }
        actions.push(GuiShellAction::ReplaceFace(GuiReplaceFaceAction::Open));
        actions.push(GuiShellAction::ReplaceFace(
            GuiReplaceFaceAction::SetPickMode(this.pick_mode),
        ));
        actions.push(GuiShellAction::ReplaceFace(
            GuiReplaceFaceAction::SetAutomaticFaceChain(this.automatic_face_chain),
        ));
    }
);
