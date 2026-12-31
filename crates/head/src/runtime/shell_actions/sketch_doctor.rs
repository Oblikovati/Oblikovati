// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Doctor of the open sketch: its tests, its findings, and their treatment (#4430).

use crate::runtime::{DesktopRuntime, edited_sketch::EditedSketch};
use oblikovati_foundation::Diagnostic;
use oblikovati_gui::{
    GuiDoctorPage as Page, GuiDoctorStep as Step, GuiDoctorTreatment as Treatment, GuiShellAction,
    GuiSketchDoctor,
};
use oblikovati_workspace::DocumentFiles;

pub(in crate::runtime) const SKETCH_DOCTOR: &str = "Sketch.Doctor";

/// The page that comes after each page, for the two buttons.
const BACK: [(Page, Page); 2] = [(Page::Examine, Page::Select), (Page::Treat, Page::Examine)];
const NEXT: [(Page, Page); 2] = [(Page::Select, Page::Examine), (Page::Examine, Page::Treat)];

/// The code and the name of each test, and if it is checked.
type Tests = Vec<(&'static str, &'static str, bool)>;

/// The open windows of Sketch Doctor. The findings are about one sketch.
pub(in crate::runtime) struct SketchDoctor {
    sketch: EditedSketch,
    page: Page,
    tests: Tests,
    /// Each problem, and if Close Loop is a treatment for it.
    findings: Vec<(Diagnostic, bool)>,
    chosen: Option<usize>,
    highlighted: bool,
    treatment: Treatment,
}

impl SketchDoctor {
    fn of(sketch: EditedSketch, tests: Tests) -> Self {
        Self {
            sketch,
            page: Page::Select,
            tests,
            findings: Vec::new(),
            chosen: None,
            highlighted: true,
            treatment: Treatment::default(),
        }
    }

    fn finding(&self) -> Option<&(Diagnostic, bool)> {
        self.findings.get(self.chosen?)
    }

    fn treatments(&self) -> Vec<Treatment> {
        let can_close = self.finding().is_some_and(|(_, can_close)| *can_close);
        let close = can_close.then_some(Treatment::CloseLoop);
        close.into_iter().chain([Treatment::EditSketch]).collect()
    }

    /// The first treatment of the finding is the proposed one.
    fn choose(&mut self, number: usize) {
        self.chosen = (number < self.findings.len()).then_some(number);
        self.highlighted = true;
        self.treatment = self.treatments()[0];
    }

    fn selected_tests(&self) -> Vec<&'static str> {
        let tests = self.tests.iter().filter(|(.., checked)| *checked);
        tests.map(|(code, ..)| *code).collect()
    }

    fn show(&mut self, findings: Vec<(Diagnostic, bool)>) {
        self.findings = findings;
        self.page = Page::Select;
        self.choose(0);
    }

    fn shown(&self) -> GuiSketchDoctor {
        let tests = self
            .tests
            .iter()
            .map(|(_, name, checked)| (*name, *checked));
        let titles = self.findings.iter().map(|(problem, _)| title(problem));
        let explanation = self.finding().map(|(problem, _)| problem.message.clone());
        GuiSketchDoctor {
            page: self.page,
            tests: tests.collect(),
            findings: titles.collect(),
            chosen: self.chosen,
            explanation: explanation.unwrap_or_default(),
            highlighted: self.highlighted,
            treatments: self.treatments(),
            treatment: self.treatment,
        }
    }

    /// Change the state of the open page. The other steps need the application.
    fn change(&mut self, step: Step) {
        match step {
            Step::OpenTests => self.open_tests(),
            Step::SetTest(number, on) => self.set_test(number, on),
            Step::Choose(number) => self.choose(number),
            Step::Highlight(on) => self.highlighted = on,
            Step::Treat(treatment) => self.treatment = treatment,
            Step::Back => self.turn_page(BACK),
            Step::Next => self.turn_page(NEXT),
            Step::RunTests | Step::Cancel => {}
        }
    }

    fn open_tests(&mut self) {
        for (.., checked) in &mut self.tests {
            *checked = true;
        }
        self.page = Page::Tests;
    }

    fn set_test(&mut self, number: usize, on: bool) {
        if let Some((.., checked)) = self.tests.get_mut(number) {
            *checked = on;
        }
    }

    fn turn_page(&mut self, turns: [(Page, Page); 2]) {
        let turn = turns.into_iter().find(|(from, _)| *from == self.page);
        if let Some((_, to)) = turn.filter(|_| self.chosen.is_some()) {
            self.page = to;
        }
    }
}

/// The name of the problem in the list.
fn title(problem: &Diagnostic) -> String {
    let defect = problem.defect.as_ref();
    defect.map_or_else(|| problem.code.clone(), |defect| defect.offending.clone())
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_sketch_doctor(&mut self) -> Result<(), String> {
        let sketch = self
            .frame
            .edited_sketch
            .filter(|_| self.active_sketch().is_some());
        let sketch = sketch.ok_or("Sketch Doctor: expected an open sketch; edit a sketch first")?;
        let tests = self.workspace.sketch_doctor_tests();
        let tests = tests.map(|(code, name)| (code, name, true)).to_vec();
        self.frame.sketch_doctor = Some(SketchDoctor::of(sketch, tests));
        self.status_message = "Diagnose the sketch, and select a problem".into();
        Ok(())
    }

    /// Use a control of the windows; `None` for each other action.
    pub(in crate::runtime) fn sketch_doctor_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        let GuiShellAction::SketchDoctor(step) = action else {
            return None;
        };
        let page = self.frame.sketch_doctor.as_ref()?.page;
        Some(match (page, *step) {
            (_, Step::RunTests) => self.run_sketch_tests(),
            (Page::Treat, Step::Next) => self.treat_sketch_problem(),
            (Page::Tests, Step::Cancel) => self.leave_sketch_tests(),
            (_, Step::Cancel) => self.close_sketch_doctor(),
            (_, step) => self.change_sketch_doctor(step),
        })
    }

    pub(in crate::runtime) fn shown_sketch_doctor(&self) -> Option<GuiSketchDoctor> {
        self.frame.sketch_doctor.as_ref().map(SketchDoctor::shown)
    }

    /// The curves of the problem that the view shows in green.
    pub(in crate::runtime) fn entities_of_problem(&self) -> Vec<u64> {
        let doctor = self.frame.sketch_doctor.as_ref();
        let doctor = doctor.filter(|it| it.highlighted && it.page != Page::Returned);
        let finding = doctor.and_then(SketchDoctor::finding);
        let entities =
            finding.map(|(problem, _)| self.workspace.entities_of_sketch_problem(problem));
        entities.unwrap_or_default()
    }

    /// The findings end with their sketch: they must not come back in the next one.
    pub(in crate::runtime) fn end_doctor_without_sketch(&mut self) {
        let open = self
            .frame
            .edited_sketch
            .filter(|_| self.active_sketch().is_some());
        let doctor = &mut self.frame.sketch_doctor;
        if doctor.as_ref().is_some_and(|it| Some(it.sketch) != open) {
            *doctor = None;
        }
    }

    fn change_sketch_doctor(&mut self, step: Step) -> Result<(), String> {
        if let Some(doctor) = &mut self.frame.sketch_doctor {
            doctor.change(step);
        }
        Ok(())
    }

    fn leave_sketch_tests(&mut self) -> Result<(), String> {
        if let Some(doctor) = &mut self.frame.sketch_doctor {
            doctor.page = Page::Select;
        }
        Ok(())
    }

    fn run_sketch_tests(&mut self) -> Result<(), String> {
        let Some(doctor) = &mut self.frame.sketch_doctor else {
            return Ok(());
        };
        let findings = self
            .workspace
            .diagnose_edited_sketch(&doctor.selected_tests());
        let findings = findings.map_err(|cause| cause.to_string())?.into_iter();
        let findings = findings.map(|problem| {
            let can_close = self.workspace.can_close_loop(&problem);
            (problem, can_close)
        });
        doctor.show(findings.collect());
        Ok(())
    }

    /// Finish: Close Loop has its own instructions, and Edit Sketch tells that the user must do it.
    fn treat_sketch_problem(&mut self) -> Result<(), String> {
        let Some(doctor) = &mut self.frame.sketch_doctor else {
            return Ok(());
        };
        if doctor.treatment == Treatment::EditSketch {
            doctor.page = Page::Returned;
            return Ok(());
        }
        self.close_sketch_doctor()?;
        self.ask_close_loop()
    }

    fn close_sketch_doctor(&mut self) -> Result<(), String> {
        self.frame.sketch_doctor = None;
        self.status_message = self.resting_status();
        Ok(())
    }
}
