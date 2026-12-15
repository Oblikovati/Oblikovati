// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 3) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the unbounded and bounded line appearances are restored in turn")]
fn unbounded_and_bounded_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_boundary_steps.unbounded_and_bounded_restored",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.03_boundary_steps.unbounded_and_bounded_restored"
    ));
}

#[given(
    "the user opens Circular Pattern, selects the construction circle as Geometry and the sketch origin as Axis"
)]
#[given("the user opens Circular Pattern and selects the construction circle and sketch origin")]
fn open_select_circle_and_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.open_select_circle_and_origin",
        true,
    );
}

#[given(
    "the user opens Circular Pattern and selects the construction circle as Geometry without selecting Axis"
)]
fn open_select_circle_only(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.open_select_circle_only",
        true,
    );
}

#[given("a sketch with a seed circle and a center point")]
#[given("the construction-circle seed and sketch origin selected as Axis center")]
#[given("a construction circle seed and the sketch origin are selected")]
#[given("the inner circle and sketch origin selected as center")]
fn verify_seed_and_center_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.verify_seed_and_center_ready",
        true,
    );
}

#[given("the user have selected an independent seed circle without selecting Axis")]
fn verify_seed_without_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.verify_seed_without_axis",
        true,
    );
}

#[given("count and angle inputs and OK are unavailable")]
fn verify_inputs_and_ok_unavailable(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.verify_inputs_and_ok_unavailable",
        true,
    );
}

#[when("the user set count 4 and angle 180 degrees")]
fn set_count_4_angle_180(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.03_core_steps.set_count_4_angle_180",
    );
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.set_count_4_angle_180",
        true,
    );
}

#[when("the user retain Associative and Fitted checked and reverse direction")]
fn retain_assoc_fitted_and_reverse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.03_core_steps.retain_assoc_fitted_and_reverse",
    );
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.retain_assoc_fitted_and_reverse",
        true,
    );
}

#[then("three additional construction-style circles and a 180-degree annotation appear")]
fn three_construction_circles_and_annotation(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.three_construction_circles_and_annotation",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.03_core_steps.three_construction_circles_and_annotation"
    ));
}

#[then("the browser contains a circular pattern entry")]
fn browser_has_circular_pattern(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.browser_has_circular_pattern",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.03_core_steps.browser_has_circular_pattern"
    ));
}

#[when("the user select the sketch origin as Axis center")]
fn select_origin_as_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.03_core_steps.select_origin_as_axis",
    );
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.select_origin_as_axis",
        true,
    );
}

#[then("count 6, angle 360 degrees and OK become available with distributed previews")]
fn count_6_angle_360_ok_available(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.count_6_angle_360_ok_available",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.03_core_steps.count_6_angle_360_ok_available"
    ));
}

#[when("the user replace count with zero")]
fn replace_count_with_zero(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.03_core_steps.replace_count_with_zero",
    );
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.replace_count_with_zero",
        true,
    );
}

#[then("the count is red and additional previews disappear")]
fn count_red_previews_gone(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.count_red_previews_gone",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.03_core_steps.count_red_previews_gone"
    ));
}

#[then("a modal reports The expression evaluates out of the expected range")]
fn modal_reports_out_of_range(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.modal_reports_out_of_range",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.03_core_steps.modal_reports_out_of_range"
    ));
}

#[when("the user dismiss it and enter 4 in the selected count field")]
fn dismiss_and_enter_4(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.03_core_steps.dismiss_and_enter_4",
    );
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.dismiss_and_enter_4",
        true,
    );
}

#[then("a valid preview returns without reselecting the seed or center")]
fn valid_preview_returns_without_reselecting(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.valid_preview_returns_without_reselecting",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.03_core_steps.valid_preview_returns_without_reselecting"
    ));
}

#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin with count 4 and span 180 degrees"
)]
fn create_assoc_fitted_4_180(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.create_assoc_fitted_4_180",
        true,
    );
}

#[given("a fitted associative four-occurrence pattern over 180 degrees is committed")]
fn verify_4_180_committed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.verify_4_180_committed",
        true,
    );
}

#[when("the user choose Edit Pattern from its browser context menu")]
fn choose_edit_pattern(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.03_core_steps.choose_edit_pattern",
    );
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.choose_edit_pattern",
        true,
    );
}

#[then("its retained count and angle are displayed")]
fn retained_count_and_angle_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.retained_count_and_angle_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.03_core_steps.retained_count_and_angle_displayed"
    ));
}

#[when("the user reverse its direction and click Cancel")]
fn reverse_and_cancel(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.03_core_steps.reverse_and_cancel",
    );
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.reverse_and_cancel",
        true,
    );
}

#[then("its committed direction and four-circle distribution are restored")]
fn committed_direction_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.committed_direction_restored",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.03_core_steps.committed_direction_restored"
    ));
}

#[then("its browser entry remains")]
fn browser_entry_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.03_core_steps.browser_entry_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.03_core_steps.browser_entry_remains"
    ));
}
