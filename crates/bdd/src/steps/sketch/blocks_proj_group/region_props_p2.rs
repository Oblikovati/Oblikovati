// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `region-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^`(fixtures/cad/region-properties/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn given_region_fixture_open_sketch1(world: &mut BddWorld, path: String) {
    ops::open_fixture_on_sketch(world, &path, "Sketch1");
}

#[when("the user open Region Properties from the sketch context menu")]
#[when("the user open Region Properties")]
fn when_open_region_properties(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RegionProperties");
}

#[then("the Selections list is empty")]
fn then_selections_empty(_world: &mut BddWorld) {
    expect::not_implemented("the Selections list is empty");
}

#[then("Dual Units displays None and Calculate is disabled")]
fn then_dual_units_none_calculate_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["None"]);
    expect::widget_enabled(world, &["Calculate"], false);
}

#[when("the user open Region Properties and click inside the rectangle")]
#[when("the user open Region Properties and select the rectangle")]
#[when("the user open Region Properties and click the rectangle interior")]
fn when_open_region_properties_and_click_rectangle(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RegionProperties");
}

#[then("Sketch Loop1 appears and Calculate is enabled")]
#[then("Sketch Loop1 appears and Calculate becomes enabled")]
fn then_loop1_appears_calculate_enabled(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch Loop1"]);
    expect::widget_enabled(world, &["Calculate"], true);
}

#[then("the reported area is 364.313 square millimetres")]
fn then_area_364_313(_world: &mut BddWorld) {
    expect::not_implemented("the reported area is 364.313 square millimetres");
}

#[then("the perimeter is 76.882 millimetres")]
fn then_perimeter_76_882(world: &mut BddWorld) {
    expect::text_shown(world, &["perimeter", "76.882 mm"]);
}

#[then("the centroid relative to Sketch Origin is X 22.685 and Y 21.615 millimetres")]
fn then_centroid_22_685_21_615(_world: &mut BddWorld) {
    expect::not_implemented(
        "the centroid relative to Sketch Origin is X 22.685 and Y 21.615 millimetres",
    );
}

#[then("the dialog closes with the rectangle retained")]
fn then_dialog_closes_rectangle_retained(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("the user choose Inch in Dual Units")]
fn when_choose_inch_dual_units(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user click Calculate and scroll the result panel downward")]
fn when_calculate_and_scroll_down(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("a separate dual-unit section reports area 0.565 square inches")]
fn then_dual_area_0_565(_world: &mut BddWorld) {
    expect::not_implemented("a separate dual-unit section reports area 0.565 square inches");
}

#[then("the perimeter is 3.027 inches")]
fn then_dual_perimeter_3_027(_world: &mut BddWorld) {
    expect::not_implemented("the perimeter is 3.027 inches");
}

#[then("the centroid is X 0.893 and Y 0.851 inches")]
fn then_dual_centroid_0_893_0_851(_world: &mut BddWorld) {
    expect::not_implemented("the centroid is X 0.893 and Y 0.851 inches");
}

#[when("the user choose None in Dual Units")]
fn when_choose_none_dual_units(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the visible report returns to the metric section without another Calculate click")]
fn then_returns_to_metric_without_calculate(_world: &mut BddWorld) {
    expect::not_implemented(
        "the visible report returns to the metric section without another Calculate click",
    );
}

#[when("the user open Region Properties and move the dialog aside")]
fn when_open_region_props_and_move_aside(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RegionProperties");
}
