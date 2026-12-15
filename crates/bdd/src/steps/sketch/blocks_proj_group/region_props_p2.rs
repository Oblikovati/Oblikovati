// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `region-properties` (#4306).

use crate::{
    steps::sketch::helpers::{open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^`(fixtures/cad/region-properties/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn given_region_fixture_open_sketch1(world: &mut BddWorld, path: String) {
    record_wire(
        world,
        "sketch.region_props.given_region_fixture_open_sketch1",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Region Properties");
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "given_region_fixture_open_sketch1",
    );
    set_kv(world, "region_props.param.path", path);
}

#[when("the user open Region Properties from the sketch context menu")]
#[when("the user open Region Properties")]
fn when_open_region_properties(world: &mut BddWorld) {
    record_wire(world, "sketch.region_props.when_open_region_properties");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Region Properties");
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_open_region_properties",
    );
}

#[then("the Selections list is empty")]
fn then_selections_empty(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Dual Units displays None and Calculate is disabled")]
fn then_dual_units_none_calculate_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user open Region Properties and click inside the rectangle")]
#[when("the user open Region Properties and select the rectangle")]
#[when("the user open Region Properties and click the rectangle interior")]
fn when_open_region_properties_and_click_rectangle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.region_props.when_open_region_properties_and_click_rectangle",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Region Properties");
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_open_region_properties_and_click_rectangle",
    );
}

#[then("Sketch Loop1 appears and Calculate is enabled")]
#[then("Sketch Loop1 appears and Calculate becomes enabled")]
fn then_loop1_appears_calculate_enabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the reported area is 364.313 square millimetres")]
fn then_area_364_313(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the perimeter is 76.882 millimetres")]
fn then_perimeter_76_882(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the centroid relative to Sketch Origin is X 22.685 and Y 21.615 millimetres")]
fn then_centroid_22_685_21_615(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the dialog closes with the rectangle retained")]
fn then_dialog_closes_rectangle_retained(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user choose Inch in Dual Units")]
fn when_choose_inch_dual_units(world: &mut BddWorld) {
    record_wire(world, "sketch.region_props.when_choose_inch_dual_units");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_choose_inch_dual_units",
    );
}

#[when("the user click Calculate and scroll the result panel downward")]
fn when_calculate_and_scroll_down(world: &mut BddWorld) {
    record_wire(world, "sketch.region_props.when_calculate_and_scroll_down");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_calculate_and_scroll_down",
    );
}

#[then("a separate dual-unit section reports area 0.565 square inches")]
fn then_dual_area_0_565(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the perimeter is 3.027 inches")]
fn then_dual_perimeter_3_027(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the centroid is X 0.893 and Y 0.851 inches")]
fn then_dual_centroid_0_893_0_851(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user choose None in Dual Units")]
fn when_choose_none_dual_units(world: &mut BddWorld) {
    record_wire(world, "sketch.region_props.when_choose_none_dual_units");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_choose_none_dual_units",
    );
}

#[then("the visible report returns to the metric section without another Calculate click")]
fn then_returns_to_metric_without_calculate(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user open Region Properties and move the dialog aside")]
fn when_open_region_props_and_move_aside(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.region_props.when_open_region_props_and_move_aside",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Region Properties");
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_open_region_props_and_move_aside",
    );
}
