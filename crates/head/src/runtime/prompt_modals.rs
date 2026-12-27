// SPDX-License-Identifier: GPL-2.0-only
//! Prompt-frequency, sketch-constraint dialog, and GUI constraint/dimension routing
//! on [`DesktopRuntime`] (#4307).

use super::DesktopRuntime;
use oblikovati_api::wire::{
    METHOD_SKETCH_ADD_CONSTRAINT, METHOD_SKETCH_ADD_DIMENSION, METHOD_SKETCH_DRIVE_DIMENSION,
};
use oblikovati_foundation::{ApplicationPrompt, PromptFrequency};
use oblikovati_gui::{
    GuiConstraintDialogKind, GuiConstraintDialogState, GuiNoticedDimension, GuiShellAction,
    GuiSketchConstraint,
};
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::DocumentFiles;

const RELATION_METHODS: [&str; 3] = [
    METHOD_SKETCH_ADD_CONSTRAINT,
    METHOD_SKETCH_ADD_DIMENSION,
    METHOD_SKETCH_DRIVE_DIMENSION,
];

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_prompt_modal_shell_action(&mut self, action: &GuiShellAction) -> bool {
        if self.try_spatial_mark_action(action) {
            return true;
        }
        if let GuiShellAction::SetPromptFrequency { prompt, frequency } = action {
            self.apply_prompt_frequency_action(*prompt, *frequency);
            return true;
        }
        match action {
            GuiShellAction::SectionView(sv) => self.apply_section_view_shell_action(sv),
            GuiShellAction::DismissConstraintDialog => drop(self.dismiss_constraint_dialog()),
            GuiShellAction::AnswerSuppression(accepted) => self.answer_suppression(*accepted),
            GuiShellAction::CloseSheetNotice => self.frame.sheet_notice = None,
            GuiShellAction::StyleEditor(it) => self.style_editor_action(it),
            GuiShellAction::Table(it) => self.table_action(it),
            GuiShellAction::CloseComponentProperties => self.frame.component_properties = None,
            GuiShellAction::Appearance(it) => self.appearance_action(it),
            GuiShellAction::Relationship(it) => self.relationship_action(it),
            GuiShellAction::Motion(it) => self.motion_action(it),
            GuiShellAction::Analysis(it) => self.analysis_action(*it),
            GuiShellAction::Bill(it) => self.bill_action(it),
            GuiShellAction::Pattern(it) => self.pattern_action(it),
            GuiShellAction::CopyComponents(it) => self.copy_action(it),
            GuiShellAction::SimplifyAssembly(it) => self.simplify_action(it),
            GuiShellAction::Placement(it) => self.placement_action(it),
            GuiShellAction::ComponentCreation(it) => self.component_creation_action(it),
            GuiShellAction::SketchMove(mv) => self.apply_sketch_move_shell_action(*mv),
            GuiShellAction::ConstrainSketch(c) => {
                self.start_sketch_relation(constraint_command(*c))
            }
            _ => return false,
        }
        true
    }

    /// The user read the cause in the notice, thus the status bar does not keep it. False when no
    /// notice is open.
    pub(super) fn dismiss_constraint_dialog(&mut self) -> bool {
        let closed = self.frame.constraint_dialog.take().is_some();
        if closed {
            self.status_message = "Ready".into();
        }
        closed
    }

    pub(super) fn clear_sketch_operation_prompts(&mut self) {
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
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::DuplicateSketchConstraint);
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::OverConstrainedSketch);
    }

    pub(super) fn clear_active_sketch_for_part_feature(&mut self) {
        if let Err(cause) = self.leave_edited_sketch() {
            self.status_message = cause;
        }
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

    /// Start a constraint tool. Each start can show its notice one time.
    pub(super) fn start_sketch_relation(&mut self, command: &str) {
        self.reset_constraint_once_prompts();
        self.run_command_or_status(command);
    }

    /// Call the host, and show the notice when it refuses a constraint or a dimension.
    pub(super) fn call_display_host_checked(
        &mut self,
        method: &str,
        request: &[u8],
        capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        let result = self.call_display_host(method, request, capture);
        if let Err(cause) = &result
            && RELATION_METHODS.contains(&method)
        {
            self.maybe_open_constraint_dialog_for_error(&cause.0);
        }
        result
    }

    pub(super) fn maybe_open_constraint_dialog_for_error(&mut self, message: &str) {
        let kind = match constraint_dialog_kind_for_error(message) {
            Some(GuiConstraintDialogKind::OverConstrained)
                if self.workspace.has_refused_dimension() =>
            {
                GuiConstraintDialogKind::OverConstrainedDimension(noticed_dimension(message))
            }
            Some(GuiConstraintDialogKind::AlreadyExists)
                if message.contains("sketch dimension") =>
            {
                GuiConstraintDialogKind::DimensionExists(noticed_dimension(message))
            }
            Some(kind) => kind,
            None => return,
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
            GuiConstraintDialogKind::FixedOrReference
            | GuiConstraintDialogKind::OverConstrainedDimension(_)
            | GuiConstraintDialogKind::DimensionExists(_)
            | GuiConstraintDialogKind::DimensionStaysDriven
            | GuiConstraintDialogKind::FailedToCreate => false,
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

/// The tool of a constraint button.
fn constraint_command(constraint: GuiSketchConstraint) -> &'static str {
    match constraint {
        GuiSketchConstraint::Horizontal => "Sketch.Horizontal",
        GuiSketchConstraint::Vertical => "Sketch.Vertical",
        GuiSketchConstraint::Coincident => "Sketch.Coincident",
        GuiSketchConstraint::Fix => "Sketch.Fix",
        GuiSketchConstraint::Parallel => "Sketch.Parallel",
        GuiSketchConstraint::Perpendicular => "Sketch.Perpendicular",
        GuiSketchConstraint::Collinear => "Sketch.Collinear",
        GuiSketchConstraint::Equal => "Sketch.Equal",
        GuiSketchConstraint::Concentric => "Sketch.Concentric",
        GuiSketchConstraint::Tangent => "Sketch.Tangent",
        GuiSketchConstraint::Symmetric => "Sketch.Symmetric",
        GuiSketchConstraint::Smooth => "Sketch.Smooth",
    }
}

/// The constraint whose mark the cursor shows; only these two tools have a mark.
pub(super) fn constraint_at_cursor(command: &str) -> Option<GuiSketchConstraint> {
    match command {
        "Sketch.Horizontal" => Some(GuiSketchConstraint::Horizontal),
        "Sketch.Vertical" => Some(GuiSketchConstraint::Vertical),
        _ => None,
    }
}

/// The refusal names the wire kind of the dimension, for example `sketch dimension "radius"`.
fn noticed_dimension(refusal: &str) -> GuiNoticedDimension {
    let kind = refusal
        .split("sketch dimension \"")
        .nth(1)
        .unwrap_or_default();
    match kind
        .split('"')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
    {
        kind if kind.contains("radius") => GuiNoticedDimension::Radial,
        kind if kind.contains("diameter") => GuiNoticedDimension::Diameter,
        kind if kind == "arclength" => GuiNoticedDimension::ArcLength,
        kind if kind.contains("angle") => GuiNoticedDimension::Angular,
        _ => GuiNoticedDimension::Linear,
    }
}

pub(super) fn constraint_dialog_kind_for_error(message: &str) -> Option<GuiConstraintDialogKind> {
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
