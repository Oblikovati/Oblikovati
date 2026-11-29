// SPDX-License-Identifier: GPL-2.0-only
//! Measure and projected-source steps for `features/sketch/bridge-curve`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::{baseline_spline_count, click_sketch_point, open_bridge_curve_tool, spline_count};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "the user creates a bridge between the facing line endpoints, undoes it and redoes it in this session"
)]
fn create_undo_redo_measured_bridge(world: &mut ApplicationWorld) {
    open_bridge_curve_tool(world);
    click_sketch_point(world, [-6.4, 0.0]);
    world.expect_text("Select second curve");
    click_sketch_point(world, [0.1, 0.0]);
    world.expect_ready();
    assert_eq!(spline_count(world), baseline_spline_count(world) + 1);
    world.undo();
    world.pump(Vec::new());
    assert_eq!(spline_count(world), baseline_spline_count(world));
    world.redo();
    world.pump(Vec::new());
    assert_eq!(spline_count(world), baseline_spline_count(world) + 1);
}

#[when("the user open Measure and select the connector span away from the source lines")]
fn open_measure_select_connector(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry("Measure").is_some());
    click_sketch_point(world, [-3.15, 0.0]);
}

#[then("Selection 1 is Curve and length is 63.058 millimeters")]
fn selection_1_curve_length(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("63.058");
}

#[when("the user add the recorded left source line")]
fn measure_add_left_line(world: &mut ApplicationWorld) {
    click_sketch_point(world, [-7.8, 0.0]);
}

#[then("minimum distance is 0.000 millimeters and source length is 19.597 millimeters")]
fn min_distance_and_source_length(world: &mut ApplicationWorld) {
    world.expect_measure("0.000");
    world.expect_measure("19.597");
}

#[when("the user close Measure")]
fn close_measure(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the connector remains")]
fn connector_remains(world: &mut ApplicationWorld) {
    assert_eq!(spline_count(world), baseline_spline_count(world) + 1);
}

#[given("the user projects the arc and interpolation spline from Sketch1 into Sketch2")]
fn project_sketch1_into_sketch2(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active Sketch2");
    let sketch1 = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(edit.document)
            .expect("session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == "Sketch1")
            .expect("expected Sketch1")
            .id()
    };
    world
        .app()
        .owner
        .document_commands(edit.document)
        .run("Project Geometry", |snapshot, ids| {
            snapshot.project_coplanar_sketch_curves(sketch1, edit.sketch, ids)?;
            Ok::<(), String>(())
        })
        .expect("project Sketch1 curves into Sketch2");
    world.pump(Vec::new());
    world.record_initial_sketch();
    let g = world.edited_geometry();
    assert_eq!(g.arcs().len(), 1);
    assert_eq!(g.splines().len(), 1);
}

#[given("Sketch1 visibility is off so the projected sources are isolated")]
fn hide_sketch1(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active Sketch2");
    let sketch1 = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(edit.document)
            .expect("session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == "Sketch1")
            .expect("expected Sketch1")
            .id()
    };
    world
        .app()
        .owner
        .set_sketch_visibility_from_gui(edit.document, sketch1, false)
        .expect("hide Sketch1");
    world.pump(Vec::new());
}

#[when(
    "the user invoke Bridge Curve and select the projected arc near its left endpoint at (-40, 0) mm"
)]
fn invoke_and_select_projected_arc(world: &mut ApplicationWorld) {
    open_bridge_curve_tool(world);
    click_sketch_point(world, [-3.95, 0.3]);
}

#[when("the user select the projected spline near its upper endpoint at (40, 20) mm")]
fn select_projected_spline(world: &mut ApplicationWorld) {
    click_sketch_point(world, [3.9, 1.95]);
}

#[then("Ready returns with a new connector and both projected sources remain visible")]
fn ready_with_projected_connector(world: &mut ApplicationWorld) {
    world.expect_ready();
    let g = world.edited_geometry();
    assert_eq!(g.arcs().len(), 1);
    assert_eq!(g.splines().len(), 2);
}

#[then("the new connector disappears and both projected sources remain")]
fn projected_connector_disappears(world: &mut ApplicationWorld) {
    let g = world.edited_geometry();
    assert_eq!(g.arcs().len(), 1);
    assert_eq!(g.splines().len(), 1);
}
