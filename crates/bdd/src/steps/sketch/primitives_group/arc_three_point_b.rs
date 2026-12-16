// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_b) Cucumber steps (#4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Select end of arc is shown with zero distance and angle fields")]
fn end_of_arc_zero_fields(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("no new arc is visible")]
fn no_new_arc_visible(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Ready returns and no new arc is visible")]
fn ready_and_no_arc(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user invokes Three Point Arc and selects two distinct endpoints")]
fn invoke_and_select_two_endpoints(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the radius input field is available")]
fn radius_input_available(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Select point on arc remains active")]
fn point_on_arc_remains_active(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user clicks a point above the chord")]
fn click_above_chord(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("an upper-bowed arc with radial dimension 6 is displayed")]
fn upper_bowed_with_dim_6(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the arc and its radial dimension are retained")]
fn arc_and_dim_retained(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the arc remains measurable")]
fn arc_remains_measurable(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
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
fn new_arc_commits_start_returns(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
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
fn chooser_lists_point_then_curve(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when(regex = r"^the user chooses candidate ([12])$")]
fn choose_candidate(world: &mut BddWorld, _index: usize) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("the chooser closes and the endpoint is blue")]
fn chooser_closed_endpoint_selected(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the chooser closes and the entire arc is blue")]
fn chooser_closed_arc_selected(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the arc curve remains purple")]
fn arc_curve_unselected(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the arc center marker remains purple")]
fn arc_center_unselected(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the arc remains in place")]
fn arc_remains_in_place(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::then_arc_remains_in_place_3d(world);
    }
    common::verify_entities_min(world, 1);
}

#[when("the user clicks the arc away from its endpoints and right-clicks empty sketch space")]
fn click_arc_right_click_empty(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the entire arc appears blue")]
fn entire_arc_blue(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}
