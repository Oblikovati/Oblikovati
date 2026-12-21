// SPDX-License-Identifier: GPL-2.0-only
//! Document open/save shell actions and viewport camera synchronization on [`DesktopRuntime`].

use super::{DesktopRuntime, scene_upload};
use oblikovati_api::wire::{
    ActivateDocumentArgs, CloseDocumentArgs, OpenDocumentArgs, SaveDocumentAsArgs,
};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{
    DeclarativePromptFrequency, DeclarativePromptKind, GuiConstraintDialogKind,
    GuiConstraintDialogState, GuiSectionManipulationMode, GuiSectionStage, GuiSectionViewAction,
    GuiSectionViewMode, GuiSectionViewSession, GuiShellAction, GuiSketchMoveAction,
    GuiSketchMoveDimPolicy, GuiSketchMoveGeomPolicy, GuiSketchMoveStage, GuiSketchMoveStatus,
};
use oblikovati_workspace::{DocumentFiles, UiScale, WorkspaceDisplaySnapshot};
use std::path::{Path, PathBuf};

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Configure an optional filesystem path (`options.yaml`) for loading and persisting prompt
    /// preferences. Returns an error if an existing file cannot be read or parsed.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_head::runtime::DesktopRuntime;
    /// use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0")
    ///     .unwrap()
    ///     .with_prompt_prefs_path(None)
    ///     .unwrap();
    /// assert!(rt.shell().prompt_preferences().save_changes.is_durable());
    /// ```
    pub fn with_prompt_prefs_path(mut self, path: Option<PathBuf>) -> Result<Self, String> {
        if let Some(ref persist_path) = path {
            let loaded = super::prompt_preferences::load_from_path(persist_path)?;
            self.shell.set_prompt_preferences(loaded);
        }
        self.frame.prompt_prefs_path = path;
        Ok(self)
    }
    pub(super) fn apply_display_snapshot(&mut self, snapshot: Option<WorkspaceDisplaySnapshot>) {
        match snapshot {
            Some(snapshot) => self.apply_loaded_display_snapshot(&snapshot),
            None => self.reset_empty_display_scene(),
        }
    }

    fn reset_empty_display_scene(&mut self) {
        self.current_scene = scene_upload::empty_viewport_scene();
        self.frame.browser_rows.clear();
        self.frame.window_title = "Oblikovati".into();
        self.frame.scene_dirty = true;
    }

    fn apply_loaded_display_snapshot(&mut self, snapshot: &WorkspaceDisplaySnapshot) {
        self.current_scene = scene_upload::build_viewport_scene(snapshot);
        self.frame.browser_rows = scene_upload::build_browser_rows(&snapshot.browser_features);
        self.frame.window_title = format!("{} - Oblikovati", snapshot.title);
        self.frame.scene_dirty = true;
    }

    pub(super) fn sync_camera_from_workspace(&mut self) {
        let next_cam = scene_upload::build_viewport_camera(self.workspace.camera());
        if next_cam != self.current_camera {
            self.current_camera = next_cam;
            self.frame.camera_dirty = true;
        }
    }

    pub(super) fn try_document_shell_action(&mut self, action: &GuiShellAction) -> bool {
        if self.try_prompt_modal_shell_action(action) {
            return true;
        }
        match action {
            GuiShellAction::OpenDocument(req) => self.open_document_shell_action(req),
            GuiShellAction::Save => self.save_active_document_shell_action(),
            GuiShellAction::SaveDocumentAs(req) => self.save_document_as_shell_action(req),
            GuiShellAction::ActivateDocument(req) => self.activate_document_shell_action(req),
            GuiShellAction::CloseDocument(req) => self.close_document_shell_action(req),
            GuiShellAction::EditSketch { document, .. } => self.edit_sketch_shell_action(*document),
            GuiShellAction::FinishSketch => self.finish_active_sketch_shell_action(),
            GuiShellAction::Exit => self.handle_close_requested(),
            _ => return false,
        }
        true
    }

    fn try_prompt_modal_shell_action(&mut self, action: &GuiShellAction) -> bool {
        if let Some((kind, frequency)) = action.declarative_prompt_frequency() {
            self.apply_prompt_frequency_action(kind, frequency);
            return true;
        }
        if let Some(factor) = action.ui_scale_factor() {
            self.apply_ui_scale_shell_action(factor);
            return true;
        }
        match action {
            GuiShellAction::SectionView(sv) => self.apply_section_view_shell_action(sv),
            GuiShellAction::DismissConstraintDialog => self.frame.constraint_dialog = None,
            GuiShellAction::SketchMove(mv) => self.apply_sketch_move_shell_action(*mv),
            _ => return false,
        }
        true
    }

    fn save_active_document_shell_action(&mut self) {
        let Some(doc_id) = self.workspace.active_document_id() else {
            self.status_message = "Save: no active document".into();
            return;
        };
        if self.guard_sketch_before_save(doc_id) {
            return;
        }
        match self
            .workspace
            .save_document(doc_id, &self.version, &mut self.guids)
        {
            Ok(_) => self.status_message = "Saved document".into(),
            Err(err) => self.status_message = err.to_string(),
        }
    }

    fn guard_sketch_before_save(&mut self, doc_id: DocumentId) -> bool {
        if !self.is_sketch_authoring_active(Some(doc_id)) {
            return false;
        }
        if self.should_suppress_prompt(DeclarativePromptKind::ExitEnvironment) {
            self.finish_active_sketch_shell_action();
            return false;
        }
        self.shell.request_save_exit_environment(doc_id.raw());
        true
    }

    fn activate_document_shell_action(&mut self, req: &ActivateDocumentArgs) {
        let Ok(doc_id) = DocumentId::new(req.id) else {
            return;
        };
        if let Err(err) = self.workspace.set_active_document(doc_id) {
            self.status_message = err.to_string();
            return;
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    fn close_document_shell_action(&mut self, req: &CloseDocumentArgs) {
        let Ok(doc_id) = DocumentId::new(req.id) else {
            return;
        };
        if let Err(err) = self.workspace.close_document(doc_id, req.force) {
            self.status_message = err.to_string();
            return;
        }
        if self.frame.active_sketch_doc == Some(doc_id) {
            self.frame.active_sketch_doc = None;
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    fn open_document_shell_action(&mut self, req: &OpenDocumentArgs) {
        let path = Path::new(&req.full_document_name);
        let opened = self.workspace.open_document_with_options(
            path,
            req.express,
            &self.version,
            &mut self.guids,
        );
        if let Err(err) = opened {
            self.status_message = err.to_string();
            return;
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    fn save_document_as_shell_action(&mut self, req: &SaveDocumentAsArgs) {
        let Some(doc_id) =
            resolve_action_document_id(req.document, self.workspace.active_document_id())
        else {
            self.status_message = "Save As: no active document".into();
            return;
        };
        let dest = Path::new(&req.new_full_document_name);
        match self
            .workspace
            .save_document_as(doc_id, dest, &self.version, &mut self.guids)
        {
            Ok(_) => self.status_message = "Saved document".into(),
            Err(err) => self.status_message = err.to_string(),
        }
    }

    fn edit_sketch_shell_action(&mut self, document: u64) {
        let Ok(doc_id) = DocumentId::new(document) else {
            return;
        };
        if !self.workspace.documents().contains_key(&doc_id) {
            return;
        }
        self.clear_sketch_operation_prompts();
        self.frame.active_sketch_doc = Some(doc_id);
        self.status_message = "Editing sketch".into();
    }

    fn finish_active_sketch_shell_action(&mut self) {
        self.frame.active_sketch_doc = None;
        self.frame.sketch_move = None;
        self.clear_sketch_operation_prompts();
        drop(self.sketch_panels.cancel());
        self.shell.close_sketch_panel();
        self.status_message = "Finished sketch".into();
    }

    fn clear_sketch_operation_prompts(&mut self) {
        for kind in [
            DeclarativePromptKind::ExitEnvironment,
            DeclarativePromptKind::DuplicateSketchConstraint,
            DeclarativePromptKind::OverConstrainedSketch,
            DeclarativePromptKind::RemoveSketchConstraintsOnMove,
        ] {
            self.frame.shown_once_prompts.remove(&kind);
        }
    }

    fn apply_prompt_frequency_action(
        &mut self,
        kind: DeclarativePromptKind,
        frequency: DeclarativePromptFrequency,
    ) {
        if let Some(path) = self.frame.prompt_prefs_path.as_deref()
            && let Err(err) =
                super::prompt_preferences::persist_prompt_update(path, kind, frequency)
        {
            self.status_message = err;
            return;
        }
        self.frame.shown_once_prompts.remove(&kind);
        self.shell.set_prompt_frequency(kind, frequency);
    }

    fn apply_ui_scale_shell_action(&mut self, factor: f32) {
        match UiScale::new(f64::from(factor)) {
            Ok(scale) => self.workspace.preferences_mut().ui_scale = scale,
            Err(err) => self.status_message = err,
        }
    }

    fn apply_section_view_shell_action(&mut self, action: &GuiSectionViewAction) {
        match action {
            GuiSectionViewAction::RequestMode(mode) => self.request_section_view_mode(*mode),
            GuiSectionViewAction::Delete => self.delete_section_view(),
            GuiSectionViewAction::PromptEditExisting => self.edit_existing_section_view(),
            GuiSectionViewAction::PromptCancel => {
                self.frame.section_view.existing_prompt_mode = None;
            }
            GuiSectionViewAction::Accept | GuiSectionViewAction::Cancel => {
                self.end_section_view_session();
            }
            GuiSectionViewAction::PromptReplaceExisting => self.replace_existing_section_view(),
            _ => {}
        }
    }

    fn delete_section_view(&mut self) {
        self.frame.section_view.active_section = None;
        self.frame.section_view.existing_prompt_mode = None;
        self.frame.section_view.session = None;
        self.frame
            .shown_once_prompts
            .remove(&DeclarativePromptKind::ExistingSectionView);
    }

    fn end_section_view_session(&mut self) {
        self.frame.section_view.existing_prompt_mode = None;
        self.frame.section_view.session = None;
        self.frame
            .shown_once_prompts
            .remove(&DeclarativePromptKind::ExistingSectionView);
    }

    fn edit_existing_section_view(&mut self) {
        self.frame.section_view.existing_prompt_mode = None;
        let Some(mode) = self.frame.section_view.active_section else {
            return;
        };
        let stage = if mode == GuiSectionViewMode::Half {
            GuiSectionStage::EditPlane1
        } else {
            GuiSectionStage::EditTwoPlanes
        };
        let document = self
            .workspace
            .active_document_id()
            .map_or(0, DocumentId::raw);
        self.frame.section_view.session = Some(new_section_view_session(document, mode, stage));
        self.status_message = format!("Editing {}", mode.label());
    }

    fn replace_existing_section_view(&mut self) {
        let Some(mode) = self.frame.section_view.existing_prompt_mode.take() else {
            return;
        };
        self.frame.section_view.active_section = Some(mode);
        self.frame.section_view.session = None;
    }

    fn request_section_view_mode(&mut self, mode: GuiSectionViewMode) {
        if self.frame.section_view.active_section.is_some()
            && !self.should_suppress_prompt(DeclarativePromptKind::ExistingSectionView)
        {
            self.frame.section_view.existing_prompt_mode = Some(mode);
            return;
        }
        self.frame.section_view.active_section = Some(mode);
        self.frame.section_view.existing_prompt_mode = None;
    }

    pub(super) fn maybe_open_constraint_dialog_for_error(&mut self, message: &str) {
        let Some(kind) = constraint_dialog_kind_for_error(message) else {
            return;
        };
        self.open_constraint_dialog(kind);
    }

    /// Open a sketch constraint notice modal unless its corresponding prompt is suppressed.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_gui::GuiConstraintDialogKind;
    /// use oblikovati_head::runtime::DesktopRuntime;
    /// use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_constraint_dialog(GuiConstraintDialogKind::AlreadyExists);
    /// ```
    pub fn open_constraint_dialog(&mut self, kind: GuiConstraintDialogKind) {
        let suppressed = match kind {
            GuiConstraintDialogKind::AlreadyExists => {
                self.should_suppress_prompt(DeclarativePromptKind::DuplicateSketchConstraint)
            }
            GuiConstraintDialogKind::OverConstrained => {
                self.should_suppress_prompt(DeclarativePromptKind::OverConstrainedSketch)
            }
            GuiConstraintDialogKind::FixedOrReference | GuiConstraintDialogKind::FailedToCreate => {
                false
            }
        };
        if !suppressed {
            self.frame.constraint_dialog = Some(GuiConstraintDialogState { kind });
        }
    }

    /// Request the sketch Move constraint-removal confirmation modal unless suppressed.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_head::runtime::DesktopRuntime;
    /// use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.request_sketch_move_constraint_removal();
    /// ```
    pub fn request_sketch_move_constraint_removal(&mut self) {
        let suppressed =
            self.should_suppress_prompt(DeclarativePromptKind::RemoveSketchConstraintsOnMove);
        let stage = if suppressed {
            GuiSketchMoveStage::Target
        } else {
            GuiSketchMoveStage::ConfirmConstraintRemoval
        };
        self.frame.sketch_move = Some(GuiSketchMoveStatus {
            stage,
            selection_count: 1,
            optimize_single: true,
            copy: false,
            dim_policy: GuiSketchMoveDimPolicy::Prompt,
            geom_policy: GuiSketchMoveGeomPolicy::Prompt,
        });
    }

    fn apply_sketch_move_shell_action(&mut self, action: GuiSketchMoveAction) {
        match action {
            GuiSketchMoveAction::Start => self.request_sketch_move_constraint_removal(),
            GuiSketchMoveAction::Done | GuiSketchMoveAction::CancelRejection => {
                self.frame.sketch_move = None;
                self.frame
                    .shown_once_prompts
                    .remove(&DeclarativePromptKind::RemoveSketchConstraintsOnMove);
            }
            GuiSketchMoveAction::RespondConstraintRemoval(confirm)
            | GuiSketchMoveAction::RespondDimRelax(confirm) => {
                self.advance_sketch_move_stage(confirm);
            }
            _ => {}
        }
    }

    fn advance_sketch_move_stage(&mut self, confirm: bool) {
        let Some(status) = self.frame.sketch_move.as_mut() else {
            return;
        };
        status.stage = if confirm {
            GuiSketchMoveStage::Target
        } else {
            GuiSketchMoveStage::Geometry
        };
    }

    fn should_suppress_prompt(&mut self, kind: DeclarativePromptKind) -> bool {
        match self.shell.prompt_preferences().frequency(kind) {
            DeclarativePromptFrequency::AlwaysShow => false,
            DeclarativePromptFrequency::OncePerOperation => {
                !self.frame.shown_once_prompts.insert(kind)
            }
            DeclarativePromptFrequency::SuppressForSession
            | DeclarativePromptFrequency::SuppressPermanently => true,
        }
    }
}

fn new_section_view_session(
    document: u64,
    mode: GuiSectionViewMode,
    stage: GuiSectionStage,
) -> GuiSectionViewSession {
    GuiSectionViewSession {
        document,
        mode,
        stage,
        active_plane: 0,
        manipulation: GuiSectionManipulationMode::Move,
        offset_mm: 0.0,
        angle_deg: 0.0,
        flipped: false,
        toolbar_anchor: None,
        rotate_ring: Vec::new(),
    }
}

fn constraint_dialog_kind_for_error(message: &str) -> Option<GuiConstraintDialogKind> {
    let lower = message.to_ascii_lowercase();
    if lower.contains("already exists")
        || (lower.contains("duplicate") && lower.contains("constraint"))
    {
        return Some(GuiConstraintDialogKind::AlreadyExists);
    }
    if lower.contains("over-constrain")
        || lower.contains("overconstrain")
        || (lower.contains("conflict") && lower.contains("constraint"))
    {
        return Some(GuiConstraintDialogKind::OverConstrained);
    }
    None
}

fn resolve_action_document_id(requested: u64, active: Option<DocumentId>) -> Option<DocumentId> {
    if requested == 0 {
        return active;
    }
    DocumentId::new(requested).ok()
}
