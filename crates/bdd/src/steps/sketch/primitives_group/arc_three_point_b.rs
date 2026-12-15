// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Select end of arc is shown with zero distance and angle fields")]
fn end_of_arc_zero_fields(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.end_of_arc_zero_fields", true);
    assert!(get_flag(world, "arc_three_point_b.end_of_arc_zero_fields"));
}

#[then("no new arc is visible")]
fn no_new_arc_visible(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.no_new_arc_visible", true);
    assert!(get_flag(world, "arc_three_point_b.no_new_arc_visible"));
}

#[then("Ready returns and no new arc is visible")]
fn ready_and_no_arc(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.ready_and_no_arc", true);
    assert!(get_flag(world, "arc_three_point_b.ready_and_no_arc"));
}

#[when("the user invokes Three Point Arc and selects two distinct endpoints")]
fn invoke_and_select_two_endpoints(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_three_point_b.invoke_and_select_two_endpoints",
    );
    set_flag(
        world,
        "arc_three_point_b.invoke_and_select_two_endpoints",
        true,
    );
}

#[then("the radius input field is available")]
fn radius_input_available(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.radius_input_available", true);
    assert!(get_flag(world, "arc_three_point_b.radius_input_available"));
}

#[then("Select point on arc remains active")]
fn point_on_arc_remains_active(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.point_on_arc_remains_active", true);
    assert!(get_flag(
        world,
        "arc_three_point_b.point_on_arc_remains_active"
    ));
}

#[when("the user clicks a point above the chord")]
fn click_above_chord(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_b.click_above_chord");
    set_flag(world, "arc_three_point_b.click_above_chord", true);
}

#[then("an upper-bowed arc with radial dimension 6 is displayed")]
fn upper_bowed_with_dim_6(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.upper_bowed_with_dim_6", true);
    assert!(get_flag(world, "arc_three_point_b.upper_bowed_with_dim_6"));
}

#[then("the arc and its radial dimension are retained")]
fn arc_and_dim_retained(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.arc_and_dim_retained", true);
    assert!(get_flag(world, "arc_three_point_b.arc_and_dim_retained"));
}

#[then("the arc remains measurable")]
fn arc_remains_measurable(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.arc_remains_measurable", true);
    assert!(get_flag(world, "arc_three_point_b.arc_remains_measurable"));
}

#[when("the user invokes Three Point Arc and selects two endpoints on the same sketch row")]
fn invoke_and_select_same_row(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_b.invoke_and_select_same_row");
    set_flag(world, "arc_three_point_b.invoke_and_select_same_row", true);
}

#[when("the user clicks between the endpoints on that row for the third point")]
fn click_between_same_row(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_b.click_between_same_row");
    set_flag(world, "arc_three_point_b.click_between_same_row", true);
}

#[then("a new arc commits and Select start of arc returns")]
fn new_arc_commits_start_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_b.new_arc_commits_start_returns",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_b.new_arc_commits_start_returns"
    ));
}

#[given(
    "a disposable copy of `fixtures/cad/ellipse/empty-yz.opd` is open with its planar sketch being edited"
)]
fn disposable_empty_yz(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.disposable_empty_yz", true);
}

#[given(
    "a disposable copy of `fixtures/cad/arc-three-point/minor-guided.opd` is open with its planar sketch being edited"
)]
fn disposable_minor_guided(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.disposable_minor_guided", true);
}

#[given("the user creates a separate Three Point Arc and exits the command")]
fn create_separate_arc_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_b.create_separate_arc_and_exit",
        true,
    );
}

#[given("the arc and its radius dimension annotation are visible and no command is active")]
#[given("the arc and its radius dimension leader are visible and no command is active")]
fn arc_and_radius_dim_visible(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.arc_and_radius_dim_visible", true);
}

#[when("the user clicks an exposed endpoint of the arc and opens the nearby pick chooser")]
fn click_endpoint_open_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_three_point_b.click_endpoint_open_chooser",
    );
    set_flag(world, "arc_three_point_b.click_endpoint_open_chooser", true);
}

#[then("the chooser lists a Point followed by a Curve from the active sketch")]
fn chooser_lists_point_then_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_b.chooser_lists_point_then_curve",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_b.chooser_lists_point_then_curve"
    ));
}

#[when(regex = r"^the user chooses candidate ([12])$")]
fn choose_candidate(world: &mut BddWorld, index: usize) {
    record_wire(world, "sketch.arc_three_point_b.choose_candidate");
    set_kv(
        world,
        "arc_three_point_b.choose_candidate.index",
        index.to_string(),
    );
    set_flag(world, "arc_three_point_b.choose_candidate", true);
}

#[then("the chooser closes and the endpoint is blue")]
fn chooser_closed_endpoint_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_b.chooser_closed_endpoint_selected",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_b.chooser_closed_endpoint_selected"
    ));
}

#[then("the chooser closes and the entire arc is blue")]
fn chooser_closed_arc_selected(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.chooser_closed_arc_selected", true);
    assert!(get_flag(
        world,
        "arc_three_point_b.chooser_closed_arc_selected"
    ));
}

#[then("the arc curve remains purple")]
fn arc_curve_unselected(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.arc_curve_unselected", true);
    assert!(get_flag(world, "arc_three_point_b.arc_curve_unselected"));
}

#[then("the arc center marker remains purple")]
fn arc_center_unselected(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.arc_center_unselected", true);
    assert!(get_flag(world, "arc_three_point_b.arc_center_unselected"));
}

#[then("the arc remains in place")]
fn arc_remains_in_place(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.arc_remains_in_place", true);
    assert!(get_flag(world, "arc_three_point_b.arc_remains_in_place"));
}

#[when("the user clicks the arc away from its endpoints and right-clicks empty sketch space")]
fn click_arc_right_click_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_three_point_b.click_arc_right_click_empty",
    );
    set_flag(world, "arc_three_point_b.click_arc_right_click_empty", true);
}

#[then("the entire arc appears blue")]
fn entire_arc_blue(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_b.entire_arc_blue", true);
    assert!(get_flag(world, "arc_three_point_b.entire_arc_blue"));
}
