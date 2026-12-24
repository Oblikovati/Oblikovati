// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Select end of arc is shown with zero distance and angle fields")]
fn end_of_arc_zero_fields(_world: &mut BddWorld) {
    expect::not_implemented("Select end of arc is shown with zero distance and angle fields");
}

#[then("no new arc is visible")]
fn no_new_arc_visible(_world: &mut BddWorld) {
    expect::not_implemented("no new arc is visible");
}

#[then("Ready returns and no new arc is visible")]
fn ready_and_no_arc(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and no new arc is visible");
}

#[when("the user invokes Three Point Arc and selects two distinct endpoints")]
fn invoke_and_select_two_endpoints(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the radius input field is available")]
fn radius_input_available(_world: &mut BddWorld) {
    expect::not_implemented("the radius input field is available");
}

#[then("Select point on arc remains active")]
fn point_on_arc_remains_active(_world: &mut BddWorld) {
    expect::not_implemented("Select point on arc remains active");
}

#[when("the user clicks a point above the chord")]
fn click_above_chord(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("an upper-bowed arc with radial dimension 6 is displayed")]
fn upper_bowed_with_dim_6(_world: &mut BddWorld) {
    expect::not_implemented("an upper-bowed arc with radial dimension 6 is displayed");
}

#[then("the arc and its radial dimension are retained")]
fn arc_and_dim_retained(_world: &mut BddWorld) {
    expect::not_implemented("the arc and its radial dimension are retained");
}

#[then("the arc remains measurable")]
fn arc_remains_measurable(_world: &mut BddWorld) {
    expect::not_implemented("the arc remains measurable");
}

#[when("the user invokes Three Point Arc and selects two endpoints on the same sketch row")]
fn invoke_and_select_same_row(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user clicks between the endpoints on that row for the third point")]
fn click_between_same_row(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("a new arc commits and Select start of arc returns")]
fn new_arc_commits_start_returns(_world: &mut BddWorld) {
    expect::not_implemented("a new arc commits and Select start of arc returns");
}

#[given(
    "a disposable copy of `fixtures/cad/ellipse/empty-yz.opd` is open with its planar sketch being edited"
)]
fn disposable_empty_yz(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/ellipse/empty-yz.opd");
}

#[given(
    "a disposable copy of `fixtures/cad/arc-three-point/minor-guided.opd` is open with its planar sketch being edited"
)]
fn disposable_minor_guided(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/arc-three-point/minor-guided.opd");
}

#[given("the user creates a separate Three Point Arc and exits the command")]
fn create_separate_arc_and_exit(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("the arc and its radius dimension annotation are visible and no command is active")]
#[given("the arc and its radius dimension leader are visible and no command is active")]
fn arc_and_radius_dim_visible(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user clicks an exposed endpoint of the arc and opens the nearby pick chooser")]
fn click_endpoint_open_chooser(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the chooser lists a Point followed by a Curve from the active sketch")]
fn chooser_lists_point_then_curve(_world: &mut BddWorld) {
    expect::not_implemented("the chooser lists a Point followed by a Curve from the active sketch");
}

#[when(regex = r"^the user chooses candidate ([12])$")]
fn choose_candidate(world: &mut BddWorld, _index: usize) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("the chooser closes and the endpoint is blue")]
fn chooser_closed_endpoint_selected(_world: &mut BddWorld) {
    expect::not_implemented("the chooser closes and the endpoint is blue");
}

#[then("the chooser closes and the entire arc is blue")]
fn chooser_closed_arc_selected(_world: &mut BddWorld) {
    expect::not_implemented("the chooser closes and the entire arc is blue");
}

#[then("the arc curve remains purple")]
fn arc_curve_unselected(_world: &mut BddWorld) {
    expect::not_implemented("the arc curve remains purple");
}

#[then("the arc center marker remains purple")]
fn arc_center_unselected(_world: &mut BddWorld) {
    expect::not_implemented("the arc center marker remains purple");
}

#[then("the arc remains in place")]
fn arc_remains_in_place(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::then_arc_remains_in_place_3d(world);
    }
    expect::not_implemented("the arc remains in place");
}

#[when("the user clicks the arc away from its endpoints and right-clicks empty sketch space")]
fn click_arc_right_click_empty(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the entire arc appears blue")]
fn entire_arc_blue(_world: &mut BddWorld) {
    expect::not_implemented("the entire arc appears blue");
}
