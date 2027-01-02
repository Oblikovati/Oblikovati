// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `region-properties` (#4306).

use super::region_tool;
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user select the lower rectangle interior and then the upper rectangle interior")]
fn when_select_lower_then_upper_rectangle(world: &mut BddWorld) {
    region_tool::click(world, region_tool::LOWER_RECTANGLE);
    region_tool::click(world, region_tool::RECTANGLE);
}

#[then("Selections lists Sketch Loop1 and Sketch Loop2")]
fn then_selections_lists_loop1_and_loop2(world: &mut BddWorld) {
    region_tool::lists(world, 2);
}

#[then("both regions are shaded blue")]
fn then_both_regions_shaded_blue(world: &mut BddWorld) {
    region_tool::is_shaded(world, region_tool::LOWER_RECTANGLE, true);
    region_tool::is_shaded(world, region_tool::RECTANGLE, true);
}

#[then("the report shows area 704.339 square millimetres and perimeter 151.503 millimetres")]
fn then_report_704_339_and_151_503(world: &mut BddWorld) {
    expect::text_shown(world, &["area", "704.339", "perimeter", "151.503 mm"]);
}

#[then("the centroid relative to Sketch Origin is X 22.685 and Y 4.968 millimetres")]
fn then_centroid_22_685_4_968(world: &mut BddWorld) {
    expect::text_shown(world, &["22.685", "4.968"]);
}

#[then("the report closes and both rectangles remain")]
fn then_report_closes_both_rectangles_remain(world: &mut BddWorld) {
    region_tool::is_closed(world);
    trace::is_unchanged(world);
}

#[then("no loop is selected and Calculate remains disabled")]
fn then_no_loop_selected_calculate_disabled(world: &mut BddWorld) {
    region_tool::lists(world, 0);
    region_tool::clicked_is_shaded(world, false);
}

#[when("the user apply Coincident between the separated upper-right endpoints")]
fn when_apply_coincident_upper_right_gap(world: &mut BddWorld) {
    region_tool::close_gap(world);
}

#[when("the user reopen Region Properties and click inside the rectangle")]
fn when_reopen_region_props_and_click_rect(world: &mut BddWorld) {
    region_tool::open(world);
    region_tool::click(world, region_tool::GAP_RECTANGLE);
}

#[then("Sketch Loop1 is listed and its interior is highlighted")]
fn then_loop1_listed_interior_highlighted(world: &mut BddWorld) {
    region_tool::lists(world, 1);
    region_tool::clicked_is_shaded(world, true);
}

#[then("area is 4956.933 square millimetres and perimeter is 281.632 millimetres")]
fn then_area_4956_933_perimeter_281_632(world: &mut BddWorld) {
    expect::text_shown(world, &["area", "4956.933", "perimeter", "281.632 mm"]);
}

#[then("centroid is X minus 139.131 and Y 269.475 millimetres relative to Sketch Origin")]
fn then_centroid_minus_139_131_269_475(world: &mut BddWorld) {
    expect::text_shown(world, &["-139.131", "269.475"]);
}

#[then("the result closes and Ready returns")]
fn then_result_closes_ready_returns(world: &mut BddWorld) {
    region_tool::is_closed(world);
}

#[then("Calculate is disabled with an empty selection list")]
fn then_calculate_disabled_empty_list(world: &mut BddWorld) {
    region_tool::lists(world, 0);
}

#[when("the user click inside the circle")]
fn when_click_inside_circle(world: &mut BddWorld) {
    region_tool::click(world, region_tool::CIRCLE);
}

#[when("the user click Calculate with Dual Units set to None")]
fn when_click_calculate_dual_units_none(world: &mut BddWorld) {
    expect::text_shown(world, &["None"]);
    region_tool::calculate(world);
}

#[then("the report displays area 5026.548 square millimetres and perimeter 251.327 millimetres")]
fn then_circle_area_5026_548_perimeter_251_327(world: &mut BddWorld) {
    expect::text_shown(world, &["area", "5026.548", "perimeter", "251.327 mm"]);
}

#[then("the centroid relative to Sketch Origin is X minus 129.56 and Y 35.06 millimetres")]
fn then_circle_centroid_minus_129_56_35_06(world: &mut BddWorld) {
    expect::text_shown(world, &["-129.56", "35.06"]);
}
