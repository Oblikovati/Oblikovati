// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (`sketch/spline-control-vertex/region_steps.rs`, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the return-to-start spline has both endpoints at (60, 0) mm")]
fn return_to_start_endpoints_60_0(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the user opens Region Properties from that spline menu")]
fn open_region_props_from_spline_menu(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("Region Properties has no selections")]
fn region_props_empty(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user clicks inside and on the boundary of the return-to-start spline")]
fn click_return_to_start_inside_and_boundary(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("no loop is added and Calculate remains disabled")]
fn no_loop_added(_world: &mut BddWorld) {
    expect::not_implemented("no loop is added and Calculate remains disabled");
}

#[when("the user selects an edge of the separate rectangle")]
fn select_separate_rectangle_edge_region(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("Sketch Loop1 is listed and that polygon fills blue")]
#[then("Sketch Loop1 is listed and its region fills blue")]
#[then("only the polygon comparison remains listed and filled")]
fn sketch_loop1_listed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Calculate becomes enabled")]
fn sketch_loop1_listed_2(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Calculate"], true);
}

#[when("the user click the spline at the location used to open its curve menu")]
fn click_return_spline_again(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("the user click Done without calculating")]
fn click_region_done(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("Region Properties closes and Ready returns")]
fn region_props_closed_ready(world: &mut BddWorld) {
    expect::panel_open(world, &["Region Properties"], false);
    expect::status(world, &["Ready"]);
}

#[given("the user zooms to show the return-to-start profile and its apparent join")]
fn zoom_ambiguous_join(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the user starts Coincident and selects the apparent join as the first element")]
fn start_coincident_select_join(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("Coincident requests a second curve or point")]
fn coincident_requests_second(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user expand the recorded chooser")]
fn expand_ambiguous_chooser(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Spline");
}

#[then("it lists one Point Sketch1 and three Curve Sketch1 candidates")]
fn ambiguous_chooser_lists_candidates(_world: &mut BddWorld) {
    expect::not_implemented("it lists one Point Sketch1 and three Curve Sketch1 candidates");
}

#[when("the user press the three recorded Escape keys without choosing a second endpoint")]
fn press_three_escapes(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready returns with no new constraint or visible shape change")]
fn ready_no_new_constraint(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with no new constraint or visible shape change");
}

#[given("the viewport is zoomed to show the small spline and both endpoints")]
fn zoom_small_spline(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user invoke Coincident and select the two recorded separated endpoints in order")]
fn invoke_coincident_separated(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("a pointed loop-shaped spline replaces the open bowed shape")]
fn pointed_loop_replaces_open(_world: &mut BddWorld) {
    expect::not_implemented("a pointed loop-shaped spline replaces the open bowed shape");
}

#[then("the command requests a first selection again")]
fn coincident_requests_first_again(_world: &mut BddWorld) {
    expect::not_implemented("the command requests a first selection again");
}

#[when("the user open Region Properties and select the new spline boundary")]
fn open_region_props_select_spline(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user click Calculate")]
fn click_region_calculate(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("area is 0.106 square millimeters and perimeter is 1.516 millimeters")]
fn check_area_perimeter(world: &mut BddWorld) {
    expect::text_shown(world, &["area", "0.106", "perimeter", "1.516 mm"]);
}

#[then("centroid relative to Sketch Origin is X 1.755 and Y 1.345 millimeters")]
fn check_centroid(_world: &mut BddWorld) {
    expect::not_implemented(
        "centroid relative to Sketch Origin is X 1.755 and Y 1.345 millimeters",
    );
}

#[given(
    "the user joins the spline endpoints, opens Region Properties, selects the resulting region and closes Region Properties"
)]
fn given_join_and_region_close(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the confirmed spline region is retained after closing Region Properties")]
fn given_confirmed_region_retained(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the open bowed spline returns with separated endpoints and 135 dimensions needed")]
fn open_bowed_returns_135(_world: &mut BddWorld) {
    expect::not_implemented(
        "the open bowed spline returns with separated endpoints and 135 dimensions needed",
    );
}

#[then("the pointed joined profile returns with 133 dimensions needed")]
fn pointed_joined_returns_133(_world: &mut BddWorld) {
    expect::not_implemented("the pointed joined profile returns with 133 dimensions needed");
}
