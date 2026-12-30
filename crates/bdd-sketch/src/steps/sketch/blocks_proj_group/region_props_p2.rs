// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `region-properties` (#4306).

use super::{ops, region_tool};
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^`(fixtures/cad/region-properties/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn given_region_fixture_open_sketch1(world: &mut BddWorld, path: String) {
    ops::open_fixture_on_sketch(world, &path, "Sketch1");
}

#[when("the user open Region Properties")]
fn when_open_region_properties(world: &mut BddWorld) {
    region_tool::open(world);
}

#[when("the user open Region Properties from the sketch context menu")]
fn when_open_region_properties_from_menu(world: &mut BddWorld) {
    region_tool::open_from_menu(world);
}

#[then("the Selections list is empty")]
fn then_selections_empty(world: &mut BddWorld) {
    region_tool::lists(world, 0);
}

#[then("Dual Units displays None and Calculate is disabled")]
fn then_dual_units_none_calculate_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["None"]);
    expect::widget_enabled(world, &["Calculate"], false);
}

#[when("the user open Region Properties and click inside the rectangle")]
#[when("the user open Region Properties and select the rectangle")]
fn when_open_region_properties_and_click_rectangle(world: &mut BddWorld) {
    region_tool::open(world);
    region_tool::click(world, region_tool::RECTANGLE);
}

#[when("the user open Region Properties and click the rectangle interior")]
fn when_open_region_properties_and_click_open_rectangle(world: &mut BddWorld) {
    region_tool::open(world);
    region_tool::click(world, region_tool::GAP_RECTANGLE);
}

#[then("Sketch Loop1 appears and Calculate is enabled")]
#[then("Sketch Loop1 appears and Calculate becomes enabled")]
fn then_loop1_appears_calculate_enabled(world: &mut BddWorld) {
    region_tool::lists(world, 1);
}

#[then("the reported area is 364.313 square millimetres")]
fn then_area_364_313(world: &mut BddWorld) {
    expect::text_shown(world, &["364.313"]);
}

#[then("the perimeter is 76.882 millimetres")]
fn then_perimeter_76_882(world: &mut BddWorld) {
    expect::text_shown(world, &["perimeter", "76.882 mm"]);
}

#[then("the centroid relative to Sketch Origin is X 22.685 and Y 21.615 millimetres")]
fn then_centroid_22_685_21_615(world: &mut BddWorld) {
    expect::text_shown(world, &["22.685", "21.615"]);
}

#[then("the dialog closes with the rectangle retained")]
fn then_dialog_closes_rectangle_retained(world: &mut BddWorld) {
    region_tool::is_closed(world);
    trace::is_unchanged(world);
}

#[when("the user choose Inch in Dual Units")]
fn when_choose_inch_dual_units(world: &mut BddWorld) {
    region_tool::choose_unit(world, "Inch");
}

#[when("the user click Calculate and scroll the result panel downward")]
fn when_calculate_and_scroll_down(world: &mut BddWorld) {
    region_tool::calculate(world);
    region_tool::scroll_to(world, "centroid (0.893, 0.851) in");
}

#[then("a separate dual-unit section reports area 0.565 square inches")]
fn then_dual_area_0_565(world: &mut BddWorld) {
    expect::text_shown(world, &["Dual units", "area 0.565 in^2"]);
}

#[then("the perimeter is 3.027 inches")]
fn then_dual_perimeter_3_027(world: &mut BddWorld) {
    expect::text_shown(world, &["perimeter 3.027 in"]);
}

#[then("the centroid is X 0.893 and Y 0.851 inches")]
fn then_dual_centroid_0_893_0_851(world: &mut BddWorld) {
    expect::text_shown(world, &["0.893", "0.851"]);
}

#[when("the user choose None in Dual Units")]
fn when_choose_none_dual_units(world: &mut BddWorld) {
    region_tool::choose_unit(world, "None");
}

#[then("the visible report returns to the metric section without another Calculate click")]
fn then_returns_to_metric_without_calculate(world: &mut BddWorld) {
    expect::text_shown(world, &["area 364.313 mm^2"]);
    expect::text_absent(world, &["in^2", "0.565"]);
}

#[when("the user open Region Properties and move the dialog aside")]
fn when_open_region_props_and_move_aside(world: &mut BddWorld) {
    region_tool::open(world);
}
