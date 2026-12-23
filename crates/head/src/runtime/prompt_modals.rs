// SPDX-License-Identifier: GPL-2.0-only
//! Prompt-frequency, sketch-constraint dialog, and GUI constraint/dimension routing
//! on [`DesktopRuntime`] (#4307).

use super::DesktopRuntime;
use oblikovati_api::wire::{
    METHOD_SKETCH_ADD_CONSTRAINT, METHOD_SKETCH_ADD_DIMENSION, METHOD_SKETCH_DRIVE_DIMENSION,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{ApplicationPrompt, PromptFrequency};
use oblikovati_gui::{
    GuiConstraintDialogKind, GuiConstraintDialogState, GuiDimensionAction, GuiShellAction,
    GuiSketchConstraint,
};
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::{DocumentFiles, UiScale};

const SKETCH_DIMENSION: &str = "Sketch.Dimension";
const RELATION_METHODS: [&str; 3] = [
    METHOD_SKETCH_ADD_CONSTRAINT,
    METHOD_SKETCH_ADD_DIMENSION,
    METHOD_SKETCH_DRIVE_DIMENSION,
];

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
            GuiShellAction::ConstrainSketch(c) => {
                self.start_sketch_relation(constraint_command(*c))
            }
            GuiShellAction::Dimension(d) => self.apply_gui_dimension_action(d),
            _ => return false,
        }
        true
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

    fn apply_ui_scale_shell_action(&mut self, factor: f32) {
        match UiScale::new(f64::from(factor)) {
            Ok(scale) => self.workspace.preferences_mut().ui_scale = scale,
            Err(err) => self.status_message = err,
        }
    }

    fn apply_gui_dimension_action(&mut self, action: &GuiDimensionAction) {
        match action {
            GuiDimensionAction::Start | GuiDimensionAction::OpenProperties => {
                self.start_sketch_relation(SKETCH_DIMENSION);
            }
            GuiDimensionAction::Apply {
                expression, driven, ..
            } => self.apply_gui_dimension_value(expression, *driven),
            _ => {}
        }
    }

    /// Start a constraint tool. Each start can show its notice one time.
    fn start_sketch_relation(&mut self, command: &str) {
        self.reset_constraint_once_prompts();
        self.run_command_or_status(command);
    }

    fn apply_gui_dimension_value(&mut self, expression: &str, driven: bool) {
        if self.active_sketch_tool().as_deref() != Some(SKETCH_DIMENSION) {
            self.status_message = format!(
                "dimension value {expression:?}: expected an active Dimension tool with a selection"
            );
            return;
        }
        let values = [
            ("value", PanelValue::Expression(expression.to_owned())),
            ("driven", PanelValue::Toggle(driven)),
        ];
        for (field, value) in values {
            self.workspace.edit_active_tool_field(field, value);
        }
        self.finish_sketch_tool(false);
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
                GuiConstraintDialogKind::OverConstrainedDimension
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
            | GuiConstraintDialogKind::OverConstrainedDimension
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
