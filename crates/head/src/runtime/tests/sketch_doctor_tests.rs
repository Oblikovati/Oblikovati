// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Doctor in the open sketch: its tests, its findings, and their treatment (#4430).

use super::super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, frame, open_sketch},
};
use oblikovati_api::wire::{METHOD_DOCUMENTS_CREATE, METHOD_SKETCH_ADD_ENTITY};
use oblikovati_gui::{
    GuiDoctorPage as Page, GuiDoctorStep as Step, GuiDoctorTreatment as Treatment, GuiShellAction,
    GuiSketchDoctor,
};
use serde_json::json;

/// Sketch Doctor for one open line.
fn with_open_line() -> Runtime {
    let mut rt = open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[1.0, 1.0], [3.0, 1.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    rt.start_command("Sketch.Doctor").expect("Sketch Doctor");
    frame(&mut rt);
    rt
}

fn step(rt: &mut Runtime, steps: &[Step]) {
    for step in steps {
        rt.handle_shell_action(&GuiShellAction::SketchDoctor(*step));
        frame(rt);
    }
}

fn shown(rt: &Runtime) -> GuiSketchDoctor {
    let shown = rt.build_frame_commands().sketch_doctor;
    shown.expect("an open window of Sketch Doctor")
}

#[test]
fn the_first_problem_is_selected_and_the_view_shows_its_curves() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_open_line();
    assert!(shown(&rt).findings.is_empty());
    assert!(rt.entities_of_problem().is_empty());
    step(&mut rt, &[Step::Next]);
    assert_eq!(shown(&rt).page, Page::Select, "no problem to examine");
    step(&mut rt, &[Step::OpenTests, Step::RunTests]);
    let doctor = shown(&rt);
    assert_eq!(
        (doctor.findings, doctor.chosen),
        (vec!["Open loop".to_owned()], Some(0))
    );
    assert_eq!(rt.entities_of_problem().len(), 1);
    step(&mut rt, &[Step::Next, Step::Highlight(false)]);
    assert!(rt.entities_of_problem().is_empty());
    step(&mut rt, &[Step::Highlight(true), Step::Next, Step::Back]);
    assert_eq!(shown(&rt).page, Page::Examine);
    assert_eq!(rt.entities_of_problem().len(), 1);
}

#[test]
fn no_test_finds_nothing_and_all_tests_are_checked_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_open_line();
    let clear = [0, 1, 2, 3, 4].map(|number| Step::SetTest(number, false));
    step(&mut rt, &[Step::OpenTests]);
    step(&mut rt, &clear);
    assert!(shown(&rt).tests.iter().all(|(_, checked)| !checked));
    step(&mut rt, &[Step::RunTests]);
    assert_eq!((shown(&rt).findings.len(), shown(&rt).chosen), (0, None));
    step(&mut rt, &[Step::OpenTests]);
    assert!(shown(&rt).tests.iter().all(|(_, checked)| *checked));
    step(&mut rt, &[Step::Cancel]);
    assert_eq!(
        shown(&rt).page,
        Page::Select,
        "only the list of tests closes"
    );
}

#[test]
fn finish_starts_the_selected_treatment() {
    let _lease = crate::test_context::acquire();
    let to_treat = [Step::OpenTests, Step::RunTests, Step::Next, Step::Next];
    let mut rt = with_open_line();
    step(&mut rt, &to_treat);
    let both = [Treatment::CloseLoop, Treatment::EditSketch];
    assert_eq!(shown(&rt).treatments, both);
    step(&mut rt, &[Step::Treat(Treatment::EditSketch), Step::Next]);
    assert_eq!(shown(&rt).page, Page::Returned);
    assert!(rt.entities_of_problem().is_empty());
    step(&mut rt, &[Step::Cancel]);
    assert_eq!(rt.build_frame_commands().sketch_doctor, None);
    assert_eq!(rt.status_message(), "Ready");
    rt.start_command("Sketch.Doctor").expect("Sketch Doctor");
    step(&mut rt, &to_treat);
    step(&mut rt, &[Step::Next]);
    let state = rt.build_frame_commands();
    assert_eq!((state.sketch_doctor, state.close_loop_notice), (None, true));
}

#[test]
fn the_findings_end_with_their_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_open_line();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    frame(&mut rt);
    assert_eq!(rt.build_frame_commands().sketch_doctor, None);
    let refused = rt.start_command("Sketch.Doctor").unwrap_err();
    assert!(refused.contains("expected an open sketch"), "{refused}");
}
