// SPDX-License-Identifier: GPL-2.0-only
//! The commands that change the complete part, and not one feature, in a window of their own.

use crate::{
    PartDocument, align_form, eval::EvaluatedPart, export_objects, ipart_author, shape_generator,
};
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

pub(crate) type EditorValues = BTreeMap<String, PanelValue>;

/// The draft that one window shows and changes. The document changes only at the end.
pub(crate) trait DocumentEditor: Send + Sync {
    const COMMAND: &'static str;
    /// The name in the message of a cancelled command.
    const NAME: &'static str;
    const PROMPT: &'static str;
    /// The message after OK.
    const DONE: &'static str;

    fn panel(&self) -> PropertyPanelSpec;
    fn edit(&mut self, field: &str, value: PanelValue) -> Result<(), String>;
    /// Close the page that is open in the place of the first one, and keep its values or not.
    /// The answer is false when no such page is open; then the window itself closes.
    fn leave_page(&mut self, _keep: bool) -> bool {
        false
    }
    /// What the document stores after OK.
    fn values(&self) -> EditorValues;
}

/// A document editor as an interactive tool. All inputs come from its panel.
pub(crate) struct EditorTool<E>(pub(crate) E);

impl<E: DocumentEditor> EditorTool<E> {
    fn stay_open() -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: E::PROMPT.into(),
            message: None,
        }
    }

    fn only_in_the_panel(input: impl std::fmt::Debug) -> ToolStepOutcome {
        ToolStepOutcome::Rejected {
            reason: format!(
                "{} {input:?}: expected an input in the {} panel",
                E::COMMAND,
                E::NAME
            ),
        }
    }
}

impl<E: DocumentEditor> InteractiveTool for EditorTool<E> {
    fn command_id(&self) -> &str {
        E::COMMAND
    }

    fn prompt(&self) -> &str {
        E::PROMPT
    }

    fn options(&self) -> &[&str] {
        &[]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        self.0.panel()
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        Self::only_in_the_panel(pick)
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        match self.0.edit(field_id, value) {
            Ok(()) => Self::stay_open(),
            Err(reason) => ToolStepOutcome::Rejected { reason },
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Keyword(word) if ["OK", "DONE"].contains(&word.as_str()) => {
                self.on_enter()
            }
            other => Self::only_in_the_panel(other),
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        if self.0.leave_page(true) {
            return Self::stay_open();
        }
        match self.panel_spec().diagnostics.into_iter().next() {
            Some(problem) => ToolStepOutcome::Rejected {
                reason: problem.message,
            },
            None => ToolStepOutcome::Committed {
                message: E::DONE.into(),
            },
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        if self.0.leave_page(false) {
            return Self::stay_open();
        }
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {}", E::NAME),
        }
    }

    fn commit_values(&self) -> EditorValues {
        self.0.values()
    }
}

impl PartDocument {
    /// Whether the command edits the complete part in a window of its own.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_part::PartDocument::has_editor("Manage.CreateIPart"));
    /// assert!(!oblikovati_part::PartDocument::has_editor("Part.Extrude"));
    /// ```
    pub fn has_editor(command: &str) -> bool {
        [
            ipart_author::COMMAND,
            export_objects::COMMAND,
            shape_generator::COMMAND,
            align_form::COMMAND,
        ]
        .contains(&command)
    }

    /// The editor of a command that `has_editor` knows, with the present state of the part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Bolt");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let tool = part.editor("Manage.CreateIPart", &evaluated).unwrap();
    /// assert_eq!(tool.panel_spec().title, "iPart Author");
    /// ```
    pub fn editor(
        &self,
        command: &str,
        evaluated: &EvaluatedPart,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        match command {
            ipart_author::COMMAND => Ok(self.ipart_author()),
            export_objects::COMMAND => self.export_objects_editor(evaluated),
            shape_generator::COMMAND => self.shape_generator_editor(evaluated),
            align_form::COMMAND => self.align_form_editor(evaluated),
            other => Err(no_editor(other)),
        }
    }

    /// Store what the editor of the command made.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Bolt");
    /// let refused = part.adopt_editor("Part.Extrude", &Default::default()).unwrap_err();
    /// assert!(refused.to_string().contains("Part.Extrude"));
    /// ```
    pub fn adopt_editor(
        &mut self,
        command: &str,
        values: &EditorValues,
    ) -> Result<(), DomainError> {
        match command {
            ipart_author::COMMAND => self.adopt_ipart_table(values),
            export_objects::COMMAND => self.adopt_export_status(values),
            shape_generator::COMMAND => self.adopt_shape_generator(values),
            align_form::COMMAND => self.adopt_align_form(values),
            other => Err(no_editor(other)),
        }
    }
}

fn no_editor(command: &str) -> DomainError {
    DomainError::Validation {
        subject: format!("command {command:?}"),
        expected: "a command with an editor of the complete part".into(),
    }
}
