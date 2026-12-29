// SPDX-License-Identifier: GPL-2.0-only
//! UI state, submenus, and modal dialogs for Part Design View & Model State representations (#4429).

use super::browser_view_options::AnnotationScaleDialog;
use super::model_state_table_dialog::{ModelStateTableDraft, ModelStateTableStore};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::modal_frame::ModalFrame;
use crate::declarative::view_models::part_views::{
    GuiModelStateMember, GuiModelStateMembers, GuiPartDesignView,
};
use crate::{GuiBrowserChoice, GuiShellAction};
use imgui::{Key, Ui};

pub(super) const DIALOG_BUTTON: [f32; 2] = [80., 0.];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RepresentationKind {
    PartView,
    ModelState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InlineRename {
    pub kind: RepresentationKind,
    pub id: u64,
    pub original: String,
    pub buffer: String,
    pub focus_next: bool,
    pub settle_frames: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PendingNewState {
    pub existing_ids: Vec<u64>,
    pub activate: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DuplicateNamePrompt {
    pub kind: RepresentationKind,
    pub id: u64,
    pub original: String,
    pub attempted: String,
    pub is_new: bool,
}

/// Browser-owned transient state for design views and model states.
#[derive(Debug, Default)]
pub(crate) struct RepresentationUiState {
    pub document: Option<u64>,
    pub rename_buffer: String,
    pub selected_view: Option<u64>,
    pub selected_state: Option<u64>,
    pub inline_rename: Option<InlineRename>,
    pub pending_new_view_ids: Option<Vec<u64>>,
    pub pending_new_state: Option<PendingNewState>,
    pub duplicate_prompt: Option<DuplicateNamePrompt>,
    pub annotation_scale_dialog: Option<AnnotationScaleDialog>,
    pub model_state_expansion: Option<bool>,
    pub edit_scope_all: bool,
    pub table_store: ModelStateTableStore,
    pub table_dialog: Option<ModelStateTableDraft>,
}

impl RepresentationUiState {
    pub(crate) fn sync_document(&mut self, document: Option<u64>, suspended: bool) {
        if suspended || self.document != document {
            *self = Self {
                document,
                ..Default::default()
            };
        }
    }

    pub(crate) fn wants_text(&self) -> bool {
        self.inline_rename.is_some()
            || self.annotation_scale_dialog.is_some()
            || self.table_dialog.is_some()
            || self.selected_view.is_some()
            || self.selected_state.is_some()
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.inline_rename
            .as_ref()
            .is_some_and(|r| r.focus_next || r.settle_frames > 0)
            || self.pending_new_view_ids.is_some()
            || self.pending_new_state.is_some()
            || self.duplicate_prompt.is_some()
            || self.annotation_scale_dialog.is_some()
            || self.table_dialog.is_some()
            || self.model_state_expansion.is_some()
    }

    pub(crate) fn open_model_state_table(&mut self, states: &GuiModelStateMembers) {
        self.table_dialog = Some(ModelStateTableDraft::open_from(&self.table_store, states));
    }

    pub(crate) fn start_inline_rename(
        &mut self,
        kind: RepresentationKind,
        id: u64,
        current_name: &str,
    ) {
        let mut buffer = String::with_capacity(128);
        buffer.push_str(current_name);
        self.inline_rename = Some(InlineRename {
            kind,
            id,
            original: current_name.to_owned(),
            buffer,
            focus_next: true,
            settle_frames: 2,
        });
    }

    pub(crate) fn resolve_pending_view(&mut self, views: &[GuiPartDesignView]) {
        let Some(existing) = self.pending_new_view_ids.as_ref() else {
            return;
        };
        if let Some(created) = views.iter().find(|v| !existing.contains(&v.id)) {
            let (id, name) = (created.id, created.name.clone());
            self.pending_new_view_ids = None;
            self.selected_view = Some(id);
            self.start_inline_rename(RepresentationKind::PartView, id, &name);
        }
    }

    pub(crate) fn prompt_duplicate(
        &mut self,
        kind: RepresentationKind,
        id: u64,
        original: String,
        attempted: String,
    ) {
        self.duplicate_prompt = Some(DuplicateNamePrompt {
            kind,
            id,
            original,
            attempted,
            is_new: true,
        });
    }

    pub(crate) fn resolve_pending_state(
        &mut self,
        doc: u64,
        members: &[GuiModelStateMember],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some((id, name, activate)) = self.take_created_state(members) else {
            return;
        };
        self.selected_state = Some(id);
        if activate {
            actions.push(choice_action(doc, GuiBrowserChoice::ActivateModelState(id)));
        }
        self.start_inline_rename(RepresentationKind::ModelState, id, &name);
    }

    fn take_created_state(
        &mut self,
        members: &[GuiModelStateMember],
    ) -> Option<(u64, String, bool)> {
        let p = self.pending_new_state.as_ref()?;
        let m = members.iter().find(|m| !p.existing_ids.contains(&m.id))?;
        let out = (m.id, m.name.clone(), p.activate);
        self.pending_new_state = None;
        Some(out)
    }

    pub(crate) fn dialogs(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        self.draw_duplicate_name_dialog(ui);
        self.draw_annotation_scale_dialog(ui, actions);
        super::model_state_table_dialog::step_model_state_table(
            ui,
            &mut self.table_dialog,
            &mut self.table_store,
        );
    }

    fn draw_duplicate_name_dialog(&mut self, ui: &Ui) {
        let Some(prompt) = self.duplicate_prompt.as_mut() else {
            return;
        };
        let attempted = prompt.attempted.clone();
        let is_new = std::mem::take(&mut prompt.is_new);
        let outcome = ModalFrame {
            title: "Duplicate View Name",
            size: [360., 130.],
            is_new,
        }
        .draw(ui, || draw_duplicate_body(ui, &attempted));
        if let Some(edit) = outcome {
            self.apply_duplicate_outcome(edit);
        }
    }

    fn apply_duplicate_outcome(&mut self, edit: bool) {
        let Some(prompt) = self.duplicate_prompt.take() else {
            return;
        };
        if edit {
            let mut buffer = String::with_capacity(128);
            buffer.push_str(&prompt.attempted);
            self.inline_rename = Some(InlineRename {
                kind: prompt.kind,
                id: prompt.id,
                original: prompt.original,
                buffer,
                focus_next: true,
                settle_frames: 2,
            });
        } else {
            self.inline_rename = None;
        }
    }
}

fn draw_duplicate_body(ui: &Ui, attempted: &str) -> Option<bool> {
    ui.plain_text(format!("The name \"{attempted}\" is already used."));
    ui.separator();
    if crate::widget_abi::button(ui, "Edit", DIALOG_BUTTON) {
        return Some(true);
    }
    ui.same_line();
    let cancel = crate::widget_abi::button(ui, "Cancel", DIALOG_BUTTON)
        || ui.is_key_pressed_no_repeat(Key::Escape);
    cancel.then_some(false)
}

pub(super) fn choice_action(document: u64, choice: GuiBrowserChoice) -> GuiShellAction {
    GuiShellAction::BrowserChoice { document, choice }
}

/// What one representation row shows and what its commands ask for.
pub(crate) struct RepresentationRow<'a> {
    pub kind: RepresentationKind,
    pub label: &'a str,
    pub active: bool,
    pub locked: bool,
    pub renamable: bool,
    pub copy_label: &'static str,
    pub activate: GuiBrowserChoice,
    pub copy: GuiBrowserChoice,
    pub rename: fn(u64, String) -> GuiBrowserChoice,
    pub id: u64,
}

pub(crate) fn is_duplicate_view_name(
    row: &RepresentationRow<'_>,
    views: &[GuiPartDesignView],
    name: &str,
) -> bool {
    row.kind == RepresentationKind::PartView
        && views.iter().any(|v| v.id != row.id && v.name == name)
}

pub(crate) fn record_lock_annotation(ui: &Ui, label: &str) {
    let (min, max) = (ui.item_rect_min(), ui.item_rect_max());
    let name = format!("{label} (Locked)");
    let bounds = [min[0], min[1], max[0], max[1]];
    crate::declarative::accessible_values::record_annotation(&name, "Locked", bounds, None);
}

pub(crate) fn state_row(member: &GuiModelStateMember, active: bool) -> RepresentationRow<'_> {
    RepresentationRow {
        kind: RepresentationKind::ModelState,
        label: &member.name,
        active,
        locked: false,
        renamable: !member.primary,
        copy_label: "Duplicate",
        activate: GuiBrowserChoice::ActivateModelState(member.id),
        copy: GuiBrowserChoice::CopyModelState(member.id),
        rename: |id, name| GuiBrowserChoice::RenameModelState { id, name },
        id: member.id,
    }
}

pub(crate) fn view_row(view: &GuiPartDesignView) -> RepresentationRow<'_> {
    RepresentationRow {
        kind: RepresentationKind::PartView,
        label: &view.name,
        active: view.active,
        locked: view.locked,
        renamable: !view.built_in,
        copy_label: "Copy",
        activate: GuiBrowserChoice::ActivatePartView(view.id),
        copy: GuiBrowserChoice::CopyPartView(view.id),
        rename: |id, name| GuiBrowserChoice::RenamePartView { id, name },
        id: view.id,
    }
}
