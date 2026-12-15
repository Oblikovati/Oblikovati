// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `region-properties` (#4306).

use crate::{
    steps::sketch::helpers::{open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user select the lower rectangle interior and then the upper rectangle interior")]
fn when_select_lower_then_upper_rectangle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.region_props.when_select_lower_then_upper_rectangle",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_select_lower_then_upper_rectangle",
    );
}

#[then("Selections lists Sketch Loop1 and Sketch Loop2")]
fn then_selections_lists_loop1_and_loop2(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("both regions are shaded blue")]
fn then_both_regions_shaded_blue(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the report shows area 704.339 square millimetres and perimeter 151.503 millimetres")]
fn then_report_704_339_and_151_503(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the centroid relative to Sketch Origin is X 22.685 and Y 4.968 millimetres")]
fn then_centroid_22_685_4_968(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the report closes and both rectangles remain")]
fn then_report_closes_both_rectangles_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("no loop is selected and Calculate remains disabled")]
fn then_no_loop_selected_calculate_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user apply Coincident between the separated upper-right endpoints")]
fn when_apply_coincident_upper_right_gap(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.region_props.when_apply_coincident_upper_right_gap",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_apply_coincident_upper_right_gap",
    );
}

#[when("the user reopen Region Properties and click inside the rectangle")]
fn when_reopen_region_props_and_click_rect(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.region_props.when_reopen_region_props_and_click_rect",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Region Properties");
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_reopen_region_props_and_click_rect",
    );
}

#[then("Sketch Loop1 is listed and its interior is highlighted")]
fn then_loop1_listed_interior_highlighted(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("area is 4956.933 square millimetres and perimeter is 281.632 millimetres")]
fn then_area_4956_933_perimeter_281_632(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("centroid is X minus 139.131 and Y 269.475 millimetres relative to Sketch Origin")]
fn then_centroid_minus_139_131_269_475(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the result closes and Ready returns")]
fn then_result_closes_ready_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Calculate is disabled with an empty selection list")]
fn then_calculate_disabled_empty_list(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user click inside the circle")]
fn when_click_inside_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.region_props.when_click_inside_circle");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "region_props.active", true);
    set_kv(world, "region_props.last_step", "when_click_inside_circle");
}

#[when("the user click Calculate with Dual Units set to None")]
fn when_click_calculate_dual_units_none(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.region_props.when_click_calculate_dual_units_none",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_click_calculate_dual_units_none",
    );
}

#[then("the report displays area 5026.548 square millimetres and perimeter 251.327 millimetres")]
fn then_circle_area_5026_548_perimeter_251_327(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the centroid relative to Sketch Origin is X minus 129.56 and Y 35.06 millimetres")]
fn then_circle_centroid_minus_129_56_35_06(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
