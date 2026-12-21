// SPDX-License-Identifier: GPL-2.0-only
//! Prompt-frequency, section-view, sketch-constraint dialog, and sketch-move modal routing
//! on [`DesktopRuntime`] (#4307).

use super::DesktopRuntime;
use oblikovati_api::{
    client::Caller,
    wire::{
        AddConstraintArgs, AddDimensionArgs, ConstraintStatusResult, METHOD_SKETCH_ADD_CONSTRAINT,
        METHOD_SKETCH_ADD_DIMENSION, METHOD_SKETCH_CONSTRAINT_STATUS, SketchArgs,
    },
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{ApplicationPrompt, DocumentId, PromptFrequency};
use oblikovati_gui::{
    GuiConstraintDialogKind, GuiConstraintDialogState, GuiShellAction, GuiSketchMoveAction,
    GuiSketchMoveDimPolicy, GuiSketchMoveGeomPolicy, GuiSketchMoveStage, GuiSketchMoveStatus,
    SketchPanelKind,
};
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::{DocumentFiles, UiScale, WorkspaceHost};

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_prompt_modal_shell_action(&mut self, action: &GuiShellAction) -> bool {
        if let GuiShellAction::SetPromptFrequency { prompt, frequency } = action {
            self.apply_prompt_frequency_action(*prompt, *frequency);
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

    pub(super) fn clear_sketch_operation_prompts(&mut self) {
        self.frame.last_constraint_command = None;
        for kind in [
            ApplicationPrompt::ExitEnvironment,
            ApplicationPrompt::DuplicateSketchConstraint,
            ApplicationPrompt::OverConstrainedSketch,
            ApplicationPrompt::RemoveSketchConstraintsOnMove,
        ] {
            self.frame.shown_once_prompts.remove(&kind);
        }
    }

    pub(super) fn clear_active_sketch_for_part_feature(&mut self) {
        self.frame.active_sketch_doc = None;
        self.frame.sketch_move = None;
        self.frame.constraint_dialog = None;
        self.clear_sketch_operation_prompts();
    }

    fn apply_prompt_frequency_action(
        &mut self,
        kind: ApplicationPrompt,
        frequency: PromptFrequency,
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

    pub(super) fn call_display_host_checked(
        &mut self,
        method: &str,
        request: &[u8],
        capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        let probe = self.begin_constraint_wire_probe(method, request);
        let result = self.call_display_host(method, request, capture);
        match &result {
            Err(err) if probe.is_some() => self.maybe_open_constraint_dialog_for_error(&err.0),
            Ok(_) => self.finish_constraint_wire_probe(probe),
            Err(_) => {}
        }
        result
    }

    fn begin_constraint_wire_probe(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<ConstraintProbe> {
        match method {
            METHOD_SKETCH_ADD_CONSTRAINT => self.probe_add_constraint(request),
            METHOD_SKETCH_ADD_DIMENSION => self.probe_add_dimension(request),
            _ => None,
        }
    }

    fn probe_add_constraint(&mut self, request: &[u8]) -> Option<ConstraintProbe> {
        let args: AddConstraintArgs = serde_json::from_slice(request).ok()?;
        self.begin_constraint_command(&args.kind);
        let before_redundant = self.sketch_redundant_count(args.sketch_index);
        let key = self.constraint_key(args.sketch_index, &args.kind, args.entities.as_deref());
        let duplicate = key
            .as_ref()
            .is_some_and(|k| self.frame.applied_sketch_constraints.contains(k));
        Some(ConstraintProbe {
            sketch_index: args.sketch_index,
            before_redundant,
            key,
            duplicate,
        })
    }

    fn probe_add_dimension(&mut self, request: &[u8]) -> Option<ConstraintProbe> {
        let args: AddDimensionArgs = serde_json::from_slice(request).ok()?;
        self.begin_constraint_command("dimension");
        let before_redundant = self.sketch_redundant_count(args.sketch_index);
        Some(ConstraintProbe {
            sketch_index: args.sketch_index,
            before_redundant,
            key: None,
            duplicate: false,
        })
    }

    fn begin_constraint_command(&mut self, command: &str) {
        if self.frame.last_constraint_command.as_deref() == Some(command) {
            return;
        }
        self.frame.last_constraint_command = Some(command.to_owned());
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::DuplicateSketchConstraint);
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::OverConstrainedSketch);
    }

    fn finish_constraint_wire_probe(&mut self, probe: Option<ConstraintProbe>) {
        let Some(probe) = probe else {
            return;
        };
        if probe.duplicate {
            self.open_constraint_dialog(GuiConstraintDialogKind::AlreadyExists);
            return;
        }
        if let Some(key) = probe.key {
            self.frame.applied_sketch_constraints.insert(key);
        }
        if self.sketch_redundant_count(probe.sketch_index) > probe.before_redundant {
            self.open_constraint_dialog(GuiConstraintDialogKind::OverConstrained);
        }
    }

    fn constraint_key(
        &self,
        sketch_index: i64,
        kind: &str,
        entities: Option<&[u64]>,
    ) -> Option<(DocumentId, i64, String, Vec<u64>)> {
        let doc_id = self.workspace.active_document_id()?;
        let mut ids = entities.unwrap_or_default().to_vec();
        ids.sort_unstable();
        Some((doc_id, sketch_index, kind.to_owned(), ids))
    }

    fn sketch_constraint_status(&mut self, sketch_index: i64) -> Option<ConstraintStatusResult> {
        let req = serde_json::to_vec(&SketchArgs { sketch_index }).ok()?;
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, &self.version);
        let raw = host.call(METHOD_SKETCH_CONSTRAINT_STATUS, &req).ok()?;
        serde_json::from_slice(&raw).ok()
    }

    fn sketch_redundant_count(&mut self, sketch_index: i64) -> i64 {
        let Some(status) = self.sketch_constraint_status(sketch_index) else {
            return 0;
        };
        status.redundant
    }

    pub(super) fn active_sketch_has_constraints(&mut self) -> bool {
        let Some(index) = self.active_sketch_index() else {
            return false;
        };
        self.sketch_constraint_status(index)
            .is_some_and(|status| status.equations > 0)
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
                self.should_suppress_prompt(ApplicationPrompt::DuplicateSketchConstraint)
            }
            GuiConstraintDialogKind::OverConstrained => {
                self.should_suppress_prompt(ApplicationPrompt::OverConstrainedSketch)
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
            self.should_suppress_prompt(ApplicationPrompt::RemoveSketchConstraintsOnMove);
        let stage = if suppressed {
            GuiSketchMoveStage::Target
        } else {
            GuiSketchMoveStage::ConfirmConstraintRemoval
        };
        let mut status = self
            .frame
            .sketch_move
            .unwrap_or_else(initial_sketch_move_status);
        status.stage = stage;
        status.selection_count = status.selection_count.max(1);
        self.frame.sketch_move = Some(status);
    }

    pub(super) fn begin_sketch_move_geometry_selection(&mut self) {
        let status = initial_sketch_move_status();
        self.frame.sketch_move = Some(status);
        self.frame.scene_dirty = true;
        self.status_message = "Select sketch geometry to move".into();
    }

    pub(super) fn note_sketch_move_pick(&mut self) {
        if let Some(status) = self.frame.sketch_move.as_mut()
            && status.stage == GuiSketchMoveStage::Geometry
        {
            status.selection_count += 1;
        }
    }

    fn apply_sketch_move_shell_action(&mut self, action: GuiSketchMoveAction) {
        match action {
            GuiSketchMoveAction::Start => {
                self.open_sketch_panel(SketchPanelKind::Move, ToolLaunchMode::Create);
            }
            GuiSketchMoveAction::ChooseBase => self.advance_sketch_move_to_base(),
            GuiSketchMoveAction::Done | GuiSketchMoveAction::CancelRejection => {
                self.finish_sketch_move_session();
            }
            GuiSketchMoveAction::RespondConstraintRemoval(confirm)
            | GuiSketchMoveAction::RespondDimRelax(confirm) => {
                self.advance_sketch_move_stage(confirm);
            }
            other => self.apply_sketch_move_option(other),
        }
    }

    fn advance_sketch_move_to_base(&mut self) {
        let has_picks = self
            .frame
            .sketch_move
            .is_some_and(|s| s.selection_count > 0);
        if !has_picks {
            return;
        }
        if self.active_sketch_has_constraints() {
            self.request_sketch_move_constraint_removal();
        } else if let Some(status) = self.frame.sketch_move.as_mut() {
            status.stage = GuiSketchMoveStage::Target;
        }
    }

    fn finish_sketch_move_session(&mut self) {
        self.frame.sketch_move = None;
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::RemoveSketchConstraintsOnMove);
        if self.sketch_panels.active_panel() == Some(SketchPanelKind::Move) {
            let _ = self.cancel_sketch_panel();
        }
    }

    fn apply_sketch_move_option(&mut self, action: GuiSketchMoveAction) {
        let Some(status) = self.frame.sketch_move.as_mut() else {
            return;
        };
        match action {
            GuiSketchMoveAction::SetOptimizeSingle(v) => status.optimize_single = v,
            GuiSketchMoveAction::SetCopy(v) => status.copy = v,
            GuiSketchMoveAction::SetDimPolicy(p) => status.dim_policy = p,
            GuiSketchMoveAction::SetGeomPolicy(p) => status.geom_policy = p,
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

    pub(super) fn should_suppress_prompt(&mut self, kind: ApplicationPrompt) -> bool {
        match self.shell.prompt_preferences().frequency(kind) {
            PromptFrequency::AlwaysShow => false,
            PromptFrequency::OncePerOperation => !self.frame.shown_once_prompts.insert(kind),
            PromptFrequency::SuppressForSession | PromptFrequency::SuppressPermanently => true,
        }
    }
}

struct ConstraintProbe {
    sketch_index: i64,
    before_redundant: i64,
    key: Option<(DocumentId, i64, String, Vec<u64>)>,
    duplicate: bool,
}

fn initial_sketch_move_status() -> GuiSketchMoveStatus {
    GuiSketchMoveStatus {
        stage: GuiSketchMoveStage::Geometry,
        selection_count: 0,
        optimize_single: true,
        copy: false,
        dim_policy: GuiSketchMoveDimPolicy::Prompt,
        geom_policy: GuiSketchMoveGeomPolicy::Prompt,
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
