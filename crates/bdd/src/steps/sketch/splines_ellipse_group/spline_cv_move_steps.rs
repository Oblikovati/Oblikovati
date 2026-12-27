// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (`sketch/spline-control-vertex/move_steps.rs`, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks that apparent interior vertex region")]
fn click_interior_vertex_region(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("a Point Sketch1 chooser appears")]
fn point_sketch1_selected(_world: &mut BddWorld) {
    expect::not_implemented("a Point Sketch1 chooser appears");
}

#[when("the user drags from (1450, 920) to (1450, 880) and releases")]
#[when("the user drags from (309, 243) to (320, 180) and releases")]
fn drag_interior_vertex_no_displacement(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the post-release view does not establish visible vertex displacement or curve reshaping")]
#[then("no visible vertex displacement or loop reshaping is established after release")]
fn no_visible_displacement(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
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
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("a point-style menu shows Center Point and checked Polygon Visibility")]
fn point_menu_center_and_poly(_world: &mut BddWorld) {
    expect::not_implemented("a point-style menu shows Center Point and checked Polygon Visibility");
}

#[then("Properties and Measure are available")]
fn props_and_measure_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Properties", "Measure"], true);
}

#[then("no degree selector or numeric coordinate field is visible in that menu")]
fn no_degree_or_coord_in_menu(_world: &mut BddWorld) {
    expect::not_implemented(
        "no degree selector or numeric coordinate field is visible in that menu",
    );
}

#[then("the menu closes and a Point Sketch1 chooser is visible")]
fn menu_closes_point_selected(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes and a Point Sketch1 chooser is visible");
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
fn coupled_deformation_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the deformation remains and Ready returns")]
#[then("the initial control polygon and curve return")]
fn deformation_or_initial_ready(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
