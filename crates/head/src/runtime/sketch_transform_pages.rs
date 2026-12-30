// SPDX-License-Identifier: GPL-2.0-only
//! The questions of Rotate, Scale, and Stretch about dimensions and relations, and their refusal
//! (#4430). They are pages of the panel, thus the picks and the value stay while the user decides.

use super::{DesktopRuntime, sketch_transform_session::TransformPage};
use oblikovati_command_core::{
    PanelControlSpec, PanelLifecycleActions, PanelSection, PanelValue, PropertyPanelSpec,
};
use oblikovati_workspace::{DocumentFiles, Workspace};

const DIMENSIONS: &str = "Relax Dimensions";
const DIMENSIONS_TEXT: &str =
    "The selected geometry has dimensions. Relax the existing dimensions if necessary?";
const QUESTION: &str = "Remove Constraints";
const QUESTION_TEXT: &str =
    "The selected geometry is constrained to other geometry. Remove these constraints?";
const REFUSED_TEXT: &str = "The selected geometry could not be rotated";
const SCALE_REFUSED_TEXT: &str = "The selected geometry could not be scaled. See Constraint Settings for Sketch Edit Tools (Constraint Policies)";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show the open page in place of the fields, and a value that the tool refuses in red.
    pub(super) fn refine_transform_panel(&self, spec: &mut PropertyPanelSpec) {
        if let Some(page) = self.frame.transform.page {
            *spec = page_spec(page, &spec.command_id);
            return;
        }
        if let Some(field) = self.workspace.refused_sketch_tool_field() {
            spec.refused_fields.insert(field.to_owned());
            spec.actions.can_apply = false;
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

    /// Open the page of the next question that the tool has.
    pub(super) fn ask_transform_question(&mut self) {
        if let Some(question) = self.workspace.sketch_tool_question() {
            self.frame.transform.page = Some(TransformPage::Question(question));
        }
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
