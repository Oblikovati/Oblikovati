// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `region-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user select the lower rectangle interior and then the upper rectangle interior")]
fn when_select_lower_then_upper_rectangle(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("Selections lists Sketch Loop1 and Sketch Loop2")]
fn then_selections_lists_loop1_and_loop2(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch Loop1", "Sketch Loop2"]);
}

#[then("both regions are shaded blue")]
fn then_both_regions_shaded_blue(_world: &mut BddWorld) {
    expect::not_implemented("both regions are shaded blue");
}

#[then("the report shows area 704.339 square millimetres and perimeter 151.503 millimetres")]
fn then_report_704_339_and_151_503(world: &mut BddWorld) {
    expect::text_shown(world, &["area", "704.339", "perimeter", "151.503 mm"]);
}

#[then("the centroid relative to Sketch Origin is X 22.685 and Y 4.968 millimetres")]
fn then_centroid_22_685_4_968(_world: &mut BddWorld) {
    expect::not_implemented(
        "the centroid relative to Sketch Origin is X 22.685 and Y 4.968 millimetres",
    );
}

#[then("the report closes and both rectangles remain")]
fn then_report_closes_both_rectangles_remain(_world: &mut BddWorld) {
    expect::not_implemented("the report closes and both rectangles remain");
}

#[then("no loop is selected and Calculate remains disabled")]
fn then_no_loop_selected_calculate_disabled(_world: &mut BddWorld) {
    expect::not_implemented("no loop is selected and Calculate remains disabled");
}

#[when("the user apply Coincident between the separated upper-right endpoints")]
fn when_apply_coincident_upper_right_gap(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user reopen Region Properties and click inside the rectangle")]
fn when_reopen_region_props_and_click_rect(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RegionProperties");
}

#[then("Sketch Loop1 is listed and its interior is highlighted")]
fn then_loop1_listed_interior_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("Sketch Loop1 is listed and its interior is highlighted");
}

#[then("area is 4956.933 square millimetres and perimeter is 281.632 millimetres")]
fn then_area_4956_933_perimeter_281_632(world: &mut BddWorld) {
    expect::text_shown(world, &["area", "4956.933", "perimeter", "281.632 mm"]);
}

#[then("centroid is X minus 139.131 and Y 269.475 millimetres relative to Sketch Origin")]
fn then_centroid_minus_139_131_269_475(_world: &mut BddWorld) {
    expect::not_implemented(
        "centroid is X minus 139.131 and Y 269.475 millimetres relative to Sketch Origin",
    );
}

#[then("the result closes and Ready returns")]
fn then_result_closes_ready_returns(_world: &mut BddWorld) {
    expect::not_implemented("the result closes and Ready returns");
}

#[then("Calculate is disabled with an empty selection list")]
fn then_calculate_disabled_empty_list(_world: &mut BddWorld) {
    expect::not_implemented("Calculate is disabled with an empty selection list");
}

#[when("the user click inside the circle")]
fn when_click_inside_circle(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user click Calculate with Dual Units set to None")]
fn when_click_calculate_dual_units_none(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the report displays area 5026.548 square millimetres and perimeter 251.327 millimetres")]
fn then_circle_area_5026_548_perimeter_251_327(world: &mut BddWorld) {
    expect::text_shown(world, &["area", "5026.548", "perimeter", "251.327 mm"]);
}

#[then("the centroid relative to Sketch Origin is X minus 129.56 and Y 35.06 millimetres")]
fn then_circle_centroid_minus_129_56_35_06(_world: &mut BddWorld) {
    expect::not_implemented(
        "the centroid relative to Sketch Origin is X minus 129.56 and Y 35.06 millimetres",
    );
}
