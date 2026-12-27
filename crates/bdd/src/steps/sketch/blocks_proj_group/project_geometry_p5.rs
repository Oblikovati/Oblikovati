// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::ops;
use crate::steps::expect;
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
fn no_visible_replacement_occurs(_world: &mut BddWorld) {
    expect::not_implemented("no visible replacement occurs in that selection sequence");
}

#[when("the user press Escape and hide Sketch2")]
fn press_escape_and_hide_sketch2(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the original horizontal yellow reference remains")]
fn original_horizontal_yellow_reference_remains(_world: &mut BddWorld) {
    expect::not_implemented("the original horizontal yellow reference remains");
}

#[given("the user projects Origin Z Axis into Sketch3 and exits Project Geometry")]
fn given_project_z_axis_and_exit(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Origin Y Axis is visible in the canvas")]
fn origin_y_axis_visible_in_canvas(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Replace Reference on the projected horizontal axis")]
fn replace_reference_on_projected_axis(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user click the visible vertical Y Axis")]
fn click_visible_vertical_y_axis(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("the command returns Ready with 4 dimensions needed")]
fn command_returns_ready_with_4_dims(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 4);
}

#[then("the horizontal yellow geometry remains in its recorded position")]
fn horizontal_yellow_remains_recorded_pos(_world: &mut BddWorld) {
    expect::not_implemented("the horizontal yellow geometry remains in its recorded position");
}

#[then("Fully Constrained returns")]
#[then("the constrained fixture is restored")]
fn fully_constrained_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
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
    ops::open_fixture(
        world,
        "fixtures/cad/project-cut-edges/rectangular-section-10mm.opd",
    );
}

#[given(
    "a writable copy of `fixtures/cad/project-cut-edges/rectangular-section-10mm.opd` is open with its XY Sketch1 being edited"
)]
fn open_rect_section_10mm_sketch1(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/project-cut-edges/rectangular-section-10mm.opd",
    );
}
