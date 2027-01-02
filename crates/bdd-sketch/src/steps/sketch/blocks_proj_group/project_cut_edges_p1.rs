// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-cut-edges` (#4306).

use super::{cut_edges_tool, new_sketch_tool, ops, projection_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::model_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user draws a 10 mm radius circle in Sketch1 and finishes the sketch")]
fn draw_10mm_circle_and_finish(world: &mut BddWorld) {
    let sid = ops::ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&oblikovati_api::wire::AddSketchEntityArgs {
            sketch_index: sid,
            kind: "circle".into(),
            points: Some(vec![crate::mm_point([0.0, 0.0])]),
            radius: "10 mm".into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(circle)");
    ops::open_ribbon_tool(world, "Sketch", "Finish Sketch");
}

#[given("the user extrudes its profile symmetrically 20 mm to create a cylindrical solid")]
fn extrude_cylinder_symmetrically_20mm(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .features()
        .add(&oblikovati_api::wire::AddFeatureArgs {
            kind: "extrude".into(),
            args: oblikovati_api::json::JsonValue(Some(serde_json::json!({
                "sketchIndex": 0,
                "distance": "20 mm",
                "direction": "symmetric"
            }))),
        })
        .expect("features.add(extrude)");
}

#[given("the user creates Sketch3 on the original XY plane through the cylinder and edits it")]
fn create_and_edit_sketch3_xy(world: &mut BddWorld) {
    // The shared step for the empty Sketch2 opens Sketch1 again and makes no sketch.
    if world.find_widget("Finish Sketch").is_ok() {
        new_sketch_tool::finish(world);
    }
    if !new_sketch_tool::names(world)
        .iter()
        .any(|name| name == "Sketch2")
    {
        new_sketch_tool::start_on(world, "XY Plane");
        model_checks::edited_sketch_is(world, "Sketch2");
        new_sketch_tool::finish(world);
    }
    new_sketch_tool::start_on(world, "XY Plane");
    model_checks::edited_sketch_is(world, "Sketch3");
    world.sketch.active_sketch_index = Some(ops::sketch_index_named(world, "Sketch3"));
}

#[given("the cylinder intersects active Sketch3")]
fn cylinder_intersects_sketch3(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch3");
    projection_tool::body_is_high(world, 2.0);
}

#[given("the user invokes Project Cut Edges in this session and creates the circular intersection")]
fn invoke_cut_edges_circular_in_session(world: &mut BddWorld) {
    cut_edges_tool::invoke(world);
    trace::has_new(world, "circle", 1);
}

#[when("the user invoke Project Cut Edges")]
fn when_invoke_project_cut_edges(world: &mut BddWorld) {
    cut_edges_tool::invoke(world);
}

#[then("a yellow circular intersection appears and the status returns Ready")]
fn yellow_circular_intersection_and_ready(world: &mut BddWorld) {
    trace::has_new(world, "circle", 1);
    projection_tool::is_yellow(world);
    expect::status(world, &["Ready"]);
}

#[then("no body-selection dialog is offered")]
fn no_body_selection_dialog(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[when("the user press F7")]
fn press_f7(world: &mut BddWorld) {
    new_sketch_tool::note_picture(world);
    ops::tap_key(world, "F7");
}

#[then("Slice Graphics changes the section display")]
fn slice_graphics_changes_display(world: &mut BddWorld) {
    new_sketch_tool::picture_is_same(world, false);
}

#[then("the yellow intersection boundary is removed")]
fn yellow_intersection_removed(world: &mut BddWorld) {
    trace::went_away(world);
    view_colors::shows(world, view_colors::YELLOW, false);
}

#[then("the circle and center point reappear")]
fn circle_and_center_reappear(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given(
    "a copy of `fixtures/cad/project-cut-edges/outside-plane.opd` is open with Sketch4 being edited"
)]
fn open_outside_plane_sketch4(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(
        world,
        "fixtures/cad/project-cut-edges/outside-plane.opd",
        "Sketch4",
    );
}

#[given("Work Plane1 is offset 50 mm from XZ Plane")]
fn work_plane1_offset_50mm(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let listed = client.work_planes().list().expect("workPlanes.list");
    let planes = listed.planes.unwrap_or_default();
    let plane = planes.iter().find(|plane| plane.name == "Work Plane1");
    let origin = plane.and_then(|plane| plane.origin.clone());
    let origin = origin.unwrap_or_else(|| panic!("Work Plane1: expected it in {planes:?}"));
    assert!(
        (origin[1].abs() - 5.0).abs() < 1.0e-6,
        "Work Plane1: {origin:?}"
    ); // tol:test
}

#[given("active Sketch4 uses that plane with Solid1 visible")]
fn active_sketch4_with_solid1_visible(world: &mut BddWorld) {
    sketch4_is_ready(world);
    model_checks::bodies_are_shown(world, true);
}

#[given("Sketch4 is Ready")]
fn sketch4_is_ready(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch4");
    expect::status(world, &["Ready"]);
}

#[when("the user open the projection flyout")]
fn open_projection_flyout(world: &mut BddWorld) {
    cut_edges_tool::open_flyout(world);
}

#[when("the user press Escape before selecting Project Cut Edges")]
fn press_escape_on_flyout(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}
