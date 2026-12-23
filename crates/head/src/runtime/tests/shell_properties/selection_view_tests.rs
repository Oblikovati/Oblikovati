// SPDX-License-Identifier: GPL-2.0-only
//! The selection filter, and the views that show the selected items (#4308).
use super::super::DesktopRuntime;
use super::sketch_tool_input_tests::{click, open_sketch};
use super::{author_extruded_part, call_wire};
use oblikovati_api::{types::INFERENCE_SCOPE_SELECTED_GEOMETRY, wire::METHOD_VIEW_SET_CAMERA};
use oblikovati_gui::{
    GuiCommandState, GuiCubeFace, GuiOrientCommand, GuiSelectionKind, GuiSelectionMode,
    GuiShellAction, GuiViewCommand,
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
/// The center of the window shows the top face of the box.
const TOP_FACE: [i32; 2] = [640, 400];

fn runtime_over_box() -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    author_extruded_part(&mut rt, "Views", "5 mm");
    look_from(&mut rt, [1.0, 0.5, 12.0]);
    rt
}

fn look_from(rt: &mut Runtime, eye: [f64; 3]) {
    let camera = json!({"eye": eye, "target": [1.0, 0.5, 0.0], "up": [0, 1, 0], "fov": 0.4});
    call_wire(rt, METHOD_VIEW_SET_CAMERA, camera);
    rt.step_frame([1280, 800], [1.0; 2], 0.016).expect("frame");
}

fn click_top(rt: &mut Runtime) -> Vec<String> {
    let document = rt.workspace.active_document_id().unwrap().raw();
    rt.handle_shell_action(&GuiShellAction::ClickModel {
        document,
        pixel: TOP_FACE,
        toggle: false,
        extrude_profile: None,
    });
    rt.selected_model_items().to_vec()
}

fn state(rt: &mut Runtime) -> GuiCommandState {
    rt.build_frame_commands()
}

fn enable(rt: &mut Runtime, kind: GuiSelectionKind, enabled: bool) {
    rt.handle_shell_action(&GuiShellAction::SetSelectionEnabled { kind, enabled });
}

#[test]
fn the_filter_selects_only_the_kinds_that_are_on() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    assert!(click_top(&mut rt)[0].starts_with("face:"));
    enable(&mut rt, GuiSelectionKind::Face, false);
    assert!(click_top(&mut rt).is_empty(), "{}", rt.status_message);
    enable(&mut rt, GuiSelectionKind::Body, true);
    assert_eq!(click_top(&mut rt), ["body/0"]);
    assert_eq!(state(&mut rt).selection_mode, GuiSelectionMode::Custom);
}

#[test]
fn the_first_kind_of_the_list_wins() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    enable(&mut rt, GuiSelectionKind::Body, true);
    assert!(click_top(&mut rt)[0].starts_with("face:"));
    let entries = state(&mut rt).selection_filter.unwrap().entries;
    let from = entries
        .iter()
        .position(|it| it.kind == GuiSelectionKind::Body);
    let from = from.unwrap();
    rt.handle_shell_action(&GuiShellAction::MoveSelectionKind { from, to: 0 });
    assert_eq!(click_top(&mut rt), ["body/0"]);
    rt.handle_shell_action(&GuiShellAction::MoveSelectionKind { from: 90, to: 0 });
    assert!(rt.status_message.contains("90"), "{}", rt.status_message);
    rt.handle_shell_action(&GuiShellAction::ResetSelectionFilter);
    assert_eq!(state(&mut rt).selection_mode, GuiSelectionMode::All);
    let faces = GuiShellAction::SetSelectionMode(GuiSelectionMode::Faces);
    rt.handle_shell_action(&faces);
    assert_eq!(state(&mut rt).selection_mode, GuiSelectionMode::Faces);
}

#[test]
fn view_face_turns_to_the_selected_face_and_refuses_without_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.handle_shell_action(&GuiShellAction::LookAtSelection);
    assert!(rt.status_message.contains("select one flat face"));
    assert!(!state(&mut rt).look_at_available);
    click_top(&mut rt);
    assert!(state(&mut rt).look_at_available);
    look_from(&mut rt, [9.0, 4.0, 9.0]);
    rt.handle_shell_action(&GuiShellAction::LookAtSelection);
    let camera = rt.workspace.camera();
    let sight = [0, 1].map(|axis| (camera.eye[axis] - camera.target[axis]).abs());
    assert!(sight.iter().all(|side| *side < 1.0e-6), "{camera:?}");
}

#[test]
fn zoom_selected_and_zoom_face_frame_the_item() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let zoom = GuiShellAction::ViewCommand(GuiViewCommand::ZoomSelected {
        extent: [1280, 800],
    });
    rt.handle_shell_action(&zoom);
    assert!(rt.status_message.contains("Select an item"));
    let before = rt.workspace.camera().clone();
    click_top(&mut rt);
    rt.handle_shell_action(&zoom);
    assert_ne!(*rt.workspace.camera(), before);
    look_from(&mut rt, [1.0, 0.5, 12.0]);
    let before = rt.workspace.camera().clone();
    let zoom_face = |pixel| {
        let extent = [1280, 800];
        GuiShellAction::ViewCommand(GuiViewCommand::ZoomFaceAt { pixel, extent })
    };
    rt.handle_shell_action(&zoom_face(TOP_FACE));
    assert_ne!(*rt.workspace.camera(), before);
    look_from(&mut rt, [1.0, 0.5, 12.0]);
    rt.handle_shell_action(&zoom_face([2, 2]));
    assert!(
        rt.status_message.contains("no face"),
        "{}",
        rt.status_message
    );
}

#[test]
fn a_locked_view_keeps_the_items_in_the_middle_when_it_turns() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.handle_shell_action(&GuiShellAction::SetOrientationSelectionLock(true));
    assert!(!state(&mut rt).orientation_selection_locked);
    click_top(&mut rt);
    rt.handle_shell_action(&GuiShellAction::SetOrientationSelectionLock(true));
    assert!(state(&mut rt).orientation_selection_locked);
    let front = GuiOrientCommand::Face(GuiCubeFace::Front);
    rt.orient_view(front, false);
    let target = rt.workspace.camera().target;
    assert!(
        (target[2] - 0.5).abs() < 1.0e-3,
        "the top face is at 5 mm: {target:?}"
    );
    rt.handle_shell_action(&GuiShellAction::SetOrientationSelectionLock(false));
    assert!(!state(&mut rt).orientation_selection_locked);
}

#[test]
fn a_line_still_works_after_the_scope_geometry_is_deleted() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let line = |rt: &mut Runtime, ends: [[f64; 2]; 2]| {
        rt.handle_shell_action(&GuiShellAction::Command("Sketch.Line"));
        ends.into_iter().for_each(|at| click(rt, at));
        rt.escape_active_interaction();
        rt.escape_active_interaction();
    };
    line(&mut rt, [[0.0, 0.0], [2.0, 1.0]]);
    click(&mut rt, [1.0, 0.5]);
    let entities = rt.workspace().selected_sketch_entities();
    assert_eq!(entities.len(), 1, "{}", rt.status_message);
    let mut scope = state(&mut rt).sketch_inference_scope.expect("a scope");
    scope.scope = INFERENCE_SCOPE_SELECTED_GEOMETRY;
    scope.entities = Some(entities);
    rt.handle_shell_action(&GuiShellAction::SetInferenceScope(scope.clone()));
    assert_eq!(state(&mut rt).sketch_inference_scope, Some(scope));
    rt.handle_shell_action(&GuiShellAction::DeleteSketchSelection);
    line(&mut rt, [[0.0, 2.0], [2.0, 2.5]]);
    click(&mut rt, [1.0, 2.25]);
    let drawn = rt.workspace().selected_sketch_entities();
    assert_eq!(drawn.len(), 1, "{}", rt.status_message);
}
