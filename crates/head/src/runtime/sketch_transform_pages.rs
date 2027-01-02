// SPDX-License-Identifier: GPL-2.0-only
//! The questions of Rotate, Scale, and Stretch about dimensions and relations, and their refusal
//! (#4430). They are pages of the panel, thus the picks and the value stay while the user decides.

use super::{DesktopRuntime, sketch_transform_session::TransformPage};
use oblikovati_command_core::{
    ApplicationPrompt, PanelControlSpec, PanelLifecycleActions, PanelSection, PanelValue,
    PromptFrequency, PropertyPanelSpec,
};
use oblikovati_foundation::{Defect, Diagnostic, Severity};
use oblikovati_gui::{GuiShellAction, LAST_ANSWER, QUESTION_FREQUENCY, question_frequency_view};
use oblikovati_workspace::{DocumentFiles, Workspace};

const DIMENSIONS: &str = "Relax Dimensions";
const DIMENSIONS_TEXT: &str =
    "The selected geometry has dimensions. Relax the existing dimensions if necessary?";
const QUESTION: &str = "Remove Constraints";
const QUESTION_TEXT: &str =
    "The selected geometry is constrained to other geometry. Remove these constraints?";
const REFUSED_TEXT: &str = "The selected geometry could not be rotated";
const SCALE_REFUSED_TEXT: &str = "The selected geometry could not be scaled. See Constraint Settings for Sketch Edit Tools (Constraint Policies)";

fn units_diagnostic(field: &str, conflict: &str) -> Diagnostic {
    const CODE: &str = "P008";
    let defect = Defect::new(CODE, field, conflict, "a value with the units of the field");
    Diagnostic::new(Severity::Error, CODE, conflict).with_defect(defect)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show the open page in place of the fields, and a value that the tool refuses in red.
    pub(super) fn refine_transform_panel(&self, spec: &mut PropertyPanelSpec) {
        if let Some(page) = self.frame.transform.page {
            *spec = page_spec(page, &spec.command_id);
            if let TransformPage::Question(answers) = page {
                let prompt = prompt_of(answers);
                let shown = self.frame.prompt_preferences.frequency(prompt);
                spec.sections[0].controls.push(frequency_control(shown));
            }
            return;
        }
        spec.actions.can_apply &= !self.workspace.scales_image_to_zero();
        self.check_transform_value(spec);
    }

    /// Show the result of the value, or why the tool refuses it.
    fn check_transform_value(&self, spec: &mut PropertyPanelSpec) {
        let result = self.workspace.sketch_tool_value_text();
        spec.expression_values
            .extend(result.map(|(field, text)| (field.to_owned(), text)));
        if let Some(field) = self.workspace.refused_sketch_tool_field() {
            spec.refused_fields.insert(field.to_owned());
            spec.actions.can_apply = false;
            if let Some(conflict) = self.workspace.sketch_tool_units_conflict() {
                spec.refuse_field(field, units_diagnostic(field, &conflict));
            }
        }
    }

    /// The user pressed the first (`accepts`) or the last button of the page. False when no page
    /// is open.
    pub(super) fn answer_transform_page(&mut self, accepts: bool) -> bool {
        let Some(page) = self.frame.transform.page.take() else {
            return false;
        };
        match page {
            TransformPage::Question(answers) => {
                let on = PanelValue::Toggle(true);
                let answer = answers[usize::from(accepts)];
                self.workspace.edit_active_tool_field(answer, on);
                self.ask_transform_question();
                self.start_transform_value();
            }
            TransformPage::Refused => self.start_transform_again(),
        }
        self.frame.sketch_input.typing = Default::default();
        self.show_sketch_tool_panel();
        true
    }

    /// Return gives the answer that has the keyboard, which is No when a question opens
    /// (stretch-46). False when no question is open.
    pub(super) fn answer_question_with_key(&mut self) -> bool {
        if !matches!(self.frame.transform.page, Some(TransformPage::Question(_))) {
            return false;
        }
        let mut widgets = self.frame.accessible_widgets.iter();
        let accepts = widgets.any(|it| it.focused && it.label == "Yes");
        self.answer_transform_page(accepts)
    }

    /// Open the page of the next question that the tool has. A question that the user suppressed
    /// has the answer No (stretch-31, scale-27).
    pub(super) fn ask_transform_question(&mut self) {
        while let Some(question) = self.workspace.sketch_tool_question() {
            let prompt = prompt_of(question);
            if !self.is_prompt_suppressed(prompt) {
                self.consume_once_prompt(prompt);
                self.frame.transform.page = Some(TransformPage::Question(question));
                self.shell.property_panel_mut().focus_field(LAST_ANSWER);
                return;
            }
            let on = PanelValue::Toggle(true);
            self.workspace.edit_active_tool_field(question[0], on);
            if self.workspace.sketch_tool_question() == Some(question) {
                return;
            }
        }
    }

    /// The user chose in the list of the open question how often it comes back. False for each
    /// other field.
    pub(super) fn choose_question_frequency(&mut self, field: &str, value: &PanelValue) -> bool {
        let (QUESTION_FREQUENCY, PanelValue::Choice(label)) = (field, value) else {
            return false;
        };
        let mut all = PromptFrequency::ALL.into_iter();
        let chosen = all.find(|it| it.label() == label);
        if let (Some(TransformPage::Question(answers)), Some(frequency)) =
            (self.frame.transform.page, chosen)
        {
            let prompt = prompt_of(answers);
            self.handle_shell_action(&GuiShellAction::SetPromptFrequency { prompt, frequency });
            self.show_sketch_tool_panel();
        }
        true
    }

    /// After a refusal, the next try starts with the geometry.
    fn start_transform_again(&mut self) {
        let settings = self.kept_transform_values();
        if let Some(command) = self.active_sketch_tool() {
            self.restart_sketch_tool(&command, settings);
        }
    }

    /// Tell that a relation stopped the rotation or the scale. False for each other result.
    pub(super) fn shows_refused_transform(&mut self, command: &str, error: &str) -> bool {
        // An incomplete input is not a refusal of the geometry.
        let is_complete = self.waits_for_transform_value()
            && self.workspace.refused_sketch_tool_field().is_none();
        let is_scale = command == "Sketch.Scale" && !error.is_empty() && is_complete;
        if !is_scale && !Workspace::<F>::is_held_rotation(error) {
            return false;
        }
        self.frame.transform.page = Some(TransformPage::Refused);
        self.show_sketch_tool_panel();
        true
    }
}

/// The prompts of the question pages.
pub(super) const QUESTIONS: [ApplicationPrompt; 2] = [
    ApplicationPrompt::RelaxSketchDimensions,
    ApplicationPrompt::RemoveSketchConstraintsOnMove,
];

/// The question about relations is the same as the one of Move.
fn prompt_of([_, yes]: [&'static str; 2]) -> ApplicationPrompt {
    match yes {
        "relax" => ApplicationPrompt::RelaxSketchDimensions,
        _ => ApplicationPrompt::RemoveSketchConstraintsOnMove,
    }
}

fn frequency_control(shown: PromptFrequency) -> PanelControlSpec {
    PanelControlSpec::CustomView {
        id: QUESTION_FREQUENCY.into(),
        label: "Show this message".into(),
        view_id: question_frequency_view(shown),
    }
}

/// The title, the text, and the names of the two buttons.
fn page_words(
    page: TransformPage,
    command: &str,
) -> (&'static str, &'static str, [&'static str; 2]) {
    match page {
        TransformPage::Question([_, "relax"]) => (DIMENSIONS, DIMENSIONS_TEXT, ["Yes", "No"]),
        TransformPage::Question(_) => (QUESTION, QUESTION_TEXT, ["Yes", "No"]),
        TransformPage::Refused if command == "Sketch.Scale" => {
            ("Scale", SCALE_REFUSED_TEXT, ["OK", "Cancel"])
        }
        TransformPage::Refused => ("Rotate", REFUSED_TEXT, ["OK", "Cancel"]),
    }
}

fn page_spec(page: TransformPage, command: &str) -> PropertyPanelSpec {
    let (title, text, [ok_label, cancel_label]) = page_words(page, command);
    let mut spec = PropertyPanelSpec::new(command, title);
    spec.sections.push(text_section(title, text));
    spec.actions = PanelLifecycleActions {
        can_apply: false,
        ok_label,
        cancel_label,
        ..PanelLifecycleActions::default()
    };
    spec
}

fn text_section(title: &str, text: &str) -> PanelSection {
    let note = PanelControlSpec::Note {
        id: "page_text".into(),
        text: text.into(),
    };
    PanelSection {
        id: "page".into(),
        title: title.into(),
        collapsed: false,
        controls: vec![note],
    }
}
