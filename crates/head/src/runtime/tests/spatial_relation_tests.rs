// SPDX-License-Identifier: GPL-2.0-only
//! The relation commands of the 3D sketch with clicks in the view (#4431).
//!
//! The view looks down on a box from (0, 0) to (2, 1), and the lines are beside it.

use super::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_box},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{types::SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE, wire::*};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// Two lines from (3, -1) to (3, 2) and from (4, -1) to (5, 2), and a free point.
fn runtime_with_lines() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    let shapes = [
        ("line", json!([[3.0, -1.0, 0.0], [3.0, 2.0, 0.0]])),
        ("line", json!([[4.0, -1.0, 0.0], [5.0, 2.0, 0.0]])),
        ("point", json!([[3.5, 0.5, 0.0]])),
    ];
    for (kind, points) in shapes {
        let shape = json!({"sketchIndex": 0, "kind": kind, "points": points});
        call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, shape);
    }
    frame(&mut rt);
    rt
}

fn start(rt: &mut Runtime, command: &str) {
    rt.start_command(command).expect("relation command");
    frame(rt);
}

fn relations(rt: &mut Runtime) -> Vec<Value> {
    let sketch = json!({"sketchIndex": 0});
    let reply = call_wire(rt, METHOD_SKETCH3_D_CONSTRAINTS, sketch);
    reply["constraints"].as_array().cloned().unwrap_or_default()
}

#[test]
fn two_clicks_make_two_lines_parallel_and_the_command_asks_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    start(&mut rt, "Sketch3D.Parallel");
    assert_eq!(rt.status_message(), "Select line");
    click_at(&mut rt, [3.0, 1.0]);
    assert_eq!(rt.status_message(), "Select line, plane or axis");
    assert!(relations(&mut rt).is_empty());
    click_at(&mut rt, [4.5, 0.5]);
    assert_eq!(rt.status_message(), "Select line");
    let found = relations(&mut rt);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["kind"], "parallel", "{found:?}");
    rt.start_command("Edit.Undo").expect("undo");
    assert!(relations(&mut rt).is_empty(), "one undo step");
}

#[test]
fn the_point_of_a_coincidence_can_be_the_second_click() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    start(&mut rt, "Sketch3D.Coincident");
    assert_eq!(
        rt.status_message(),
        "Select sketch geometry to be constrained"
    );
    click_at(&mut rt, [3.0, 1.0]);
    assert_eq!(rt.status_message(), "Select geometry to constrain to");
    click_at(&mut rt, [3.5, 0.5]);
    let found = relations(&mut rt);
    assert_eq!(found.len(), 1, "{}: {found:?}", rt.status_message());
    click_at(&mut rt, [3.0, 1.0]);
    click_at(&mut rt, [4.5, 0.5]);
    let refused = "Coincident: expected a point as one of the two items";
    assert_eq!(rt.status_message(), refused);
    assert_eq!(relations(&mut rt).len(), 1);
}

#[test]
fn a_click_on_the_model_or_beside_the_lines_selects_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    start(&mut rt, "Sketch3D.ParallelX");
    click_at(&mut rt, [1.0, 0.0]);
    let refused = "Select line: nothing suitable at this point";
    assert_eq!(rt.status_message(), refused);
    assert!(relations(&mut rt).is_empty());
    click_at(&mut rt, [3.0, 1.0]);
    assert_eq!(relations(&mut rt).len(), 1, "{}", rt.status_message());
}

#[test]
fn escape_and_a_different_command_end_the_relation_command() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    start(&mut rt, "Sketch3D.Fix");
    assert!(rt.end_spatial_relation());
    assert_eq!(rt.status_message(), "Ready");
    click_at(&mut rt, [3.0, 1.0]);
    assert!(relations(&mut rt).is_empty());
    start(&mut rt, "Sketch3D.Fix");
    start(&mut rt, "Sketch3D.Line");
    assert!(!rt.end_spatial_relation(), "the line command replaced it");
}

#[test]
fn a_relation_command_needs_an_open_3d_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let refused = rt.start_command("Sketch3D.Equal").unwrap_err();
    assert_eq!(refused, "Equal: expected an open 3D sketch");
}

/// The cue beside the click names the item that the command took, until the relation is complete.
#[test]
fn the_cue_names_the_first_curve_of_a_relation() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    start(&mut rt, "Sketch3D.Equal");
    click_at(&mut rt, [3.0, 1.0]);
    let cue = rt.spatial_pick_cue().expect("a cue");
    assert_eq!(cue.candidates, ["1. Curve (3D Sketch1)"]);
    click_at(&mut rt, [4.5, 0.5]);
    assert!(rt.spatial_pick_cue().is_none(), "the relation is complete");
}

/// The view outlines the spline that Tangent took.
#[test]
fn a_picked_spline_has_an_outline() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    let points = json!([[3.2, 3.0, 0.0], [4.0, 4.0, 0.0], [4.8, 3.0, 0.0]]);
    let shape = json!({"sketchIndex": 0, "kind": SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0, "points": points});
    call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, shape);
    frame(&mut rt);
    start(&mut rt, "Sketch3D.Tangent");
    click_at(&mut rt, [4.0, 3.5]);
    let items = rt.relation_items().expect("the running command");
    assert_eq!(items.len(), 1, "{items:?}: {}", rt.status_message());
    let outline = rt.outline_of(&items[0]).expect("an outline");
    assert!(outline.iter().flatten().count() > 8, "{outline:?}");
}

/// Escape takes away the cue first, then the command and its pick (perpendicular-02, equal-07).
#[test]
fn the_second_escape_ends_a_relation_with_one_pick() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    start(&mut rt, "Sketch3D.Perpendicular");
    click_at(&mut rt, [3.0, 1.0]);
    let prompt = rt.status_message().to_owned();
    assert!(rt.end_spatial_relation() && rt.relation_items().is_some());
    assert_eq!(rt.status_message(), prompt);
    assert!(rt.end_spatial_relation() && rt.relation_items().is_none());
    assert_eq!(rt.status_message(), "Ready");
    assert!(rt.selected_model_items().is_empty());
}

/// Tangent ends with one Escape, and its spline stays selected (tangent-02).
#[test]
fn escape_from_tangent_keeps_the_picked_spline_selected() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    let points = json!([[3.2, 3.0, 0.0], [4.0, 4.0, 0.0], [4.8, 3.0, 0.0]]);
    let shape = json!({"sketchIndex": 0, "kind": SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0, "points": points});
    call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, shape);
    frame(&mut rt);
    start(&mut rt, "Sketch3D.Tangent");
    click_at(&mut rt, [4.0, 3.5]);
    let picked = rt.relation_items().expect("the running command");
    assert_eq!(picked.len(), 1);
    assert!(rt.end_spatial_relation() && rt.relation_items().is_none());
    assert_eq!(rt.selected_model_items(), picked);
}

#[test]
fn on_face_constrains_a_3d_point_onto_a_solid_face_in_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    start(&mut rt, "Sketch3D.OnFace");
    assert_eq!(rt.status_message(), "Select point, line, arc or spline");
    click_at(&mut rt, [3.5, 0.5]);
    assert_eq!(
        rt.status_message(),
        "Select plane or select face for points"
    );
    click_at(&mut rt, [1.0, 0.5]);
    assert_eq!(rt.status_message(), "Select point, line, arc or spline");
    let found = relations(&mut rt);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["kind"], "onFace", "{found:?}");
    rt.start_command("Edit.Undo").expect("undo");
    assert!(relations(&mut rt).is_empty(), "one undo step");
}

#[test]
fn trim_and_extend_edit_3d_lines_in_one_undo_step_and_end_on_escape() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    for points in [
        json!([[3.0, 0.0, 0.0], [5.0, 0.0, 0.0]]),
        json!([[4.0, -1.0, 0.0], [4.0, 1.0, 0.0]]),
    ] {
        call_wire(
            &mut rt,
            METHOD_SKETCH3_D_ADD_ENTITY,
            json!({"sketchIndex": 0, "kind": "line", "points": points}),
        );
    }
    frame(&mut rt);
    start(&mut rt, "Sketch3D.Trim");
    assert_eq!(rt.status_message(), "Select portion of curve to trim");
    click_at(&mut rt, [3.5, 0.0]);
    assert_eq!(rt.status_message(), "Select portion of curve to trim");
    assert!(rt.end_spatial_edit());
    assert_eq!(rt.status_message(), "Ready");
    let ents = call_wire(
        &mut rt,
        METHOD_SKETCH3_D_ENTITIES,
        json!({"sketchIndex": 0}),
    );
    let first_line = ents["entities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "line")
        .expect("trimmed line");
    let min_x = first_line["points"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p[0].as_f64().unwrap())
        .fold(f64::INFINITY, f64::min);
    assert!(
        (min_x - 4.0).abs() < 1e-2,
        "expected trimmed to x=4, got {min_x}"
    );
    rt.start_command("Edit.Undo").expect("undo trim");

    // Now test Extend: add horizontal line [2.5..3.5] at y=0.5 and extend to x=4 boundary.
    call_wire(
        &mut rt,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({"sketchIndex": 0, "kind": "line", "points": [[2.5, 0.5, 0.0], [3.5, 0.5, 0.0]]}),
    );
    frame(&mut rt);
    start(&mut rt, "Sketch3D.Extend");
    assert_eq!(rt.status_message(), "Select curve to extend");
    click_at(&mut rt, [3.4, 0.5]);
    let cue = rt.spatial_pick_cue().expect("curve cue after extend");
    assert_eq!(cue.candidates, ["1. Curve (3D Sketch1)"]);
    assert!(rt.end_spatial_edit());
    assert!(rt.spatial_pick_cue().is_none());
    let ents = call_wire(
        &mut rt,
        METHOD_SKETCH3_D_ENTITIES,
        json!({"sketchIndex": 0}),
    );
    let extended_line = ents["entities"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "line")
        .nth(2)
        .expect("extended line");
    let max_x = extended_line["points"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p[0].as_f64().unwrap())
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        (max_x - 4.0).abs() < 1e-2,
        "expected extended to x=4, got {max_x}"
    );
    rt.start_command("Edit.Undo").expect("undo extend");
}

#[test]
fn on_face_escape_returns_ready_and_keeps_point_pick_cue() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    start(&mut rt, "Sketch3D.OnFace");
    click_at(&mut rt, [3.5, 0.5]);
    assert!(rt.end_spatial_relation() && rt.relation_items().is_none());
    assert_eq!(rt.status_message(), "Ready");
    let cue = rt.spatial_pick_cue().expect("point pick cue remains");
    assert_eq!(cue.candidates, ["1. Point (3D Sketch1)"]);
}

#[test]
fn point_context_menu_offers_checked_center_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    click_at(&mut rt, [3.5, 0.5]);
    let rows = rt.spatial_mark_rows();
    let center = rows
        .iter()
        .find(|row| row.label == "Center Point")
        .expect("Center Point row");
    assert!(center.checked);
}

#[test]
fn extend_without_boundary_emits_curve_pick_cue_and_clears_on_escape() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    start(&mut rt, "Sketch3D.Extend");
    click_at(&mut rt, [3.0, 1.0]);
    let cue = rt.spatial_pick_cue().expect("curve pick cue");
    assert_eq!(cue.candidates, ["1. Curve (3D Sketch1)"]);
    assert!(rt.end_spatial_edit());
    assert!(rt.spatial_pick_cue().is_none());
}

#[test]
fn show_constraints_emits_constraint_pick_cue_for_constrained_line() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    start(&mut rt, "Sketch3D.ParallelX");
    click_at(&mut rt, [3.0, 1.0]);
    assert!(rt.end_spatial_relation());
    start(&mut rt, "Sketch3D.ShowConstraints");
    click_at(&mut rt, [3.0, 1.0]);
    assert_eq!(rt.status_message(), "1 constraints");
    let cue = rt.spatial_pick_cue().expect("constraint cue");
    assert_eq!(cue.candidates, ["1. Constraint"]);
    assert!(rt.end_spatial_marks());
    assert_eq!(rt.status_message(), "Ready");
    let cue = rt.spatial_pick_cue().expect("cue stays after first escape");
    assert_eq!(cue.candidates, ["1. Constraint"]);
    assert!(rt.end_spatial_marks());
    assert!(rt.spatial_pick_cue().is_none());
}

#[test]
fn construction_toggles_selected_3d_line_and_shows_checked_in_menu() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    click_at(&mut rt, [3.0, 1.0]);
    assert_eq!(rt.selected_model_items().len(), 1);
    let offers = |rt: &Runtime, label: &str| {
        let rows = rt.spatial_mark_rows();
        rows.iter().any(|row| row.label == label)
    };
    assert!(!offers(&rt, "Repeat Construction"));
    rt.start_command("Sketch3D.Construction").expect("toggle");
    assert!(offers(&rt, "Repeat Construction") && !offers(&rt, "Repeat Line"));
    let ents = call_wire(
        &mut rt,
        METHOD_SKETCH3_D_ENTITIES,
        json!({"sketchIndex": 0}),
    );
    let line = ents["entities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "line")
        .expect("line");
    assert_eq!(line["construction"], json!(true), "{line:?}");
    let rows = rt.spatial_mark_rows();
    let cons = rows
        .iter()
        .find(|r| r.label == "Construction")
        .expect("Construction row");
    assert!(cons.checked);
}

#[test]
fn the_menu_of_a_curve_offers_the_transform_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    rt.start_command("Sketch3D.Transform").expect("transform");
    assert!(rt.cancel_sketch3d_panel());
    click_at(&mut rt, [3.0, 1.0]);
    let rows = rt.spatial_mark_rows();
    let labels: Vec<_> = rows.iter().map(|row| row.label.as_str()).collect();
    assert!(labels.contains(&"Repeat 3D Transform"), "{labels:?}");
    assert!(!labels.contains(&"Repeat Line"), "{labels:?}");
}

/// The scenario "Apply XZ Parallel to a straight line": the plane is in the view and in the browser
/// until the command ends.
#[test]
fn a_plane_relation_shows_its_plane_until_the_command_ends() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines();
    let marked = |rt: &mut Runtime| {
        frame(rt);
        let browser = rt.build_frame_commands().browser.expect("a browser");
        browser.selected_origin_rows
    };
    for (command, plane, row) in [
        ("Sketch3D.ParallelYZ", "origin/plane/yz", 0),
        ("Sketch3D.ParallelXZ", "origin/plane/xz", 1),
        ("Sketch3D.ParallelXY", "origin/plane/xy", 2),
    ] {
        start(&mut rt, command);
        assert!(marked(&mut rt).is_empty(), "{command}: no relation yet");
        click_at(&mut rt, [4.5, 0.5]);
        assert_eq!(marked(&mut rt), [row], "{command}");
        let sets = rt.highlighted_with_related_plane();
        let items: Vec<_> = sets.iter().flat_map(|(_, items)| items).collect();
        assert_eq!(items, [plane]);
        assert!(rt.end_spatial_relation());
        assert!(marked(&mut rt).is_empty(), "{command}: the command ended");
        rt.start_command("Edit.Undo").expect("undo");
        frame(&mut rt);
    }
}
