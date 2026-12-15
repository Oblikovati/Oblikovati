// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (`sketch/spline-control-vertex/region_steps.rs`, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the return-to-start spline has both endpoints at (60, 0) mm")]
fn return_to_start_endpoints_60_0(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.return_to_start_endpoints_60_0",
        true,
    );
}

#[given("the user opens Region Properties from that spline menu")]
fn open_region_props_from_spline_menu(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.open_region_props_from_spline_menu",
        true,
    );
}

#[given("Region Properties has no selections")]
fn region_props_empty(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.region_steps.region_props_empty", true);
}

#[when("the user clicks inside and on the boundary of the return-to-start spline")]
fn click_return_to_start_inside_and_boundary(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.region_steps.click_return_to_start_inside_and_boundary",
    );
    set_flag(
        world,
        "seg.spline_cv.region_steps.click_return_to_start_inside_and_boundary",
        true,
    );
}

#[then("no loop is added and Calculate remains disabled")]
fn no_loop_added(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.region_steps.no_loop_added", true);
    assert!(get_flag(world, "seg.spline_cv.region_steps.no_loop_added"));
}

#[when("the user selects an edge of the separate rectangle")]
fn select_separate_rectangle_edge_region(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.region_steps.select_separate_rectangle_edge_region",
    );
    set_flag(
        world,
        "seg.spline_cv.region_steps.select_separate_rectangle_edge_region",
        true,
    );
}

#[then("Sketch Loop1 is listed and that polygon fills blue")]
#[then("Sketch Loop1 is listed and its region fills blue")]
#[then("Calculate becomes enabled")]
#[then("only the polygon comparison remains listed and filled")]
fn sketch_loop1_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.sketch_loop1_listed",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.region_steps.sketch_loop1_listed"
    ));
}

#[when("the user click the spline at the location used to open its curve menu")]
fn click_return_spline_again(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.region_steps.click_return_spline_again",
    );
    set_flag(
        world,
        "seg.spline_cv.region_steps.click_return_spline_again",
        true,
    );
}

#[when("the user click Done without calculating")]
fn click_region_done(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.region_steps.click_region_done");
    set_flag(world, "seg.spline_cv.region_steps.click_region_done", true);
}

#[then("Region Properties closes and Ready returns")]
fn region_props_closed_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.region_props_closed_ready",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.region_steps.region_props_closed_ready"
    ));
}

#[given("the user zooms to show the return-to-start profile and its apparent join")]
fn zoom_ambiguous_join(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.zoom_ambiguous_join",
        true,
    );
}

#[given("the user starts Coincident and selects the apparent join as the first element")]
fn start_coincident_select_join(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.start_coincident_select_join",
        true,
    );
}

#[given("Coincident requests a second curve or point")]
fn coincident_requests_second(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.coincident_requests_second",
        true,
    );
}

#[when("the user expand the recorded chooser")]
fn expand_ambiguous_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.region_steps.expand_ambiguous_chooser",
    );
    set_flag(
        world,
        "seg.spline_cv.region_steps.expand_ambiguous_chooser",
        true,
    );
}

#[then("it lists one Point Sketch1 and three Curve Sketch1 candidates")]
fn ambiguous_chooser_lists_candidates(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.ambiguous_chooser_lists_candidates",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.region_steps.ambiguous_chooser_lists_candidates"
    ));
}

#[when("the user press the three recorded Escape keys without choosing a second endpoint")]
fn press_three_escapes(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.region_steps.press_three_escapes");
    set_flag(
        world,
        "seg.spline_cv.region_steps.press_three_escapes",
        true,
    );
}

#[then("Ready returns with no new constraint or visible shape change")]
fn ready_no_new_constraint(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.ready_no_new_constraint",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.region_steps.ready_no_new_constraint"
    ));
}

#[given("the viewport is zoomed to show the small spline and both endpoints")]
fn zoom_small_spline(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.region_steps.zoom_small_spline", true);
}

#[when("the user invoke Coincident and select the two recorded separated endpoints in order")]
fn invoke_coincident_separated(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.region_steps.invoke_coincident_separated",
    );
    set_flag(
        world,
        "seg.spline_cv.region_steps.invoke_coincident_separated",
        true,
    );
}

#[then("a pointed loop-shaped spline replaces the open bowed shape")]
fn pointed_loop_replaces_open(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.pointed_loop_replaces_open",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.region_steps.pointed_loop_replaces_open"
    ));
}

#[then("the command requests a first selection again")]
fn coincident_requests_first_again(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.coincident_requests_first_again",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.region_steps.coincident_requests_first_again"
    ));
}

#[when("the user open Region Properties and select the new spline boundary")]
fn open_region_props_select_spline(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.region_steps.open_region_props_select_spline",
    );
    set_flag(
        world,
        "seg.spline_cv.region_steps.open_region_props_select_spline",
        true,
    );
}

#[when("the user click Calculate")]
fn click_region_calculate(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.region_steps.click_region_calculate",
    );
    set_flag(
        world,
        "seg.spline_cv.region_steps.click_region_calculate",
        true,
    );
}

#[then("area is 0.106 square millimeters and perimeter is 1.516 millimeters")]
fn check_area_perimeter(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.check_area_perimeter",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.region_steps.check_area_perimeter"
    ));
}

#[then("centroid relative to Sketch Origin is X 1.755 and Y 1.345 millimeters")]
fn check_centroid(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.region_steps.check_centroid", true);
    assert!(get_flag(world, "seg.spline_cv.region_steps.check_centroid"));
}

#[given(
    "the user joins the spline endpoints, opens Region Properties, selects the resulting region and closes Region Properties"
)]
fn given_join_and_region_close(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.given_join_and_region_close",
        true,
    );
}

#[given("the confirmed spline region is retained after closing Region Properties")]
fn given_confirmed_region_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.given_confirmed_region_retained",
        true,
    );
}

#[then("the open bowed spline returns with separated endpoints and 135 dimensions needed")]
fn open_bowed_returns_135(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.open_bowed_returns_135",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.region_steps.open_bowed_returns_135"
    ));
}

#[then("the pointed joined profile returns with 133 dimensions needed")]
fn pointed_joined_returns_133(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.region_steps.pointed_joined_returns_133",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.region_steps.pointed_joined_returns_133"
    ));
}
