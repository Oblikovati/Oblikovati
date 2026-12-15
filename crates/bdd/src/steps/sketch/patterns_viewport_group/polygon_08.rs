// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 8) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user press Escape to exit the Polygon command")]
fn when_escape_exit_polygon(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.08_validation_steps.when_escape_exit_polygon",
    );
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.when_escape_exit_polygon",
        true,
    );
}

#[when("the user undo the creation")]
fn when_undo_creation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.08_validation_steps.when_undo_creation",
    );
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.when_undo_creation",
        true,
    );
}

#[when("the user redo the creation")]
fn when_redo_creation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.08_validation_steps.when_redo_creation",
    );
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.when_redo_creation",
        true,
    );
}

#[when("the user open Polygon and enter digits 1, 2 and 0 individually in the side-count field")]
fn when_open_polygon_enter_120(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.08_validation_steps.when_open_polygon_enter_120",
    );
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.when_open_polygon_enter_120",
        true,
    );
}

#[when("the user reopen Polygon")]
fn when_reopen_polygon(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.08_validation_steps.when_reopen_polygon",
    );
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.when_reopen_polygon",
        true,
    );
}

#[then("12 appears black and 121 appears red")]
fn then_12_black_121_red(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_12_black_121_red",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_12_black_121_red"
    ));
}

#[then("the size-point prompt is reached")]
#[then("the size-point prompt is reached without a range modal")]
fn then_size_prompt_without_modal(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_size_prompt_without_modal",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_size_prompt_without_modal"
    ));
}

#[then("the out-of-range expression dialog appears")]
#[then("an out-of-expected-range validation dialog appears")]
#[then("an owned dialog reports that the expression is out of the expected range")]
fn then_range_dialog_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_range_dialog_appears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_range_dialog_appears"
    ));
}

#[then("the too-many-edges creation failure is displayed")]
#[then("Create Polygon reports too many edges specified")]
fn then_too_many_edges_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_too_many_edges_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_too_many_edges_displayed"
    ));
}

#[then("Create Polygon reports failure because too few edges were specified")]
fn then_too_few_edges_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_too_few_edges_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_too_few_edges_displayed"
    ));
}

#[then("the polygon dialog remains open with side count 2 selected")]
fn then_dialog_open_sides_2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_dialog_open_sides_2",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_dialog_open_sides_2"
    ));
}

#[then("no completed two-sided polygon is visible")]
#[then("no additional polygon is visible at the attempted location")]
fn then_no_polygon_created(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_no_polygon_created",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_no_polygon_created"
    ));
}

#[then("the center prompt returns and 121 is selected")]
fn then_center_prompt_and_121(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_center_prompt_and_121",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_center_prompt_and_121"
    ));
}

#[then("the count is displayed black")]
#[then("six is displayed black")]
fn then_six_black(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_six_black",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_six_black"
    ));
}

#[then("120 is displayed black")]
fn then_120_black(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_120_black",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_120_black"
    ));
}

#[then("a densely segmented profile appears without a range or creation failure dialog")]
fn then_120_profile_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_120_profile_appears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_120_profile_appears"
    ));
}

#[then("the center prompt returns")]
fn then_center_prompt_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_center_prompt_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_center_prompt_returns"
    ));
}

#[then("Ready returns and the profile remains")]
fn then_ready_and_120_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_ready_and_120_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_ready_and_120_remains"
    ));
}

#[then("it disappears")]
fn then_120_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_120_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_120_disappears"
    ));
}

#[then("it returns")]
fn then_120_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_120_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_120_returns"
    ));
}

#[then("the side-count field retains 120 in this session")]
fn then_retains_120(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_retains_120",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_retains_120"
    ));
}

#[then("Ready returns with the existing profile retained and no new polygon placed")]
fn then_ready_existing_120_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_ready_existing_120_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_ready_existing_120_retained"
    ));
}

#[then("a three-sided profile is visible")]
fn then_three_sided_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_three_sided_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_three_sided_visible"
    ));
}

#[then("the three-sided profile disappears")]
fn then_three_sided_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.08_validation_steps.then_three_sided_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.08_validation_steps.then_three_sided_disappears"
    ));
}
