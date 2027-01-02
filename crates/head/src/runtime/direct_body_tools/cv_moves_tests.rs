// SPDX-License-Identifier: GPL-2.0-only
//! Moves of picked CVs on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_rectangle},
};
use oblikovati_api::wire::METHOD_MODEL_TREE;
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A flat surface with four points in each direction, and the CV in the second row and the third
/// column picked. The keys are of its body and of its face.
fn picked_cv() -> Runtime {
    let mut rt = runtime_over_rectangle();
    let row = |y: u8| (0..4).map(|x| json!([x, y, 0])).collect::<Vec<_>>();
    let rows: Vec<_> = (0..4).map(row).collect();
    let add = json!({ "kind": "networkSurface", "args": { "uCurves": rows } });
    call_wire(&mut rt, "features.add", add);
    frame(&mut rt);
    let [body, face] = keys(&mut rt);
    rt.select_items(vec![format!("cv:{body}:{face}:1:2")]);
    rt
}

fn keys(rt: &mut Runtime) -> [String; 2] {
    let bodies = call_wire(rt, "body.list", json!({}));
    let body = &bodies["bodies"][0];
    [&body["key"], &body["faceKeys"][0]].map(|key| key.as_str().expect("a key").to_owned())
}

/// The highest place of the surface in cm.
fn height(rt: &mut Runtime) -> f64 {
    let [body, _] = keys(rt);
    let range = call_wire(rt, "body.rangeBox", json!({ "bodyKey": body }));
    range["max"][2].as_f64().expect("a number")
}

fn features(rt: &mut Runtime) -> usize {
    let list = call_wire(rt, METHOD_MODEL_TREE, json!({}));
    list["features"].as_array().expect("features").len()
}

#[test]
fn a_typed_number_moves_the_picked_cv_along_its_normal() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_cv();
    let before = features(&mut rt);
    assert_eq!(rt.submit_repl_line("MOVECVNORMAL").error, "");
    assert!(rt.status_message().ends_with("Enter the steps (n, u, v)"));
    assert!(rt.submit_repl_line("1 2 3 4").error.contains("1 to 3"));
    assert_eq!(rt.submit_repl_line("3").error, "");
    assert_eq!(features(&mut rt), before + 1);
    let once = height(&mut rt);
    assert!(once > 0.01);
    // The CV stays picked, thus the next number moves it again.
    assert_eq!(rt.submit_repl_line("3").error, "");
    assert!(height(&mut rt) > 1.9 * once);
    rt.escape_active_interaction();
    assert!(!rt.frame.cv_moves.is_running());
}

#[test]
fn the_panel_moves_the_picked_cv_and_closes() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_cv();
    rt.start_command("Surface.MoveCv").unwrap();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "Z".into(),
        value: PanelValue::Expression("10 mm".into()),
    });
    assert!(rt.commit_cv_panel(false));
    assert!(!rt.cv_panel_is_open() && !rt.frame.cv_moves.is_running());
    assert!(height(&mut rt) > 0.05);
}

#[test]
fn a_tool_without_a_picked_cv_keeps_its_panel_and_tells_the_reason() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_cv();
    rt.select_items(Vec::new());
    let before = features(&mut rt);
    rt.start_command("Surface.MoveCv").unwrap();
    assert!(rt.commit_cv_panel(false));
    assert!(rt.cv_panel_is_open());
    assert!(rt.status_message().contains("pick CVs first"));
    assert_eq!(features(&mut rt), before);
}

fn press(button: ViewportButton, pressed: bool, position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button,
        pressed,
        position,
        modifiers: Default::default(),
    })
}

/// A place in the view without a panel on it.
fn free_place(rt: &Runtime) -> [i32; 2] {
    rt.end_pixel([0.5, 0.5, 0.0]).expect("in the view")
}

#[test]
fn a_drag_moves_the_picked_cv_by_the_sensitivity() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_cv();
    rt.start_command("Surface.MoveCvNormal").unwrap();
    let from = free_place(&rt);
    let to = [from[0] + 120, from[1]];
    let left = ViewportButton::Left;
    assert!(rt.keep_event_from_gui(&press(left, true, from)));
    let motion = ViewportInput::Motion {
        position: to,
        modifiers: Default::default(),
    };
    assert!(rt.try_route_cv_drag(&ViewportEvent::Input(motion)));
    assert!(rt.status_message().ends_with("N 3.000 mm"));
    assert!(rt.try_route_cv_drag(&press(left, false, to)));
    let dragged = height(&mut rt);
    drop(rt);
    let mut typed = picked_cv();
    typed.start_command("Surface.MoveCvNormal").unwrap();
    assert_eq!(typed.submit_repl_line("3").error, "");
    assert!((dragged - height(&mut typed)).abs() < 1e-9);
}

#[test]
fn a_wrong_sensitivity_moves_nothing_and_reset_gives_the_usual_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_cv();
    rt.start_command("Surface.MoveCvNormal").unwrap();
    let wrong = PanelValue::Expression("2".into());
    assert!(rt.edit_cv_panel("Mouse sensitivity", &wrong));
    let before = features(&mut rt);
    let at = free_place(&rt);
    rt.try_route_cv_drag(&press(ViewportButton::Left, true, at));
    rt.try_route_cv_drag(&press(ViewportButton::Left, false, [at[0] + 9, at[1]]));
    assert!(rt.status_message().contains("0.001 to 1"));
    assert_eq!(features(&mut rt), before);
    assert!(rt.edit_cv_panel("Reset", &PanelValue::Toggle(true)));
    assert_eq!(rt.frame.cv_moves.sensitivity, "0.0250");
}

#[test]
fn a_press_without_a_picked_cv_goes_to_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_cv();
    rt.select_items(Vec::new());
    rt.start_command("Surface.MoveCvNormal").unwrap();
    let at = free_place(&rt);
    assert!(!rt.try_route_cv_drag(&press(ViewportButton::Left, true, at)));
}

#[test]
fn a_picked_cv_gets_the_keys_of_the_result() {
    let renames = vec![("cv:b:f:".into(), "cv:c:g:".into())];
    let mut steps = ["cv:b:f:1:2", "cv:x:f:0:0"].map(|item| CvStep {
        item: item.into(),
        by: no_steps(),
        is_picked: true,
    });
    rename(&mut steps, &renames);
    assert_eq!(steps.map(|step| step.item), ["cv:c:g:1:2", "cv:x:f:0:0"]);
}

#[test]
fn only_cvs_of_the_selection_move() {
    let items = [
        "cv:b:f:1:2",
        "cv:b:f:0:3",
        "cv:b:g:0:0",
        "ep:b:f:1:1",
        "body/0",
    ];
    let picked = picked_cvs(&items.map(String::from));
    assert_eq!(picked["f"], [[1, 2], [0, 3]]);
    assert_eq!((picked["g"].len(), picked.len()), (1, 2));
}
