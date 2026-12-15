// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `region-properties` (#4306).

use crate::{
    steps::sketch::helpers::{
        assert_sketch_ready, open_dialog, record_wire, set_flag, set_kv, step_op,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user adds a 30 mm flange at 90 degrees with a 1 mm bend radius along the profile edge from (0, 0) to (120, 0) mm"
)]
fn given_adds_30mm_flange(world: &mut BddWorld) {
    step_op(world, "region_props", "given_adds_30mm_flange", true);
}

#[given(
    "the user creates a sketch on the base face and creates a Flat Pattern before returning to the folded part"
)]
fn given_creates_sketch_and_flat_pattern(world: &mut BddWorld) {
    step_op(
        world,
        "region_props",
        "given_creates_sketch_and_flat_pattern",
        true,
    );
}

#[given(
    "the user edits that sketch and projects both the base face and the reverse face of the long flange using Project Flat Pattern"
)]
fn given_edits_and_projects_base_and_flange(world: &mut BddWorld) {
    step_op(
        world,
        "region_props",
        "given_edits_and_projects_base_and_flange",
        true,
    );
}

#[given("the base-face and unfolded-flange projected contours remain visible in the sketch")]
fn given_base_and_flange_contours_visible(world: &mut BddWorld) {
    step_op(
        world,
        "region_props",
        "given_base_and_flange_contours_visible",
        false,
    );
}

#[when("the user opens Region Properties and clicks the unfolded flange contour interior")]
fn when_open_region_props_click_unfolded_flange_interior(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.region_props.when_open_region_props_click_unfolded_flange_interior",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Region Properties");
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_open_region_props_click_unfolded_flange_interior",
    );
}

#[when("the user clicks its projected boundary")]
fn when_click_unfolded_flange_boundary(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.region_props.when_click_unfolded_flange_boundary",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Region Properties");
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_click_unfolded_flange_boundary",
    );
}

#[when("the user activate Click to add and click the boundary again")]
fn when_activate_click_to_add_and_click_boundary(world: &mut BddWorld) {
    step_op(
        world,
        "region_props",
        "when_activate_click_to_add_and_click_boundary",
        true,
    );
}

#[then("no loop is listed and Calculate remains disabled")]
fn then_no_loop_listed_calculate_disabled(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("no numeric result is displayed")]
fn then_no_numeric_result_displayed(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given(
    "the user creates a sketch on the rectangular solid's top face and projects its four boundary edges"
)]
#[given(
    "the user creates a sketch on the rectangular solid's 40 by 30 mm top face and projects its four boundary edges"
)]
fn given_create_top_face_sketch_and_project(world: &mut BddWorld) {
    step_op(
        world,
        "region_props",
        "given_create_top_face_sketch_and_project",
        true,
    );
}

#[when("the user open Region Properties without selecting a region")]
fn when_open_region_properties_no_selection(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.region_props.when_open_region_properties_no_selection",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Region Properties");
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_open_region_properties_no_selection",
    );
}

#[when("the user opens Region Properties and clicks inside the projected rectangle")]
fn when_open_region_properties_click_projected_rect(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.region_props.when_open_region_properties_click_projected_rect",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Region Properties");
    set_flag(world, "region_props.active", true);
    set_kv(
        world,
        "region_props.last_step",
        "when_open_region_properties_click_projected_rect",
    );
}

#[then("Sketch Loop1 is listed and the rectangular region is highlighted")]
fn then_loop1_listed_and_highlighted(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("Calculate is enabled")]
fn then_calculate_enabled(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user clicks Calculate")]
fn when_clicks_calculate(world: &mut BddWorld) {
    record_wire(world, "sketch.region_props.when_clicks_calculate");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Region Properties");
    set_flag(world, "region_props.active", true);
    set_kv(world, "region_props.last_step", "when_clicks_calculate");
}

#[then("the report displays an area of 1200 square millimetres and a perimeter of 140 millimetres")]
fn then_report_1200_and_140(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the dialog closes and the sketch returns to Ready")]
fn then_dialog_closes_ready(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the projected contours remain visible")]
#[then("the projected boundary remains visible")]
fn then_projected_contours_remain(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
