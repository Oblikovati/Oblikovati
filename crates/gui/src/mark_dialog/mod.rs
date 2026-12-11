// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Modify Mark (#3918).
mod controls;
mod modals;
pub mod types;

use crate::declarative::view_models::feature::{MarkDirection, MarkMethod};
use crate::{GuiCommandState, GuiShellAction};
use modals::{MarkModalOutcome, MarkModals};
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiMarkAction, GuiMarkEditSeed, GuiMarkEligibility, GuiMarkFacePick, GuiMarkGeometrySet,
    GuiMarkPreview, GuiMarkPreviewState, GuiMarkRequest, GuiMarkSketchPick,
};

pub(crate) struct MarkDialog {
    dock: crate::dockable_lifecycle::DockableState,
    pub(super) document: Option<u64>,
    editing: Option<FeatureId>,
    body: Option<Vec<u8>>,
    pub(super) geometry_sets: Vec<GuiMarkGeometrySet>,
    pub(super) active_set: usize,
    pub(super) method: MarkMethod,
    pub(super) seed_face: Option<Vec<u8>>,
    pub(super) faces: Vec<Vec<u8>>,
    pub(super) automatic_face_chain: bool,
    pub(super) direction: MarkDirection,
    preview_hidden: bool,
    presets_shown: bool,
    attempted: Option<GuiMarkRequest>,
    pub(super) submitted: Option<GuiMarkRequest>,
    pub(super) reopen_after_commit: bool,
    consumed_face_pick: Option<GuiMarkFacePick>,
    consumed_sketch_pick: Option<GuiMarkSketchPick>,
    pub(in crate::mark_dialog) modals: MarkModals,
}

impl Default for MarkDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            body: None,
            geometry_sets: vec![GuiMarkGeometrySet::default()],
            active_set: 0,
            method: MarkMethod::ProjectToClosestFace,
            seed_face: None,
            faces: Vec::new(),
            automatic_face_chain: false,
            direction: MarkDirection::Positive,
            preview_hidden: false,
            presets_shown: false,
            attempted: None,
            submitted: None,
            reopen_after_commit: false,
            consumed_face_pick: None,
            consumed_sketch_pick: None,
            modals: MarkModals::default(),
        }
    }
}

impl crate::dockable_window::DockableWindow for MarkDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(MarkDialog, "Mark");

impl MarkDialog {
    pub(crate) fn open(
        &mut self,
        state: &GuiCommandState,
        edit: Option<FeatureId>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.modals.reset();
        self.attempted = None;
        self.submitted = None;
        self.reopen_after_commit = false;
        self.preview_hidden = false;
        self.consumed_face_pick = state.mark_face_pick.clone();
        self.consumed_sketch_pick = state.mark_sketch_pick.clone();
        if edit.is_none() {
            match state.mark_eligibility {
                GuiMarkEligibility::MultipleSolidBodies => {
                    self.document = None;
                    self.editing = None;
                    self.dock.set_open(false);
                    self.modals.show_multi_body();
                    return;
                }
                GuiMarkEligibility::NoVolume => {
                    self.document = None;
                    self.editing = None;
                    self.dock.set_open(false);
                    self.modals.show_no_volume();
                    return;
                }
                GuiMarkEligibility::Eligible => {}
            }
        }
        self.document = state.document;
        self.editing = edit;
        self.dock.set_open(self.document.is_some());
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.mark_edits.get(&id))
        {
            self.body = Some(seed.body.clone());
            self.geometry_sets = if seed.geometry_sets.is_empty() {
                vec![GuiMarkGeometrySet::default()]
            } else {
                seed.geometry_sets.clone()
            };
            self.active_set = 0;
            self.method = seed.method;
            self.seed_face = seed.faces.first().cloned();
            self.faces = seed.faces.clone();
            self.automatic_face_chain = seed.automatic_face_chain;
            self.direction = seed.direction;
            actions.push(GuiShellAction::Mark(GuiMarkAction::OpenEdit(id)));
            return;
        }
        self.body = None;
        self.geometry_sets = vec![GuiMarkGeometrySet::default()];
        self.active_set = 0;
        self.method = MarkMethod::ProjectToClosestFace;
        self.seed_face = None;
        self.faces.clear();
        self.automatic_face_chain = false;
        self.direction = MarkDirection::Positive;
        actions.push(GuiShellAction::Mark(GuiMarkAction::Open));
    }

    pub(super) fn has_any_geometry(&self) -> bool {
        self.geometry_sets
            .iter()
            .any(|set| set.sketch.is_some() && !set.curves.is_empty())
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiMarkRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiMarkRequest {
            document,
            generation,
            feature: self.editing,
            body: self.body.clone(),
            geometry_sets: self.geometry_sets.clone(),
            method: self.method,
            faces: self.faces.clone(),
            automatic_face_chain: self.automatic_face_chain,
            direction: self.direction,
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState) {
        if let Some(pick) = &state.mark_face_pick
            && self.consumed_face_pick.as_ref() != Some(pick)
        {
            self.consumed_face_pick = Some(pick.clone());
            self.body = Some(pick.body.clone());
            self.seed_face = Some(pick.seed_face.clone());
            self.faces = pick.faces.clone();
            self.automatic_face_chain = pick.automatic_face_chain;
        }
        if let Some(pick) = &state.mark_sketch_pick
            && self.consumed_sketch_pick.as_ref() != Some(pick)
        {
            self.consumed_sketch_pick = Some(pick.clone());
            if let Some(set) = self.geometry_sets.get_mut(self.active_set) {
                set.sketch = Some(pick.sketch);
                set.curves = pick.curves.clone();
            }
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_modal_part_panel! {
    dialog: MarkDialog,
    title: "Mark",
    adv_id: "##mark-adv",
    body_id: "##mark-body",
    size: (280.0, 560.0, 320.0),
    close_outcome: MarkModalOutcome::CloseMark,
    consume_pick: |this, state| this.consume_picks(state),
    draw_body: |this, ui, state, actions| {
        if let Some(preview) = &state.mark_preview
            && let GuiMarkPreview::Failed(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
        this.draw_selection_sets_section(ui);
        this.draw_behavior_section(ui, state, actions);
    },
    draw_footer: |this, ui, state, _out, popup_active, actions| {
        this.draw_footer_controls(ui, state, popup_active, actions);
    }
}

crate::feature_properties::part_dialog_macros::impl_part_simple_sync_and_preview! {
    MarkDialog,
    sync_fn: synchronize,
    shell_variant: Mark,
    action: GuiMarkAction,
    reopen_with_actions: |this: &mut MarkDialog, state, actions| this.open(state, None, actions)
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    MarkDialog,
    GuiShellAction::Mark(GuiMarkAction::Clear),
    |this| {
        this.editing = None;
        this.attempted = None;
        this.submitted = None;
        this.reopen_after_commit = false;
        this.modals.reset();
    }
);
