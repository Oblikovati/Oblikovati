// SPDX-License-Identifier: GPL-2.0-only
//! The windows of Sketch Doctor: select a problem, examine it, and treat it (#4430).

use crate::accessible_controls::AccessibleControls;
use crate::widget_abi::{ModalVeil, dialog_selectable, next_window_position};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Key, Ui};

const WIZARD: &str = "Sketch Doctor";
const TESTS: &str = "Diagnose Sketch";
const RETURNED: &str = "Return To Sketch Environment";
const TEXT_WIDTH: f32 = 340.0;
const LIST_SIZE: [f32; 2] = [TEXT_WIDTH, 150.0];
/// The left border of the window, in pixels: it covers the browser, and not the problem in the view.
const LEFT: f32 = 12.0;
/// The upper border of the window, as a part of the height of the application.
const TOP: f32 = 0.25;

/// The open page of Sketch Doctor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiDoctorPage {
    Select,
    /// The list of the tests, above the page Select.
    Tests,
    Examine,
    Treat,
    /// The user must correct the problem in the sketch.
    Returned,
}

impl GuiDoctorPage {
    fn title(self) -> &'static str {
        match self {
            Self::Select | Self::Examine | Self::Treat => WIZARD,
            Self::Tests => TESTS,
            Self::Returned => RETURNED,
        }
    }
}

/// What Finish starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDoctorTreatment {
    CloseLoop,
    #[default]
    EditSketch,
}

impl GuiDoctorTreatment {
    fn label(self) -> &'static str {
        match self {
            Self::CloseLoop => "Close Loop",
            Self::EditSketch => "Edit Sketch",
        }
    }
}

/// What the user does in the windows of Sketch Doctor.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiDoctorStep, GuiShellAction};
/// let next = GuiShellAction::SketchDoctor(GuiDoctorStep::Next);
/// assert_ne!(next, GuiShellAction::SketchDoctor(GuiDoctorStep::Back));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiDoctorStep {
    OpenTests,
    /// The position of a test, and if it is checked.
    SetTest(usize, bool),
    RunTests,
    /// Select the finding at this position.
    Choose(usize),
    Highlight(bool),
    Treat(GuiDoctorTreatment),
    Back,
    /// The next page, or Finish on the last one.
    Next,
    /// Leave the open window.
    Cancel,
}

/// The state of Sketch Doctor; the host owns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchDoctor {
    pub page: GuiDoctorPage,
    pub tests: Vec<(&'static str, bool)>,
    pub findings: Vec<String>,
    pub chosen: Option<usize>,
    pub explanation: String,
    pub highlighted: bool,
    pub treatments: Vec<GuiDoctorTreatment>,
    pub treatment: GuiDoctorTreatment,
}

#[derive(Default)]
pub(crate) struct SketchDoctorUi {
    open: Option<&'static str>,
    veil: ModalVeil,
}

impl SketchDoctorUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let shown = state.sketch_doctor.as_ref();
        // The user must see the highlighted curves behind the window.
        self.veil.lift(ui, shown.is_some());
        let title = shown.map(|it| it.page.title());
        if let Some(title) = title.filter(|title| self.open != Some(title)) {
            ui.open_popup(title);
        }
        self.open = title;
        if let Some(doctor) = shown {
            draw_window(ui, doctor, actions);
        }
    }
}

fn draw_window(ui: &Ui, doctor: &GuiSketchDoctor, actions: &mut Vec<GuiShellAction>) {
    next_window_position(ui, [LEFT, ui.io().display_size[1] * TOP]);
    let title = doctor.page.title();
    let Some(_window) = ui.modal_dialog(title) else {
        return;
    };
    let step = match doctor.page {
        GuiDoctorPage::Select => select_page(ui, doctor),
        GuiDoctorPage::Tests => tests_page(ui, doctor),
        GuiDoctorPage::Examine => examine_page(ui, doctor),
        GuiDoctorPage::Treat => treat_page(ui, doctor),
        GuiDoctorPage::Returned => returned_page(ui),
    };
    let left = ui.is_key_pressed_no_repeat(Key::Escape);
    let step = step.or(left.then_some(GuiDoctorStep::Cancel));
    actions.extend(step.map(GuiShellAction::SketchDoctor));
}

fn select_page(ui: &Ui, doctor: &GuiSketchDoctor) -> Option<GuiDoctorStep> {
    ui.plain_text("Select a problem to examine.");
    let mut step = ui
        .push_button("Diagnose Sketch...")
        .then_some(GuiDoctorStep::OpenTests);
    if let Some(_list) = ui.child_window("##findings").size(LIST_SIZE).begin() {
        for (number, finding) in doctor.findings.iter().enumerate() {
            let _row = ui.push_id(number.to_string());
            if dialog_selectable(ui, finding, doctor.chosen == Some(number)) {
                step = Some(GuiDoctorStep::Choose(number));
            }
        }
    }
    step.or(footer(ui, false, ("Next", doctor.chosen.is_some())))
}

fn tests_page(ui: &Ui, doctor: &GuiSketchDoctor) -> Option<GuiDoctorStep> {
    let mut step = None;
    for (number, (name, checked)) in doctor.tests.iter().enumerate() {
        let mut checked = *checked;
        if ui.check_row(name, &mut checked) {
            step = Some(GuiDoctorStep::SetTest(number, checked));
        }
    }
    ui.separator();
    let run = ui.push_button("OK");
    ui.same_line();
    let left = ui.push_button("Cancel");
    step.or(run.then_some(GuiDoctorStep::RunTests))
        .or(left.then_some(GuiDoctorStep::Cancel))
}

fn examine_page(ui: &Ui, doctor: &GuiSketchDoctor) -> Option<GuiDoctorStep> {
    ui.plain_text("Examine");
    problem_text(ui, doctor);
    let label = match doctor.highlighted {
        true => "Unhighlight Problem",
        false => "Highlight Problem",
    };
    let highlight = ui.push_button(label);
    let highlight = highlight.then_some(GuiDoctorStep::Highlight(!doctor.highlighted));
    highlight.or(footer(ui, true, ("Next", true)))
}

fn treat_page(ui: &Ui, doctor: &GuiSketchDoctor) -> Option<GuiDoctorStep> {
    ui.plain_text("Treat");
    problem_text(ui, doctor);
    let mut step = None;
    for treatment in &doctor.treatments {
        if ui.radio_row(treatment.label(), *treatment == doctor.treatment) {
            step = Some(GuiDoctorStep::Treat(*treatment));
        }
    }
    step.or(footer(ui, true, ("Finish", true)))
}

fn returned_page(ui: &Ui) -> Option<GuiDoctorStep> {
    wrapped(ui, "Correct the problem manually with the sketch commands.");
    ui.separator();
    ui.push_button("OK").then_some(GuiDoctorStep::Cancel)
}

fn problem_text(ui: &Ui, doctor: &GuiSketchDoctor) {
    let name = doctor.chosen.and_then(|number| doctor.findings.get(number));
    ui.plain_text(name.map_or("", String::as_str));
    wrapped(ui, &doctor.explanation);
}

fn wrapped(ui: &Ui, text: &str) {
    let _wrap = ui.push_text_wrap_pos_with_pos(ui.cursor_pos()[0] + TEXT_WIDTH);
    ui.plain_text_wrapped(text);
}

fn footer(ui: &Ui, has_back: bool, (next, ready): (&str, bool)) -> Option<GuiDoctorStep> {
    ui.separator();
    let mut step = None;
    if has_back {
        step = ui.push_button("Back").then_some(GuiDoctorStep::Back);
        ui.same_line();
    }
    ui.disabled(!ready, || {
        if ui.push_button(next) {
            step = Some(GuiDoctorStep::Next);
        }
    });
    ui.same_line();
    step.or(ui.push_button("Cancel").then_some(GuiDoctorStep::Cancel))
}
