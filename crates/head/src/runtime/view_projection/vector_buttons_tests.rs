// SPDX-License-Identifier: GPL-2.0-only
//! The buttons of Project (#4405).
use crate::runtime::{DesktopRuntime, tests::part_panel_picks_tests::runtime_over_box};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn projecting_along(eye: [f64; 3]) -> Runtime {
    let mut rt = runtime_over_box();
    start(&mut rt, eye);
    rt
}

fn start(rt: &mut Runtime, eye: [f64; 3]) {
    rt.workspace.camera_mut().eye = eye;
    rt.workspace.camera_mut().target = [0.0; 3];
    rt.start_command("Surface.ProjectCos").unwrap();
}

fn edit(rt: &mut Runtime, field: &str, value: PanelValue) {
    let event = PropertyPanelEvent::FieldChanged {
        field_id: field.into(),
        value,
    };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(event));
}

fn press(rt: &mut Runtime, field: &str) {
    edit(rt, field, PanelValue::Toggle(true));
}

fn features(rt: &Runtime) -> usize {
    let part = rt.workspace.active_document().unwrap().as_part().unwrap();
    part.document().features().features().len()
}

#[test]
fn the_status_shows_the_vector_into_the_scene_while_the_view_gives_it() {
    let _guard = crate::runtime::tests::lock_gui_runtime();
    let mut rt = projecting_along([0.0, 0.0, 9.0]);
    let shown = rt.status_message.clone();
    assert!(shown.ends_with("Vector: (-0.000 -0.000 -1.000)"), "{shown}");
    edit(&mut rt, "vectorOptions", PanelValue::Choice("X".into()));
    assert!(!rt.status_message.contains("Vector: ("));
}

/// The draft vector of a flange is the view until the user selects an axis.
#[test]
fn a_flange_tool_takes_the_direction_of_the_view() {
    let _guard = crate::runtime::tests::lock_gui_runtime();
    for command in ["Surface.FilletFlange", "Surface.TubeFlange"] {
        let mut rt = runtime_over_box();
        rt.workspace.camera_mut().eye = [0.0, 0.0, 9.0];
        rt.workspace.camera_mut().target = [0.0; 3];
        rt.start_command(command).unwrap();
        let view = Some(PanelValue::Text("0,0,9".into()));
        assert_eq!(rt.vector_field("viewDirection"), view, "{command}");
    }
}

#[test]
fn a_retained_vector_is_there_at_the_next_start() {
    let _guard = crate::runtime::tests::lock_gui_runtime();
    let mut rt = projecting_along([0.0, 0.0, 9.0]);
    press(&mut rt, "retainVector");
    start(&mut rt, [5.0, 0.0, 0.0]);
    let kept = Some(PanelValue::Text("0,0,9".into()));
    assert_eq!(rt.vector_field("viewDirection"), kept);
    press(&mut rt, "refreshVector");
    let now = Some(PanelValue::Text("5,0,0".into()));
    assert_eq!(rt.vector_field("viewDirection"), now);
}

#[test]
fn a_created_vector_is_a_work_feature_and_the_tool_stays_open() {
    let _guard = crate::runtime::tests::lock_gui_runtime();
    let mut rt = projecting_along([0.0, 0.0, 9.0]);
    let before = features(&rt);
    press(&mut rt, "createVector");
    assert_eq!(features(&rt), before + 1, "{}", rt.status_message);
    assert!(rt.is_projecting());
}

#[test]
fn undo_keeps_a_step_that_is_no_projection() {
    let _guard = crate::runtime::tests::lock_gui_runtime();
    let mut rt = projecting_along([0.0, 0.0, 9.0]);
    let before = features(&rt);
    press(&mut rt, "undoProjection");
    assert_eq!(features(&rt), before);
    assert!(rt.status_message.contains("no projection"));
}
