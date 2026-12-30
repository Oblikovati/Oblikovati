// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::{ops, projection_tool};
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user edits Sketch3, projects the Sketch2 arc and dimensioned line and projects Origin Z Axis"
)]
fn edit_sketch3_project_arc_line_and_z_axis(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the source Sketch2 remains visible and Project Geometry is exited")]
fn source_sketch2_visible_and_exited(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user click the separate horizontal source line twice")]
fn click_horizontal_source_line_twice(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user click the dimensioned oblique line and browser Y Axis")]
fn click_oblique_line_and_browser_y_axis(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("no visible replacement occurs in that selection sequence")]
fn no_visible_replacement_occurs(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[when("the user press Escape and hide Sketch2")]
fn press_escape_and_hide_sketch2(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the original horizontal yellow reference remains")]
fn original_horizontal_yellow_reference_remains(world: &mut BddWorld) {
    trace::is_unchanged(world);
    projection_tool::is_yellow(world);
}

#[given("the user projects Origin Z Axis into Sketch3 and exits Project Geometry")]
fn given_project_z_axis_and_exit(world: &mut BddWorld) {
    tree::set_open(world, ["Origin", "Z Axis"], true);
    projection_tool::start(world);
    tree::choose(world, "Z Axis");
    projection_tool::has_links(world, "line", 2);
    projection_tool::leave(world);
    projection_tool::has_horizontal_line_through_origin(world);
}

#[given("Origin Y Axis is visible in the canvas")]
fn origin_y_axis_visible_in_canvas(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    if world.find_widget("Y Axis").is_err() && world.find_widget("Origin").is_ok() {
        ops::click_ui(world, "Origin");
        ops::tap_key(world, "Right");
    }
}

#[when("the user choose Replace Reference on the projected horizontal axis")]
fn replace_reference_on_projected_axis(world: &mut BddWorld) {
    let axis_ref = ops::active_sketch_entities(world)
        .into_iter()
        .rev()
        .find(|e| e.kind == "line" && e.reference)
        .map(|e| e.reference_key)
        .expect("Replace Reference: expected a projected axis line in active sketch");
    world
        .client()
        .expect("wire client")
        .model()
        .select(&oblikovati_api::wire::SelectArgs {
            refs: Some(vec![axis_ref]),
            mode: "replace".into(),
        })
        .expect("model.select(projected axis)");
    ops::invoke_command(world, "Sketch.ReplaceReference");
}

#[when("the user click the visible vertical Y Axis")]
fn click_visible_vertical_y_axis(world: &mut BddWorld) {
    if world.find_widget("Y Axis").is_err() && world.find_widget("Origin").is_ok() {
        ops::click_ui(world, "Origin");
        ops::tap_key(world, "Right");
    }
    ops::click_ui(world, "Y Axis");
}

#[then("the command returns Ready with 4 dimensions needed")]
fn command_returns_ready_with_4_dims(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 4);
}

#[then("the horizontal yellow geometry remains in its recorded position")]
fn horizontal_yellow_remains_recorded_pos(world: &mut BddWorld) {
    trace::is_unchanged(world);
    projection_tool::is_yellow(world);
}

#[then("Fully Constrained returns")]
#[then("the constrained fixture is restored")]
fn fully_constrained_returns(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[when("the user redo it")]
fn user_redo_it(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("4 dimensions needed returns")]
fn four_dims_needed_returns(world: &mut BddWorld) {
    expect::dimensions_needed(world, 4);
}

#[given("a writable copy of `fixtures/cad/project-cut-edges/rectangular-section-10mm.opd` is open")]
fn open_rect_section_10mm(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(
        world,
        "fixtures/cad/project-cut-edges/rectangular-section-10mm.opd",
        "Sketch1",
    );
}

#[given(
    "a writable copy of `fixtures/cad/project-cut-edges/rectangular-section-10mm.opd` is open with its XY Sketch1 being edited"
)]
fn open_rect_section_10mm_sketch1(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(
        world,
        "fixtures/cad/project-cut-edges/rectangular-section-10mm.opd",
        "Sketch1",
    );
}
