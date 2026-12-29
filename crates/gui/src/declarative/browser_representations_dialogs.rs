// SPDX-License-Identifier: GPL-2.0-only
//! UI state, submenus, and modal dialogs for Part Design View & Model State representations (#4429).

use super::model_state_table_dialog::{ModelStateTableDraft, ModelStateTableStore};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::modal_frame::ModalFrame;
use crate::declarative::view_models::part_views::{
    GuiModelStateMember, GuiModelStateMembers, GuiPartDesignView,
};
use crate::{GuiBrowserChoice, GuiShellAction};
use imgui::{InputTextFlags, Key, StyleColor, Ui};
use oblikovati_api::types::{PART_ANNOTATION_SCALE_AUTO, PartAnnotationScale};

const INVALID_TEXT_COLOR: [f32; 4] = [0.92, 0.24, 0.24, 1.0];
const DIALOG_BUTTON: [f32; 2] = [80., 0.];
const FIXED_ANNOTATION_SCALES: [(&str, u32, u32); 3] =
    [("1:1", 1, 1), ("1:2", 1, 2), ("2:1", 2, 1)];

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AnnotationScaleDialog {
    pub view_id: u64,
    pub input: String,
    pub focus_next: bool,
    pub is_new: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScaleInputStatus {
    Auto,
    ValidCustom,
    Invalid,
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

    pub(crate) fn open_annotation_scale_dialog(&mut self, view: &GuiPartDesignView) {
        let mut input = String::with_capacity(64);
        input.push_str(&format_annotation_scale(&view.annotation_scale));
        self.annotation_scale_dialog = Some(AnnotationScaleDialog {
            view_id: view.id,
            input,
            focus_next: true,
            is_new: true,
        });
    }

    pub(crate) fn dialogs(&mut self, ui: &Ui) {
        self.draw_duplicate_name_dialog(ui);
        self.draw_annotation_scale_dialog(ui);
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

    fn draw_annotation_scale_dialog(&mut self, ui: &Ui) {
        let Some(dialog) = self.annotation_scale_dialog.as_mut() else {
            return;
        };
        let is_new = std::mem::take(&mut dialog.is_new);
        let closed = ModalFrame {
            title: "Edit Annotation Scale",
            size: [320., 140.],
            is_new,
        }
        .draw(ui, || draw_annotation_scale_body(ui, dialog));
        if closed.is_some() {
            self.annotation_scale_dialog = None;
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

fn draw_annotation_scale_body(ui: &Ui, dialog: &mut AnnotationScaleDialog) -> Option<bool> {
    let status = classify_scale_input(&dialog.input);
    let can_confirm = status == ScaleInputStatus::ValidCustom;
    let entered = draw_annotation_scale_input(ui, dialog, status == ScaleInputStatus::Invalid);
    ui.separator();
    let pressed = {
        let _disabled = ui.begin_disabled(!can_confirm);
        crate::widget_abi::button(ui, "OK", DIALOG_BUTTON)
    };
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::Button, "OK", can_confirm);
    if (pressed || entered) && can_confirm {
        return Some(true);
    }
    ui.same_line();
    let cancel = crate::widget_abi::button(ui, "Cancel", DIALOG_BUTTON)
        || ui.is_key_pressed_no_repeat(Key::Escape);
    cancel.then_some(false)
}

fn draw_annotation_scale_input(ui: &Ui, dialog: &mut AnnotationScaleDialog, invalid: bool) -> bool {
    ui.plain_text("Annotation Scale:");
    if std::mem::take(&mut dialog.focus_next) {
        ui.set_keyboard_focus_here();
    }
    let _red = invalid.then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT_COLOR));
    let flags = InputTextFlags::AUTO_SELECT_ALL | InputTextFlags::ENTER_RETURNS_TRUE;
    let entered = ui
        .input_text("##annotation-scale-input", &mut dialog.input)
        .flags(flags)
        .build();
    drop(_red);
    record_scale_accessibility(ui, &dialog.input, invalid);
    entered
}

fn record_scale_accessibility(ui: &Ui, input: &str, invalid: bool) {
    let (min, max) = (ui.item_rect_min(), ui.item_rect_max());
    crate::accessibility::record_input(ui, "Annotation Scale", input, true);
    let state = if invalid { "Invalid" } else { "Valid" };
    let bounds = [min[0], min[1], max[0], max[1]];
    crate::declarative::accessible_values::record_annotation(
        "Annotation Scale Validation",
        state,
        bounds,
        None,
    );
}

pub(crate) fn draw_camera_view_submenu(
    ui: &Ui,
    doc: u64,
    view: &GuiPartDesignView,
    free: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_sub) = ui.sub_menu_enabled("Camera View", free) else {
        return;
    };
    camera_submenu_items(ui, doc, view, free, actions);
}

fn camera_submenu_items(
    ui: &Ui,
    doc: u64,
    view: &GuiPartDesignView,
    free: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut push = |c| actions.push(choice_action(doc, c));
    let save = free && view.active && !view.locked;
    if crate::accessibility::menu_item_enabled(ui, "Save Current Camera", save) {
        push(GuiBrowserChoice::SavePartViewCamera(view.id));
    }
    if crate::accessibility::menu_item_enabled(ui, "Restore Saved Camera", free) {
        push(GuiBrowserChoice::ActivatePartView(view.id));
    }
    let row = ui.menu_row_config("Autosave Camera");
    row.selected(view.autosave_camera).enabled(free).build();
}

pub(crate) fn draw_annotation_scale_submenu(
    ui: &Ui,
    view: &GuiPartDesignView,
    free: bool,
    ui_state: &mut RepresentationUiState,
) {
    if let Some(_sub) = ui.sub_menu_enabled("Annotation Scale", free) {
        let is_auto = view.annotation_scale.mode == PART_ANNOTATION_SCALE_AUTO;
        draw_scale_ratio_items(ui, &view.annotation_scale, is_auto, free);
        let custom = is_custom_scale(&view.annotation_scale, is_auto);
        if ui
            .menu_row_config("Custom")
            .selected(custom)
            .enabled(free)
            .build()
        {
            ui_state.open_annotation_scale_dialog(view);
        }
    }
}

fn is_custom_scale(scale: &PartAnnotationScale, is_auto: bool) -> bool {
    !is_auto
        && !FIXED_ANNOTATION_SCALES
            .iter()
            .any(|&(_, n, d)| scale_matches(scale, n, d))
}

fn draw_scale_ratio_items(ui: &Ui, scale: &PartAnnotationScale, is_auto: bool, free: bool) {
    ui.menu_row_config("Auto")
        .selected(is_auto)
        .enabled(free)
        .build();
    for (label, num, den) in FIXED_ANNOTATION_SCALES {
        let selected = !is_auto && scale_matches(scale, num, den);
        ui.menu_row_config(label)
            .selected(selected)
            .enabled(free)
            .build();
    }
}

fn choice_action(document: u64, choice: GuiBrowserChoice) -> GuiShellAction {
    GuiShellAction::BrowserChoice { document, choice }
}

fn scale_matches(scale: &PartAnnotationScale, num: u32, den: u32) -> bool {
    scale.numerator == num && scale.denominator == den
}

pub(crate) fn classify_scale_input(raw: &str) -> ScaleInputStatus {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("Auto") {
        return ScaleInputStatus::Auto;
    }
    if parse_positive_scale_ratio(trimmed).is_some() {
        ScaleInputStatus::ValidCustom
    } else {
        ScaleInputStatus::Invalid
    }
}

pub(crate) fn parse_positive_scale_ratio(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some((left, right)) = trimmed.split_once(':') {
        let num: f64 = left.trim().parse().ok()?;
        let den: f64 = right.trim().parse().ok()?;
        return (num.is_finite() && den.is_finite() && num > 0.0 && den > 0.0).then_some(num / den);
    }
    let val: f64 = trimmed.parse().ok()?;
    (val.is_finite() && val > 0.0).then_some(val)
}

pub(crate) fn format_annotation_scale(scale: &PartAnnotationScale) -> String {
    if scale.mode == PART_ANNOTATION_SCALE_AUTO || scale.numerator == 0 || scale.denominator == 0 {
        "Auto".into()
    } else {
        format!("{}:{}", scale.numerator, scale.denominator)
    }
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
