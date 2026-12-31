// SPDX-License-Identifier: GPL-2.0-only
use super::{DialogFixture, WHOLE};
use crate::{
    GuiCommandState, GuiDoctorPage as Page, GuiDoctorStep as Step, GuiDoctorTreatment as Treatment,
    GuiShellAction, GuiSketchDoctor,
};

/// All steps that the controls of `page` send; `found` tells if there is a problem.
fn steps(page: Page, found: bool) -> Vec<Step> {
    let doctor = GuiSketchDoctor {
        page,
        tests: vec![("Open loops", true), ("Overlapping curves", false)],
        findings: vec!["Open loop".into(); usize::from(found) * 2],
        chosen: found.then_some(0),
        explanation: "The curves do not make a closed loop.".into(),
        highlighted: true,
        treatments: vec![Treatment::CloseLoop, Treatment::EditSketch],
        treatment: Treatment::CloseLoop,
    };
    let mut fixture = DialogFixture::new(GuiCommandState {
        sketch_doctor: Some(doctor),
        ..Default::default()
    });
    let actions = fixture.click_all(WHOLE).into_iter();
    let steps = actions.filter_map(|action| match action {
        GuiShellAction::SketchDoctor(step) => Some(step),
        _ => None,
    });
    steps.collect()
}

fn has_all(steps: &[Step], wanted: &[Step]) {
    for step in wanted {
        assert!(steps.contains(step), "expected {step:?} in {steps:?}");
    }
}

#[test]
fn next_needs_a_problem() {
    let empty = steps(Page::Select, false);
    has_all(&empty, &[Step::OpenTests, Step::Cancel]);
    assert!(!empty.contains(&Step::Next), "{empty:?}");
    has_all(&steps(Page::Select, true), &[Step::Choose(1), Step::Next]);
}

#[test]
fn the_list_of_tests_changes_each_test() {
    let wanted = [Step::SetTest(0, false), Step::SetTest(1, true)];
    let found = steps(Page::Tests, false);
    has_all(&found, &wanted);
    has_all(&found, &[Step::RunTests, Step::Cancel]);
}

#[test]
fn the_pages_of_a_problem_go_back_and_forward() {
    let examine = [Step::Highlight(false), Step::Back, Step::Next, Step::Cancel];
    has_all(&steps(Page::Examine, true), &examine);
    let edit = Step::Treat(Treatment::EditSketch);
    has_all(&steps(Page::Treat, true), &[edit, Step::Back, Step::Next]);
    let mut returned = steps(Page::Returned, true);
    returned.dedup();
    assert_eq!(returned, [Step::Cancel], "OK is the only control");
}
