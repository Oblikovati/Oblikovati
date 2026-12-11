// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Modify Thread (#3918).
mod catalog;
mod controls;
mod modals;
pub mod types;

use crate::declarative::view_models::feature::{ThreadHandedness, ThreadSpecification};
use crate::{GuiCommandState, GuiShellAction};
use catalog::{default_for_face, validate_fields};
use imgui::Ui;
use modals::{ThreadModalOutcome, ThreadModals};
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiThreadAction, GuiThreadEditSeed, GuiThreadPick, GuiThreadPreview, GuiThreadPreviewState,
    GuiThreadRequest,
};

pub(crate) struct ThreadDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    editing: Option<FeatureId>,
    body: Option<Vec<u8>>,
    pub(super) face: Option<Vec<u8>>,
    pub(super) full_depth: bool,
    pub(super) measured_depth_mm: f64,
    pub(super) depth: String,
    pub(super) offset: String,
    pub(super) display_in_model: bool,
    pub(super) spec: ThreadSpecification,
    pub(super) face_conical: bool,
    pub(super) face_internal: bool,
    preview_hidden: bool,
    presets_shown: bool,
    attempted: Option<GuiThreadRequest>,
    pub(super) submitted: Option<GuiThreadRequest>,
    pub(super) reopen_after_commit: bool,
    consumed_pick: Option<GuiThreadPick>,
    modals: ThreadModals,
}

impl Default for ThreadDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            body: None,
            face: None,
            full_depth: false,
            measured_depth_mm: 10.0,
            depth: "10 mm".into(),
            offset: "0 mm".into(),
            display_in_model: true,
            spec: ThreadSpecification {
                thread_type: "ANSI Metric M Profile".into(),
                size: "9".into(),
                designation: "M9x1.25".into(),
                class: "6H".into(),
                handedness: ThreadHandedness::RightHand,
            },
            face_conical: false,
            face_internal: true,
            preview_hidden: false,
            presets_shown: false,
            attempted: None,
            submitted: None,
            reopen_after_commit: false,
            consumed_pick: None,
            modals: ThreadModals::default(),
        }
    }
}

impl crate::dockable_window::DockableWindow for ThreadDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(ThreadDialog, "Thread");

impl ThreadDialog {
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
        self.consumed_pick = state.thread_pick.clone();
        if edit.is_none() && !state.has_threadable_faces {
            self.document = None;
            self.editing = None;
            self.dock.set_open(false);
            self.modals.show_no_faces();
            return;
        }
        self.document = state.document;
        self.editing = edit;
        self.dock.set_open(self.document.is_some());
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.thread_edits.get(&id))
        {
            self.body = Some(seed.body.clone());
            self.face = Some(seed.face.clone());
            self.full_depth = seed.full_depth;
            self.measured_depth_mm = seed.measured_depth_mm;
            self.depth = seed.depth.clone();
            self.offset = seed.offset.clone();
            self.display_in_model = seed.display_in_model;
            self.spec = seed.spec.clone();
            self.face_conical = seed.face_conical;
            self.face_internal = seed.face_internal;
            actions.push(GuiShellAction::Thread(GuiThreadAction::OpenEdit(id)));
            return;
        }
        self.body = None;
        self.face = None;
        self.full_depth = false;
        self.measured_depth_mm = 10.0;
        self.depth = "10 mm".into();
        self.offset = "0 mm".into();
        self.display_in_model = true;
        self.face_conical = false;
        self.face_internal = true;
        actions.push(GuiShellAction::Thread(GuiThreadAction::Open));
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiThreadRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiThreadRequest {
            document,
            generation,
            feature: self.editing,
            body: self.body.clone(),
            face: self.face.clone(),
            full_depth: self.full_depth,
            depth: self.depth.clone(),
            offset: self.offset.clone(),
            display_in_model: self.display_in_model,
            spec: self.spec.clone(),
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        if self.editing.is_some() {
            return;
        }
        if let Some(pick) = &state.thread_pick
            && self.consumed_pick.as_ref() != Some(pick)
        {
            self.consumed_pick = Some(pick.clone());
            self.body = Some(pick.body.clone());
            self.face = Some(pick.face.clone());
            self.measured_depth_mm = pick.full_depth_mm;
            self.face_conical = pick.conical;
            self.face_internal = pick.internal;
            self.full_depth = false;
            self.offset = "0 mm".into();
            let (spec, depth) = default_for_face(
                pick.diameter_mm,
                pick.full_depth_mm,
                pick.conical,
                pick.internal,
            );
            self.spec = spec;
            self.depth = depth;
        }
    }

    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState) -> bool {
        let local_error = validate_fields(self.full_depth, &self.depth, &self.offset);
        if let Some(error) = local_error {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {error}"));
        } else if let Some(preview) = &state.thread_preview
            && let GuiThreadPreview::Failed(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
        let enter_commit = self.draw_location_section(ui, local_error);
        self.draw_specification_section(ui);
        enter_commit
    }
}

crate::feature_properties::part_dialog_macros::impl_modal_part_panel! {
    dialog: ThreadDialog,
    title: "Thread",
    adv_id: "##thread-adv",
    body_id: "##thread-body",
    size: (280.0, 560.0, 340.0),
    close_outcome: ThreadModalOutcome::CloseThread,
    consume_pick: |this, state| this.consume_pick(state),
    draw_body: |this, ui, state, _actions| this.draw_body(ui, state),
    draw_footer: |this, ui, state, enter_commit, popup_active, actions| {
        this.draw_footer_controls(ui, state, enter_commit, popup_active, actions);
    }
}

crate::feature_properties::part_dialog_macros::impl_part_simple_sync_and_preview! {
    ThreadDialog,
    sync_fn: synchronize,
    shell_variant: Thread,
    action: GuiThreadAction,
    reopen_with_actions: |this: &mut ThreadDialog, state, actions| this.open(state, None, actions)
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    ThreadDialog,
    GuiShellAction::Thread(GuiThreadAction::Clear),
    |this| {
        this.editing = None;
        this.attempted = None;
        this.submitted = None;
        this.reopen_after_commit = false;
        this.modals.reset();
    }
);
