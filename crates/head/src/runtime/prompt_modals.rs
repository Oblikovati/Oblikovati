// SPDX-License-Identifier: GPL-2.0-only
//! Prompt-frequency, sketch-constraint dialog, and GUI constraint/dimension routing
//! on [`DesktopRuntime`] (#4307).

use super::{DesktopRuntime, sketch_panel_commit::call_host_raw};
use oblikovati_api::{
    client::Caller,
    wire::{
        AddConstraintArgs, AddDimensionArgs, ConstraintStatusResult, DriveDimensionArgs,
        METHOD_SKETCH_ADD_CONSTRAINT, METHOD_SKETCH_ADD_DIMENSION, METHOD_SKETCH_CONSTRAINT_STATUS,
        METHOD_SKETCH_DRIVE_DIMENSION, SketchArgs,
    },
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{ApplicationPrompt, DocumentId, PromptFrequency};
use oblikovati_gui::{
    GuiConstraintDialogKind, GuiConstraintDialogState, GuiDimensionAction, GuiShellAction,
    GuiSketchConstraint, SketchPanelKind,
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
            GuiShellAction::ConstrainSketch(c) => self.apply_gui_constrain_sketch(*c),
            GuiShellAction::Dimension(d) => self.apply_gui_dimension_action(d),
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

    pub(super) fn reset_constraint_once_prompts(&mut self) {
        self.frame.last_constraint_command = None;
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::DuplicateSketchConstraint);
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::OverConstrainedSketch);
    }

    pub(super) fn clear_active_sketch_for_part_feature(&mut self) {
        self.frame.active_sketch_doc = None;
        self.frame.sketch_move = None;
        self.frame.sketch_move_picked.clear();
        self.frame.sketch_move_base = None;
        self.frame.sketch_move_approved_geom = false;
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
        self.frame.prompt_preferences = self.frame.prompt_preferences.with(kind, frequency);
    }

    fn apply_ui_scale_shell_action(&mut self, factor: f32) {
        match UiScale::new(f64::from(factor)) {
            Ok(scale) => self.workspace.preferences_mut().ui_scale = scale,
            Err(err) => self.status_message = err,
        }
    }

    fn apply_gui_constrain_sketch(&mut self, constraint: GuiSketchConstraint) {
        self.reset_constraint_once_prompts();
        let Some(sk) = self.active_sketch_index() else {
            return;
        };
        let Ok(ids) = super::sketch_panel_commit_ops::ensure_curve_ids(self, sk) else {
            return;
        };
        let args = AddConstraintArgs {
            sketch_index: sk,
            kind: gui_constraint_wire_kind(constraint).to_owned(),
            entities: Some(ids),
            ..Default::default()
        };
        if let Err(err) = call_host_raw(self, METHOD_SKETCH_ADD_CONSTRAINT, &args) {
            self.status_message = err;
        }
    }

    fn apply_gui_dimension_action(&mut self, action: &GuiDimensionAction) {
        self.reset_constraint_once_prompts();
        match action {
            GuiDimensionAction::Start | GuiDimensionAction::OpenProperties => {
                self.open_sketch_panel(
                    SketchPanelKind::DimensionProperties,
                    ToolLaunchMode::Create,
                );
            }
            GuiDimensionAction::Apply {
                expression, driven, ..
            } => self.apply_gui_dimension_value(expression, *driven),
            _ => {}
        }
    }

    fn apply_gui_dimension_value(&mut self, expression: &str, driven: bool) {
        let Some(sk) = self.active_sketch_index() else {
            return;
        };
        let Ok(ids) = super::sketch_panel_commit_ops::ensure_curve_ids(self, sk) else {
            return;
        };
        let args = AddDimensionArgs {
            sketch_index: sk,
            kind: "distance".into(),
            entities: Some(vec![ids[0]]),
            expression: expression.to_owned(),
            driven,
            ..Default::default()
        };
        if let Err(err) = call_host_raw(self, METHOD_SKETCH_ADD_DIMENSION, &args) {
            self.status_message = err;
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

    pub(super) fn begin_constraint_wire_probe(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<ConstraintProbe> {
        match method {
            METHOD_SKETCH_ADD_CONSTRAINT => self.probe_add_constraint(request),
            METHOD_SKETCH_ADD_DIMENSION => self.probe_add_dimension(request),
            METHOD_SKETCH_DRIVE_DIMENSION => self.probe_drive_dimension(request),
            _ => None,
        }
    }

    fn probe_add_constraint(&mut self, request: &[u8]) -> Option<ConstraintProbe> {
        let args: AddConstraintArgs = serde_json::from_slice(request).ok()?;
        self.begin_constraint_command(&args.kind);
        let before_redundant = self.sketch_redundant_count(args.sketch_index);
        let entities = args.entities.as_deref().unwrap_or_default();
        let key = self.constraint_key(args.sketch_index, &args.kind, Some(entities));
        let duplicate =
            self.workspace
                .sketch_has_constraint_kind(args.sketch_index, &args.kind, entities)
                || key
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

    fn probe_drive_dimension(&mut self, request: &[u8]) -> Option<ConstraintProbe> {
        let args: DriveDimensionArgs = serde_json::from_slice(request).ok()?;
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

    pub(super) fn finish_constraint_wire_probe(&mut self, probe: Option<ConstraintProbe>) {
        let Some(probe) = probe else {
            return;
        };
        if probe.duplicate {
            self.rollback_last_sketch_edit();
            self.open_constraint_dialog(GuiConstraintDialogKind::AlreadyExists);
            return;
        }
        if self.sketch_redundant_count(probe.sketch_index) > probe.before_redundant {
            self.rollback_last_sketch_edit();
            self.open_constraint_dialog(GuiConstraintDialogKind::OverConstrained);
            return;
        }
        if let Some(key) = probe.key {
            self.frame.applied_sketch_constraints.insert(key);
        }
    }

    fn rollback_last_sketch_edit(&mut self) {
        if let Some(doc_id) = self.workspace.active_document_id()
            && let Err(err) = self.workspace.undo(doc_id)
        {
            self.status_message = err.to_string();
        }
        self.frame.scene_dirty = true;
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

    pub(super) fn should_suppress_prompt(&mut self, kind: ApplicationPrompt) -> bool {
        match self.frame.prompt_preferences.frequency(kind) {
            PromptFrequency::AlwaysShow => false,
            PromptFrequency::OncePerOperation => !self.frame.shown_once_prompts.insert(kind),
            PromptFrequency::SuppressForSession | PromptFrequency::SuppressPermanently => true,
        }
    }

    pub(super) fn is_prompt_suppressed(&self, kind: ApplicationPrompt) -> bool {
        match self.frame.prompt_preferences.frequency(kind) {
            PromptFrequency::AlwaysShow => false,
            PromptFrequency::OncePerOperation => self.frame.shown_once_prompts.contains(&kind),
            PromptFrequency::SuppressForSession | PromptFrequency::SuppressPermanently => true,
        }
    }

    pub(super) fn consume_once_prompt(&mut self, kind: ApplicationPrompt) {
        if self.frame.prompt_preferences.frequency(kind) == PromptFrequency::OncePerOperation {
            self.frame.shown_once_prompts.insert(kind);
        }
    }

    pub(super) fn handle_repl_submit_outcome(
        &mut self,
        line: &str,
        prev_cmd: Option<&str>,
        res: &oblikovati_api::wire::CommandLineResult,
    ) {
        if !res.error.is_empty() {
            self.status_message = res.error.clone();
            if prev_cmd.is_some_and(is_sketch_command_id) {
                self.reset_constraint_once_prompts();
            }
            self.maybe_open_constraint_dialog_for_error(&res.error);
            return;
        }
        if !res.prompt.is_empty() {
            self.status_message = res.prompt.clone();
        }
        if self.workspace.repl().active_tool().is_none()
            && !res.awaiting
            && repl_committed_part_feature(prev_cmd, line)
        {
            self.clear_active_sketch_for_part_feature();
        }
    }
}

pub(super) fn is_sketch_command_id(command_id: &str) -> bool {
    if command_id.starts_with("Sketch.") {
        return true;
    }
    command_id.starts_with("Sketch3D.")
}

fn repl_committed_part_feature(prev_cmd: Option<&str>, line: &str) -> bool {
    if let Some(cmd) = prev_cmd {
        return !is_sketch_command_id(cmd);
    }
    let word = line.split_whitespace().next().unwrap_or_default();
    matches!(
        word.to_ascii_uppercase().as_str(),
        "EXTRUDE"
            | "REVOLVE"
            | "LOFT"
            | "SWEEP"
            | "FILLET"
            | "CHAMFER"
            | "HOLE"
            | "SHELL"
            | "DRAFT"
            | "RIB"
            | "COIL"
            | "EMBOSS"
            | "THICKEN"
            | "SPLIT"
            | "COMBINE"
            | "MIRROR"
    )
}

pub(super) struct ConstraintProbe {
    sketch_index: i64,
    before_redundant: i64,
    key: Option<(DocumentId, i64, String, Vec<u64>)>,
    duplicate: bool,
}

fn gui_constraint_wire_kind(constraint: GuiSketchConstraint) -> &'static str {
    match constraint {
        GuiSketchConstraint::Horizontal => "horizontal",
        GuiSketchConstraint::Vertical => "vertical",
        GuiSketchConstraint::Coincident => "coincident",
        GuiSketchConstraint::Fix => "fix",
        GuiSketchConstraint::Parallel => "parallel",
        GuiSketchConstraint::Perpendicular => "perpendicular",
        GuiSketchConstraint::Collinear => "collinear",
        GuiSketchConstraint::Equal => "equal",
        GuiSketchConstraint::Concentric => "concentric",
        GuiSketchConstraint::Tangent => "tangent",
        GuiSketchConstraint::Symmetric => "symmetric",
        GuiSketchConstraint::Smooth => "smooth",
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
