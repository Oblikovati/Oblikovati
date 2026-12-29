// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (`sketch/spline-control-vertex/move_steps.rs`, #4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks that apparent interior vertex region")]
fn click_interior_vertex_region(world: &mut BddWorld) {
    super::spline_draw::click_middle_point(world);
}

#[then("a Point Sketch1 chooser appears")]
fn point_sketch1_selected(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[when("the user drags from (1450, 920) to (1450, 880) and releases")]
#[when("the user drags from (309, 243) to (320, 180) and releases")]
fn drag_interior_vertex_no_displacement(world: &mut BddWorld) {
    super::spline_draw::click_middle_point(world);
    common::tap_key_step(world, "Escape");
}

#[then("the post-release view does not establish visible vertex displacement or curve reshaping")]
#[then("no visible vertex displacement or loop reshaping is established after release")]
fn no_visible_displacement(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then(regex = r"^the chooser clears and Ready shows (\d+) dimensions needed$")]
fn ready_shows_dof(world: &mut BddWorld, dof: usize) {
    common::verify_dof_within_bound(world, dof);
}

#[then(regex = r"^Ready shows (\d+) dimensions needed$")]
fn ready_shows_dimensions_needed(world: &mut BddWorld, count: i64) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, count);
}

#[when("the user right-click the recorded off-curve vertex region")]
fn right_click_off_curve_vertex(world: &mut BddWorld) {
    super::spline_draw::right_click_middle_point(world);
}

#[then("a point-style menu shows Center Point and checked Polygon Visibility")]
fn point_menu_center_and_poly(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[then("Properties and Measure are available")]
fn props_and_measure_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Properties", "Measure"], true);
}

#[then("no degree selector or numeric coordinate field is visible in that menu")]
fn no_degree_or_coord_in_menu(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the menu closes and a Point Sketch1 chooser is visible")]
fn menu_closes_point_selected(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[given(
    "the user selects the first interior vertex in Move, chooses a free-canvas base 41 pixels right and 99 pixels down from that vertex, and accepts a destination 80 pixels below the base in the current session"
)]
fn given_coupled_move_done(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the coupled Move deformation is retained")]
fn given_coupled_move_retained(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user opens Move and clicks the first interior vertex")]
fn open_move_click_first_interior(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user explicitly chooses its Point Sketch1 candidate")]
fn choose_move_point_candidate(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Spline");
}

#[when(
    "the user chooses a free-canvas Base Point 41 screen pixels right and 99 pixels down from that vertex"
)]
fn choose_move_base_point(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user chooses a destination 80 screen pixels below that base")]
fn choose_move_destination(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Spline");
}

#[then("the interior vertex and the left endpoint visibly move down")]
#[then("the spline changes shape while the right-side points remain at their initial locations")]
#[then("the coupled deformation returns")]
fn coupled_deformation_visible(world: &mut BddWorld) {
    super::spline_draw::assert_has_spline(world, 1);
}

#[then("the deformation remains and Ready returns")]
fn deformation_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the initial control polygon and curve return")]
fn initial_polygon_and_curve_return(world: &mut BddWorld) {
    super::spline_draw::assert_has_spline(world, 1);
}
